use std::collections::BTreeMap;
use std::sync::Arc;

use dbx_plugin_sdk::PluginError;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::client::{
    ConfigFilter, CreateConfigRequest, CreateServiceRequest, InstanceFilter, LocalCSEClient,
    ServiceFilter, UpdateConfigRequest,
};
use crate::config::{get_bool, get_int, get_string, parse_lifecycle, value_to_plain_string};
use crate::handler::LocalCSEPlugin;

#[derive(Debug, Clone, Serialize)]
pub struct McpToolDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
    pub annotations: Value,
}

fn conn_prop() -> Value {
    json!({
        "type": "string",
        "description": "DBX connection ID (automatically bound by the host)."
    })
}

fn schema_obj(props: Value, required: &[&str]) -> Value {
    let mut merged = Map::new();
    merged.insert("connectionId".to_string(), conn_prop());
    if let Value::Object(extra) = props {
        for (k, v) in extra {
            merged.insert(k, v);
        }
    }
    let mut schema = Map::new();
    schema.insert("type".to_string(), json!("object"));
    schema.insert("properties".to_string(), Value::Object(merged));
    if !required.is_empty() {
        schema.insert("required".to_string(), json!(required));
    }
    Value::Object(schema)
}

fn read_annotations() -> Value {
    json!({
        "readOnlyHint": true,
        "destructiveHint": false
    })
}

fn write_annotations() -> Value {
    json!({
        "readOnlyHint": false,
        "destructiveHint": false
    })
}

fn destructive_annotations() -> Value {
    json!({
        "readOnlyHint": false,
        "destructiveHint": true
    })
}

