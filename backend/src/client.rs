use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};
use ureq::http::HeaderMap;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::Agent;

use crate::config::{
    deserialize_null_default, join_host_port, value_to_plain_string, ConnectionSettings,
};

const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

// Keep RFC 3986 unreserved characters unescaped in path segments and query values.
const URL_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

static CRYPTO_INIT: Once = Once::new();

/// Ensures rustls uses the pure-Rust/ring CryptoProvider process-wide so HTTPS
/// works across Linux, macOS, and Windows without OpenSSL or CMake/NASM toolchains.
pub fn ensure_crypto_provider() {
    CRYPTO_INIT.call_once(|| {
        // Intentionally use ring so cross-platform DBX plugin CI builds do not require CMake/NASM.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

/// Unmarshals either a JSON integer, numeric string, empty string, or null
/// (Kie timestamps vary across LocalCSE versions).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct FlexibleInt64(pub i64);

impl Serialize for FlexibleInt64 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for FlexibleInt64 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Option::<Value>::deserialize(deserializer)?;
        match raw {
            None | Some(Value::Null) => Ok(FlexibleInt64(0)),
            Some(Value::Number(n)) => {
                if let Some(i) = n.as_i64() {
                    Ok(FlexibleInt64(i))
                } else if let Some(u) = n.as_u64() {
                    Ok(FlexibleInt64(u as i64))
                } else if let Some(f) = n.as_f64() {
                    Ok(FlexibleInt64(f as i64))
                } else {
                    Err(serde::de::Error::custom("invalid integer"))
                }
            }
            Some(Value::String(s)) => {
                let trimmed = s.trim();
                if trimmed.is_empty() {
                    return Ok(FlexibleInt64(0));
                }
                let n = trimmed
                    .parse::<i64>()
                    .map_err(|e| serde::de::Error::custom(format!("invalid int64 string: {e}")))?;
                Ok(FlexibleInt64(n))
            }
            Some(other) => Err(serde::de::Error::custom(format!(
                "expected integer or numeric string, got {other}"
            ))),
        }
    }
}

fn is_zero_flex(v: &FlexibleInt64) -> bool {
    v.0 == 0
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

#[derive(Debug)]
struct TunnelResolver {
    dial_host: String,
    dial_port: u16,
}

impl Resolver for TunnelResolver {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let scheme = uri.scheme_str().unwrap_or("https");
        let dial_uri: ureq::http::Uri = format!(
            "{scheme}://{}/",
            join_host_port(&self.dial_host, self.dial_port)
        )
        .parse()
        .map_err(|_| ureq::Error::HostNotFound)?;
        DefaultResolver::default().resolve(&dial_uri, config, timeout)
    }
}

/// Client for Huawei LocalCSE ServiceCenter v4 and Kie v1 REST APIs.
pub struct LocalCSEClient {
    settings: ConnectionSettings,
    agent: Agent,
}

impl LocalCSEClient {
    pub fn new(settings: ConnectionSettings) -> Self {
        ensure_crypto_provider();

        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .root_certs(RootCerts::WebPki)
            .disable_verification(settings.insecure_tls)
            .build();

        let config = Agent::config_builder()
            .timeout_global(Some(settings.timeout))
            .http_status_as_error(false)
            .tls_config(tls)
            .build();

        let agent = if settings.uses_https_tunnel() {
            Agent::with_parts(
                config,
                DefaultConnector::default(),
                TunnelResolver {
                    dial_host: settings.dial_host.clone(),
                    dial_port: settings.dial_port,
                },
            )
        } else {
            Agent::new_with_config(config)
        };

        Self { settings, agent }
    }

    pub fn settings(&self) -> &ConnectionSettings {
        &self.settings
    }

    fn govern_url(&self, path: &str) -> String {
        format!(
            "{}{}/v4/{}/govern{}",
            self.settings.request_base_url(),
            self.settings.api_prefix,
            encode_segment(&self.settings.project),
            path
        )
    }

    fn registry_url(&self, path: &str) -> String {
        format!(
            "{}{}/v4/{}/registry{}",
            self.settings.request_base_url(),
            self.settings.api_prefix,
            encode_segment(&self.settings.project),
            path
        )
    }

    fn kie_url(&self, path: &str) -> String {
        format!(
            "{}{}/v1/{}/kie{}",
            self.settings.request_base_url(),
            self.settings.api_prefix,
            encode_segment(&self.settings.project),
            path
        )
    }

    fn auth_header_value(&self) -> Option<String> {
        match self.settings.auth_type.as_str() {
            "bearer" if !self.settings.token.is_empty() => {
                let tok = &self.settings.token;
                if tok.len() >= 7 && tok[..7].eq_ignore_ascii_case("bearer ") {
                    Some(tok.clone())
                } else {
                    Some(format!("Bearer {tok}"))
                }
            }
            "basic" if !self.settings.username.is_empty() => {
                let creds = BASE64_STANDARD
                    .encode(format!("{}:{}", self.settings.username, self.settings.password));
                Some(format!("Basic {creds}"))
            }
            _ => None,
        }
    }

    fn do_json_raw(
        &self,
        method: &str,
        raw_url: &str,
        body: Option<&Value>,
    ) -> Result<(HeaderMap, Vec<u8>), String> {
        let encoded_body = match body {
            Some(v) => Some(
                serde_json::to_vec(v)
                    .map_err(|e| format!("failed to marshal request body: {e}"))?,
            ),
            None => None,
        };

        let auth = self.auth_header_value();

        let mut resp = match method {
            "GET" => {
                let mut req = self
                    .agent
                    .get(raw_url)
                    .header("Accept", "application/json")
                    .header("x-domain-name", &self.settings.domain);
                if let Some(ref a) = auth {
                    req = req.header("Authorization", a);
                }
                req.call()
            }
            "DELETE" => {
                let mut req = self
                    .agent
                    .delete(raw_url)
                    .header("Accept", "application/json")
                    .header("x-domain-name", &self.settings.domain);
                if let Some(ref a) = auth {
                    req = req.header("Authorization", a);
                }
                req.call()
            }
            "POST" => {
                let mut req = self
                    .agent
                    .post(raw_url)
                    .header("Accept", "application/json")
                    .header("x-domain-name", &self.settings.domain);
                if let Some(ref a) = auth {
                    req = req.header("Authorization", a);
                }
                if let Some(bytes) = encoded_body {
                    req = req.header("Content-Type", "application/json;charset=UTF-8");
                    req.send(bytes)
                } else {
                    req.send_empty()
                }
            }
            "PUT" => {
                let mut req = self
                    .agent
                    .put(raw_url)
                    .header("Accept", "application/json")
                    .header("x-domain-name", &self.settings.domain);
                if let Some(ref a) = auth {
                    req = req.header("Authorization", a);
                }
                if let Some(bytes) = encoded_body {
                    req = req.header("Content-Type", "application/json;charset=UTF-8");
                    req.send(bytes)
                } else {
                    req.send_empty()
                }
            }
            other => return Err(format!("unsupported HTTP method: {other}")),
        }
        .map_err(|e| format!("request to LocalCSE failed: {e}"))?;

        let status = resp.status();
        let headers = resp.headers().clone();

        let mut resp_bytes = Vec::new();
        resp.body_mut()
            .as_reader()
            .take((MAX_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut resp_bytes)
            .map_err(|e| format!("failed reading response: {e}"))?;
        if resp_bytes.len() > MAX_RESPONSE_BYTES {
            return Err(format!(
                "response exceeded {MAX_RESPONSE_BYTES} bytes limit"
            ));
        }

        let code = status.as_u16();
        if !(200..300).contains(&code) {
            let mut msg = extract_remote_error(&resp_bytes);
            if msg.is_empty() {
                msg = status.canonical_reason().unwrap_or("").to_string();
            }
            return Err(format!("LocalCSE HTTP {code}: {msg}"));
        }

        Ok((headers, resp_bytes))
    }

    fn do_json<T: serde::de::DeserializeOwned + Default>(
        &self,
        method: &str,
        raw_url: &str,
        body: Option<&Value>,
    ) -> Result<(HeaderMap, T), String> {
        let (headers, resp_bytes) = self.do_json_raw(method, raw_url, body)?;
        let trimmed = trim_ascii_bytes(&resp_bytes);
        if trimmed.is_empty() {
            return Ok((headers, T::default()));
        }
        let decoded: T = serde_json::from_slice(trimmed)
            .map_err(|e| format!("failed decoding LocalCSE JSON response: {e}"))?;
        Ok((headers, decoded))
    }

    fn do_json_empty(
        &self,
        method: &str,
        raw_url: &str,
        body: Option<&Value>,
    ) -> Result<HeaderMap, String> {
        let (headers, _) = self.do_json_raw(method, raw_url, body)?;
        Ok(headers)
    }

    // --- ServiceCenter Methods ---

    pub fn get_overview(&self) -> Result<OverviewResult, String> {
        let (stats, headers) = self.get_statistics()?;
        let checked_at_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut res = OverviewResult {
            connection: self.settings.summary(),
            statistics: stats,
            config_total: 0,
            kie_revision: String::new(),
            server_header: header_str(&headers, "server"),
            kie_available: false,
            kie_error: String::new(),
            checked_at_unix,
        };
        match self.get_config_summary() {
            Ok((total, revision)) => {
                res.kie_available = true;
                res.config_total = total;
                res.kie_revision = revision;
            }
            Err(err) => {
                res.kie_available = false;
                res.kie_error = err;
            }
        }
        Ok(res)
    }

    pub fn get_statistics(&self) -> Result<(ClusterStatistics, HeaderMap), String> {
        let u = self.govern_url("/microservices?options=statistics");
        let (headers, resp): (HeaderMap, StatisticsResponse) = self.do_json("GET", &u, None)?;
        Ok((resp.statistics, headers))
    }

    pub fn list_services(
        &self,
        filter: &ServiceFilter,
        options: &str,
    ) -> Result<Vec<ServiceDetail>, String> {
        let opts = if options.trim().is_empty() {
            "all"
        } else {
            options
        };
        let u = self.govern_url(&format!("/microservices?options={}", encode_segment(opts)));
        let (_, resp): (HeaderMap, AllServicesDetailResponse) = self.do_json("GET", &u, None)?;
        let mut filtered = Vec::with_capacity(resp.all_services_detail.len());
        for item in resp.all_services_detail {
            let ms = &item.micro_service;
            if !filter.app_id.is_empty() && !eq_fold(&ms.app_id, &filter.app_id) {
                continue;
            }
            if !filter.service_name.is_empty() && !contains_fold(&ms.service_name, &filter.service_name)
            {
                continue;
            }
            if !filter.environment.is_empty() && !eq_fold(&ms.environment, &filter.environment) {
                continue;
            }
            if !filter.version.is_empty() && !contains_fold(&ms.version, &filter.version) {
                continue;
            }
            if !filter.search.is_empty()
                && !contains_fold(&ms.service_name, &filter.search)
                && !contains_fold(&ms.app_id, &filter.search)
                && !contains_fold(&ms.version, &filter.search)
                && !contains_fold(&ms.environment, &filter.search)
                && !eq_fold(&ms.service_id, &filter.search)
            {
                continue;
            }
            filtered.push(item);
        }
        filtered.sort_by(|a, b| {
            a.micro_service
                .app_id
                .cmp(&b.micro_service.app_id)
                .then_with(|| a.micro_service.service_name.cmp(&b.micro_service.service_name))
                .then_with(|| a.micro_service.version.cmp(&b.micro_service.version))
        });
        Ok(filtered)
    }

    pub fn get_service_detail(&self, service_id: &str) -> Result<ServiceDetail, String> {
        let id = service_id.trim();
        if id.is_empty() {
            return Err("serviceId is required".to_string());
        }
        let u = self.govern_url(&format!("/microservices/{}?options=all", encode_segment(id)));
        let (_, mut resp): (HeaderMap, SingleServiceDetailResponse) =
            self.do_json("GET", &u, None)?;
        // The govern/detail endpoint is served from ServiceCenter's cache and can
        // briefly lag behind instance register/status/deregister calls. Prefer the
        // strongly consistent registry instances endpoint so the detail pane and
        // service-scoped instance lists reflect changes immediately, while keeping
        // any cache fallback observable.
        match self.list_service_instances(id) {
            Ok(instances) => {
                resp.service.instances = instances;
                resp.service.instances_source = "registry".to_string();
            }
            Err(err) => {
                eprintln!(
                    "[dbx-plugin-localcse] registry instances lookup failed for {id}, falling back to govern cache: {err}"
                );
                resp.service.instances_source = "govern-cache".to_string();
                resp.service.instances_warning = err;
            }
        }
        Ok(resp.service)
    }

    pub fn list_service_instances(
        &self,
        service_id: &str,
    ) -> Result<Vec<MicroServiceInstance>, String> {
        let id = service_id.trim();
        if id.is_empty() {
            return Err("serviceId is required".to_string());
        }
        let u = self.registry_url(&format!(
            "/microservices/{}/instances",
            encode_segment(id)
        ));
        #[derive(Default, Deserialize)]
        struct InstancesResp {
            #[serde(default, deserialize_with = "deserialize_null_default")]
            instances: Vec<MicroServiceInstance>,
        }
        let (_, resp): (HeaderMap, InstancesResp) = self.do_json("GET", &u, None)?;
        Ok(resp.instances)
    }

    pub fn get_service_schema(
        &self,
        service_id: &str,
        schema_id: &str,
    ) -> Result<SchemaInfo, String> {
        let service_id = service_id.trim();
        let schema_id = schema_id.trim();
        if service_id.is_empty() || schema_id.is_empty() {
            return Err("serviceId and schemaId are required".to_string());
        }
        let u = self.registry_url(&format!(
            "/microservices/{}/schemas/{}",
            encode_segment(service_id),
            encode_segment(schema_id)
        ));
        #[derive(Default, Deserialize)]
        struct SchemaResp {
            #[serde(default, deserialize_with = "deserialize_null_default")]
            schema: String,
            #[serde(default, deserialize_with = "deserialize_null_default")]
            summary: String,
        }
        let (_, resp): (HeaderMap, SchemaResp) = self.do_json("GET", &u, None)?;
        Ok(SchemaInfo {
            schema_id: schema_id.to_string(),
            schema: resp.schema,
            summary: resp.summary,
        })
    }

    pub fn create_service(&self, req: &CreateServiceRequest) -> Result<String, String> {
        if req.app_id.trim().is_empty()
            || req.service_name.trim().is_empty()
            || req.version.trim().is_empty()
        {
            return Err("appId, serviceName, and version are required".to_string());
        }
        let mut svc = serde_json::Map::new();
        svc.insert("appId".into(), json!(req.app_id.trim()));
        svc.insert("serviceName".into(), json!(req.service_name.trim()));
        svc.insert("version".into(), json!(req.version.trim()));
        svc.insert("environment".into(), json!(req.environment.trim()));
        svc.insert("description".into(), json!(req.description));
        if !req.level.is_empty() {
            svc.insert("level".into(), json!(req.level));
        }
        if !req.status.is_empty() {
            svc.insert("status".into(), json!(req.status));
        }
        if !req.framework_name.is_empty() || !req.framework_version.is_empty() {
            svc.insert(
                "framework".into(),
                json!({
                    "name": req.framework_name.trim(),
                    "version": req.framework_version.trim(),
                }),
            );
        }
        if !req.properties.is_empty() {
            svc.insert("properties".into(), json!(req.properties));
        }
        #[derive(Default, Deserialize)]
        struct CreateResp {
            #[serde(
                default,
                rename = "serviceId",
                deserialize_with = "deserialize_null_default"
            )]
            service_id: String,
        }
        let u = self.registry_url("/microservices");
        let body = json!({ "service": Value::Object(svc) });
        let (_, resp): (HeaderMap, CreateResp) = self.do_json("POST", &u, Some(&body))?;
        Ok(resp.service_id)
    }

    pub fn delete_service(&self, service_id: &str, force: bool) -> Result<(), String> {
        let service_id = service_id.trim();
        if service_id.is_empty() {
            return Err("serviceId is required".to_string());
        }
        let force_str = if force { "true" } else { "false" };
        let u = self.registry_url(&format!(
            "/microservices/{}?force={force_str}",
            encode_segment(service_id)
        ));
        self.do_json_empty("DELETE", &u, None)?;
        Ok(())
    }

    pub fn list_instances(
        &self,
        filter: &InstanceFilter,
    ) -> Result<Vec<InstanceWithService>, String> {
        if !filter.service_id.is_empty() {
            let detail = self.get_service_detail(&filter.service_id)?;
            if !detail.instances_warning.is_empty() {
                return Err(format!(
                    "failed to fetch strongly consistent instances from registry: {}",
                    detail.instances_warning
                ));
            }
            return Ok(flatten_instances(&[detail], filter));
        }
        let services = self.list_services(
            &ServiceFilter {
                app_id: filter.app_id.clone(),
                service_name: filter.service_name.clone(),
                ..ServiceFilter::default()
            },
            "instances",
        )?;
        Ok(flatten_instances(&services, filter))
    }

    pub fn update_instance_status(
        &self,
        service_id: &str,
        instance_id: &str,
        status: &str,
    ) -> Result<(), String> {
        let service_id = service_id.trim();
        let instance_id = instance_id.trim();
        let status = status.trim().to_ascii_uppercase();
        if service_id.is_empty() || instance_id.is_empty() {
            return Err("serviceId and instanceId are required".to_string());
        }
        if !is_valid_instance_status(&status) {
            return Err(format!(
                "invalid instance status {status:?} (expected UP, DOWN, OUTOFSERVICE, STARTING, or TESTING)"
            ));
        }
        let u = self.registry_url(&format!(
            "/microservices/{}/instances/{}/status?value={}",
            encode_segment(service_id),
            encode_segment(instance_id),
            encode_segment(&status)
        ));
        self.do_json_empty("PUT", &u, None)?;
        Ok(())
    }

    pub fn deregister_instance(&self, service_id: &str, instance_id: &str) -> Result<(), String> {
        let service_id = service_id.trim();
        let instance_id = instance_id.trim();
        if service_id.is_empty() || instance_id.is_empty() {
            return Err("serviceId and instanceId are required".to_string());
        }
        let u = self.registry_url(&format!(
            "/microservices/{}/instances/{}",
            encode_segment(service_id),
            encode_segment(instance_id)
        ));
        self.do_json_empty("DELETE", &u, None)?;
        Ok(())
    }

    // --- Kie Config Center Methods ---

    /// Lightweight count + revision check using `limit=1&offset=0` so `get_overview`
    /// avoids a full paginated scan of all configs on every refresh cycle.
    pub fn get_config_summary(&self) -> Result<(usize, String), String> {
        let u = self.kie_url("/kv?limit=1&offset=0");
        let (headers, resp): (HeaderMap, KiePageResponse) = self.do_json("GET", &u, None)?;
        let revision = header_str(&headers, "x-kie-revision");
        if let Some(total) = resp.total {
            return Ok((total, revision));
        }
        if resp.data.is_empty() {
            return Ok((0, revision));
        }
        // Fallback for non-standard gateways that omit `total`.
        let full = self.list_configs(&ConfigFilter::default())?;
        let rev = if full.revision.is_empty() {
            revision
        } else {
            full.revision
        };
        Ok((full.total, rev))
    }

    pub fn list_configs(&self, filter: &ConfigFilter) -> Result<KieListResponse, String> {
        // Kie caps `limit` at 100 and defaults to a single page; walk all pages so
        // deployments with more than one page of configs are fully visible.
        const PAGE_SIZE: usize = 100;
        const MAX_PAGES: usize = 1000;
        self.list_configs_with_budget(filter, PAGE_SIZE, MAX_PAGES)
    }

    pub fn list_configs_with_budget(
        &self,
        filter: &ConfigFilter,
        page_size: usize,
        max_pages: usize,
    ) -> Result<KieListResponse, String> {
        let page_size = page_size.clamp(1, 100);
        let max_pages = max_pages.max(1);
        let mut all_data: Vec<KieKV> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();
        let mut revision = String::new();
        let mut raw_fetched: usize = 0;
        let mut truncated = false;

        for page in 0..max_pages {
            let offset = page * page_size;
            let u = self.kie_url(&format!("/kv?limit={page_size}&offset={offset}"));
            let (headers, resp): (HeaderMap, KiePageResponse) = self.do_json("GET", &u, None)?;
            if revision.is_empty() {
                revision = header_str(&headers, "x-kie-revision");
            }
            let page_len = resp.data.len();
            raw_fetched += page_len;
            for item in resp.data {
                if !item.id.is_empty() && !seen_ids.insert(item.id.clone()) {
                    continue;
                }
                all_data.push(item);
            }
            let reached_reported_total =
                matches!(resp.total, Some(t) if t > 0 && raw_fetched >= t);
            if page_len == 0 || page_len < page_size || reached_reported_total {
                break;
            }
            if page + 1 == max_pages {
                truncated = true;
                eprintln!(
                    "[dbx-plugin-localcse] Kie config listing reached page budget ({max_pages} pages, {raw_fetched} items); results may be incomplete"
                );
            }
        }
        let mut filtered: Vec<KieKV> = all_data
            .into_iter()
            .filter(|item| matches_config_filter(item, filter))
            .collect();
        filtered.sort_by(|a, b| {
            b.update_time
                .cmp(&a.update_time)
                .then_with(|| a.key.cmp(&b.key))
        });
        let total = filtered.len();
        Ok(KieListResponse {
            total,
            revision,
            data: filtered,
            truncated,
        })
    }

    pub fn get_config(&self, kv_id: &str) -> Result<KieKV, String> {
        let kv_id = kv_id.trim();
        if kv_id.is_empty() {
            return Err("kvId is required".to_string());
        }
        let u = self.kie_url(&format!("/kv/{}", encode_segment(kv_id)));
        let (_, resp): (HeaderMap, KieKV) = self.do_json("GET", &u, None)?;
        Ok(resp)
    }

    pub fn create_config(&self, mut req: CreateConfigRequest) -> Result<KieKV, String> {
        req.key = req.key.trim().to_string();
        if req.key.is_empty() {
            return Err("key is required".to_string());
        }
        if req.value_type.is_empty() {
            req.value_type = "text".to_string();
        }
        req.value_type = req.value_type.trim().to_ascii_lowercase();
        if req.status.is_empty() {
            req.status = "enabled".to_string();
        }
        req.status = req.status.trim().to_ascii_lowercase();
        if req.status != "enabled" && req.status != "disabled" {
            return Err(format!(
                "invalid config status {:?} (expected enabled or disabled)",
                req.status
            ));
        }
        let mut body = serde_json::Map::new();
        body.insert("key".into(), json!(req.key));
        body.insert("value".into(), json!(req.value));
        body.insert("value_type".into(), json!(req.value_type));
        body.insert("status".into(), json!(req.status));
        if !req.labels.is_empty() {
            body.insert("labels".into(), json!(req.labels));
        }
        let u = self.kie_url("/kv");
        let body_val = Value::Object(body);
        let (_, resp): (HeaderMap, KieKV) = self.do_json("POST", &u, Some(&body_val))?;
        Ok(resp)
    }

    pub fn update_config(
        &self,
        kv_id: &str,
        req: UpdateConfigRequest,
    ) -> Result<KieKV, String> {
        let kv_id = kv_id.trim();
        if kv_id.is_empty() {
            return Err("kvId is required".to_string());
        }
        let mut body = serde_json::Map::new();
        if let Some(val) = req.value {
            body.insert("value".into(), json!(val));
        }
        if let Some(status) = req.status {
            let st = status.trim().to_ascii_lowercase();
            if st != "enabled" && st != "disabled" {
                return Err(format!(
                    "invalid config status {st:?} (expected enabled or disabled)"
                ));
            }
            body.insert("status".into(), json!(st));
        }
        if body.is_empty() {
            return Err("at least one of value or status is required".to_string());
        }
        let u = self.kie_url(&format!("/kv/{}", encode_segment(kv_id)));
        let body_val = Value::Object(body);
        let (_, resp): (HeaderMap, KieKV) = self.do_json("PUT", &u, Some(&body_val))?;
        Ok(resp)
    }

    pub fn delete_config(&self, kv_id: &str) -> Result<(), String> {
        let kv_id = kv_id.trim();
        if kv_id.is_empty() {
            return Err("kvId is required".to_string());
        }
        let u = self.kie_url(&format!("/kv/{}", encode_segment(kv_id)));
        self.do_json_empty("DELETE", &u, None)?;
        Ok(())
    }

    pub fn get_config_history(&self, kv_id: &str) -> Result<KieListResponse, String> {
        let kv_id = kv_id.trim();
        if kv_id.is_empty() {
            return Err("kvId is required".to_string());
        }
        let u = self.kie_url(&format!("/revision/{}", encode_segment(kv_id)));
        let (headers, mut resp): (HeaderMap, KieListResponse) = self.do_json("GET", &u, None)?;
        resp.data.sort_by(|a, b| {
            b.update_revision
                .cmp(&a.update_revision)
                .then_with(|| b.update_time.cmp(&a.update_time))
        });
        resp.revision = header_str(&headers, "x-kie-revision");
        if resp.total == 0 {
            resp.total = resp.data.len();
        }
        Ok(resp)
    }

    pub fn rollback_config(
        &self,
        kv_id: &str,
        target_revision: i64,
    ) -> Result<KieKV, String> {
        if target_revision <= 0 {
            return Err("revision must be positive".to_string());
        }
        let history = self.get_config_history(kv_id)?;
        let target = history
            .data
            .iter()
            .find(|item| item.update_revision == target_revision)
            .ok_or_else(|| {
                format!("revision {target_revision} not found for config {kv_id}")
            })?;
        let status = if target.status.is_empty() {
            None
        } else {
            Some(target.status.clone())
        };
        self.update_config(
            kv_id,
            UpdateConfigRequest {
                value: Some(target.value.clone()),
                status,
            },
        )
    }
}

