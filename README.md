# DBX Huawei LocalCSE Plugin (`io.github.forthedreamhy.localcse`)

面向 [DBX](https://github.com/t8y2/dbx) 的华为 **LocalCSE（ServiceComb ServiceCenter + Kie 配置中心）** 插件。提供类似 Nacos 的可视化沙箱工作台与原生 Go Sidecar 后端，并完整接入 **DBX MCP Server（`dbx_localcse__*`）** 与 DBX 内置 AI Agent。

## 核心能力

### 1. 微服务与实例治理（ServiceCenter v4）
- **集群概览**：展示应用数、微服务数（在线 / 总计）、实例数及 Kie 配置总数。
- **微服务目录**：按应用、环境、版本、关键字筛选；查看微服务详情、实例列表、服务契约（OpenAPI Schema）、Provider / Consumer 调用关系与完整元数据；支持新建与强制删除微服务。
- **实例状态管理**：跨服务平铺查看所有实例的 `hostName`、Endpoints、状态与更新时间，支持一键 **上线（UP）**、**下线（DOWN）**、**摘机（OUTOFSERVICE）**、**拨测（TESTING）** 及 **注销实例**。

### 2. 配置管理（Kie v1）
- **配置列表与编辑器**：按 Key、状态（启用 / 禁用）、作用域（应用级 / 微服务级 / 自定义标签）搜索筛选；右侧提供代码编辑器支持 `YAML`、`JSON`、`Properties`、`TEXT`、`INI`、`XML` 查看与保存。
- **快速创建与状态切换**：自动关联当前已发现的 `app` / `service` 候选值，支持启用/禁用切换与删除。
- **历史配置与 Diff 回滚**：查看指定配置项的全量历史 revision，提供逐行 Diff 对比并支持一键回滚到历史版本。

### 3. DBX MCP 与内置 AI 支持
本插件在 `manifest.json` 中声明了 `mcp` 贡献点（`external_tools: true`、`ai_tools: true`），安装并授权后将在 DBX MCP Server 中以 `dbx_localcse__<tool>` 命名空间暴露 **16 个工具**（支持外部 MCP 客户端冷启动直接通过宿主注入的 `lifecycle` 调用，无需提前打开桌面工作台 Tab）：

| 工具名（MCP 暴露名） | 分组 | 权限级别 | 功能说明 |
| --- | --- | --- | --- |
| `dbx_localcse__get_overview` | `services` | `read` | 获取应用/微服务/实例统计与 Kie 配置总数 |
| `dbx_localcse__list_services` | `services` | `read` | 按应用、名称、环境、版本检索微服务列表 |
| `dbx_localcse__get_service` | `services` | `read` | 查看单个微服务详情、实例、Schema 与调用关系 |
| `dbx_localcse__get_schema` | `services` | `read` | 读取指定微服务的 OpenAPI / Swagger 契约内容 |
| `dbx_localcse__list_instances` | `services` | `read` | 按微服务/状态/关键字查询实例列表 |
| `dbx_localcse__create_service` | `services` | `write` | 注册新微服务 |
| `dbx_localcse__update_instance_status` | `services` | `write` | 变更实例状态（`UP`/`DOWN`/`OUTOFSERVICE`/`STARTING`/`TESTING`） |
| `dbx_localcse__delete_service` | `services` | `full` | 删除微服务（默认 `force=true`） |
| `dbx_localcse__deregister_instance` | `services` | `full` | 注销指定微服务实例 |
| `dbx_localcse__list_configs` | `configs` | `read` | 按 Key、状态、标签/作用域检索 Kie 配置列表 |
| `dbx_localcse__get_config` | `configs` | `read` | 按 `kv_id` 或 `key` 读取配置完整内容与元数据 |
| `dbx_localcse__config_history` | `configs` | `read` | 查询配置项历史 revision 列表 |
| `dbx_localcse__create_config` | `configs` | `write` | 创建新 Kie 配置项 |
| `dbx_localcse__update_config` | `configs` | `write` | 更新配置内容和/或启用禁用状态 |
| `dbx_localcse__rollback_config` | `configs` | `write` | 回滚配置项到指定历史 `revision` |
| `dbx_localcse__delete_config` | `configs` | `full` | 永久删除 Kie 配置项 |

> 若 DBX 连接勾选了「只读（Read-only）」，Go Sidecar 会在工作台与 MCP 双端统一拦截所有写操作。

## 项目结构

```text
dbx-plugin-localcse/
├── manifest.json                 # DBX Manifest v1（连接表单、工作台、MCP 权限与中英文本地化）
├── dbx-plugin.toml               # dbx-plugin 构建与打包配置（Go Sidecar + assets/ui）
├── assets/
│   └── plugin.svg                # 插件与连接图标
├── ui/
│   ├── index.html                # 沙箱工作台入口
│   ├── styles.css                # 跟随 DBX 亮暗主题变量样式
│   └── app.js                    # 微服务/实例/配置/历史 Diff 工作台逻辑
├── backend/
│   ├── go.mod                    # Go 1.22 模块定义（零外部第三方依赖）
│   ├── main.go                   # Sidecar 入口（stdio-jsonl）
│   ├── config.go                 # DBX lifecycle / 隧道 / 凭据配置解析
│   ├── client.go                 # LocalCSE ServiceCenter v4 + Kie v1 HTTP 客户端
│   ├── handler.go                # connection/* 与 localcse/* RPC 处理
│   ├── mcp.go                    # mcp/tools 与 mcp/call 桥接实现
│   ├── plugin_test.go            # 单元、协议与 Manifest 一致性测试
│   └── third_party/dbx-plugin-sdk/ # 官方 DBX Go Sidecar SDK 离线副本
└── .github/workflows/plugin-release.yml
```

## 本地开发与打包

### 运行测试
```bash
cd backend
go test -v ./...
```

### 独立浏览器调试（无需启动 DBX）
```bash
npx @dbx-app/plugin-cli dev --path . --port 5190
```

### 打包 `.dbxp` 安装包
```bash
npx @dbx-app/plugin-cli package .
```
产物输出在 `dist/` 目录：
- `dist/io.github.forthedreamhy.localcse-0.1.0-<target>.dbxp`
- `dist/io.github.forthedreamhy.localcse-0.1.0-<target>.artifact.json`

## 在 DBX 中安装与使用

### 1. 安装本地开发包
1. 打开 DBX 顶部工具栏 **插件中心 → 设置 → 第三方与开发者选项**。
2. 开启 **允许安装未签名开发包**。
3. 点击 **安装 `.dbxp`**，选择 `dist/io.github.forthedreamhy.localcse-0.1.0-windows-x64.dbxp`。

### 2. 新建 LocalCSE 连接
在 DBX 新建连接中选择 **华为 LocalCSE（Huawei LocalCSE）**：
- **主机地址（Host）**：例如 `27.196.51.69`（或 `127.0.0.1`）
- **端口（Port）**：`30103`（LocalCSE 控制台统一端口）
- **协议（Protocol）**：`HTTP`
- **API 前缀（API prefix）**：`/api`（控制台端口 `30103` 保持默认 `/api`；若直连原生 ServiceCenter/Kie 端口可留空）
- **项目（Project）**：`default`
- **域（Domain）**：`default`
- **认证方式**：本地 LocalCSE 选 `无认证`；若开启鉴权可选 `Bearer Token` 或 `Basic 认证`

点击 **测试连接** 验证通过后保存并打开，即可进入 **LocalCSE 工作台**。

### 3. 开启 DBX MCP 工具
1. 进入 DBX **设置 → MCP → 能力（Capabilities）**。
2. 找到 **华为 LocalCSE（Huawei LocalCSE）** 插件卡片，开启外部 MCP 暴露并选择权限上限（建议先选 `只读` 或 `读写`，按需开放 `完全` 权限）。
3. 在 **MCP → 权限（Permissions）** 中允许对应的 LocalCSE 连接后，AI 客户端（Antigravity / Claude Code / Cursor 等）即可通过 `dbx_localcse__*` 工具直接查询与管理微服务及配置。
