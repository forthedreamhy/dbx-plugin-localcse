# DBX 华为 LocalCSE 插件（`io.github.forthedreamhy.localcse`）

[English](./README.md) | 简体中文

面向 [DBX](https://github.com/t8y2/dbx) 的华为 **LocalCSE（ServiceComb ServiceCenter v4 + Kie v1 配置中心）** 插件。提供类似 Nacos 的可视化沙箱工作台与零外部依赖 Go Sidecar 后端，并完整接入 **DBX MCP Server（`dbx_localcse__*`）**。

## 核心能力

### 1. 微服务与实例治理（ServiceCenter v4）
- **集群概览**：顶栏紧凑展示应用数、微服务/实例/配置计数与异常指标快捷芯片（点击异常实例/禁用配置一键筛选），支持 `关闭 / 5s / 15s / 30s` 定时自动刷新。
- **微服务目录**：按应用、环境、版本、关键字筛选；整行点击展开右侧详情抽屉，查看 **实例、OpenAPI 服务契约、Provider/Consumer 调用关系与元数据 JSON**，支持一键跳转关联配置或实例列表，支持新建与强制删除微服务。
- **实例状态管理**：跨服务平铺查看所有实例（点击 Endpoint 一键复制），提供上下文主按钮、更多操作菜单（**上线 / 下线 / 摘机 / 拨测 / 注销**）及多选批量状态治理。

### 2. 配置管理（Kie v1）
- **分栏配置编辑器**：按 Key、状态（启用 / 禁用）、作用域（应用级 / 微服务级 / 自定义标签）与微服务名筛选。
- **YAML 与编辑体验**：实时语法高亮（注释行柔和底纹与独立配色、2 空格垂直缩进对齐参考线、奇数空格与 Tab 错位高亮警示）、同步行号槽、未保存草稿防误丢保护、`Ctrl/Cmd+S` 保存、`Tab`/`Shift+Tab` 缩进、保存前实时 Diff 预览、JSON 格式化与语法校验、一键克隆配置。
- **历史配置时间轴与回滚**：双栏历史版本时间轴，支持 **「仅看变更（±3 行上下文）」「完整对比」「版本原文」** 三种视图，展示 `+N / -M` 变更统计并支持一键复制或回滚。

### 3. DBX MCP 支持
本插件在 `manifest.json` 中声明了 `mcp` 贡献点（`external_tools: true`、`ai_tools: true`），在 DBX **设置 → MCP → 能力（Capabilities）** 授权后将以 `dbx_localcse__<tool>` 命名空间暴露 **16 个工具**（支持外部 MCP 客户端冷启动直接通过宿主注入的 `lifecycle` 调用）：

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

## 本地开发与打包

```bash
# 运行 Go 单元与协议测试
cd backend && go test -v ./...

# 独立浏览器调试（无需启动 DBX）
npx @dbx-app/plugin-cli dev --path . --port 5190

# 打包当前平台未签名 .dbxp 开发包
npx @dbx-app/plugin-cli package .
```

## 在 DBX 中安装与使用

1. **安装插件**：在 DBX **插件中心 → 插件市场** 搜索安装；或本地开发时在 **插件中心 → 设置 → 第三方与开发者选项** 开启 **允许安装未签名开发包** 并选择 `dist/io.github.forthedreamhy.localcse-0.1.0-windows-x64.dbxp`。
2. **新建连接**：选择 **华为 LocalCSE（Huawei LocalCSE）**：
   - **主机地址（Host）**：例如 `127.0.0.1`
   - **端口（Port）**：`30103`（LocalCSE 控制台统一端口）
   - **协议（Protocol）**：`HTTP`（或 `HTTPS`）
   - **API 前缀（API prefix）**：`/api`（控制台端口 `30103` 保持默认 `/api`；直连原生 ServiceCenter/Kie 端口时可留空）
   - **项目 / 域**：`default` / `default`
   - **认证方式**：默认 `无认证`，按需支持 `Bearer Token` 或 `Basic 认证`
3. **开启 DBX MCP**：进入 **设置 → MCP → 能力（Capabilities）** 开启 **华为 LocalCSE** 并选择权限上限，在 **MCP → 权限** 勾选对应连接即可。

## 开源协议

[MIT](./LICENSE)