impl LocalCSEPlugin {
    pub fn mcp_tool_definitions(&self) -> Vec<McpToolDefinition> {
        vec![
            McpToolDefinition {
                name: "get_overview".into(),
                description: "Get Huawei LocalCSE cluster statistics including apps count, microservices count (total/online), instances count, and Kie configurations total.".into(),
                input_schema: schema_obj(json!({}), &[]),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "list_services".into(),
                description: "List microservices registered in LocalCSE ServiceCenter with optional filters by app_id, service_name, environment, version, or free-text search.".into(),
                input_schema: schema_obj(
                    json!({
                        "app_id": { "type": "string", "description": "Optional exact application ID filter." },
                        "service_name": { "type": "string", "description": "Optional microservice name substring filter." },
                        "environment": { "type": "string", "description": "Optional environment filter (e.g. development, testing, production, acceptance)." },
                        "version": { "type": "string", "description": "Optional version filter." },
                        "search": { "type": "string", "description": "Optional free-text search across service name, app, version, and ID." },
                        "include_instances": { "type": "boolean", "description": "Include full instance arrays for each service (default: false; summary counts are always included)." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "get_service".into(),
                description: "Get detailed information for a LocalCSE microservice, including instances, schema IDs, providers, consumers, and metadata. Identify by service_id or service_name.".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Exact microservice ID." },
                        "service_name": { "type": "string", "description": "Microservice name (used when service_id is omitted)." },
                        "app_id": { "type": "string", "description": "Optional app_id to disambiguate service_name." },
                        "version": { "type": "string", "description": "Optional version to disambiguate service_name." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "get_schema".into(),
                description: "Fetch a microservice's OpenAPI / Swagger schema contract content by service_id and schema_id.".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Microservice ID." },
                        "schema_id": { "type": "string", "description": "Schema ID listed on the microservice." }
                    }),
                    &["service_id", "schema_id"],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "list_instances".into(),
                description: "List microservice instances in LocalCSE with endpoints, hostnames, health check config, and status (UP/DOWN/OUTOFSERVICE/STARTING/TESTING).".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Optional exact microservice ID." },
                        "app_id": { "type": "string", "description": "Optional app ID filter." },
                        "service_name": { "type": "string", "description": "Optional microservice name filter." },
                        "status": { "type": "string", "description": "Optional instance status filter.", "enum": ["UP", "DOWN", "OUTOFSERVICE", "STARTING", "TESTING"] },
                        "search": { "type": "string", "description": "Optional free-text search over hostName, endpoints, instanceId, or serviceName." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "create_service".into(),
                description: "Register a new microservice entry in LocalCSE ServiceCenter.".into(),
                input_schema: schema_obj(
                    json!({
                        "app_id": { "type": "string", "description": "Application ID." },
                        "service_name": { "type": "string", "description": "Microservice name." },
                        "version": { "type": "string", "description": "Microservice semantic version (e.g. 1.0.0)." },
                        "environment": { "type": "string", "description": "Optional environment (e.g. development, testing, production, acceptance)." },
                        "description": { "type": "string", "description": "Optional description." },
                        "framework_name": { "type": "string", "description": "Optional framework name (e.g. springCloud, Java-Chassis, Go-Chassis)." },
                        "framework_version": { "type": "string", "description": "Optional framework version." }
                    }),
                    &["app_id", "service_name", "version"],
                ),
                annotations: write_annotations(),
            },
            McpToolDefinition {
                name: "update_instance_status".into(),
                description: "Update the status of a microservice instance in LocalCSE (UP = online, DOWN = offline, OUTOFSERVICE = isolated, TESTING = probing, STARTING).".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Microservice ID owning the instance." },
                        "instance_id": { "type": "string", "description": "Instance ID to update." },
                        "status": { "type": "string", "description": "Target instance status.", "enum": ["UP", "DOWN", "OUTOFSERVICE", "STARTING", "TESTING"] }
                    }),
                    &["service_id", "instance_id", "status"],
                ),
                annotations: write_annotations(),
            },
            McpToolDefinition {
                name: "delete_service".into(),
                description: "Delete a microservice from LocalCSE ServiceCenter. Set force=true to remove it even if instances or dependencies exist.".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Microservice ID to delete." },
                        "force": { "type": "boolean", "description": "Force delete even with active instances (default: true)." }
                    }),
                    &["service_id"],
                ),
                annotations: destructive_annotations(),
            },
            McpToolDefinition {
                name: "deregister_instance".into(),
                description: "Deregister and remove a microservice instance from LocalCSE ServiceCenter.".into(),
                input_schema: schema_obj(
                    json!({
                        "service_id": { "type": "string", "description": "Microservice ID owning the instance." },
                        "instance_id": { "type": "string", "description": "Instance ID to deregister." }
                    }),
                    &["service_id", "instance_id"],
                ),
                annotations: destructive_annotations(),
            },
            McpToolDefinition {
                name: "list_configs".into(),
                description: "List Kie configuration items in LocalCSE with optional filters by key, status, app, service, environment, label (k=v), or free-text search.".into(),
                input_schema: schema_obj(
                    json!({
                        "key": { "type": "string", "description": "Optional key substring filter." },
                        "status": { "type": "string", "description": "Optional status filter.", "enum": ["enabled", "disabled"] },
                        "app": { "type": "string", "description": "Optional labels.app exact filter." },
                        "service": { "type": "string", "description": "Optional labels.service exact filter." },
                        "environment": { "type": "string", "description": "Optional labels.environment exact filter." },
                        "label": { "type": "string", "description": "Optional label filter (key=value or substring)." },
                        "search": { "type": "string", "description": "Optional free-text search over key, labels, and content." },
                        "include_value": { "type": "boolean", "description": "Include full config value text in list output (default: false to save tokens; use get_config for full content)." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "get_config".into(),
                description: "Get a single LocalCSE Kie configuration item with its full content, labels, format, status, and revision metadata. Identify by kv_id or key (+ optional app/service/environment).".into(),
                input_schema: schema_obj(
                    json!({
                        "kv_id": { "type": "string", "description": "Kie KV UUID." },
                        "key": { "type": "string", "description": "Exact config key (used when kv_id is omitted)." },
                        "app": { "type": "string", "description": "Optional labels.app to disambiguate key." },
                        "service": { "type": "string", "description": "Optional labels.service to disambiguate key." },
                        "environment": { "type": "string", "description": "Optional labels.environment to disambiguate key." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "config_history".into(),
                description: "List historical revisions of a LocalCSE Kie configuration item by kv_id (or exact key).".into(),
                input_schema: schema_obj(
                    json!({
                        "kv_id": { "type": "string", "description": "Kie KV UUID." },
                        "key": { "type": "string", "description": "Exact config key (used when kv_id is omitted)." },
                        "app": { "type": "string", "description": "Optional labels.app to disambiguate key." },
                        "service": { "type": "string", "description": "Optional labels.service to disambiguate key." },
                        "environment": { "type": "string", "description": "Optional labels.environment to disambiguate key." },
                        "include_values": { "type": "boolean", "description": "Include full content of each historical revision (default: true)." }
                    }),
                    &[],
                ),
                annotations: read_annotations(),
            },
            McpToolDefinition {
                name: "create_config".into(),
                description: "Create a new Kie configuration item in LocalCSE with key, content, format (yaml/json/properties/text/ini/xml), status, and scope labels.".into(),
                input_schema: schema_obj(
                    json!({
                        "key": { "type": "string", "description": "Configuration item key (1-128 chars)." },
                        "value": { "type": "string", "description": "Configuration content." },
                        "value_type": { "type": "string", "description": "Configuration format.", "enum": ["yaml", "json", "properties", "text", "ini", "xml"] },
                        "status": { "type": "string", "description": "Initial status (default: enabled).", "enum": ["enabled", "disabled"] },
                        "app": { "type": "string", "description": "Convenience scope label: labels.app." },
                        "service": { "type": "string", "description": "Convenience scope label: labels.service." },
                        "environment": { "type": "string", "description": "Convenience scope label: labels.environment." },
                        "labels": { "type": "object", "description": "Optional custom key-value labels map (merged with app/service/environment)." }
                    }),
                    &["key", "value"],
                ),
                annotations: write_annotations(),
            },
            McpToolDefinition {
                name: "update_config".into(),
                description: "Update an existing LocalCSE Kie configuration item's content (value) and/or status (enabled/disabled). Identify by kv_id or exact key.".into(),
                input_schema: schema_obj(
                    json!({
                        "kv_id": { "type": "string", "description": "Kie KV UUID." },
                        "key": { "type": "string", "description": "Exact config key (used when kv_id is omitted)." },
                        "app": { "type": "string", "description": "Optional labels.app to disambiguate key." },
                        "service": { "type": "string", "description": "Optional labels.service to disambiguate key." },
                        "environment": { "type": "string", "description": "Optional labels.environment to disambiguate key." },
                        "value": { "type": "string", "description": "New configuration content (optional if only toggling status)." },
                        "status": { "type": "string", "description": "New status (optional if only updating value).", "enum": ["enabled", "disabled"] }
                    }),
                    &[],
                ),
                annotations: write_annotations(),
            },
            McpToolDefinition {
                name: "rollback_config".into(),
                description: "Rollback a LocalCSE Kie configuration item to a specific historical update_revision number.".into(),
                input_schema: schema_obj(
                    json!({
                        "kv_id": { "type": "string", "description": "Kie KV UUID." },
                        "revision": { "type": "integer", "description": "Target historical update_revision number from config_history.", "minimum": 1 }
                    }),
                    &["kv_id", "revision"],
                ),
                annotations: write_annotations(),
            },
            McpToolDefinition {
                name: "delete_config".into(),
                description: "Permanently delete a LocalCSE Kie configuration item by kv_id.".into(),
                input_schema: schema_obj(
                    json!({
                        "kv_id": { "type": "string", "description": "Kie KV UUID to delete." }
                    }),
                    &["kv_id"],
                ),
                annotations: destructive_annotations(),
            },
        ]
    }

    pub fn handle_mcp_tools(&self) -> Value {
        json!({ "tools": self.mcp_tool_definitions() })
    }

    pub fn handle_mcp_call(&self, params: Value) -> Result<Value, PluginError> {
        #[derive(Deserialize)]
        struct McpCallParams {
            #[serde(default)]
            tool: Option<String>,
            #[serde(default)]
            arguments: Option<Map<String, Value>>,
            #[serde(default)]
            lifecycle: Option<Value>,
        }

        let call: McpCallParams = serde_json::from_value(params)
            .map_err(|_| PluginError::new(-32602, "Invalid mcp/call parameters"))?;
        let tool = call.tool.unwrap_or_default();
        let tool = tool.trim();
        if tool.is_empty() {
            return Err(PluginError::new(-32602, "Missing tool name"));
        }
        let args = call.arguments.unwrap_or_default();

        let client = match self.resolve_mcp_client(call.lifecycle.as_ref(), &args) {
            Ok(c) => c,
            Err(err) => return Ok(mcp_error_result(&err)),
        };

        match dispatch_mcp_tool(&client, tool, &args) {
            Ok(data) => Ok(mcp_json_result(&data)),
            Err(err) => Ok(mcp_error_result(&err)),
        }
    }

    fn resolve_mcp_client(
        &self,
        lifecycle_raw: Option<&Value>,
        args: &Map<String, Value>,
    ) -> Result<Arc<LocalCSEClient>, String> {
        // Prefer the host-generated lifecycle payload (always fresh for external dbx-mcp cold calls & tunnels).
        if let Some(lifecycle) = lifecycle_raw {
            let is_non_empty = match lifecycle {
                Value::Null => false,
                Value::Object(map) => !map.is_empty(),
                _ => true,
            };
            if is_non_empty {
                let settings = parse_lifecycle(lifecycle)?;
                return Ok(Arc::new(LocalCSEClient::new(settings)));
            }
        }
        // Fallback to already-connected session by connectionId.
        let conn_id = get_string(args, "connectionId", "");
        if let Some(client) = self.find_client(conn_id.trim()) {
            return Ok(client);
        }
        Err("no LocalCSE connection lifecycle or active session available; select a LocalCSE connection".to_string())
    }
}

fn dispatch_mcp_tool(
    client: &LocalCSEClient,
    tool: &str,
    args: &Map<String, Value>,
) -> Result<Value, String> {
    let is_write = matches!(
        tool,
        "create_service"
            | "update_instance_status"
            | "delete_service"
            | "deregister_instance"
            | "create_config"
            | "update_config"
            | "rollback_config"
            | "delete_config"
    );
    if is_write && client.settings().read_only {
        return Err(format!(
            "connection {:?} is read-only; write tool {:?} is blocked",
            client.settings().name,
            tool
        ));
    }

    match tool {
        "get_overview" => to_value(client.get_overview()?),

        "list_services" => {
            let services = client.list_services(
                &ServiceFilter {
                    app_id: get_string(args, "app_id", ""),
                    service_name: get_string(args, "service_name", ""),
                    environment: get_string(args, "environment", ""),
                    version: get_string(args, "version", ""),
                    search: get_string(args, "search", ""),
                },
                "instances",
            )?;
            let include_instances = get_bool(args, "include_instances", false);
            let mut items = Vec::with_capacity(services.len());
            for svc in services {
                let up_count = svc
                    .instances
                    .iter()
                    .filter(|inst| inst.status.eq_ignore_ascii_case("UP"))
                    .count();
                let mut entry = json!({
                    "serviceId": svc.micro_service.service_id,
                    "appId": svc.micro_service.app_id,
                    "serviceName": svc.micro_service.service_name,
                    "version": svc.micro_service.version,
                    "environment": svc.micro_service.environment,
                    "status": svc.micro_service.status,
                    "level": svc.micro_service.level,
                    "framework": svc.micro_service.framework,
                    "schemas": svc.micro_service.schemas,
                    "instanceCount": svc.instances.len(),
                    "upCount": up_count,
                    "timestamp": svc.micro_service.timestamp,
                    "modTimestamp": svc.micro_service.mod_timestamp,
                });
                if include_instances {
                    if let Value::Object(ref mut map) = entry {
                        map.insert(
                            "instances".to_string(),
                            to_value(&svc.instances)?,
                        );
                    }
                }
                items.push(entry);
            }
            Ok(json!({
                "total": items.len(),
                "services": items,
            }))
        }

        "get_service" => {
            let service_id = resolve_service_id(client, args)?;
            to_value(client.get_service_detail(&service_id)?)
        }

        "get_schema" => to_value(client.get_service_schema(
            &get_string(args, "service_id", ""),
            &get_string(args, "schema_id", ""),
        )?),

        "list_instances" => {
            let instances = client.list_instances(&InstanceFilter {
                service_id: get_string(args, "service_id", ""),
                app_id: get_string(args, "app_id", ""),
                service_name: get_string(args, "service_name", ""),
                status: get_string(args, "status", ""),
                search: get_string(args, "search", ""),
            })?;
            Ok(json!({
                "total": instances.len(),
                "instances": instances,
            }))
        }

        "create_service" => {
            let service_id = client.create_service(&CreateServiceRequest {
                app_id: get_string(args, "app_id", ""),
                service_name: get_string(args, "service_name", ""),
                version: get_string(args, "version", ""),
                environment: get_string(args, "environment", ""),
                description: get_string(args, "description", ""),
                level: String::new(),
                status: String::new(),
                framework_name: get_string(args, "framework_name", ""),
                framework_version: get_string(args, "framework_version", ""),
                properties: BTreeMap::new(),
            })?;
            Ok(json!({
                "success": true,
                "serviceId": service_id,
            }))
        }

        "update_instance_status" => {
            let service_id = get_string(args, "service_id", "");
            let instance_id = get_string(args, "instance_id", "");
            let status = get_string(args, "status", "").trim().to_ascii_uppercase();
            client.update_instance_status(&service_id, &instance_id, &status)?;
            Ok(json!({
                "success": true,
                "serviceId": service_id,
                "instanceId": instance_id,
                "status": status,
            }))
        }

        "delete_service" => {
            let service_id = get_string(args, "service_id", "");
            let force = get_bool(args, "force", true);
            client.delete_service(&service_id, force)?;
            Ok(json!({
                "success": true,
                "serviceId": service_id,
                "force": force,
            }))
        }

        "deregister_instance" => {
            let service_id = get_string(args, "service_id", "");
            let instance_id = get_string(args, "instance_id", "");
            client.deregister_instance(&service_id, &instance_id)?;
            Ok(json!({
                "success": true,
                "serviceId": service_id,
                "instanceId": instance_id,
            }))
        }

        "list_configs" => {
            let list = client.list_configs(&ConfigFilter {
                key: get_string(args, "key", ""),
                status: get_string(args, "status", ""),
                app: get_string(args, "app", ""),
                service: get_string(args, "service", ""),
                environment: get_string(args, "environment", ""),
                label: get_string(args, "label", ""),
                search: get_string(args, "search", ""),
            })?;
            let include_value = get_bool(args, "include_value", false);
            let mut items = Vec::with_capacity(list.data.len());
            for kv in list.data {
                let mut entry = json!({
                    "id": kv.id,
                    "key": kv.key,
                    "value_type": kv.value_type,
                    "status": kv.status,
                    "labels": kv.labels,
                    "create_revision": kv.create_revision,
                    "update_revision": kv.update_revision,
                    "create_time": kv.create_time,
                    "update_time": kv.update_time,
                    "value_length": kv.value.len(),
                });
                if include_value {
                    if let Value::Object(ref mut map) = entry {
                        map.insert("value".to_string(), Value::String(kv.value));
                    }
                }
                items.push(entry);
            }
            let mut result = json!({
                "total": list.total,
                "revision": list.revision,
                "configs": items,
            });
            if list.truncated {
                if let Value::Object(ref mut map) = result {
                    map.insert("truncated".to_string(), json!(true));
                }
            }
            Ok(result)
        }

        "get_config" => {
            let kv_id = resolve_config_id(client, args)?;
            to_value(client.get_config(&kv_id)?)
        }

        "config_history" => {
            let kv_id = resolve_config_id(client, args)?;
            let history = client.get_config_history(&kv_id)?;
            let include_values = get_bool(args, "include_values", true);
            if !include_values {
                let stripped: Vec<Value> = history
                    .data
                    .iter()
                    .map(|item| {
                        json!({
                            "id": item.id,
                            "key": item.key,
                            "value_type": item.value_type,
                            "status": item.status,
                            "labels": item.labels,
                            "create_revision": item.create_revision,
                            "update_revision": item.update_revision,
                            "create_time": item.create_time,
                            "update_time": item.update_time,
                            "value_length": item.value.len(),
                        })
                    })
                    .collect();
                return Ok(json!({
                    "total": history.total,
                    "revision": history.revision,
                    "history": stripped,
                }));
            }
            Ok(json!({
                "total": history.total,
                "revision": history.revision,
                "history": history.data,
            }))
        }

        "create_config" => {
            let mut labels = extract_string_map(args.get("labels"));
            let app = get_string(args, "app", "");
            if !app.trim().is_empty() {
                labels.insert("app".to_string(), app.trim().to_string());
            }
            let svc = get_string(args, "service", "");
            if !svc.trim().is_empty() {
                labels.insert("service".to_string(), svc.trim().to_string());
            }
            let env = get_string(args, "environment", "");
            if !env.trim().is_empty() {
                labels.insert("environment".to_string(), env.trim().to_string());
            }
            to_value(client.create_config(CreateConfigRequest {
                key: get_string(args, "key", ""),
                value: get_string(args, "value", ""),
                value_type: get_string(args, "value_type", "text"),
                status: get_string(args, "status", "enabled"),
                labels,
            })?)
        }

        "update_config" => {
            let kv_id = resolve_config_id(client, args)?;
            let value = match args.get("value") {
                Some(v) if !v.is_null() => Some(value_to_plain_string(v)),
                _ => None,
            };
            let status = match args.get("status") {
                Some(v) if !v.is_null() => {
                    let s = value_to_plain_string(v).trim().to_string();
                    if s.is_empty() { None } else { Some(s) }
                }
                _ => None,
            };
            to_value(client.update_config(&kv_id, UpdateConfigRequest { value, status })?)
        }

        "rollback_config" => {
            let kv_id = get_string(args, "kv_id", "");
            let rev = get_int(args, "revision", 0);
            to_value(client.rollback_config(&kv_id, rev)?)
        }

        "delete_config" => {
            let kv_id = get_string(args, "kv_id", "");
            client.delete_config(&kv_id)?;
            Ok(json!({
                "success": true,
                "kvId": kv_id,
            }))
        }

        _ => Err(format!("unknown LocalCSE MCP tool: {tool}")),
    }
}

fn resolve_service_id(
    client: &LocalCSEClient,
    args: &Map<String, Value>,
) -> Result<String, String> {
    let id = get_string(args, "service_id", "");
    let id = id.trim();
    if !id.is_empty() {
        return Ok(id.to_string());
    }
    let name = get_string(args, "service_name", "");
    let name = name.trim();
    if name.is_empty() {
        return Err("either service_id or service_name is required".to_string());
    }
    let app_id = get_string(args, "app_id", "").trim().to_string();
    let version = get_string(args, "version", "").trim().to_string();
    let services = client.list_services(
        &ServiceFilter {
            app_id,
            version,
            ..ServiceFilter::default()
        },
        "instances",
    )?;
    let matches: Vec<_> = services
        .into_iter()
        .filter(|svc| svc.micro_service.service_name.eq_ignore_ascii_case(name))
        .collect();
    if matches.is_empty() {
        return Err(format!("microservice {name:?} not found"));
    }
    if matches.len() > 1 {
        let choices: Vec<String> = matches
            .iter()
            .map(|m| {
                format!(
                    "{} (app={}, version={}, id={})",
                    m.micro_service.service_name,
                    m.micro_service.app_id,
                    m.micro_service.version,
                    m.micro_service.service_id
                )
            })
            .collect();
        return Err(format!(
            "multiple microservices match {name:?}; specify service_id, app_id, or version: {}",
            choices.join("; ")
        ));
    }
    Ok(matches[0].micro_service.service_id.clone())
}

fn resolve_config_id(
    client: &LocalCSEClient,
    args: &Map<String, Value>,
) -> Result<String, String> {
    let id = get_string(args, "kv_id", "");
    let id = id.trim();
    if !id.is_empty() {
        return Ok(id.to_string());
    }
    let key = get_string(args, "key", "");
    let key = key.trim();
    if key.is_empty() {
        return Err("either kv_id or key is required".to_string());
    }
    let list = client.list_configs(&ConfigFilter {
        app: get_string(args, "app", "").trim().to_string(),
        service: get_string(args, "service", "").trim().to_string(),
        environment: get_string(args, "environment", "").trim().to_string(),
        ..ConfigFilter::default()
    })?;
    let matches: Vec<_> = list.data.into_iter().filter(|kv| kv.key == key).collect();
    if matches.is_empty() {
        return Err(format!("config key {key:?} not found"));
    }
    if matches.len() > 1 {
        let choices: Vec<String> = matches
            .iter()
            .map(|m| format!("id={} labels={:?}", m.id, m.labels))
            .collect();
        return Err(format!(
            "multiple configs match key {key:?}; specify kv_id or labels (app/service/environment): {}",
            choices.join("; ")
        ));
    }
    Ok(matches[0].id.clone())
}

fn extract_string_map(raw: Option<&Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(Value::Object(map)) = raw {
        for (k, v) in map {
            let k = k.trim();
            if k.is_empty() || v.is_null() {
                continue;
            }
            out.insert(k.to_string(), value_to_plain_string(v));
        }
    }
    out
}

fn to_value<T: Serialize>(data: T) -> Result<Value, String> {
    serde_json::to_value(data).map_err(|e| format!("failed to encode tool result: {e}"))
}

fn mcp_json_result(data: &Value) -> Value {
    match serde_json::to_string_pretty(data) {
        Ok(encoded) => json!({
            "content": [
                { "type": "text", "text": encoded }
            ],
            "isError": false
        }),
        Err(err) => mcp_error_result(&format!("failed to encode tool result: {err}")),
    }
}

fn mcp_error_result(message: &str) -> Value {
    json!({
        "content": [
            { "type": "text", "text": message }
        ],
        "isError": true
    })
}