// --- ServiceCenter Models ---

#[derive(Debug, Default, Deserialize)]
struct StatisticsResponse {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    statistics: ClusterStatistics,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterStatistics {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub services: ServiceStats,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub instances: InstanceStats,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub apps: AppStats,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServiceStats {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub count: i32,
    #[serde(
        default,
        rename = "onlineCount",
        deserialize_with = "deserialize_null_default"
    )]
    pub online_count: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceStats {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub count: i32,
    #[serde(
        default,
        rename = "countByDomain",
        deserialize_with = "deserialize_null_default"
    )]
    pub count_by_domain: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppStats {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub count: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FrameworkInfo {
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub name: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicroService {
    #[serde(
        default,
        rename = "serviceId",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub service_id: String,
    #[serde(
        default,
        rename = "appId",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub app_id: String,
    #[serde(
        default,
        rename = "serviceName",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub service_name: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub version: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub environment: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub description: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub level: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub status: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub schemas: Vec<String>,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub properties: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framework: Option<FrameworkInfo>,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub timestamp: String,
    #[serde(
        default,
        rename = "modTimestamp",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub mod_timestamp: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HealthCheck {
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub mode: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "is_zero_i32"
    )]
    pub port: i32,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "is_zero_i32"
    )]
    pub interval: i32,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "is_zero_i32"
    )]
    pub times: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MicroServiceInstance {
    #[serde(
        default,
        rename = "instanceId",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub instance_id: String,
    #[serde(
        default,
        rename = "serviceId",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub service_id: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub endpoints: Vec<String>,
    #[serde(
        default,
        rename = "hostName",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub host_name: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub status: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub properties: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "healthCheck",
        skip_serializing_if = "Option::is_none"
    )]
    pub health_check: Option<HealthCheck>,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub timestamp: String,
    #[serde(
        default,
        rename = "modTimestamp",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub mod_timestamp: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchemaInfo {
    #[serde(
        default,
        rename = "schemaId",
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub schema_id: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub schema: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServiceDetail {
    #[serde(
        default,
        rename = "microService",
        deserialize_with = "deserialize_null_default"
    )]
    pub micro_service: MicroService,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub instances: Vec<MicroServiceInstance>,
    #[serde(
        default,
        rename = "schemaInfos",
        deserialize_with = "deserialize_null_default"
    )]
    pub schema_infos: Vec<SchemaInfo>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub providers: Vec<MicroService>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub consumers: Vec<MicroService>,
    #[serde(
        default,
        rename = "instancesSource",
        skip_serializing_if = "String::is_empty"
    )]
    pub instances_source: String,
    #[serde(
        default,
        rename = "instancesWarning",
        skip_serializing_if = "String::is_empty"
    )]
    pub instances_warning: String,
}

