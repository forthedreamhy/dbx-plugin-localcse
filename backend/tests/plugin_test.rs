use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use dbx_plugin_localcse::client::{ConfigFilter, FlexibleInt64, InstanceFilter, LocalCSEClient};
use dbx_plugin_localcse::config::{join_host_port, normalize_prefix, parse_lifecycle};
use dbx_plugin_localcse::handler::{LocalCSEPlugin, PLUGIN_ID, PLUGIN_VERSION};
use dbx_plugin_sdk::{PluginHandler, RequestContext};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy)]
enum TotalMode {
    Present,
    Missing,
    Null,
}

#[derive(Debug)]
struct MockState {
    instance_status: String,
    config_value: String,
    config_status: String,
    deleted_service: String,
    deleted_config: String,
    deregistered: String,
    govern_empty_instances: bool,
    registry_instances_error: bool,
    config_count: usize,
    total_mode: TotalMode,
    kie_queries: Vec<(usize, usize)>,
}

impl Default for MockState {
    fn default() -> Self {
        Self {
            instance_status: "UP".to_string(),
            config_value: "server:\n  port: 8080\n".to_string(),
            config_status: "enabled".to_string(),
            deleted_service: String::new(),
            deleted_config: String::new(),
            deregistered: String::new(),
            govern_empty_instances: false,
            registry_instances_error: false,
            config_count: 1,
            total_mode: TotalMode::Present,
            kie_queries: Vec::new(),
        }
    }
}

struct MockServer {
    port: u16,
    state: Arc<Mutex<MockState>>,
    shutdown: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();

        let state = Arc::new(Mutex::new(MockState::default()));
        let shutdown = Arc::new(AtomicBool::new(false));
        let state_bg = state.clone();
        let shutdown_bg = shutdown.clone();

        let handle = thread::spawn(move || {
            while !shutdown_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let st = state_bg.clone();
                        thread::spawn(move || handle_http_conn(stream, st));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            port,
            state,
            shutdown,
            handle: Some(handle),
        }
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn handle_http_conn(mut stream: std::net::TcpStream, state: Arc<Mutex<MockState>>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_string();
    let target = parts[1].to_string();
    let (path, query_str) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let content_len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body_bytes = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body_bytes).is_err() {
        return;
    }

    let query = parse_query(&query_str);
    let (status_code, status_text, extra_headers, resp_body) =
        route_mock(&method, &path, &query, &headers, &body_bytes, &state);

    let mut header_buf = format!(
        "HTTP/1.1 {status_code} {status_text}\r\nConnection: close\r\nContent-Length: {}\r\n",
        resp_body.len()
    );
    if !resp_body.is_empty() {
        header_buf.push_str("Content-Type: application/json\r\n");
    }
    for (k, v) in extra_headers {
        header_buf.push_str(&format!("{k}: {v}\r\n"));
    }
    header_buf.push_str("\r\n");

    let _ = stream.write_all(header_buf.as_bytes());
    let _ = stream.write_all(&resp_body);
    let _ = stream.flush();
}

fn parse_query(q: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in q.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        map.insert(k.to_string(), v.to_string());
    }
    map
}

