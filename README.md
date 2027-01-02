# DBX Huawei LocalCSE Plugin

English | [简体中文](./README.zh-CN.md)

A [DBX](https://github.com/t8y2/dbx) plugin for **Huawei LocalCSE** (Apache ServiceComb ServiceCenter & Kie). It lets you visually browse and manage microservices, instances, schemas, and configurations right inside DBX, and optionally expose LocalCSE tools to DBX AI and external MCP clients.

## Features

- **Microservices & Instances (ServiceCenter)**
  - View live cluster statistics (apps, microservices, instances, and configurations) with clickable status filters and configurable auto-refresh (`Off / 5s / 15s / 30s`).
  - Filter microservices by app, environment, version, or keyword; inspect instances, OpenAPI/Swagger schemas, provider/consumer dependencies, and metadata; create or delete services.
  - Manage instances across services: copy endpoints with one click, change status (`UP` / `DOWN` / `OUTOFSERVICE` / `TESTING`), deregister instances, and perform batch status updates.
- **Configuration Management (Kie)**
  - Browse and filter configurations by key, status (`enabled` / `disabled`), scope (`app` / `service` / `custom`), or microservice name.
  - Edit YAML, JSON, properties, and text configs with syntax highlighting, indent guides, misalignment warnings, `Ctrl/Cmd+S` save, pre-save Diff preview, JSON formatting, and one-click cloning.
  - Inspect historical revisions in a timeline Diff viewer (**Changes-only**, **Full Diff**, **Raw Content**) and roll back to any revision (restoring both content and status).
- **DBX AI & MCP Integration**
  - Exposes LocalCSE tools (`dbx_localcse__*`) for both DBX built-in AI and external MCP clients with `read` / `write` / `full` permission controls.
- **Read-only Safety**
  - When a connection is marked **Read-only** in DBX, all write and delete operations are blocked in both the Workbench UI and MCP.

## How to Use

### 1. Install the Plugin

1. Open **DBX** and go to **Plugin Center → Marketplace**.
2. Search for **Huawei LocalCSE** and click **Install**.

### 2. Create a LocalCSE Connection

Click **New Connection**, choose **Huawei LocalCSE**, and fill in your LocalCSE details:

| Field | Default | Description |
| --- | --- | --- |
| **Connection name** | `LocalCSE` | Display name for this connection (e.g. `LocalCSE Dev`). |
| **Host** | `127.0.0.1` | Hostname or IP address of your LocalCSE server. |
| **Port** | `30103` | LocalCSE console/gateway port. |
| **Protocol** | `HTTP` | Choose `HTTP` or `HTTPS` (for self-signed HTTPS, enable **Skip TLS certificate verification**). |
| **API prefix** | `/api` | Default for the LocalCSE console (`30103`). Leave empty when connecting directly to native ServiceCenter/Kie ports. |
| **Project / Domain** | `default` / `default` | ServiceCenter & Kie project and `x-domain-name` header values. |
| **Authentication** | `None` | Choose `None`, `Bearer Token`, or `Basic Auth` as required by your server. |
| **Request timeout** | `15` | HTTP request timeout in seconds. |

Click **Test Connection** to verify connectivity, then save and connect.

> **Tip:** Check **Read-only** in DBX connection settings for production environments if you want to prevent accidental changes.

### 3. Manage LocalCSE in the Workbench

Double-click or open the connected **Huawei LocalCSE** item to launch the **LocalCSE Workbench**:

- **Top bar**: Shows live counts and quick chips for abnormal instances or disabled configs (click to jump straight to filtered items), plus manual refresh and auto-refresh interval controls.
- **Microservices tab**: Search or filter services, click any row to open its detail drawer (instances, OpenAPI schemas, dependencies, metadata JSON), jump to related configs, or create/delete services.
- **Instances tab**: View all instances in one table, click any endpoint to copy it, use row actions to switch status or deregister, or select multiple rows for batch updates.
- **Configurations tab**: Pick a config from the left list to view or edit on the right. Press `Ctrl/Cmd+S` to save, click **Preview Diff** to check changes before saving, toggle **Enable/Disable**, **Clone**, or create a new config.
- **History tab**: Select a configuration to compare historical revisions against the current version and click **Rollback** to restore a previous revision.

### 4. Enable DBX AI & MCP Tools (Optional)

1. Open DBX **Settings → MCP → Capabilities**.
2. Enable **Huawei LocalCSE** and select the maximum permission level (`read`, `write`, or `full`).
3. Go to **Settings → MCP → Permissions** and authorize the target LocalCSE connection(s).

Once enabled, DBX AI and connected MCP clients can query services, instances, schemas, and configurations (or perform allowed updates) via `dbx_localcse__*` tools.

## License

[MIT](./LICENSE)