#[derive(Debug, Default, Deserialize)]
struct AllServicesDetailResponse {
    #[serde(
        default,
        rename = "allServicesDetail",
        deserialize_with = "deserialize_null_default"
    )]
    all_services_detail: Vec<ServiceDetail>,
}

#[derive(Debug, Default, Deserialize)]
struct SingleServiceDetailResponse {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    service: ServiceDetail,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceWithService {
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    #[serde(rename = "serviceId")]
    pub service_id: String,
    #[serde(rename = "appId")]
    pub app_id: String,
    #[serde(rename = "serviceName")]
    pub service_name: String,
    pub environment: String,
    pub version: String,
    #[serde(rename = "hostName")]
    pub host_name: String,
    pub endpoints: Vec<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "healthCheck",
        skip_serializing_if = "Option::is_none"
    )]
    pub health_check: Option<HealthCheck>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub timestamp: String,
    #[serde(
        default,
        rename = "modTimestamp",
        skip_serializing_if = "String::is_empty"
    )]
    pub mod_timestamp: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CreateServiceRequest {
    #[serde(
        default,
        rename = "appId",
        deserialize_with = "deserialize_null_default"
    )]
    pub app_id: String,
    #[serde(
        default,
        rename = "serviceName",
        deserialize_with = "deserialize_null_default"
    )]
    pub service_name: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub version: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub environment: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub description: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub level: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub status: String,
    #[serde(
        default,
        rename = "frameworkName",
        deserialize_with = "deserialize_null_default"
    )]
    pub framework_name: String,
    #[serde(
        default,
        rename = "frameworkVersion",
        deserialize_with = "deserialize_null_default"
    )]
    pub framework_version: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub properties: BTreeMap<String, String>,
}