fn route_mock(
    method: &str,
    path: &str,
    query: &HashMap<String, String>,
    headers: &HashMap<String, String>,
    body_bytes: &[u8],
    state: &Arc<Mutex<MockState>>,
) -> (u16, &'static str, Vec<(&'static str, &'static str)>, Vec<u8>) {
    match (method, path) {
        ("GET", "/api/v4/default/govern/microservices") => {
            if headers.get("x-domain-name").map(String::as_str) != Some("default") {
                return (
                    400,
                    "Bad Request",
                    vec![],
                    b"missing x-domain-name".to_vec(),
                );
            }
            let inst_status = state.lock().unwrap().instance_status.clone();
            if query.get("options").map(String::as_str) == Some("statistics") {
                let body = json!({
                    "statistics": {
                        "services": { "count": 1, "onlineCount": 1 },
                        "instances": { "count": 1, "countByDomain": 1 },
                        "apps": { "count": 1 }
                    }
                });
                return (
                    200,
                    "OK",
                    vec![("Server", "SERVICECENTER/0.0.1")],
                    serde_json::to_vec(&body).unwrap(),
                );
            }
            let body = json!({
                "allServicesDetail": [
                    {
                        "microService": {
                            "serviceId": "svc-001",
                            "appId": "demo-app",
                            "serviceName": "xt-ops",
                            "version": "1.0.0",
                            "environment": "development",
                            "status": "UP",
                            "schemas": ["ops-api"],
                            "timestamp": "1700000000",
                            "modTimestamp": "1700000100",
                            "framework": { "name": "springCloud", "version": "2023.0" }
                        },
                        "instances": [
                            {
                                "instanceId": "inst-001",
                                "serviceId": "svc-001",
                                "hostName": "node-01",
                                "endpoints": ["rest://10.0.0.1:8080"],
                                "status": inst_status,
                                "timestamp": "1700000000",
                                "modTimestamp": "1700000100"
                            }
                        ]
                    }
                ]
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("GET", "/api/v4/default/govern/microservices/svc-001") => {
            let (inst_status, govern_empty) = {
                let st = state.lock().unwrap();
                (st.instance_status.clone(), st.govern_empty_instances)
            };
            let instances = if govern_empty {
                json!([])
            } else {
                json!([
                    {
                        "instanceId": "inst-001",
                        "serviceId": "svc-001",
                        "hostName": "node-01",
                        "endpoints": ["rest://10.0.0.1:8080"],
                        "status": inst_status
                    }
                ])
            };
            let body = json!({
                "service": {
                    "microService": {
                        "serviceId": "svc-001",
                        "appId": "demo-app",
                        "serviceName": "xt-ops",
                        "version": "1.0.0",
                        "environment": "development",
                        "status": "UP",
                        "schemas": ["ops-api"]
                    },
                    "instances": instances
                }
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("GET", "/api/v4/default/registry/microservices/svc-001/instances") => {
            let (inst_status, reg_err) = {
                let st = state.lock().unwrap();
                (st.instance_status.clone(), st.registry_instances_error)
            };
            if reg_err {
                return (
                    503,
                    "Service Unavailable",
                    vec![],
                    serde_json::to_vec(&json!({ "errorMessage": "registry unavailable" })).unwrap(),
                );
            }
            let body = json!({
                "instances": [
                    {
                        "instanceId": "inst-001",
                        "serviceId": "svc-001",
                        "hostName": "node-01",
                        "endpoints": ["rest://10.0.0.1:8080"],
                        "status": inst_status
                    }
                ]
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("POST", "/api/v4/default/registry/microservices") => {
            let body = json!({ "serviceId": "svc-new-002" });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("DELETE", "/api/v4/default/registry/microservices/svc-001") => {
            state.lock().unwrap().deleted_service = "svc-001".to_string();
            (200, "OK", vec![], vec![])
        }

        ("GET", "/api/v4/default/registry/microservices/svc-001/schemas/ops-api") => {
            let body = json!({
                "schema": "openapi: 3.0.0\ninfo:\n  title: xt-ops\n",
                "summary": "abc123"
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("PUT", "/api/v4/default/registry/microservices/svc-001/instances/inst-001/status") => {
            if let Some(val) = query.get("value") {
                state.lock().unwrap().instance_status = val.clone();
            }
            (200, "OK", vec![], vec![])
        }

        ("DELETE", "/api/v4/default/registry/microservices/svc-001/instances/inst-001") => {
            state.lock().unwrap().deregistered = "inst-001".to_string();
            (200, "OK", vec![], vec![])
        }

        ("GET", "/api/v1/default/kie/kv") => {
            let limit = query
                .get("limit")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(100);
            let offset = query
                .get("offset")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let mut st = state.lock().unwrap();
            st.kie_queries.push((limit, offset));
            let total_count = st.config_count;
            let end = offset.saturating_add(limit).min(total_count);
            let mut page = Vec::new();
            for idx in offset..end {
                if idx == 0 {
                    page.push(json!({
                        "id": "kv-001",
                        "key": "com_xt_ops",
                        "value": st.config_value,
                        "value_type": "yaml",
                        "status": st.config_status,
                        "labels": { "app": "demo-app", "service": "xt-ops", "environment": "development" },
                        "create_revision": 1,
                        "update_revision": 12,
                        "create_time": "1700000000",
                        "update_time": 1700000100
                    }));
                } else {
                    page.push(json!({
                        "id": format!("kv-{:03}", idx + 1),
                        "key": format!("item_{:03}", idx + 1),
                        "value": "synthetic",
                        "value_type": "text",
                        "status": "enabled",
                        "labels": { "app": "demo-app" },
                        "create_revision": 1,
                        "update_revision": 1,
                        "create_time": 1700000000,
                        "update_time": 1700000000 + idx as i64
                    }));
                }
            }
            let mut body = serde_json::Map::new();
            body.insert("data".to_string(), Value::Array(page));
            match st.total_mode {
                TotalMode::Present => {
                    body.insert("total".to_string(), json!(total_count));
                }
                TotalMode::Missing => {}
                TotalMode::Null => {
                    body.insert("total".to_string(), Value::Null);
                }
            }
            (
                200,
                "OK",
                vec![("x-kie-revision", "12")],
                serde_json::to_vec(&Value::Object(body)).unwrap(),
            )
        }

        ("POST", "/api/v1/default/kie/kv") => {
            let req: Value = serde_json::from_slice(body_bytes).unwrap_or_default();
            let body = json!({
                "id": "kv-new",
                "key": req.get("key").cloned().unwrap_or(Value::Null),
                "value": req.get("value").cloned().unwrap_or(Value::Null),
                "value_type": req.get("value_type").cloned().unwrap_or(Value::Null),
                "status": req.get("status").cloned().unwrap_or(Value::Null),
                "labels": req.get("labels").cloned().unwrap_or(json!({})),
                "create_revision": 13,
                "update_revision": 13,
                "create_time": 1700000200,
                "update_time": 1700000200
            });
            (
                200,
                "OK",
                vec![("x-kie-revision", "12")],
                serde_json::to_vec(&body).unwrap(),
            )
        }

        ("GET", "/api/v1/default/kie/kv/kv-001") => {
            let st = state.lock().unwrap();
            let body = json!({
                "id": "kv-001",
                "key": "com_xt_ops",
                "value": st.config_value,
                "value_type": "yaml",
                "status": st.config_status,
                "labels": { "app": "demo-app", "service": "xt-ops", "environment": "development" },
                "create_revision": 1,
                "update_revision": 12,
                "create_time": 1700000000,
                "update_time": 1700000100
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("PUT", "/api/v1/default/kie/kv/kv-001") => {
            let req: Value = serde_json::from_slice(body_bytes).unwrap_or_default();
            let mut st = state.lock().unwrap();
            if let Some(v) = req.get("value").and_then(Value::as_str) {
                st.config_value = v.to_string();
            }
            if let Some(s) = req.get("status").and_then(Value::as_str) {
                st.config_status = s.to_string();
            }
            let body = json!({
                "id": "kv-001",
                "key": "com_xt_ops",
                "value": st.config_value,
                "value_type": "yaml",
                "status": st.config_status,
                "update_revision": 13
            });
            (200, "OK", vec![], serde_json::to_vec(&body).unwrap())
        }

        ("DELETE", "/api/v1/default/kie/kv/kv-001") => {
            state.lock().unwrap().deleted_config = "kv-001".to_string();
            (204, "No Content", vec![], vec![])
        }

        ("GET", "/api/v1/default/kie/revision/kv-001") => {
            let body = json!({
                "total": 2,
                "data": [
                    {
                        "id": "kv-001",
                        "key": "com_xt_ops",
                        "value": "server:\n  port: 8080\n",
                        "value_type": "yaml",
                        "status": "enabled",
                        "update_revision": 12,
                        "update_time": 1700000100
                    },
                    {
                        "id": "kv-001",
                        "key": "com_xt_ops",
                        "value": "server:\n  port: 7070\n",
                        "value_type": "yaml",
                        "status": "enabled",
                        "update_revision": 5,
                        "update_time": 1699990000
                    }
                ]
            });
            (
                200,
                "OK",
                vec![("x-kie-revision", "12")],
                serde_json::to_vec(&body).unwrap(),
            )
        }

        _ => (404, "Not Found", vec![], b"not found".to_vec()),
    }
}

fn make_lifecycle(port: u16, read_only: bool) -> Value {
    json!({
        "provider": {
            "id": "io.github.forthedreamhy.localcse.connection",
            "databaseType": "localcse"
        },
        "connection": {
            "id": "conn-1",
            "name": "Mock LocalCSE",
            "host": "127.0.0.1",
            "port": port,
            "read_only": read_only,
            "external_config": {
                "scheme": "http",
                "api_prefix": "/api",
                "project": "default",
                "domain": "default",
                "auth_type": "none",
                "timeout_secs": 5
            },
            "connection_secrets": {}
        },
        "runtime": {
            "host": "127.0.0.1",
            "port": port
        }
    })
}

fn empty_ctx() -> RequestContext {
    RequestContext {
        request_id: None,
        driver: None,
    }
}

/// Calls `LocalCSEPlugin::handle` via the real stdio-jsonl binary to verify
/// wire-level `plugin/initialize` and RPC framing end-to-end.
fn send_stdio_rpc_lines(lines: &[Value]) -> Vec<Value> {
    let bin = env!("CARGO_BIN_EXE_dbx-plugin-localcse");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn dbx-plugin-localcse binary");

    let mut stdin = child.stdin.take().expect("open stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("open stdout"));

    for line in lines {
        writeln!(stdin, "{}", serde_json::to_string(line).unwrap()).unwrap();
    }
    stdin.flush().unwrap();

    let mut responses = Vec::with_capacity(lines.len());
    for _ in 0..lines.len() {
        let mut raw = String::new();
        let n = stdout.read_line(&mut raw).expect("read stdout line");
        assert!(n > 0, "unexpected EOF waiting for JSON-RPC response");
        responses.push(serde_json::from_str(&raw).expect("valid JSON-RPC line"));
    }

    drop(stdin);
    let output = child.wait_with_output().expect("wait binary");
    assert!(
        output.status.success(),
        "sidecar exited with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    responses
}

#[test]
fn test_manifest_mcp_tools_parity() {
    let manifest_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("manifest.json");
    let raw = std::fs::read_to_string(&manifest_path).expect("read manifest.json");

    #[derive(Deserialize)]
    struct ToolDecl {
        #[allow(dead_code)]
        toolset: String,
        access: String,
    }
    #[derive(Deserialize)]
    struct Contribution {
        #[serde(rename = "type")]
        kind: String,
        #[serde(default)]
        external_tools: bool,
        #[serde(default)]
        tools: HashMap<String, ToolDecl>,
    }
    #[derive(Deserialize)]
    struct Manifest {
        id: String,
        version: String,
        contributions: Vec<Contribution>,
    }

    let manifest: Manifest = serde_json::from_str(&raw).expect("parse manifest.json");
    assert_eq!(manifest.id, PLUGIN_ID, "manifest id mismatch");
    assert_eq!(manifest.version, PLUGIN_VERSION, "manifest version mismatch");

    let mcp = manifest
        .contributions
        .into_iter()
        .find(|c| c.kind == "mcp")
        .expect("manifest missing mcp contribution");
    assert!(
        mcp.external_tools,
        "expected external_tools=true in manifest mcp contribution"
    );
    assert!(
        !mcp.tools.is_empty(),
        "manifest missing mcp.tools declarations"
    );

    let plugin = LocalCSEPlugin::new();
    let tools = plugin.mcp_tool_definitions();
    assert_eq!(
        tools.len(),
        mcp.tools.len(),
        "tool count mismatch: handler={} manifest={}",
        tools.len(),
        mcp.tools.len()
    );

    for tool in &tools {
        let decl = mcp.tools.get(&tool.name).unwrap_or_else(|| {
            panic!(
                "mcp/tools lists {:?} without manifest mcp.tools declaration",
                tool.name
            )
        });
        let props = tool
            .input_schema
            .get("properties")
            .and_then(Value::as_object)
            .expect("inputSchema.properties must be object");
        assert!(
            props.contains_key("connectionId"),
            "tool {:?} missing connectionId property for host binding",
            tool.name
        );
        let ro = tool
            .annotations
            .get("readOnlyHint")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if decl.access == "read" {
            assert!(ro, "read tool {:?} must set readOnlyHint=true", tool.name);
        } else {
            assert!(
                !ro,
                "non-read tool {:?} must not set readOnlyHint=true",
                tool.name
            );
        }
    }
}

#[test]
fn test_sidecar_protocol_and_mcp_flow() {
    let srv = MockServer::start();
    let lifecycle = make_lifecycle(srv.port, false);

    // 1. Real wire-level JSON-RPC handshake over stdio-jsonl using the compiled binary
    let responses = send_stdio_rpc_lines(&[
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "plugin/initialize",
            "params": { "host": { "protocolVersions": [1] } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "mcp/tools",
            "params": {}
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "connection/test",
            "params": lifecycle.clone()
        }),
    ]);

    let init_resp = responses
        .iter()
        .find(|r| r.get("id") == Some(&json!(1)))
        .expect("missing initialize response");
    assert_eq!(init_resp["result"]["protocolVersion"], json!(1));
    assert_eq!(init_resp["result"]["plugin"]["id"], json!(PLUGIN_ID));
    assert_eq!(
        init_resp["result"]["plugin"]["version"],
        json!(PLUGIN_VERSION)
    );
    assert_eq!(init_resp["result"]["capabilities"], json!(["connections"]));

    let tools_resp = responses
        .iter()
        .find(|r| r.get("id") == Some(&json!(2)))
        .expect("missing mcp/tools response");
    assert_eq!(tools_resp["result"]["tools"].as_array().unwrap().len(), 16);

    let test_resp = responses
        .iter()
        .find(|r| r.get("id") == Some(&json!(3)))
        .expect("missing connection/test response");
    assert_eq!(test_resp["result"]["success"], json!(true));
    assert!(test_resp["result"]["message"]
        .as_str()
        .unwrap()
        .contains("1 configs"));

    // Now test the full stateful MCP & Workbench RPC flow against a single LocalCSEPlugin instance.
    let plugin = LocalCSEPlugin::new();

    // Helper: invoke handle via PluginServer's stdio or direct PluginHandler?
    // Notice LocalCSEPlugin implements PluginHandler, and we can construct a dummy emitter only
    // indirectly — or call the binary for stateful sessions! Let's run a single stateful sidecar
    // session over stdio-jsonl AND verify all handlers in sequence!
    let ro_lifecycle = make_lifecycle(srv.port, true);

    let bin = env!("CARGO_BIN_EXE_dbx-plugin-localcse");
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    let mut rpc = |id: u64, method: &str, params: Value| -> Value {
        let req = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });
        writeln!(stdin, "{}", serde_json::to_string(&req).unwrap()).unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).expect("valid response line")
    };

    // Initialize
    let r = rpc(
        1,
        "plugin/initialize",
        json!({ "host": { "protocolVersions": [1] } }),
    );
    assert_eq!(r["result"]["protocolVersion"], json!(1));

    // 2. connection/test
    let r = rpc(2, "connection/test", lifecycle.clone());
    assert_eq!(r["result"]["success"], json!(true));

    // 3. Cold-start MCP call (no connection/connect beforehand, only lifecycle!)
    let r = rpc(
        3,
        "mcp/call",
        json!({
            "tool": "list_services",
            "arguments": { "include_instances": true },
            "lifecycle": lifecycle.clone()
        }),
    );
    assert!(r.get("error").is_none());
    assert_eq!(r["result"]["isError"], json!(false));

    // 4. Cold-start MCP get_config by key + rollback_config
    let r = rpc(
        4,
        "mcp/call",
        json!({
            "tool": "get_config",
            "arguments": { "key": "com_xt_ops" },
            "lifecycle": lifecycle.clone()
        }),
    );
    assert!(r.get("error").is_none());
    assert_eq!(r["result"]["isError"], json!(false));

    let r = rpc(
        5,
        "mcp/call",
        json!({
            "tool": "rollback_config",
            "arguments": { "kv_id": "kv-001", "revision": 5 },
            "lifecycle": lifecycle.clone()
        }),
    );
    assert!(r.get("error").is_none());
    assert_eq!(r["result"]["isError"], json!(false));
    assert!(
        srv.state.lock().unwrap().config_value.contains("7070"),
        "expected rolled back config value to contain 7070"
    );

    // 5. Read-only connection blocks write MCP tool
    let r = rpc(
        6,
        "mcp/call",
        json!({
            "tool": "update_instance_status",
            "arguments": { "service_id": "svc-001", "instance_id": "inst-001", "status": "DOWN" },
            "lifecycle": ro_lifecycle.clone()
        }),
    );
    assert!(r.get("error").is_none());
    assert_eq!(r["result"]["isError"], json!(true));

    // 6. Workbench lifecycle: connect -> update instance -> schema -> configs -> create/delete -> disconnect
    let r = rpc(7, "connection/connect", lifecycle.clone());
    assert_eq!(r["result"]["success"], json!(true));

    let r = rpc(
        8,
        "localcse/updateInstanceStatus",
        json!({
            "connectionId": "conn-1",
            "serviceId": "svc-001",
            "instanceId": "inst-001",
            "status": "OUTOFSERVICE"
        }),
    );
    assert_eq!(r["result"]["success"], json!(true));
    assert_eq!(srv.state.lock().unwrap().instance_status, "OUTOFSERVICE");

    let r = rpc(
        9,
        "localcse/getSchema",
        json!({
            "connectionId": "conn-1",
            "serviceId": "svc-001",
            "schemaId": "ops-api"
        }),
    );
    assert!(r["result"]["schema"]
        .as_str()
        .unwrap()
        .contains("openapi: 3.0.0"));

    let r = rpc(
        10,
        "localcse/createConfig",
        json!({
            "connectionId": "conn-1",
            "key": "new_cfg",
            "value": "a: 1\n",
            "valueType": "yaml",
            "status": "enabled",
            "labels": { "app": "demo-app" }
        }),
    );
    assert_eq!(r["result"]["id"], json!("kv-new"));
    assert_eq!(r["result"]["value_type"], json!("yaml"));

    let r = rpc(
        11,
        "localcse/getConfigHistory",
        json!({ "connectionId": "conn-1", "kvId": "kv-001" }),
    );
    assert_eq!(r["result"]["total"], json!(2));
    assert_eq!(r["result"]["data"][0]["update_revision"], json!(12));
    assert_eq!(r["result"]["data"][1]["update_revision"], json!(5));

    let r = rpc(
        12,
        "localcse/createService",
        json!({
            "connectionId": "conn-1",
            "appId": "demo-app",
            "serviceName": "new-svc",
            "version": "1.0.0"
        }),
    );
    assert_eq!(r["result"]["serviceId"], json!("svc-new-002"));

    let r = rpc(
        13,
        "localcse/deregisterInstance",
        json!({
            "connectionId": "conn-1",
            "serviceId": "svc-001",
            "instanceId": "inst-001"
        }),
    );
    assert_eq!(r["result"]["success"], json!(true));
    assert_eq!(srv.state.lock().unwrap().deregistered, "inst-001");

    let r = rpc(
        14,
        "localcse/deleteService",
        json!({ "connectionId": "conn-1", "serviceId": "svc-001" }),
    );
    assert_eq!(r["result"]["success"], json!(true));
    assert_eq!(srv.state.lock().unwrap().deleted_service, "svc-001");

    let r = rpc(
        15,
        "localcse/deleteConfig",
        json!({ "connectionId": "conn-1", "kvId": "kv-001" }),
    );
    assert_eq!(r["result"]["success"], json!(true));
    assert_eq!(srv.state.lock().unwrap().deleted_config, "kv-001");

    // Read-only workbench connection blocks write RPC with -32003
    let mut ro_conn = ro_lifecycle;
    ro_conn["connection"]["id"] = json!("conn-ro");
    let r = rpc(16, "connection/connect", ro_conn);
    assert_eq!(r["result"]["success"], json!(true));

    let r = rpc(
        17,
        "localcse/deleteConfig",
        json!({ "connectionId": "conn-ro", "kvId": "kv-001" }),
    );
    assert_eq!(r["error"]["code"], json!(-32003));

    // Disconnect
    let r = rpc(18, "connection/disconnect", lifecycle);
    assert_eq!(r["result"]["success"], json!(true));

    // After disconnect, workbench calls report -32002
    let r = rpc(19, "localcse/getOverview", json!({ "connectionId": "conn-1" }));
    assert_eq!(r["error"]["code"], json!(-32002));

    drop(stdin);
    let status = child.wait().expect("wait sidecar");
    assert!(status.success());

    // Keep unused import check clean and verify plugin type implements PluginHandler
    let _: &dyn PluginHandler = &plugin;
    let _ = empty_ctx();
}

#[test]
fn test_config_and_flexible_int64_helpers() {
    assert_eq!(normalize_prefix(""), "");
    assert_eq!(normalize_prefix("/"), "");
    assert_eq!(normalize_prefix("api/"), "/api");
    assert_eq!(normalize_prefix("/api///"), "/api");

    assert_eq!(join_host_port("127.0.0.1", 30103), "127.0.0.1:30103");
    assert_eq!(join_host_port("::1", 30103), "[::1]:30103");

    let f_num: FlexibleInt64 = serde_json::from_str("1700000100").unwrap();
    let f_str: FlexibleInt64 = serde_json::from_str("\"1700000000\"").unwrap();
    let f_empty: FlexibleInt64 = serde_json::from_str("\"\"").unwrap();
    let f_null: FlexibleInt64 = serde_json::from_str("null").unwrap();
    assert_eq!(f_num.0, 1700000100);
    assert_eq!(f_str.0, 1700000000);
    assert_eq!(f_empty.0, 0);
    assert_eq!(f_null.0, 0);

    let settings = parse_lifecycle(&json!({
        "connection": {
            "id": "c1",
            "host": "cse.example.com",
            "port": 30103,
            "external_config": {
                "scheme": "https",
                "timeout_secs": 999,
                "insecure_tls": "true"
            }
        },
        "runtime": {
            "host": "127.0.0.1",
            "port": 54321
        }
    }))
    .unwrap();
    assert!(settings.uses_https_tunnel());
    assert_eq!(settings.request_base_url(), "https://cse.example.com:30103");
    assert_eq!(settings.base_url(), "https://127.0.0.1:54321");
    assert_eq!(settings.timeout, Duration::from_secs(120));
    assert!(settings.insecure_tls);
}

#[test]
fn test_registry_instance_consistency_and_fallback_observability() {
    let srv = MockServer::start();
    srv.state.lock().unwrap().govern_empty_instances = true;

    let settings = parse_lifecycle(&make_lifecycle(srv.port, false)).unwrap();
    let client = LocalCSEClient::new(settings);

    // 1. Govern cache is empty, but registry returns the live instance immediately.
    let detail = client.get_service_detail("svc-001").unwrap();
    assert_eq!(detail.instances.len(), 1);
    assert_eq!(detail.instances[0].instance_id, "inst-001");
    assert_eq!(detail.instances_source, "registry");
    assert!(detail.instances_warning.is_empty());

    let instances = client
        .list_instances(&InstanceFilter {
            service_id: "svc-001".to_string(),
            ..InstanceFilter::default()
        })
        .unwrap();
    assert_eq!(instances.len(), 1);
    assert_eq!(instances[0].instance_id, "inst-001");

    // 2. When registry fails (HTTP 503), get_service_detail records observable cache
    // fallback diagnostics, and service-scoped list_instances surfaces the error.
    srv.state.lock().unwrap().registry_instances_error = true;
    let degraded = client.get_service_detail("svc-001").unwrap();
    assert_eq!(degraded.instances_source, "govern-cache");
    assert!(
        degraded.instances_warning.contains("503"),
        "expected 503 warning, got {:?}",
        degraded.instances_warning
    );

    let list_err = client
        .list_instances(&InstanceFilter {
            service_id: "svc-001".to_string(),
            ..InstanceFilter::default()
        })
        .unwrap_err();
    assert!(
        list_err.contains("503"),
        "expected service-scoped list_instances to surface registry 503, got {list_err:?}"
    );
}

#[test]
fn test_kie_pagination_modes_overview_budget_and_rollback_status() {
    let srv = MockServer::start();
    {
        let mut st = srv.state.lock().unwrap();
        st.config_count = 105;
        st.config_status = "disabled".to_string();
    }

    let settings = parse_lifecycle(&make_lifecycle(srv.port, false)).unwrap();
    let client = LocalCSEClient::new(settings);

    // 1. Pagination across 105 items works whether `total` is present, missing, or null.
    for mode in [TotalMode::Present, TotalMode::Missing, TotalMode::Null] {
        {
            let mut st = srv.state.lock().unwrap();
            st.total_mode = mode;
            st.kie_queries.clear();
        }
        let resp = client.list_configs(&ConfigFilter::default()).unwrap();
        assert_eq!(resp.total, 105, "mode={mode:?}");
        assert_eq!(resp.data.len(), 105, "mode={mode:?}");
        assert!(!resp.truncated, "mode={mode:?}");
        let queries = srv.state.lock().unwrap().kie_queries.clone();
        assert_eq!(queries, vec![(100, 0), (100, 100)], "mode={mode:?}");
    }

    // 2. get_overview uses a single lightweight `limit=1&offset=0` probe instead of
    // scanning every Kie page when `total` is provided.
    {
        let mut st = srv.state.lock().unwrap();
        st.total_mode = TotalMode::Present;
        st.kie_queries.clear();
    }
    let overview = client.get_overview().unwrap();
    assert!(overview.kie_available);
    assert_eq!(overview.config_total, 105);
    assert_eq!(overview.kie_revision, "12");
    assert_eq!(srv.state.lock().unwrap().kie_queries, vec![(1, 0)]);

    // 3. Hitting the page budget explicitly flags `truncated: true`.
    let capped = client
        .list_configs_with_budget(&ConfigFilter::default(), 50, 2)
        .unwrap();
    assert_eq!(capped.data.len(), 100);
    assert!(capped.truncated);

    // 4. Rollback restores both historical `value` AND `status` (disabled -> enabled).
    let rolled = client.rollback_config("kv-001", 5).unwrap();
    assert!(rolled.value.contains("7070"));
    assert_eq!(rolled.status, "enabled");
    assert_eq!(srv.state.lock().unwrap().config_status, "enabled");
}
