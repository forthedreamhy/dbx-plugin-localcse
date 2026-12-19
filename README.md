# DBX Huawei LocalCSE Plugin (`io.github.forthedreamhy.localcse`)

English | [简体中文](./README.zh-CN.md)

A [DBX](https://github.com/t8y2/dbx) plugin for **Huawei LocalCSE (Apache ServiceComb ServiceCenter v4 & Kie v1)**. It provides a Nacos-style sandboxed workbench UI, a zero-external-dependency Go sidecar backend, and full **DBX MCP Server (`dbx_localcse__*`)** integration.

## Features

### 1. Microservices & Instances (ServiceCenter v4)
- **Cluster Overview**: Live apps, microservices (online/total), instances, and Kie configuration counts with clickable health filter chips and configurable auto-refresh (`Off / 5s / 15s / 30s`).
- **Microservices Directory**: Filter by app, environment, version, or keyword; full-row click opens the detail drawer with **Instances**, **OpenAPI Schemas**, **Provider/Consumer Dependencies**, **Metadata JSON**, and one-click jumps to related configs/instances. Supports creating and force-deleting services.
- **Instance Governance**: Flat cross-service view of all instances (`hostName`, clickable copyable `Endpoints`, status, timestamp), contextual primary actions, floating action menu (**UP / DOWN / OUTOFSERVICE / TESTING / Deregister**), and multi-select batch status updates.

### 2. Configurations (Kie v1)
- **Master-Detail Config Editor**: Filter by key, status (`enabled` / `disabled`), scope (`app` / `service` / `custom`), and microservice name.
- **YAML & Code Ergonomics**: Live syntax highlighting (distinct comment row styling, 2-space indent guides, odd-space & tab misalignment warnings), synchronized line-number gutter, dirty-state protection, `Ctrl/Cmd+S` save, `Tab`/`Shift+Tab` indent, pre-save inline Diff preview, JSON formatting & validation, and one-click config cloning.
- **Revision Timeline & Rollback**: Dual-pane revision timeline with **Changes-only (±3 context)**, **Full Diff**, and **Raw Content** views, `+N / -M` diff stats, copy revision, and one-click rollback.

### 3. DBX MCP Server Integration
Declares `mcp` contribution with `external_tools: true` and `ai_tools: true`. Once authorized in **DBX Settings → MCP → Capabilities**, DBX exposes **16 tools** under the `dbx_localcse__*` namespace (supporting cold-start `lifecycle` calls from external MCP clients without opening a desktop tab first):

| Exposed MCP Tool | Toolset | Access | Description |
| --- | --- | --- | --- |
| `dbx_localcse__get_overview` | `services` | `read` | Cluster statistics (apps, services, instances) and Kie config total |
| `dbx_localcse__list_services` | `services` | `read` | List microservices with optional app/name/env/version/search filters |
| `dbx_localcse__get_service` | `services` | `read` | Inspect full service details, instances, schema IDs, and dependencies |
| `dbx_localcse__get_schema` | `services` | `read` | Read a microservice's OpenAPI / Swagger schema contract |
| `dbx_localcse__list_instances` | `services` | `read` | List instances filtered by service, status, or keyword |
| `dbx_localcse__create_service` | `services` | `write` | Register a new microservice |
| `dbx_localcse__update_instance_status` | `services` | `write` | Update instance status (`UP`/`DOWN`/`OUTOFSERVICE`/`STARTING`/`TESTING`) |
| `dbx_localcse__delete_service` | `services` | `full` | Delete a microservice (`force=true` by default) |
| `dbx_localcse__deregister_instance` | `services` | `full` | Deregister a microservice instance |
| `dbx_localcse__list_configs` | `configs` | `read` | List Kie configurations with key/status/scope/label filters |
| `dbx_localcse__get_config` | `configs` | `read` | Read full config content & metadata by `kv_id` or `key` |
| `dbx_localcse__config_history` | `configs` | `read` | List historical revisions of a config item |
| `dbx_localcse__create_config` | `configs` | `write` | Create a new Kie configuration item |
| `dbx_localcse__update_config` | `configs` | `write` | Update config content and/or `enabled`/`disabled` status |
| `dbx_localcse__rollback_config` | `configs` | `write` | Rollback a config item to a historical `revision` |
| `dbx_localcse__delete_config` | `configs` | `full` | Permanently delete a Kie configuration item |

> If a DBX connection is marked **Read-only**, the Go sidecar blocks all write operations across both the Workbench UI and MCP calls.

## Development & Packaging

```bash
# Run Go unit & protocol tests
cd backend && go test -v ./...

# Local browser dev host (without launching DBX)
npx @dbx-app/plugin-cli dev --path . --port 5190

# Build unsigned .dbxp package for current platform
npx @dbx-app/plugin-cli package .
```

## Installing & Using in DBX

1. **Install**: Install from DBX **Plugin Center → Marketplace** (or enable *Allow unsigned development packages* under **Plugin Center → Settings** to install a locally built `dist/*.dbxp`).
2. **Create Connection**: Choose **Huawei LocalCSE** and configure:
   - **Host**: e.g. `127.0.0.1`
   - **Port**: `30103` (default LocalCSE console/gateway port)
   - **Protocol**: `HTTP` (or `HTTPS`)
   - **API prefix**: `/api` (default for LocalCSE console port `30103`; leave empty if connecting directly to native ServiceCenter/Kie ports)
   - **Project / Domain**: `default` / `default`
   - **Authentication**: `None` (default), `Bearer Token`, or `Basic Auth`
3. **Enable MCP**: Open **Settings → MCP → Capabilities**, enable **Huawei LocalCSE**, choose your desired access ceiling (`read` / `write` / `full`), and grant the target connection under **MCP → Permissions**.

## License

[MIT](./LICENSE)