#[derive(Debug, Default, Clone)]
pub struct ServiceFilter {
    pub app_id: String,
    pub service_name: String,
    pub environment: String,
    pub version: String,
    pub search: String,
}

#[derive(Debug, Default, Clone)]
pub struct InstanceFilter {
    pub service_id: String,
    pub app_id: String,
    pub service_name: String,
    pub status: String,
    pub search: String,
}

// --- Kie Config Center Models ---

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KieKV {
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub id: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub key: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub value: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub value_type: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub status: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub labels: BTreeMap<String, String>,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub label_format: String,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "is_zero_i64"
    )]
    pub create_revision: i64,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "is_zero_i64"
    )]
    pub update_revision: i64,
    #[serde(default, skip_serializing_if = "is_zero_flex")]
    pub create_time: FlexibleInt64,
    #[serde(default, skip_serializing_if = "is_zero_flex")]
    pub update_time: FlexibleInt64,
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Default, Deserialize)]
struct KiePageResponse {
    #[serde(default)]
    total: Option<usize>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    data: Vec<KieKV>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KieListResponse {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub total: usize,
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub revision: String,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub data: Vec<KieKV>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub truncated: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ConfigFilter {
    pub key: String,
    pub status: String,
    pub app: String,
    pub service: String,
    pub environment: String,
    pub label: String,
    pub search: String,
}

#[derive(Debug, Default, Clone)]
pub struct CreateConfigRequest {
    pub key: String,
    pub value: String,
    pub value_type: String,
    pub status: String,
    pub labels: BTreeMap<String, String>,
}

#[derive(Debug, Default, Clone)]
pub struct UpdateConfigRequest {
    pub value: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OverviewResult {
    pub connection: Value,
    pub statistics: ClusterStatistics,
    #[serde(rename = "configTotal")]
    pub config_total: usize,
    #[serde(rename = "kieRevision", skip_serializing_if = "String::is_empty")]
    pub kie_revision: String,
    #[serde(rename = "server", skip_serializing_if = "String::is_empty")]
    pub server_header: String,
    #[serde(rename = "kieAvailable")]
    pub kie_available: bool,
    #[serde(rename = "kieError", skip_serializing_if = "String::is_empty")]
    pub kie_error: String,
    #[serde(rename = "checkedAtUnix")]
    pub checked_at_unix: i64,
}

// --- Helpers ---

fn encode_segment(s: &str) -> String {
    utf8_percent_encode(s, URL_ENCODE_SET).to_string()
}

fn header_str(headers: &HeaderMap, name: &str) -> String {
    headers
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string()
}

fn trim_ascii_bytes(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map(|i| i + 1)
        .unwrap_or(start);
    &bytes[start..end]
}

fn extract_remote_error(body: &[u8]) -> String {
    let trimmed = trim_ascii_bytes(body);
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(Value::Object(obj)) = serde_json::from_slice::<Value>(trimmed) {
        let mut parts = Vec::new();
        for k in ["errorCode", "code", "errorMessage", "message", "detail"] {
            if let Some(v) = obj.get(k) {
                if !v.is_null() {
                    let s = value_to_plain_string(v);
                    let s = s.trim();
                    if !s.is_empty() {
                        parts.push(s.to_string());
                    }
                }
            }
        }
        if !parts.is_empty() {
            return parts.join(": ");
        }
    }
    let s = String::from_utf8_lossy(trimmed);
    if s.chars().count() > 400 {
        let truncated: String = s.chars().take(400).collect();
        format!("{truncated}...")
    } else {
        s.into_owned()
    }
}

fn is_valid_instance_status(status: &str) -> bool {
    matches!(
        status,
        "UP" | "DOWN" | "OUTOFSERVICE" | "STARTING" | "TESTING"
    )
}

fn flatten_instances(
    services: &[ServiceDetail],
    filter: &InstanceFilter,
) -> Vec<InstanceWithService> {
    let mut out = Vec::new();
    for svc in services {
        let ms = &svc.micro_service;
        for inst in &svc.instances {
            if !filter.status.is_empty() && !eq_fold(&inst.status, &filter.status) {
                continue;
            }
            if !filter.search.is_empty() {
                let matched = contains_fold(&inst.host_name, &filter.search)
                    || eq_fold(&inst.instance_id, &filter.search)
                    || contains_fold(&ms.service_name, &filter.search)
                    || contains_fold(&ms.app_id, &filter.search)
                    || contains_fold(&inst.status, &filter.search)
                    || inst
                        .endpoints
                        .iter()
                        .any(|ep| contains_fold(ep, &filter.search));
                if !matched {
                    continue;
                }
            }
            let version = if inst.version.is_empty() {
                ms.version.clone()
            } else {
                inst.version.clone()
            };
            out.push(InstanceWithService {
                instance_id: inst.instance_id.clone(),
                service_id: ms.service_id.clone(),
                app_id: ms.app_id.clone(),
                service_name: ms.service_name.clone(),
                environment: ms.environment.clone(),
                version,
                host_name: inst.host_name.clone(),
                endpoints: inst.endpoints.clone(),
                status: inst.status.clone(),
                properties: inst.properties.clone(),
                health_check: inst.health_check.clone(),
                timestamp: inst.timestamp.clone(),
                mod_timestamp: inst.mod_timestamp.clone(),
            });
        }
    }
    out
}

fn matches_config_filter(item: &KieKV, filter: &ConfigFilter) -> bool {
    if !filter.key.is_empty() && !contains_fold(&item.key, &filter.key) {
        return false;
    }
    if !filter.status.is_empty() && !eq_fold(&item.status, &filter.status) {
        return false;
    }
    if !filter.app.is_empty()
        && !eq_fold(
            item.labels.get("app").map(String::as_str).unwrap_or(""),
            &filter.app,
        )
    {
        return false;
    }
    if !filter.service.is_empty()
        && !eq_fold(
            item.labels.get("service").map(String::as_str).unwrap_or(""),
            &filter.service,
        )
    {
        return false;
    }
    if !filter.environment.is_empty()
        && !eq_fold(
            item.labels
                .get("environment")
                .map(String::as_str)
                .unwrap_or(""),
            &filter.environment,
        )
    {
        return false;
    }
    if !filter.label.is_empty() {
        if let Some((k, v)) = filter.label.split_once('=') {
            let actual = item
                .labels
                .get(k.trim())
                .map(String::as_str)
                .unwrap_or("");
            if !eq_fold(actual, v.trim()) {
                return false;
            }
        } else {
            let found = item
                .labels
                .iter()
                .any(|(lk, lv)| contains_fold(lk, &filter.label) || contains_fold(lv, &filter.label));
            if !found {
                return false;
            }
        }
    }
    if !filter.search.is_empty() {
        if contains_fold(&item.key, &filter.search) || contains_fold(&item.value, &filter.search) {
            return true;
        }
        return item
            .labels
            .iter()
            .any(|(lk, lv)| contains_fold(lk, &filter.search) || contains_fold(lv, &filter.search));
    }
    true
}

fn contains_fold(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

fn eq_fold(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
