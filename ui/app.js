const I18N = {
  zh: {
    apps: "应用",
    abnormalInstances: "异常实例",
    disabledConfigs: "禁用配置",
    autoOff: "自动刷新: 关",
    tabServices: "微服务",
    tabInstances: "实例",
    tabConfigs: "配置中心",
    tabHistory: "历史配置",
    newService: "新建微服务",
    newConfig: "创建配置",
    refresh: "刷新",
    retry: "重试",
    clearFilters: "重置筛选",
    relatedConfigs: "关联配置",
    viewInstances: "实例列表",
    colService: "微服务名称",
    colApp: "应用",
    colEnv: "环境",
    colVersion: "版本",
    colInstances: "实例",
    colUpdated: "更新时间",
    colActions: "操作",
    colHost: "实例（主机名）",
    colEndpoints: "Endpoints（点击复制）",
    colStatus: "状态",
    subOverview: "实例",
    subSchemas: "服务契约",
    subDeps: "调用关系",
    subMetadata: "元数据",
    selectConfigHint: "在左侧选择一个配置项即可查看、编辑或对比变更。",
    selectHistoryHint: "选择一个配置项以浏览历史版本时间轴与差异对比。",
    viewHistory: "历史",
    delete: "删除",
    save: "保存",
    discard: "放弃更改",
    unsaved: "未保存",
    copy: "复制",
    copied: "已复制到剪贴板",
    format: "格式化",
    previewDiff: "变更预览",
    exitDiff: "返回编辑",
    clone: "克隆",
    cancel: "取消",
    confirm: "确认",
    enable: "启用",
    disable: "禁用",
    enabled: "已启用",
    disabled: "已禁用",
    rollback: "回滚到此版本",
    copyRevision: "复制此版本",
    revisionTimeline: "历史版本时间轴",
    currentBadge: "当前",
    diffOnly: "仅看变更",
    diffFull: "完整对比",
    rawRevision: "版本原文",
    allApps: "全部应用",
    allEnvs: "全部环境",
    allServices: "全部微服务",
    allStatus: "全部状态",
    abnormalOnly: "仅异常（非 UP）",
    allScopes: "全部范围",
    scopeApp: "应用级配置",
    scopeService: "微服务级配置",
    scopeCustom: "自定义标签",
    actionUp: "上线",
    actionDown: "下线",
    actionOut: "摘机",
    actionTest: "拨测",
    actionDeregister: "注销实例",
    jumpService: "查看所属微服务",
    copyEndpoint: "复制 Endpoint",
    more: "更多",
    noData: "暂无匹配数据",
    noSchemas: "该微服务未注册服务契约（Schema）。",
    providers: "调用的提供者 (Providers)",
    consumers: "消费者 (Consumers)",
    savedOk: "配置已保存",
    createdOk: "创建成功",
    deletedOk: "删除成功",
    statusUpdatedOk: "实例状态已更新",
    bulkDone: (ok, total) => `批量操作完成：成功 ${ok} / ${total}`,
    rollbackOk: "配置已回滚到指定历史版本",
    formatOk: "格式化完成，语法校验通过",
    yamlTabWarn: "检测到 YAML 包含 Tab 缩进，建议替换为 2 个空格。",
    yamlIndentWarn: (n) => `检测到 ${n} 行缩进异常（奇数空格或 Tab），已在编辑器中高亮标记。`,
    indentBadge: (lvl, sp, odd, hasTab) => {
      if (hasTab) return `⚠ Tab 缩进（建议空格）`;
      if (odd) return `⚠ 非对齐缩进 (${sp}sp)`;
      return `缩进 L${lvl} (${sp}sp)`;
    },
    noUnsavedDiff: "当前内容与服务器已保存版本一致，暂无改动。",
    searchServices: "搜索微服务、应用、版本…",
    searchInstances: "搜索主机名、Endpoint、服务…",
    searchConfigs: "搜索配置 Key、标签、内容…",
    noDiff: "所选历史版本与当前版本内容完全一致。",
    resultCount: (shown, total) => (shown === total ? `共 ${total} 项` : `显示 ${shown} / ${total} 项`),
    bulkSelected: (n) => `已选 ${n} 个实例`,
    linesChars: (l, c) => `${l} 行 · ${c} 字符`,
    shortcutHint: "Ctrl+S 保存 · Tab 缩进 · Esc 关闭",
    updatedAt: (t) => `更新于 ${t}`,
    diffSummary: (rev, cur) => `rev #${rev}（历史） → rev #${cur}（当前）`,
    confirmDiscard: "当前配置有未保存的修改，确定放弃这些更改吗？",
    confirmDeleteService: (name) => `确定强制删除微服务「${name}」吗？该操作不可恢复。`,
    confirmDeleteConfig: (key) => `确定永久删除配置项「${key}」吗？`,
    confirmDeregister: (host) => `确定注销实例「${host}」吗？`,
    confirmStatus: (host, st) => `确定将实例「${host}」的状态变更为 ${st} 吗？`,
    confirmBulkStatus: (n, st) => `确定将选中的 ${n} 个实例批量变更为 ${st} 吗？`,
    confirmRollback: (key, rev) => `确定将配置项「${key}」回滚到历史版本 rev #${rev} 吗？`,
  },
  en: {
    apps: "Apps",
    abnormalInstances: "Abnormal",
    disabledConfigs: "Disabled",
    autoOff: "Auto: Off",
    tabServices: "Microservices",
    tabInstances: "Instances",
    tabConfigs: "Configurations",
    tabHistory: "History",
    newService: "New Service",
    newConfig: "New Config",
    refresh: "Refresh",
    retry: "Retry",
    clearFilters: "Reset",
    relatedConfigs: "Configs",
    viewInstances: "Instances",
    colService: "Service",
    colApp: "App",
    colEnv: "Env",
    colVersion: "Version",
    colInstances: "Instances",
    colUpdated: "Updated",
    colActions: "Actions",
    colHost: "Instance (Host)",
    colEndpoints: "Endpoints (click to copy)",
    colStatus: "Status",
    subOverview: "Instances",
    subSchemas: "Schemas",
    subDeps: "Dependencies",
    subMetadata: "Metadata",
    selectConfigHint: "Select a configuration item on the left to inspect, edit, or diff.",
    selectHistoryHint: "Select a configuration item to browse its revision timeline and diff.",
    viewHistory: "History",
    delete: "Delete",
    save: "Save",
    discard: "Discard",
    unsaved: "Unsaved",
    copy: "Copy",
    copied: "Copied to clipboard",
    format: "Format",
    previewDiff: "Diff",
    exitDiff: "Edit",
    clone: "Clone",
    cancel: "Cancel",
    confirm: "Confirm",
    enable: "Enable",
    disable: "Disable",
    enabled: "Enabled",
    disabled: "Disabled",
    rollback: "Rollback to Selected Revision",
    copyRevision: "Copy Revision",
    revisionTimeline: "Revision Timeline",
    currentBadge: "Current",
    diffOnly: "Changes",
    diffFull: "Full Diff",
    rawRevision: "Raw Content",
    allApps: "All Apps",
    allEnvs: "All Envs",
    allServices: "All Services",
    allStatus: "All Status",
    abnormalOnly: "Non-UP Only",
    allScopes: "All Scopes",
    scopeApp: "App Scope",
    scopeService: "Service Scope",
    scopeCustom: "Custom Labels",
    actionUp: "UP",
    actionDown: "DOWN",
    actionOut: "Isolate",
    actionTest: "Test",
    actionDeregister: "Deregister",
    jumpService: "Inspect Service",
    copyEndpoint: "Copy Endpoint",
    more: "More",
    noData: "No matching items",
    noSchemas: "No OpenAPI schemas registered for this service.",
    providers: "Providers",
    consumers: "Consumers",
    savedOk: "Configuration saved",
    createdOk: "Created successfully",
    deletedOk: "Deleted successfully",
    statusUpdatedOk: "Instance status updated",
    bulkDone: (ok, total) => `Batch update finished: ${ok} / ${total} succeeded`,
    rollbackOk: "Configuration rolled back",
    formatOk: "Formatted and validated",
    yamlTabWarn: "Tab characters detected in YAML; spaces are recommended.",
    yamlIndentWarn: (n) => `${n} line(s) have irregular indentation (odd spaces or tabs), highlighted in the editor.`,
    indentBadge: (lvl, sp, odd, hasTab) => {
      if (hasTab) return `⚠ Tab indent`;
      if (odd) return `⚠ Misaligned (${sp}sp)`;
      return `Indent L${lvl} (${sp}sp)`;
    },
    noUnsavedDiff: "No unsaved changes compared to the server version.",
    searchServices: "Search service, app, version…",
    searchInstances: "Search host, endpoint, service…",
    searchConfigs: "Search key, label, value…",
    noDiff: "Selected revision is identical to the current value.",
    resultCount: (shown, total) => (shown === total ? `${total} items` : `${shown} / ${total} items`),
    bulkSelected: (n) => `${n} selected`,
    linesChars: (l, c) => `${l} lines · ${c} chars`,
    shortcutHint: "Ctrl+S Save · Tab Indent · Esc Close",
    updatedAt: (t) => `Updated ${t}`,
    diffSummary: (rev, cur) => `rev #${rev} (history) → rev #${cur} (current)`,
    confirmDiscard: "You have unsaved changes. Discard them?",
    confirmDeleteService: (name) => `Force delete microservice "${name}"? This cannot be undone.`,
    confirmDeleteConfig: (key) => `Permanently delete configuration "${key}"?`,
    confirmDeregister: (host) => `Deregister instance "${host}"?`,
    confirmStatus: (host, st) => `Change status of instance "${host}" to ${st}?`,
    confirmBulkStatus: (n, st) => `Update ${n} selected instances to ${st}?`,
    confirmRollback: (key, rev) => `Rollback configuration "${key}" to historical revision #${rev}?`,
  },
};

const state = {
  lang: "zh",
  connectionId: "",
  contextGeneration: 0,
  readOnly: false,
  loading: false,
  autoRefreshSecs: 0,
  autoRefreshTimer: null,
  overview: null,
  activeTab: "services",

  services: [],
  selectedServiceId: "",
  selectedServiceDetail: null,
  serviceSubtab: "overview",
  schemaCache: {},

  instances: [],
  selectedInstanceKeys: new Set(),

  configs: [],
  selectedConfigId: "",
  selectedConfig: null,
  configOriginalValue: "",
  configDirty: false,
  configDiffMode: false,
  activeEditorLine: 0,
  activeIndentLevel: -1,

  historyConfigId: "",
  historyItems: [],
  selectedHistoryRev: null,
  historyViewMode: "diff", // diff | full | raw
};

const $ = (sel) => document.querySelector(sel);

function t(key) {
  return I18N[state.lang]?.[key] ?? I18N.en[key] ?? key;
}

function esc(val) {
  return String(val ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function fmtTime(raw) {
  if (raw === undefined || raw === null || raw === "" || raw === 0) return "-";
  const num = Number(raw);
  if (!Number.isFinite(num) || num <= 0) return String(raw);
  const ms = num > 1e12 ? num : num * 1000;
  const d = new Date(ms);
  const pad = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
}

function statusTag(status) {
  const s = String(status || "").toUpperCase();
  let cls = "tag-muted";
  let dot = "dot-muted";
  if (s === "UP" || s === "ENABLED") {
    cls = "tag-ok";
    dot = "dot-ok";
  } else if (s === "DOWN" || s === "DISABLED") {
    cls = "tag-err";
    dot = "dot-err";
  } else if (s === "OUTOFSERVICE" || s === "STARTING") {
    cls = "tag-warn";
    dot = "dot-warn";
  } else if (s === "TESTING") {
    cls = "tag-info";
    dot = "dot-info";
  }
  return `<span class="tag ${cls}"><span class="status-dot ${dot}"></span>${esc(status || "-")}</span>`;
}

function renderLabelChips(labels) {
  const entries = Object.entries(labels || {});
  if (entries.length === 0) return "";
  return entries
    .map(([k, v]) => `<span class="label-chip">${esc(k)}=<strong>${esc(v)}</strong></span>`)
    .join("");
}

async function copyText(text) {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
    } else {
      const ta = document.createElement("textarea");
      ta.value = text;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      ta.remove();
    }
    showToast(t("copied"), "ok");
  } catch {
    showToast("Copy failed", "err");
  }
}

function showToast(message, kind = "ok") {
  const el = document.createElement("div");
  el.className = `toast ${kind}`;
  el.textContent = message;
  $("#toast-container").appendChild(el);
  setTimeout(() => el.remove(), 3200);
}

function showErrorBanner(message) {
  $("#error-banner-text").textContent = message;
  $("#error-banner").classList.remove("hidden");
  $("#conn-dot").className = "status-dot dot-err";
}

function hideErrorBanner() {
  $("#error-banner").classList.add("hidden");
  $("#conn-dot").className = "status-dot dot-ok";
}

const INACTIVE_SESSION_CODE = -32002;
const SAFE_RETRY_METHODS = new Set([
  "localcse/getOverview",
  "localcse/listServices",
  "localcse/getService",
  "localcse/getSchema",
  "localcse/listInstances",
  "localcse/listConfigs",
  "localcse/getConfig",
  "localcse/getConfigHistory",
]);
const reopenInFlight = new Map();

function isSessionInactiveError(err) {
  if (!err) return false;
  if (typeof err.code === "number") {
    return err.code === INACTIVE_SESSION_CODE;
  }
  const msg = String(err.message || err || "").trim();
  // DBX Desktop strips JSON-RPC error codes across the iframe bridge and only
  // forwards the error message string. Exclude upstream LocalCSE errors and
  // match only our sidecar's exact -32002 inactive-session error message.
  if (/LocalCSE HTTP|request to LocalCSE failed/i.test(msg)) {
    return false;
  }
  return (
    /^Connection is not active$/i.test(msg) ||
    /(?:\[-32002\]|\b-32002\b).*Connection is not active/i.test(msg) ||
    /(?:^|:\s*)Connection is not active$/i.test(msg)
  );
}

async function reopenSession(targetConnectionId = state.connectionId) {
  // Workbench tabs can outlive the sidecar process (DBX restart, plugin reload,
  // or the same connection opened in multiple tabs). Ask the host to rebuild the
  // sidecar session before issuing backend calls, deduplicated per connection.
  const connId = targetConnectionId;
  if (!connId) return false;
  const invokeReopen =
    typeof window.dbxPlugin?.reopenConnection === "function"
      ? () => window.dbxPlugin.reopenConnection(connId)
      : typeof window.dbxPlugin?.request === "function"
        ? () => window.dbxPlugin.request("host.reopenConnection", { connectionId: connId })
        : null;
  if (!invokeReopen) return false;
  if (reopenInFlight.has(connId)) {
    return reopenInFlight.get(connId);
  }
  const pending = (async () => {
    try {
      await invokeReopen();
      return true;
    } catch {
      // Some hosts establish the session themselves; the invoke call will surface
      // the real error if the session is still missing.
      return false;
    } finally {
      reopenInFlight.delete(connId);
    }
  })();
  reopenInFlight.set(connId, pending);
  return pending;
}

async function rpc(method, params = {}) {
  const connId = state.connectionId;
  const contextGen = state.contextGeneration || 0;
  if (!connId) {
    throw new Error("No active LocalCSE connection");
  }
  const isContextCurrent = () =>
    state.connectionId === connId && (state.contextGeneration || 0) === contextGen;
  const invoke = () => window.dbxPlugin.invoke(method, { ...params, connectionId: connId });
  try {
    return await invoke();
  } catch (err) {
    if (!isSessionInactiveError(err)) {
      throw err;
    }
    if (!isContextCurrent()) {
      throw new Error("Connection changed; cancelled pending request");
    }
    const reopened = await reopenSession(connId);
    if (!isContextCurrent()) {
      throw new Error("Connection changed; cancelled pending request");
    }
    if (!reopened) {
      throw err;
    }
    // Never automatically replay mutating RPCs; rebuild the session so the user
    // can safely re-issue the action if they still want it applied.
    if (!SAFE_RETRY_METHODS.has(method)) {
      throw new Error("LocalCSE session reconnected; please retry this action");
    }
    return await invoke();
  }
}

function applyLocale() {
  const locale = String(window.dbxPlugin?.locale || navigator.language || "zh").toLowerCase();
  state.lang = locale.startsWith("zh") ? "zh" : "en";
  document.documentElement.lang = state.lang === "zh" ? "zh-CN" : "en";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key && typeof t(key) === "string") el.textContent = t(key);
  });
  $("#svc-search").placeholder = t("searchServices");
  $("#inst-search").placeholder = t("searchInstances");
  $("#cfg-search").placeholder = t("searchConfigs");
  $("#cfg-stat-shortcut").textContent = t("shortcutHint");
}

// --- Modal & Floating Menu ---

function openModal({ title, bodyHtml, buttons }) {
  closeActionMenu();
  $("#modal-title").textContent = title;
  $("#modal-body").innerHTML = bodyHtml;
  const footer = $("#modal-footer");
  footer.innerHTML = "";
  for (const btn of buttons) {
    const el = document.createElement("button");
    el.type = "button";
    el.className = `dbx-btn ${btn.variant ? `dbx-btn--${btn.variant}` : ""}`;
    el.textContent = btn.label;
    el.addEventListener("click", async () => {
      if (btn.onClick) {
        el.disabled = true;
        try {
          const keepOpen = await btn.onClick();
          if (keepOpen !== true) closeModal();
        } catch (err) {
          showToast(err.message || String(err), "err");
        } finally {
          el.disabled = false;
        }
      } else {
        closeModal();
      }
    });
    footer.appendChild(el);
  }
  $("#modal-backdrop").classList.remove("hidden");
}

function closeModal() {
  $("#modal-backdrop").classList.add("hidden");
}

function confirmAction(title, message, onConfirm, destructive = false) {
  openModal({
    title,
    bodyHtml: `<p style="margin:0;line-height:1.6;">${esc(message)}</p>`,
    buttons: [
      { label: t("cancel"), variant: "ghost" },
      { label: t("confirm"), variant: destructive ? "danger" : "primary", onClick: onConfirm },
    ],
  });
}

function guardDirtyConfig(onProceed) {
  if (!state.configDirty) {
    onProceed();
    return;
  }
  confirmAction(t("unsaved"), t("confirmDiscard"), () => {
    state.configDirty = false;
    onProceed();
  }, true);
}

function openActionMenu(anchorEl, items) {
  const menu = $("#action-menu");
  menu.innerHTML = "";
  for (const item of items) {
    if (item.separator) {
      const sep = document.createElement("div");
      sep.className = "dropdown-sep";
      menu.appendChild(sep);
      continue;
    }
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `dropdown-item ${item.danger ? "danger" : ""}`;
    btn.textContent = item.label;
    btn.disabled = Boolean(item.disabled);
    btn.addEventListener("click", () => {
      closeActionMenu();
      item.onClick?.();
    });
    menu.appendChild(btn);
  }
  menu.classList.remove("hidden");
  const rect = anchorEl.getBoundingClientRect();
  const menuRect = menu.getBoundingClientRect();
  let left = rect.right - menuRect.width;
  if (left < 8) left = 8;
  let top = rect.bottom + 4;
  if (top + menuRect.height > window.innerHeight - 8) {
    top = Math.max(8, rect.top - menuRect.height - 4);
  }
  menu.style.left = `${left}px`;
  menu.style.top = `${top}px`;
}

function closeActionMenu() {
  $("#action-menu").classList.add("hidden");
}

// --- Data Loading ---

async function refreshAll(isBackground = false) {
  const connId = state.connectionId;
  const gen = state.contextGeneration;
  if (!connId || state.loading) return;
  const isStale = () => state.connectionId !== connId || state.contextGeneration !== gen;
  state.loading = true;
  if (!isBackground) {
    $("#btn-refresh").disabled = true;
    $("#refresh-icon").classList.add("spinning");
  }
  try {
    const [overview, svcResp, instResp, cfgResp] = await Promise.all([
      rpc("localcse/getOverview"),
      rpc("localcse/listServices"),
      rpc("localcse/listInstances"),
      rpc("localcse/listConfigs").catch(() => ({ total: 0, data: [] })),
    ]);
    if (isStale()) return;
    hideErrorBanner();
    state.overview = overview;
    state.readOnly = Boolean(overview?.connection?.readOnly);
    state.services = svcResp?.services || [];
    state.instances = instResp?.instances || [];
    state.configs = cfgResp?.data || [];

    // Prune vanished checked instances
    const validInstKeys = new Set(state.instances.map((i) => `${i.serviceId}::${i.instanceId}`));
    for (const k of [...state.selectedInstanceKeys]) {
      if (!validInstKeys.has(k)) state.selectedInstanceKeys.delete(k);
    }

    renderHeaderAndStats();
    populateFilterOptions();
    renderServices();
    renderInstances();
    renderConfigs();
    populateHistorySelect();

    const now = new Date();
    const pad = (n) => String(n).padStart(2, "0");
    $("#last-updated-text").textContent = t("updatedAt")(`${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`);

    if (state.selectedServiceId) {
      const stillExists = state.services.some((s) => s.microService?.serviceId === state.selectedServiceId);
      if (stillExists) await loadServiceDetail(state.selectedServiceId, true);
      else closeServiceDetail();
    }
    if (isStale()) return;
    if (state.selectedConfigId && !state.configDirty) {
      const found = state.configs.find((c) => c.id === state.selectedConfigId);
      if (found) applySelectedConfigData(found);
      else clearConfigSelection();
    }
  } catch (err) {
    if (isStale()) return;
    showErrorBanner(err.message || String(err));
    if (!isBackground) showToast(err.message || String(err), "err");
  } finally {
    if (!isStale()) {
      state.loading = false;
      $("#btn-refresh").disabled = false;
      $("#refresh-icon").classList.remove("spinning");
    }
  }
}

function setAutoRefresh(secs) {
  state.autoRefreshSecs = Number(secs) || 0;
  if (state.autoRefreshTimer) {
    clearInterval(state.autoRefreshTimer);
    state.autoRefreshTimer = null;
  }
  if (state.autoRefreshSecs > 0) {
    state.autoRefreshTimer = setInterval(() => {
      if (!document.hidden && $("#modal-backdrop").classList.contains("hidden")) {
        refreshAll(true);
      }
    }, state.autoRefreshSecs * 1000);
  }
  if (window.dbxPlugin?.capabilities?.storage) {
    window.dbxPlugin.storage.set("autoRefreshSecs", state.autoRefreshSecs).catch(() => {});
  }
}

function renderHeaderAndStats() {
  const conn = state.overview?.connection || {};
  $("#conn-title").textContent = conn.name || "Huawei LocalCSE";
  $("#conn-subtitle").textContent = conn.endpoint || "";
  $("#conn-scope-badge").textContent = `${conn.project || "default"} / ${conn.domain || "default"}`;
  $("#readonly-badge").classList.toggle("hidden", !state.readOnly);
  $("#btn-new-service").disabled = state.readOnly;
  $("#btn-new-config").disabled = state.readOnly;

  const stats = state.overview?.statistics || {};
  $("#stat-apps").textContent = stats.apps?.count ?? 0;
  $("#tab-count-services").textContent = state.services.length;
  $("#tab-count-instances").textContent = state.instances.length;
  $("#tab-count-configs").textContent = state.overview?.kieAvailable ? state.configs.length : "N/A";

  const abnormalCount = state.instances.filter((i) => String(i.status).toUpperCase() !== "UP").length;
  $("#stat-unhealthy").textContent = abnormalCount;
  $("#metric-unhealthy").classList.toggle("hidden", abnormalCount === 0);

  const disabledCfgCount = state.configs.filter((c) => String(c.status).toLowerCase() === "disabled").length;
  $("#stat-disabled-cfg").textContent = disabledCfgCount;
  $("#metric-disabled-cfg").classList.toggle("hidden", disabledCfgCount === 0);
}

function populateFilterOptions() {
  const apps = [...new Set(state.services.map((s) => s.microService?.appId).filter(Boolean))].sort();
  const envs = [...new Set(state.services.map((s) => s.microService?.environment ?? ""))].sort();
  const svcs = [...new Set([
    ...state.services.map((s) => s.microService?.serviceName).filter(Boolean),
    ...state.configs.map((c) => c.labels?.service).filter(Boolean),
  ])].sort();

  fillSelect("#svc-app-filter", t("allApps"), apps);
  fillSelect("#svc-env-filter", t("allEnvs"), envs.map((e) => ({ value: e || "__EMPTY__", label: e || "<empty>" })));
  fillSelect("#inst-service-filter", t("allServices"), svcs);
  fillSelect("#cfg-service-filter", t("allServices"), svcs);
}

function fillSelect(selector, defaultLabel, items) {
  const el = $(selector);
  const current = el.value;
  el.innerHTML = `<option value="">${esc(defaultLabel)}</option>`;
  for (const item of items) {
    const val = typeof item === "string" ? item : item.value;
    const label = typeof item === "string" ? item : item.label;
    const opt = document.createElement("option");
    opt.value = val;
    opt.textContent = label;
    el.appendChild(opt);
  }
  el.value = [...el.options].some((o) => o.value === current) ? current : "";
}

// --- Services Tab ---

function renderServices() {
  const q = $("#svc-search").value.trim().toLowerCase();
  const appFilter = $("#svc-app-filter").value;
  const envFilter = $("#svc-env-filter").value;
  $("#btn-svc-clear-filters").classList.toggle("hidden", !(q || appFilter || envFilter));

  const list = state.services.filter((s) => {
    const ms = s.microService || {};
    if (appFilter && ms.appId !== appFilter) return false;
    if (envFilter) {
      const target = envFilter === "__EMPTY__" ? "" : envFilter;
      if ((ms.environment || "") !== target) return false;
    }
    if (q) {
      const hay = `${ms.serviceName || ""} ${ms.appId || ""} ${ms.version || ""} ${ms.environment || ""} ${ms.framework?.name || ""}`.toLowerCase();
      const exactId = String(ms.serviceId || "").toLowerCase() === q;
      if (!hay.includes(q) && !exactId) return false;
    }
    return true;
  });

  $("#svc-result-count").textContent = t("resultCount")(list.length, state.services.length);
  const tbody = $("#services-tbody");
  if (list.length === 0) {
    tbody.innerHTML = `<tr><td colspan="7" class="empty-cell">${esc(t("noData"))}</td></tr>`;
    return;
  }

  tbody.innerHTML = list.map((item) => {
    const ms = item.microService || {};
    const insts = item.instances || [];
    const up = insts.filter((i) => String(i.status).toUpperCase() === "UP").length;
    const sel = ms.serviceId === state.selectedServiceId ? "selected" : "";
    const fw = ms.framework?.name ? `${ms.framework.name}${ms.framework.version ? ` ${ms.framework.version}` : ""}` : "";
    const instCls = insts.length === 0 ? "tag-muted" : up === insts.length ? "tag-ok" : "tag-warn";
    return `
      <tr class="clickable-row ${sel}" data-service-id="${esc(ms.serviceId)}">
        <td>
          <div class="svc-name-cell">
            <span class="svc-name-main">${esc(ms.serviceName)}</span>
            ${fw ? `<span class="muted-line">${esc(fw)}</span>` : ""}
          </div>
        </td>
        <td><span class="tag tag-muted">${esc(ms.appId || "-")}</span></td>
        <td class="muted-line">${esc(ms.environment || "-")}</td>
        <td class="mono">${esc(ms.version || "-")}</td>
        <td><span class="tag ${instCls}">${up} / ${insts.length} UP</span></td>
        <td class="muted-line mono">${esc(fmtTime(ms.modTimestamp || ms.timestamp))}</td>
        <td class="col-right">
          <button class="dbx-btn dbx-btn--danger btn-xs" data-svc-delete="${esc(ms.serviceId)}" data-svc-name="${esc(ms.serviceName)}" ${state.readOnly ? "disabled" : ""}>${esc(t("delete"))}</button>
        </td>
      </tr>
    `;
  }).join("");
}

async function loadServiceDetail(serviceId, silent = false) {
  state.selectedServiceId = serviceId;
  renderServices();
  $("#service-detail-pane").classList.remove("hidden");
  if (!silent) {
    $("#svc-detail-body").innerHTML = `<div class="empty-state-box">Loading…</div>`;
  }
  try {
    const detail = await rpc("localcse/getService", { serviceId });
    state.selectedServiceDetail = detail;
    const ms = detail.microService || {};
    $("#svc-detail-name").textContent = ms.serviceName || serviceId;
    $("#svc-detail-version").textContent = ms.version || "";
    $("#svc-detail-meta").textContent = `app=${ms.appId || "-"}  env=${ms.environment || "<empty>"}  id=${ms.serviceId || ""}`;
    renderServiceDetailTab();
  } catch (err) {
    if (!silent) $("#svc-detail-body").innerHTML = `<div class="empty-state-box">${esc(err.message)}</div>`;
  }
}

function closeServiceDetail() {
  state.selectedServiceId = "";
  state.selectedServiceDetail = null;
  $("#service-detail-pane").classList.add("hidden");
  renderServices();
}

function renderServiceDetailTab() {
  const detail = state.selectedServiceDetail;
  if (!detail) return;
  const body = $("#svc-detail-body");
  const ms = detail.microService || {};

  if (state.serviceSubtab === "overview") {
    const insts = detail.instances || [];
    if (insts.length === 0) {
      body.innerHTML = `<div class="empty-state-box">${esc(t("noData"))}</div>`;
      return;
    }
    body.innerHTML = insts.map((inst) => {
      const dis = state.readOnly ? "disabled" : "";
      const isUp = String(inst.status).toUpperCase() === "UP";
      return `
        <div class="instance-mini-card">
          <div class="instance-mini-head">
            <strong class="mono">${esc(inst.hostName || inst.instanceId)}</strong>
            ${statusTag(inst.status)}
          </div>
          <div style="margin-top:6px;">
            ${(inst.endpoints || []).map((ep) => `<span class="endpoint-chip" data-copy="${esc(ep)}">${esc(ep)}</span>`).join("") || `<span class="muted-line">-</span>`}
          </div>
          <div class="muted-line mono" style="margin-top:5px;">ID: ${esc(inst.instanceId)} · ${esc(fmtTime(inst.modTimestamp || inst.timestamp))}</div>
          <div class="instance-mini-actions">
            <button class="dbx-btn btn-xs" data-inst-op="${isUp ? "DOWN" : "UP"}" data-svc="${esc(ms.serviceId)}" data-inst="${esc(inst.instanceId)}" data-label="${esc(inst.hostName || inst.instanceId)}" ${dis}>${esc(isUp ? t("actionDown") : t("actionUp"))}</button>
            <button class="dbx-btn btn-xs" data-inst-op="OUTOFSERVICE" data-svc="${esc(ms.serviceId)}" data-inst="${esc(inst.instanceId)}" data-label="${esc(inst.hostName || inst.instanceId)}" ${dis}>${esc(t("actionOut"))}</button>
            <button class="dbx-btn btn-xs" data-inst-op="TESTING" data-svc="${esc(ms.serviceId)}" data-inst="${esc(inst.instanceId)}" data-label="${esc(inst.hostName || inst.instanceId)}" ${dis}>${esc(t("actionTest"))}</button>
            <button class="dbx-btn dbx-btn--danger btn-xs" data-inst-op="DEREGISTER" data-svc="${esc(ms.serviceId)}" data-inst="${esc(inst.instanceId)}" data-label="${esc(inst.hostName || inst.instanceId)}" ${dis}>${esc(t("actionDeregister"))}</button>
          </div>
        </div>
      `;
    }).join("");
    return;
  }

  if (state.serviceSubtab === "schemas") {
    const schemaIds = [...new Set([
      ...(ms.schemas || []),
      ...((detail.schemaInfos || []).map((s) => s.schemaId).filter(Boolean)),
    ])];
    if (schemaIds.length === 0) {
      body.innerHTML = `<div class="empty-state-box">${esc(t("noSchemas"))}</div>`;
      return;
    }
    body.innerHTML = `
      <div style="display:flex;gap:6px;margin-bottom:8px;">
        <select id="schema-picker" class="dbx-select" style="flex:1;">
          ${schemaIds.map((id) => `<option value="${esc(id)}">${esc(id)}</option>`).join("")}
        </select>
        <button id="btn-copy-schema" class="dbx-btn btn-compact" type="button">${esc(t("copy"))}</button>
      </div>
      <pre id="schema-content" class="code-block">Loading…</pre>
    `;
    const picker = $("#schema-picker");
    const loadSelectedSchema = async () => {
      const schemaId = picker.value;
      const cacheKey = `${ms.serviceId}:${schemaId}`;
      const pre = $("#schema-content");
      if (state.schemaCache[cacheKey] !== undefined) {
        pre.textContent = state.schemaCache[cacheKey] || "(empty schema)";
        return;
      }
      pre.textContent = "Loading…";
      try {
        const res = await rpc("localcse/getSchema", { serviceId: ms.serviceId, schemaId });
        state.schemaCache[cacheKey] = res?.schema || "";
        pre.textContent = state.schemaCache[cacheKey] || "(empty schema)";
      } catch (err) {
        pre.textContent = `Error: ${err.message}`;
      }
    };
    picker.addEventListener("change", loadSelectedSchema);
    $("#btn-copy-schema").addEventListener("click", () => copyText($("#schema-content").textContent || ""));
    loadSelectedSchema();
    return;
  }

  if (state.serviceSubtab === "deps") {
    const providers = detail.providers || [];
    const consumers = detail.consumers || [];
    const renderList = (arr) => arr.length === 0
      ? `<div class="muted-line">${esc(t("noData"))}</div>`
      : arr.map((s) => `<span class="tag tag-info" style="margin:2px;">${esc(s.appId)}/${esc(s.serviceName)}@${esc(s.version)}</span>`).join("");
    body.innerHTML = `
      <div class="instance-mini-card">
        <div class="muted-line" style="font-weight:600;margin-bottom:6px;">${esc(t("providers"))} (${providers.length})</div>
        <div>${renderList(providers)}</div>
      </div>
      <div class="instance-mini-card">
        <div class="muted-line" style="font-weight:600;margin-bottom:6px;">${esc(t("consumers"))} (${consumers.length})</div>
        <div>${renderList(consumers)}</div>
      </div>
    `;
    return;
  }

  const pretty = JSON.stringify(detail, null, 2);
  body.innerHTML = `
    <div style="display:flex;justify-content:flex-end;margin-bottom:8px;">
      <button id="btn-copy-meta" class="dbx-btn btn-xs" type="button">${esc(t("copy"))}</button>
    </div>
    <pre class="code-block">${esc(pretty)}</pre>
  `;
  $("#btn-copy-meta").addEventListener("click", () => copyText(pretty));
}

// --- Instances Tab ---

function getFilteredInstances() {
  const q = $("#inst-search").value.trim().toLowerCase();
  const svcFilter = $("#inst-service-filter").value;
  const statusFilter = $("#inst-status-filter").value;
  return state.instances.filter((inst) => {
    if (svcFilter && inst.serviceName !== svcFilter) return false;
    if (statusFilter === "__ABNORMAL__") {
      if (String(inst.status).toUpperCase() === "UP") return false;
    } else if (statusFilter && String(inst.status).toUpperCase() !== statusFilter) {
      return false;
    }
    if (q) {
      const hay = `${inst.hostName || ""} ${inst.serviceName || ""} ${inst.appId || ""} ${(inst.endpoints || []).join(" ")}`.toLowerCase();
      const exactId = String(inst.instanceId || "").toLowerCase() === q;
      if (!hay.includes(q) && !exactId) return false;
    }
    return true;
  });
}

function renderInstances() {
  const q = $("#inst-search").value.trim();
  const svcFilter = $("#inst-service-filter").value;
  const statusFilter = $("#inst-status-filter").value;
  $("#btn-inst-clear-filters").classList.toggle("hidden", !(q || svcFilter || statusFilter));

  const list = getFilteredInstances();
  $("#inst-result-count").textContent = t("resultCount")(list.length, state.instances.length);

  const selectedCount = state.selectedInstanceKeys.size;
  $("#inst-bulk-bar").classList.toggle("hidden", selectedCount === 0 || state.readOnly);
  $("#inst-bulk-count").textContent = t("bulkSelected")(selectedCount);

  const checkAll = $("#inst-check-all");
  checkAll.disabled = state.readOnly || list.length === 0;
  checkAll.checked = list.length > 0 && list.every((i) => state.selectedInstanceKeys.has(`${i.serviceId}::${i.instanceId}`));

  const tbody = $("#instances-tbody");
  if (list.length === 0) {
    tbody.innerHTML = `<tr><td colspan="7" class="empty-cell">${esc(t("noData"))}</td></tr>`;
    return;
  }

  tbody.innerHTML = list.map((inst) => {
    const key = `${inst.serviceId}::${inst.instanceId}`;
    const checked = state.selectedInstanceKeys.has(key) ? "checked" : "";
    const isUp = String(inst.status).toUpperCase() === "UP";
    const primaryOp = isUp ? "DOWN" : "UP";
    const primaryLabel = isUp ? t("actionDown") : t("actionUp");
    const dis = state.readOnly ? "disabled" : "";
    return `
      <tr class="${checked ? "selected" : ""}">
        <td class="col-check">
          <input type="checkbox" data-inst-check="${esc(key)}" ${checked} ${dis} />
        </td>
        <td>
          <div class="mono" style="font-weight:600;">${esc(inst.hostName || inst.instanceId)}</div>
          <div class="muted-line mono">${esc(inst.instanceId)}</div>
        </td>
        <td>
          <div><strong>${esc(inst.serviceName)}</strong> <span class="mono muted-line">${esc(inst.version || "")}</span></div>
          <div class="muted-line">${esc(inst.appId || "-")}</div>
        </td>
        <td>${(inst.endpoints || []).map((ep) => `<span class="endpoint-chip" data-copy="${esc(ep)}">${esc(ep)}</span>`).join("") || "-"}</td>
        <td>${statusTag(inst.status)}</td>
        <td class="muted-line mono">${esc(fmtTime(inst.modTimestamp || inst.timestamp))}</td>
        <td class="col-right">
          <div style="display:inline-flex;gap:5px;align-items:center;">
            <button class="dbx-btn btn-xs" data-inst-op="${primaryOp}" data-svc="${esc(inst.serviceId)}" data-inst="${esc(inst.instanceId)}" data-label="${esc(inst.hostName || inst.instanceId)}" ${dis}>${esc(primaryLabel)}</button>
            <button class="dbx-btn btn-xs" data-inst-more="${esc(key)}" type="button" title="${esc(t("more"))}">⋯</button>
          </div>
        </td>
      </tr>
    `;
  }).join("");
}

function executeInstanceStatusChange(serviceId, instanceId, label, status) {
  confirmAction(status, t("confirmStatus")(label, status), async () => {
    await rpc("localcse/updateInstanceStatus", { serviceId, instanceId, status });
    showToast(t("statusUpdatedOk"), "ok");
    await refreshAll();
  });
}

function executeInstanceDeregister(serviceId, instanceId, label) {
  confirmAction(t("actionDeregister"), t("confirmDeregister")(label), async () => {
    await rpc("localcse/deregisterInstance", { serviceId, instanceId });
    showToast(t("deletedOk"), "ok");
    await refreshAll();
  }, true);
}

// --- Configs Tab & Enhanced Code Editor ---

function detectScope(labels = {}) {
  if (labels.service) return "service";
  if (labels.app) return "app";
  return "custom";
}

function renderConfigs() {
  const q = $("#cfg-search").value.trim().toLowerCase();
  const stFilter = $("#cfg-status-filter").value;
  const scopeFilter = $("#cfg-scope-filter").value;
  const svcFilter = $("#cfg-service-filter").value;
  $("#btn-cfg-clear-filters").classList.toggle("hidden", !(q || stFilter || scopeFilter || svcFilter));

  const list = state.configs.filter((cfg) => {
    if (stFilter && String(cfg.status).toLowerCase() !== stFilter) return false;
    if (scopeFilter && detectScope(cfg.labels) !== scopeFilter) return false;
    if (svcFilter && (cfg.labels?.service || "") !== svcFilter) return false;
    if (q) {
      const labelStr = Object.entries(cfg.labels || {}).map(([k, v]) => `${k}=${v}`).join(" ");
      const hay = `${cfg.key} ${labelStr} ${cfg.value || ""}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  $("#cfg-result-count").textContent = t("resultCount")(list.length, state.configs.length);
  const container = $("#config-list");
  if (list.length === 0) {
    container.innerHTML = `<div class="empty-state-box">${esc(t("noData"))}</div>`;
    return;
  }

  container.innerHTML = list.map((cfg) => {
    const sel = cfg.id === state.selectedConfigId ? "selected" : "";
    const enabled = String(cfg.status || "enabled").toLowerCase() === "enabled";
    const labels = renderLabelChips(cfg.labels);
    return `
      <div class="config-item ${sel}" data-kv-id="${esc(cfg.id)}">
        <div class="config-item-head">
          <div class="config-item-key-wrap">
            <span class="status-dot ${enabled ? "dot-ok" : "dot-err"}" title="${esc(enabled ? t("enabled") : t("disabled"))}"></span>
            <span class="config-item-key" title="${esc(cfg.key)}">${esc(cfg.key)}</span>
          </div>
          <span class="tag tag-muted mono">${esc((cfg.value_type || "text").toUpperCase())}</span>
        </div>
        <div class="config-item-meta mono">
          <span>rev #${esc(cfg.update_revision ?? "-")}</span>
          <span>·</span>
          <span>${esc(fmtTime(cfg.update_time))}</span>
        </div>
        ${labels ? `<div class="label-chips">${labels}</div>` : ""}
      </div>
    `;
  }).join("");
}

function normalizeLineEndings(str) {
  return String(str ?? "").replace(/\r\n/g, "\n").replace(/\r/g, "\n");
}

function applySelectedConfigData(kv) {
  state.selectedConfig = kv;
  const normalized = normalizeLineEndings(kv.value ?? "");
  state.configOriginalValue = normalized;
  state.configDirty = false;
  state.configDiffMode = false;

  $("#config-empty-state").classList.add("hidden");
  $("#config-editor-view").classList.remove("hidden");
  $("#cfg-ed-key").textContent = kv.key;
  $("#cfg-ed-type").textContent = (kv.value_type || "text").toUpperCase();

  const isEnabled = String(kv.status || "enabled").toLowerCase() === "enabled";
  $("#cfg-ed-status").className = `tag ${isEnabled ? "tag-ok" : "tag-err"}`;
  $("#cfg-ed-status").innerHTML = `<span class="status-dot ${isEnabled ? "dot-ok" : "dot-err"}"></span>${esc(isEnabled ? t("enabled") : t("disabled"))}`;
  $("#cfg-ed-meta").textContent = `rev #${kv.update_revision ?? "-"} · ${fmtTime(kv.update_time)}`;
  $("#cfg-ed-labels").innerHTML = renderLabelChips(kv.labels);

  const editor = $("#cfg-ed-value");
  editor.value = normalized;
  editor.readOnly = state.readOnly;

  $("#btn-cfg-toggle").textContent = isEnabled ? t("disable") : t("enable");
  $("#btn-cfg-toggle").disabled = state.readOnly;
  $("#btn-cfg-delete").disabled = state.readOnly;
  $("#btn-cfg-clone").disabled = state.readOnly;
  $("#btn-cfg-format").disabled = state.readOnly;

  hideValidationBar();
  setConfigDiffMode(false);
  updateEditorState();
}

async function selectConfig(kvId, fetchFresh = true) {
  if (kvId === state.selectedConfigId && !fetchFresh) return;
  guardDirtyConfig(async () => {
    state.selectedConfigId = kvId;
    renderConfigs();
    try {
      const kv = fetchFresh ? await rpc("localcse/getConfig", { kvId }) : state.configs.find((c) => c.id === kvId);
      if (kv) applySelectedConfigData(kv);
    } catch (err) {
      showToast(err.message || String(err), "err");
    }
  });
}

function clearConfigSelection() {
  state.selectedConfigId = "";
  state.selectedConfig = null;
  state.configOriginalValue = "";
  state.configDirty = false;
  $("#config-empty-state").classList.remove("hidden");
  $("#config-editor-view").classList.add("hidden");
}

function isYamlConfig(cfg) {
  if (!cfg) return false;
  const vt = String(cfg.value_type || "").toLowerCase();
  const key = String(cfg.key || "").toLowerCase();
  return vt === "yaml" || vt === "yml" || key.endsWith(".yaml") || key.endsWith(".yml");
}

function getConfigSyntaxMode(cfg) {
  if (!cfg) return "text";
  if (isYamlConfig(cfg)) return "yaml";
  const vt = String(cfg.value_type || "").toLowerCase();
  if (vt === "json" || String(cfg.key || "").toLowerCase().endsWith(".json")) return "json";
  if (vt === "properties" || vt === "ini" || String(cfg.key || "").toLowerCase().endsWith(".properties")) return "properties";
  return vt || "text";
}

function renderIndentGuides(leading, activeLevel, checkOdd) {
  if (!leading) return { html: "", bad: false, hasTab: false, spaces: 0 };
  if (leading.includes("\t")) {
    let html = "";
    for (const ch of leading) {
      if (ch === "\t") html += `<span class="ig-tab">\t</span>`;
      else html += " ";
    }
    return { html, bad: true, hasTab: true, spaces: leading.length };
  }
  const len = leading.length;
  const pairs = Math.floor(len / 2);
  const rem = len % 2;
  let html = "";
  for (let i = 0; i < pairs; i++) {
    const activeCls = i === activeLevel ? " ig-active" : "";
    html += `<span class="ig${activeCls}">  </span>`;
  }
  if (rem === 1) {
    html += checkOdd ? `<span class="ig-odd"> </span>` : " ";
  }
  return { html, bad: checkOdd && rem === 1, hasTab: false, spaces: len };
}

function splitYamlInlineComment(text) {
  let inSingle = false;
  let inDouble = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch === "'" && !inDouble) {
      inSingle = !inSingle;
    } else if (ch === '"' && !inSingle && text[i - 1] !== "\\") {
      inDouble = !inDouble;
    } else if (ch === "#" && !inSingle && !inDouble) {
      if (i === 0 || text[i - 1] === " " || text[i - 1] === "\t") {
        return [text.slice(0, i), text.slice(i)];
      }
    }
  }
  return [text, ""];
}

function highlightYamlValue(val) {
  const trimmed = val.trim();
  if (!trimmed) return esc(val);
  const lead = val.slice(0, val.indexOf(trimmed));
  const trail = val.slice(val.indexOf(trimmed) + trimmed.length);

  if ((trimmed.startsWith('"') && trimmed.endsWith('"')) || (trimmed.startsWith("'") && trimmed.endsWith("'"))) {
    return `${esc(lead)}<span class="tok-string">${esc(trimmed)}</span>${esc(trail)}`;
  }
  if (/^(true|false|yes|no|on|off|null|~)$/i.test(trimmed)) {
    return `${esc(lead)}<span class="tok-bool">${esc(trimmed)}</span>${esc(trail)}`;
  }
  if (/^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$/.test(trimmed)) {
    return `${esc(lead)}<span class="tok-number">${esc(trimmed)}</span>${esc(trail)}`;
  }
  if (/^[|>][+-]?\d*$/.test(trimmed)) {
    return `${esc(lead)}<span class="tok-punct">${esc(trimmed)}</span>${esc(trail)}`;
  }
  return esc(val);
}

function highlightYamlRest(rest) {
  if (!rest) return "";
  if (rest.startsWith("#")) {
    return `<span class="tok-comment">${esc(rest)}</span>`;
  }
  if (/^(---|\.\.\.)\s*$/.test(rest)) {
    return `<span class="tok-punct">${esc(rest)}</span>`;
  }
  const [codePart, commentPart] = splitYamlInlineComment(rest);
  let rendered = "";
  let body = codePart;

  // List item prefix "- "
  const dashMatch = body.match(/^(-)(\s+)(.*)$/);
  if (dashMatch) {
    rendered += `<span class="tok-dash">${esc(dashMatch[1])}</span>${esc(dashMatch[2])}`;
    body = dashMatch[3];
  } else if (body === "-") {
    rendered += `<span class="tok-dash">-</span>`;
    body = "";
  }

  // Mapping key: value
  const keyMatch = body.match(/^([^:#][^:]*?)(:)(\s|$)(.*)$/);
  if (keyMatch) {
    rendered += `<span class="tok-key">${esc(keyMatch[1])}</span><span class="tok-punct">:</span>${esc(keyMatch[3])}${highlightYamlValue(keyMatch[4])}`;
  } else if (body) {
    rendered += highlightYamlValue(body);
  }

  if (commentPart) {
    rendered += `<span class="tok-comment">${esc(commentPart)}</span>`;
  }
  return rendered;
}

function highlightPropertiesRest(rest) {
  if (!rest) return "";
  if (rest.startsWith("#") || rest.startsWith("!") || rest.startsWith(";")) {
    return `<span class="tok-comment">${esc(rest)}</span>`;
  }
  if (rest.startsWith("[") && rest.endsWith("]")) {
    return `<span class="tok-bool">${esc(rest)}</span>`;
  }
  const m = rest.match(/^([^=:]+?)([=:])(.*)$/);
  if (m) {
    return `<span class="tok-key">${esc(m[1])}</span><span class="tok-punct">${esc(m[2])}</span>${highlightYamlValue(m[3])}`;
  }
  return esc(rest);
}

function highlightJsonRest(rest) {
  if (!rest) return "";
  const m = rest.match(/^("(?:\\.|[^"\\])*")(\s*:\s*)(.*)$/);
  if (m) {
    return `<span class="tok-key">${esc(m[1])}</span><span class="tok-punct">${esc(m[2])}</span>${esc(m[3])}`;
  }
  return esc(rest);
}

function renderCodeHighlightAndGutter() {
  const editor = $("#cfg-ed-value");
  const hl = $("#cfg-highlight-layer");
  const gutter = $("#cfg-line-numbers");
  const val = editor.value;
  const lines = val.split("\n");
  const mode = getConfigSyntaxMode(state.selectedConfig);
  const isYaml = mode === "yaml";
  const showGuides = isYaml || mode === "json";

  // Compute cursor line/col & active indent level
  const pos = editor.selectionStart ?? 0;
  const before = val.slice(0, pos);
  const curLineIdx = before.split("\n").length - 1;
  const curCol = pos - (before.lastIndexOf("\n") + 1) + 1;
  state.activeEditorLine = curLineIdx;

  const curLineText = lines[curLineIdx] ?? "";
  const curLead = (curLineText.match(/^[ \t]*/) || [""])[0];
  const curHasTab = curLead.includes("\t");
  const curSpaces = curLead.length;
  const curLevel = Math.floor(curSpaces / 2);
  const curOdd = isYaml && !curHasTab && curSpaces % 2 === 1 && curLineText.trim().length > 0;
  state.activeIndentLevel = curLevel > 0 ? curLevel - 1 : -1;

  $("#cfg-stat-cursor").textContent = `Ln ${curLineIdx + 1}, Col ${curCol}`;
  const indentBadgeEl = $("#cfg-stat-indent");
  if (showGuides) {
    indentBadgeEl.classList.remove("hidden");
    indentBadgeEl.textContent = t("indentBadge")(curLevel, curSpaces, curOdd, curHasTab);
    indentBadgeEl.style.color = curHasTab ? "var(--err-text)" : curOdd ? "var(--warn-text)" : "";
  } else {
    indentBadgeEl.classList.add("hidden");
  }

  const hlHtml = new Array(lines.length);
  const gutterHtml = new Array(lines.length);

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const leadMatch = line.match(/^[ \t]*/);
    const leading = leadMatch ? leadMatch[0] : "";
    const rest = line.slice(leading.length);
    const isCommentLine =
      (isYaml && rest.startsWith("#")) ||
      (mode === "properties" && (rest.startsWith("#") || rest.startsWith("!") || rest.startsWith(";")));

    let leadHtml = esc(leading);
    let badIndent = false;
    if (showGuides && leading.length > 0) {
      const g = renderIndentGuides(leading, state.activeIndentLevel, isYaml && rest.length > 0);
      leadHtml = g.html;
      badIndent = g.bad;
    }

    let bodyHtml;
    if (isYaml) bodyHtml = highlightYamlRest(rest);
    else if (mode === "properties") bodyHtml = highlightPropertiesRest(rest);
    else if (mode === "json") bodyHtml = highlightJsonRest(rest);
    else bodyHtml = esc(rest);

    const lineClasses = ["hl-line"];
    if (i === curLineIdx) lineClasses.push("hl-active-line");
    if (isCommentLine) lineClasses.push("hl-comment-line");
    else if (badIndent) lineClasses.push("hl-bad-indent");

    // Trailing space/newline keeps empty lines at exact 20px height
    hlHtml[i] = `<span class="${lineClasses.join(" ")}">${leadHtml}${bodyHtml || " "}</span>`;

    const gClasses = ["gutter-line"];
    if (i === curLineIdx) gClasses.push("is-active");
    if (isCommentLine) gClasses.push("is-comment");
    if (badIndent) gClasses.push("is-bad-indent");
    gutterHtml[i] = `<span class="${gClasses.join(" ")}">${i + 1}</span>`;
  }

  hl.innerHTML = hlHtml.join("");
  gutter.innerHTML = gutterHtml.join("");
  syncEditorScroll();
}

function syncEditorScroll() {
  const editor = $("#cfg-ed-value");
  const hl = $("#cfg-highlight-layer");
  const gutter = $("#cfg-line-numbers");
  hl.scrollTop = editor.scrollTop;
  hl.scrollLeft = editor.scrollLeft;
  gutter.scrollTop = editor.scrollTop;
}

function updateEditorState() {
  const val = $("#cfg-ed-value").value;
  state.configDirty = Boolean(state.selectedConfig) && val !== state.configOriginalValue;

  $("#cfg-dirty-dot").classList.toggle("hidden", !state.configDirty);
  $("#btn-cfg-discard").classList.toggle("hidden", !state.configDirty);
  $("#btn-cfg-save").disabled = state.readOnly || !state.configDirty;

  const lines = val.split("\n");
  $("#cfg-stat-lines").textContent = t("linesChars")(lines.length, val.length);
  $("#cfg-stat-chars").textContent = (state.selectedConfig?.value_type || "text").toUpperCase();

  renderCodeHighlightAndGutter();

  if (state.configDiffMode) renderInlineConfigDiff();
}

function setConfigDiffMode(enabled) {
  state.configDiffMode = enabled;
  $("#cfg-editor-body").classList.toggle("hidden", enabled);
  $("#cfg-inline-diff").classList.toggle("hidden", !enabled);
  $("#btn-cfg-preview-diff").textContent = enabled ? t("exitDiff") : t("previewDiff");
  if (enabled) renderInlineConfigDiff();
}

function renderInlineConfigDiff() {
  const container = $("#cfg-inline-diff");
  const curVal = $("#cfg-ed-value").value;
  if (curVal === state.configOriginalValue) {
    container.innerHTML = `<div class="empty-state-box">${esc(t("noUnsavedDiff"))}</div>`;
    return;
  }
  const diff = computeLineDiff(state.configOriginalValue.split("\n"), curVal.split("\n"));
  container.innerHTML = renderDiffLinesHtml(diff, true);
}

function showValidationBar(msg, kind = "ok") {
  const bar = $("#cfg-validation-bar");
  bar.textContent = msg;
  bar.className = `validation-bar ${kind}`;
}

function hideValidationBar() {
  $("#cfg-validation-bar").classList.add("hidden");
}

function formatCurrentConfig() {
  if (!state.selectedConfig || state.readOnly) return;
  const type = String(state.selectedConfig.value_type || "text").toLowerCase();
  const editor = $("#cfg-ed-value");
  const raw = editor.value;

  if (type === "json") {
    try {
      const parsed = JSON.parse(raw);
      editor.value = JSON.stringify(parsed, null, 2) + "\n";
      updateEditorState();
      showValidationBar(t("formatOk"), "ok");
    } catch (err) {
      showValidationBar(`JSON Error: ${err.message}`, "err");
    }
    return;
  }
  if (type === "yaml" || type === "yml") {
    const cleaned = raw.split("\n").map((l) => l.replace(/[ \t]+$/, "")).join("\n");
    editor.value = cleaned;
    updateEditorState();
    let badLines = 0;
    for (const line of cleaned.split("\n")) {
      const lead = (line.match(/^[ \t]*/) || [""])[0];
      const rest = line.slice(lead.length);
      if (lead.includes("\t") || (rest.length > 0 && lead.length % 2 === 1)) badLines++;
    }
    if (/^\t/m.test(cleaned)) {
      showValidationBar(t("yamlTabWarn"), "warn");
    } else if (badLines > 0) {
      showValidationBar(t("yamlIndentWarn")(badLines), "warn");
    } else {
      showValidationBar(t("formatOk"), "ok");
    }
    return;
  }
  editor.value = raw.split("\n").map((l) => l.replace(/[ \t]+$/, "")).join("\n");
  updateEditorState();
  showValidationBar(t("formatOk"), "ok");
}

async function saveCurrentConfig() {
  if (!state.selectedConfig || state.readOnly || !state.configDirty) return;
  const type = String(state.selectedConfig.value_type || "text").toLowerCase();
  const value = $("#cfg-ed-value").value;
  if (type === "json") {
    try {
      JSON.parse(value);
    } catch (err) {
      showValidationBar(`JSON Error: ${err.message}`, "err");
      showToast(`JSON Error: ${err.message}`, "err");
      return;
    }
  }
  $("#btn-cfg-save").disabled = true;
  try {
    const updated = await rpc("localcse/updateConfig", {
      kvId: state.selectedConfig.id,
      value,
    });
    applySelectedConfigData(updated);
    showToast(t("savedOk"), "ok");
    await refreshAll(true);
  } catch (err) {
    showToast(err.message || String(err), "err");
    $("#btn-cfg-save").disabled = false;
  }
}

// --- History Timeline & Smart Diff Tab ---

function populateHistorySelect() {
  const select = $("#hist-config-select");
  const prev = state.historyConfigId || select.value;
  select.innerHTML = `<option value="">-- ${esc(t("tabConfigs"))} --</option>`;
  for (const cfg of state.configs) {
    const labels = Object.entries(cfg.labels || {}).map(([k, v]) => `${k}=${v}`).join(", ");
    const opt = document.createElement("option");
    opt.value = cfg.id;
    opt.textContent = labels ? `${cfg.key} (${labels})` : cfg.key;
    select.appendChild(opt);
  }
  if (prev && state.configs.some((c) => c.id === prev)) {
    select.value = prev;
  }
}

async function loadHistoryFor(kvId) {
  state.historyConfigId = kvId;
  $("#hist-config-select").value = kvId;
  $("#btn-hist-rollback").disabled = true;
  $("#btn-hist-copy").disabled = true;
  $("#hist-diff-stats").innerHTML = "";

  if (!kvId) {
    state.historyItems = [];
    $("#hist-count").textContent = "";
    $("#hist-meta").textContent = "";
    $("#hist-timeline-list").innerHTML = "";
    $("#hist-diff-view").innerHTML = `<div class="empty-state-box">${esc(t("selectHistoryHint"))}</div>`;
    return;
  }

  $("#hist-timeline-list").innerHTML = `<div class="empty-state-box">Loading…</div>`;
  $("#hist-diff-view").innerHTML = `<div class="empty-state-box">Loading…</div>`;

  try {
    const resp = await rpc("localcse/getConfigHistory", { kvId });
    state.historyItems = resp?.data || [];
    $("#hist-count").textContent = `${state.historyItems.length}`;
    if (state.historyItems.length === 0) {
      $("#hist-timeline-list").innerHTML = `<div class="empty-state-box">${esc(t("noData"))}</div>`;
      $("#hist-diff-view").innerHTML = `<div class="empty-state-box">${esc(t("noData"))}</div>`;
      return;
    }
    const defaultItem = state.historyItems[Math.min(1, state.historyItems.length - 1)];
    state.selectedHistoryRev = Number(defaultItem.update_revision);
    renderHistoryTimeline();
    renderHistoryDiff();
  } catch (err) {
    $("#hist-timeline-list").innerHTML = "";
    $("#hist-diff-view").innerHTML = `<div class="empty-state-box">${esc(err.message)}</div>`;
  }
}

function renderHistoryTimeline() {
  const current = state.configs.find((c) => c.id === state.historyConfigId) || state.historyItems[0];
  const container = $("#hist-timeline-list");
  container.innerHTML = state.historyItems.map((item) => {
    const rev = Number(item.update_revision);
    const isCur = current && rev === Number(current.update_revision);
    const sel = rev === Number(state.selectedHistoryRev) ? "selected" : "";
    const enabled = String(item.status || "enabled").toLowerCase() === "enabled";
    return `
      <div class="timeline-item ${sel}" data-hist-rev="${rev}">
        <div class="timeline-head">
          <span class="mono" style="font-weight:650;">rev #${rev}</span>
          <div style="display:flex;gap:4px;align-items:center;">
            ${isCur ? `<span class="tag tag-info">${esc(t("currentBadge"))}</span>` : ""}
            <span class="status-dot ${enabled ? "dot-ok" : "dot-err"}"></span>
          </div>
        </div>
        <div class="muted-line mono">${esc(fmtTime(item.update_time))}</div>
        <div class="muted-line mono">${(item.value || "").split("\n").length} lines · ${(item.value || "").length} chars</div>
      </div>
    `;
  }).join("");
}

function renderHistoryDiff() {
  const current = state.configs.find((c) => c.id === state.historyConfigId) || state.historyItems[0];
  const hist = state.historyItems.find((h) => Number(h.update_revision) === Number(state.selectedHistoryRev));
  if (!current || !hist) return;

  $("#hist-meta").textContent = t("diffSummary")(hist.update_revision, current.update_revision);
  $("#btn-hist-copy").disabled = false;
  $("#btn-hist-rollback").disabled = state.readOnly || Number(hist.update_revision) === Number(current.update_revision);

  const oldText = normalizeLineEndings(hist.value ?? "");
  const newText = normalizeLineEndings(current.value ?? "");

  if (state.historyViewMode === "raw") {
    $("#hist-diff-stats").innerHTML = "";
    const mode = getConfigSyntaxMode(current);
    const isYaml = mode === "yaml";
    const showGuides = isYaml || mode === "json";
    const lines = oldText.split("\n");
    $("#hist-diff-view").innerHTML = lines
      .map((line, idx) => {
        const leading = (line.match(/^[ \t]*/) || [""])[0];
        const rest = line.slice(leading.length);
        const isComment = isYaml && rest.startsWith("#");
        const leadHtml = showGuides && leading ? renderIndentGuides(leading, -1, isYaml && rest.length > 0).html : esc(leading);
        const bodyHtml = isYaml ? highlightYamlRest(rest) : mode === "properties" ? highlightPropertiesRest(rest) : mode === "json" ? highlightJsonRest(rest) : esc(rest);
        return `<div class="diff-line ${isComment ? "hl-comment-line" : ""}"><span class="diff-ln">${idx + 1}</span><span>${leadHtml}${bodyHtml || " "}</span></div>`;
      })
      .join("");
    return;
  }

  if (oldText === newText) {
    $("#hist-diff-stats").innerHTML = `<span class="muted-line">+0 / -0</span>`;
    $("#hist-diff-view").innerHTML = `<div class="empty-state-box">${esc(t("noDiff"))}</div>`;
    return;
  }

  const diff = computeLineDiff(oldText.split("\n"), newText.split("\n"));
  let adds = 0;
  let dels = 0;
  for (const d of diff) {
    if (d.type === "+") adds++;
    else if (d.type === "-") dels++;
  }
  $("#hist-diff-stats").innerHTML = `<span class="stat-add">+${adds}</span><span class="stat-del">-${dels}</span>`;
  $("#hist-diff-view").innerHTML = renderDiffLinesHtml(diff, state.historyViewMode === "diff");
}

function renderDiffLinesHtml(diff, collapseContext) {
  let oldLn = 0;
  let newLn = 0;
  const enriched = diff.map((item) => {
    if (item.type === "-") oldLn++;
    else if (item.type === "+") newLn++;
    else {
      oldLn++;
      newLn++;
    }
    return { ...item, oldLn, newLn };
  });

  if (!collapseContext) {
    return enriched.map((l) => formatDiffRow(l)).join("");
  }

  const radius = 3;
  const keep = new Array(enriched.length).fill(false);
  for (let i = 0; i < enriched.length; i++) {
    if (enriched[i].type !== " ") {
      for (let k = Math.max(0, i - radius); k <= Math.min(enriched.length - 1, i + radius); k++) {
        keep[k] = true;
      }
    }
  }
  const html = [];
  let skipping = false;
  for (let i = 0; i < enriched.length; i++) {
    if (keep[i]) {
      skipping = false;
      html.push(formatDiffRow(enriched[i]));
    } else if (!skipping) {
      skipping = true;
      html.push(`<div class="diff-sep">···</div>`);
    }
  }
  return html.join("");
}

function formatDiffRow(line) {
  const cls = line.type === "+" ? "diff-add" : line.type === "-" ? "diff-del" : "diff-ctx";
  const ln = line.type === "+" ? line.newLn : line.oldLn;
  const trimmed = String(line.text || "").trimStart();
  const commentCls = trimmed.startsWith("#") ? " diff-comment" : "";
  return `<div class="diff-line ${cls}${commentCls}"><span class="diff-ln">${ln}</span><span class="diff-sign">${esc(line.type)}</span><span>${esc(line.text)}</span></div>`;
}

function computeLineDiff(a, b) {
  const maxCells = 250000;
  if (a.length * b.length > maxCells) {
    return [
      ...a.map((text) => ({ type: "-", text })),
      ...b.map((text) => ({ type: "+", text })),
    ];
  }
  const m = a.length;
  const n = b.length;
  const dp = Array.from({ length: m + 1 }, () => new Uint32Array(n + 1));
  for (let i = m - 1; i >= 0; i--) {
    for (let j = n - 1; j >= 0; j--) {
      dp[i][j] = a[i] === b[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }
  const out = [];
  let i = 0;
  let j = 0;
  while (i < m && j < n) {
    if (a[i] === b[j]) {
      out.push({ type: " ", text: a[i] });
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      out.push({ type: "-", text: a[i++] });
    } else {
      out.push({ type: "+", text: b[j++] });
    }
  }
  while (i < m) out.push({ type: "-", text: a[i++] });
  while (j < n) out.push({ type: "+", text: b[j++] });
  return out;
}

// --- Create / Clone Modals ---

function openNewServiceModal() {
  openModal({
    title: t("newService"),
    bodyHtml: `
      <div class="form-grid-2">
        <div class="form-field">
          <label>App ID *</label>
          <input id="f-svc-app" class="dbx-input" value="default" />
        </div>
        <div class="form-field">
          <label>Service Name *</label>
          <input id="f-svc-name" class="dbx-input" placeholder="order-service" />
        </div>
      </div>
      <div class="form-grid-2">
        <div class="form-field">
          <label>Version *</label>
          <input id="f-svc-ver" class="dbx-input" value="1.0.0" />
        </div>
        <div class="form-field">
          <label>Environment</label>
          <select id="f-svc-env" class="dbx-select">
            <option value="">&lt;empty&gt;</option>
            <option value="development">development</option>
            <option value="testing">testing</option>
            <option value="acceptance">acceptance</option>
            <option value="production">production</option>
          </select>
        </div>
      </div>
      <div class="form-grid-2">
        <div class="form-field">
          <label>Framework Name</label>
          <input id="f-svc-fw" class="dbx-input" placeholder="springCloud / Java-Chassis" />
        </div>
        <div class="form-field">
          <label>Framework Version</label>
          <input id="f-svc-fwver" class="dbx-input" placeholder="2023.0.0" />
        </div>
      </div>
      <div class="form-field">
        <label>Description</label>
        <input id="f-svc-desc" class="dbx-input" placeholder="Optional description" />
      </div>
    `,
    buttons: [
      { label: t("cancel"), variant: "ghost" },
      {
        label: t("confirm"),
        variant: "primary",
        onClick: async () => {
          const appId = $("#f-svc-app").value.trim();
          const serviceName = $("#f-svc-name").value.trim();
          const version = $("#f-svc-ver").value.trim();
          if (!appId || !serviceName || !version) {
            showToast("App ID, Service Name and Version are required", "err");
            return true;
          }
          await rpc("localcse/createService", {
            appId,
            serviceName,
            version,
            environment: $("#f-svc-env").value,
            frameworkName: $("#f-svc-fw").value.trim(),
            frameworkVersion: $("#f-svc-fwver").value.trim(),
            description: $("#f-svc-desc").value.trim(),
          });
          showToast(t("createdOk"), "ok");
          await refreshAll();
        },
      },
    ],
  });
}

function openNewConfigModal(seed = null) {
  const knownApps = [...new Set(state.services.map((s) => s.microService?.appId).filter(Boolean))];
  const knownServices = [...new Set(state.services.map((s) => s.microService?.serviceName).filter(Boolean))];
  const seedLabels = seed?.labels || {};
  const seedScope = seed ? detectScope(seedLabels) : "service";
  const extraPairs = Object.entries(seedLabels)
    .filter(([k]) => !["app", "service", "environment"].includes(k))
    .map(([k, v]) => `${k}=${v}`)
    .join(", ");

  openModal({
    title: seed ? `${t("clone")}: ${seed.key}` : t("newConfig"),
    bodyHtml: `
      <div class="form-grid-2">
        <div class="form-field">
          <label>Key *</label>
          <input id="f-cfg-key" class="dbx-input" value="${esc(seed ? `${seed.key}_copy` : "")}" placeholder="app.yaml" />
        </div>
        <div class="form-field">
          <label>Format</label>
          <select id="f-cfg-type" class="dbx-select">
            <option value="yaml">YAML</option>
            <option value="properties">Properties</option>
            <option value="json">JSON</option>
            <option value="text">TEXT</option>
            <option value="ini">INI</option>
            <option value="xml">XML</option>
          </select>
        </div>
      </div>
      <div class="form-grid-2">
        <div class="form-field">
          <label>Scope</label>
          <select id="f-cfg-scope" class="dbx-select">
            <option value="service">${esc(t("scopeService"))}</option>
            <option value="app">${esc(t("scopeApp"))}</option>
            <option value="custom">${esc(t("scopeCustom"))}</option>
          </select>
        </div>
        <div class="form-field">
          <label>Status</label>
          <select id="f-cfg-status" class="dbx-select">
            <option value="enabled">${esc(t("enabled"))}</option>
            <option value="disabled">${esc(t("disabled"))}</option>
          </select>
        </div>
      </div>
      <div class="form-grid-2">
        <div class="form-field" id="f-cfg-app-wrap">
          <label>app</label>
          <input id="f-cfg-app" class="dbx-input" list="dl-apps" value="${esc(seedLabels.app ?? knownApps[0] ?? "")}" />
          <datalist id="dl-apps">${knownApps.map((a) => `<option value="${esc(a)}"></option>`).join("")}</datalist>
        </div>
        <div class="form-field" id="f-cfg-svc-wrap">
          <label>service</label>
          <input id="f-cfg-service" class="dbx-input" list="dl-svcs" value="${esc(seedLabels.service ?? "")}" placeholder="service-name" />
          <datalist id="dl-svcs">${knownServices.map((s) => `<option value="${esc(s)}"></option>`).join("")}</datalist>
        </div>
        <div class="form-field" id="f-cfg-env-wrap">
          <label>environment</label>
          <select id="f-cfg-env" class="dbx-select">
            <option value="">&lt;empty&gt;</option>
            <option value="development">development</option>
            <option value="testing">testing</option>
            <option value="acceptance">acceptance</option>
            <option value="production">production</option>
          </select>
        </div>
        <div class="form-field">
          <label>Extra labels (k=v, comma-separated)</label>
          <input id="f-cfg-extra" class="dbx-input" value="${esc(extraPairs)}" placeholder="region=cn-north-4" />
        </div>
      </div>
      <div class="form-field">
        <label>Value *</label>
        <textarea id="f-cfg-value" class="dbx-textarea mono" rows="9" placeholder="server:\n  port: 8080"></textarea>
      </div>
    `,
    buttons: [
      { label: t("cancel"), variant: "ghost" },
      {
        label: t("confirm"),
        variant: "primary",
        onClick: async () => {
          const key = $("#f-cfg-key").value.trim();
          const value = $("#f-cfg-value").value;
          if (!key) {
            showToast("Config key is required", "err");
            return true;
          }
          const scope = $("#f-cfg-scope").value;
          const labels = {};
          if (scope !== "custom") {
            const app = $("#f-cfg-app").value.trim();
            const env = $("#f-cfg-env").value.trim();
            if (app) labels.app = app;
            if (env) labels.environment = env;
            if (scope === "service") {
              const svc = $("#f-cfg-service").value.trim();
              if (svc) labels.service = svc;
            }
          }
          const extra = $("#f-cfg-extra").value.trim();
          if (extra) {
            for (const pair of extra.split(",")) {
              const idx = pair.indexOf("=");
              if (idx > 0) {
                const k = pair.slice(0, idx).trim();
                const v = pair.slice(idx + 1).trim();
                if (k && v) labels[k] = v;
              }
            }
          }
          const created = await rpc("localcse/createConfig", {
            key,
            value,
            valueType: $("#f-cfg-type").value,
            status: $("#f-cfg-status").value,
            labels,
          });
          showToast(t("createdOk"), "ok");
          if (created?.id) state.selectedConfigId = created.id;
          state.configDirty = false;
          await refreshAll();
        },
      },
    ],
  });

  $("#f-cfg-type").value = String(seed?.value_type || "yaml").toLowerCase();
  $("#f-cfg-scope").value = seedScope;
  $("#f-cfg-status").value = String(seed?.status || "enabled").toLowerCase();
  $("#f-cfg-env").value = seedLabels.environment || "";
  $("#f-cfg-value").value = seed ? $("#cfg-ed-value").value : "";

  const syncScopeVisibility = () => {
    const scope = $("#f-cfg-scope").value;
    $("#f-cfg-svc-wrap").classList.toggle("hidden", scope !== "service");
    $("#f-cfg-app-wrap").classList.toggle("hidden", scope === "custom");
    $("#f-cfg-env-wrap").classList.toggle("hidden", scope === "custom");
  };
  $("#f-cfg-scope").addEventListener("change", syncScopeVisibility);
  syncScopeVisibility();
}

// --- Navigation & Global Events ---

function switchTab(tab) {
  closeActionMenu();
  state.activeTab = tab;
  document.querySelectorAll(".tab-btn").forEach((b) => b.classList.toggle("active", b.dataset.tab === tab));
  document.querySelectorAll(".panel").forEach((p) => p.classList.toggle("active", p.id === `panel-${tab}`));
  if (window.dbxPlugin?.capabilities?.storage) {
    window.dbxPlugin.storage.set("lastTab", tab).catch(() => {});
  }
}

function bindEvents() {
  $("#btn-refresh").addEventListener("click", () => refreshAll(false));
  $("#btn-error-retry").addEventListener("click", () => refreshAll(false));
  $("#btn-error-dismiss").addEventListener("click", hideErrorBanner);
  $("#auto-refresh-select").addEventListener("change", (e) => setAutoRefresh(e.target.value));

  // Clickable header metrics
  $("#metric-apps").addEventListener("click", () => switchTab("services"));
  $("#metric-unhealthy").addEventListener("click", () => {
    $("#inst-search").value = "";
    $("#inst-service-filter").value = "";
    $("#inst-status-filter").value = "__ABNORMAL__";
    renderInstances();
    switchTab("instances");
  });
  $("#metric-disabled-cfg").addEventListener("click", () => {
    $("#cfg-search").value = "";
    $("#cfg-scope-filter").value = "";
    $("#cfg-service-filter").value = "";
    $("#cfg-status-filter").value = "disabled";
    renderConfigs();
    switchTab("configs");
  });

  // Modals & floating menu dismissal
  $("#modal-close").addEventListener("click", closeModal);
  $("#modal-backdrop").addEventListener("click", (e) => {
    if (e.target === $("#modal-backdrop")) closeModal();
  });
  document.addEventListener("click", (e) => {
    if (!e.target.closest("#action-menu") && !e.target.closest("[data-inst-more]")) {
      closeActionMenu();
    }
    const copyChip = e.target.closest("[data-copy]");
    if (copyChip) {
      e.stopPropagation();
      copyText(copyChip.dataset.copy);
    }
  });

  // Global keyboard shortcuts: Ctrl/Cmd+S to save config, Esc to close overlays
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      if (state.activeTab === "configs" && state.selectedConfig && !state.readOnly) {
        e.preventDefault();
        saveCurrentConfig();
      }
      return;
    }
    if (e.key === "Escape") {
      if (!$("#modal-backdrop").classList.contains("hidden")) {
        closeModal();
      } else if (!$("#action-menu").classList.contains("hidden")) {
        closeActionMenu();
      } else if (state.activeTab === "services" && state.selectedServiceId) {
        closeServiceDetail();
      }
    }
  });

  // Tabs & subtabs
  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.tab));
  });
  document.querySelectorAll(".subtab-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.serviceSubtab = btn.dataset.subtab;
      document.querySelectorAll(".subtab-btn").forEach((b) => b.classList.toggle("active", b === btn));
      renderServiceDetailTab();
    });
  });

  // Service detail actions & cross-tab jumps
  $("#btn-close-svc-detail").addEventListener("click", closeServiceDetail);
  $("#btn-svc-jump-configs").addEventListener("click", () => {
    const svcName = state.selectedServiceDetail?.microService?.serviceName;
    if (!svcName) return;
    $("#cfg-search").value = "";
    $("#cfg-status-filter").value = "";
    $("#cfg-scope-filter").value = "";
    $("#cfg-service-filter").value = svcName;
    renderConfigs();
    switchTab("configs");
  });
  $("#btn-svc-jump-instances").addEventListener("click", () => {
    const svcName = state.selectedServiceDetail?.microService?.serviceName;
    if (!svcName) return;
    $("#inst-search").value = "";
    $("#inst-status-filter").value = "";
    $("#inst-service-filter").value = svcName;
    renderInstances();
    switchTab("instances");
  });

  $("#btn-new-service").addEventListener("click", openNewServiceModal);
  $("#btn-new-config").addEventListener("click", () => openNewConfigModal(null));

  // Filters & reset buttons
  $("#svc-search").addEventListener("input", renderServices);
  $("#svc-app-filter").addEventListener("change", renderServices);
  $("#svc-env-filter").addEventListener("change", renderServices);
  $("#btn-svc-clear-filters").addEventListener("click", () => {
    $("#svc-search").value = "";
    $("#svc-app-filter").value = "";
    $("#svc-env-filter").value = "";
    renderServices();
  });

  $("#inst-search").addEventListener("input", renderInstances);
  $("#inst-service-filter").addEventListener("change", renderInstances);
  $("#inst-status-filter").addEventListener("change", renderInstances);
  $("#btn-inst-clear-filters").addEventListener("click", () => {
    $("#inst-search").value = "";
    $("#inst-service-filter").value = "";
    $("#inst-status-filter").value = "";
    renderInstances();
  });

  $("#cfg-search").addEventListener("input", renderConfigs);
  $("#cfg-status-filter").addEventListener("change", renderConfigs);
  $("#cfg-scope-filter").addEventListener("change", renderConfigs);
  $("#cfg-service-filter").addEventListener("change", renderConfigs);
  $("#btn-cfg-clear-filters").addEventListener("click", () => {
    $("#cfg-search").value = "";
    $("#cfg-status-filter").value = "";
    $("#cfg-scope-filter").value = "";
    $("#cfg-service-filter").value = "";
    renderConfigs();
  });

  // Services table: full-row click + delete button
  $("#services-tbody").addEventListener("click", (e) => {
    const delBtn = e.target.closest("[data-svc-delete]");
    if (delBtn) {
      e.stopPropagation();
      const id = delBtn.dataset.svcDelete;
      const name = delBtn.dataset.svcName;
      confirmAction(t("delete"), t("confirmDeleteService")(name), async () => {
        await rpc("localcse/deleteService", { serviceId: id, force: true });
        showToast(t("deletedOk"), "ok");
        if (state.selectedServiceId === id) closeServiceDetail();
        await refreshAll();
      }, true);
      return;
    }
    const row = e.target.closest("tr[data-service-id]");
    if (row) loadServiceDetail(row.dataset.serviceId);
  });

  // Instances table: checkboxes, primary op, floating more menu, and bulk actions
  $("#inst-check-all").addEventListener("change", (e) => {
    const filtered = getFilteredInstances();
    if (e.target.checked) {
      for (const inst of filtered) state.selectedInstanceKeys.add(`${inst.serviceId}::${inst.instanceId}`);
    } else {
      for (const inst of filtered) state.selectedInstanceKeys.delete(`${inst.serviceId}::${inst.instanceId}`);
    }
    renderInstances();
  });

  $("#btn-inst-bulk-clear").addEventListener("click", () => {
    state.selectedInstanceKeys.clear();
    renderInstances();
  });

  $("#inst-bulk-bar").addEventListener("click", (e) => {
    const btn = e.target.closest("[data-bulk-op]");
    if (!btn) return;
    const status = btn.dataset.bulkOp;
    const targets = [...state.selectedInstanceKeys].map((k) => {
      const [serviceId, instanceId] = k.split("::");
      return { serviceId, instanceId };
    });
    confirmAction(status, t("confirmBulkStatus")(targets.length, status), async () => {
      let ok = 0;
      for (const item of targets) {
        try {
          await rpc("localcse/updateInstanceStatus", { ...item, status });
          ok++;
        } catch {
          // continue remaining instances
        }
      }
      state.selectedInstanceKeys.clear();
      showToast(t("bulkDone")(ok, targets.length), ok === targets.length ? "ok" : "warn");
      await refreshAll();
    });
  });

  const handleInstOpEvent = (e) => {
    const chk = e.target.closest("[data-inst-check]");
    if (chk) {
      const key = chk.dataset.instCheck;
      if (chk.checked) state.selectedInstanceKeys.add(key);
      else state.selectedInstanceKeys.delete(key);
      renderInstances();
      return;
    }
    const moreBtn = e.target.closest("[data-inst-more]");
    if (moreBtn) {
      e.stopPropagation();
      const key = moreBtn.dataset.instMore;
      const inst = state.instances.find((i) => `${i.serviceId}::${i.instanceId}` === key);
      if (!inst) return;
      const label = inst.hostName || inst.instanceId;
      const dis = state.readOnly;
      openActionMenu(moreBtn, [
        { label: `${t("actionUp")} (UP)`, disabled: dis || inst.status === "UP", onClick: () => executeInstanceStatusChange(inst.serviceId, inst.instanceId, label, "UP") },
        { label: `${t("actionDown")} (DOWN)`, disabled: dis || inst.status === "DOWN", onClick: () => executeInstanceStatusChange(inst.serviceId, inst.instanceId, label, "DOWN") },
        { label: `${t("actionOut")} (OUTOFSERVICE)`, disabled: dis || inst.status === "OUTOFSERVICE", onClick: () => executeInstanceStatusChange(inst.serviceId, inst.instanceId, label, "OUTOFSERVICE") },
        { label: `${t("actionTest")} (TESTING)`, disabled: dis || inst.status === "TESTING", onClick: () => executeInstanceStatusChange(inst.serviceId, inst.instanceId, label, "TESTING") },
        { separator: true },
        {
          label: t("jumpService"),
          onClick: () => {
            switchTab("services");
            loadServiceDetail(inst.serviceId);
          },
        },
        {
          label: t("copyEndpoint"),
          disabled: !(inst.endpoints && inst.endpoints.length > 0),
          onClick: () => copyText((inst.endpoints || []).join("\n")),
        },
        { separator: true },
        { label: t("actionDeregister"), danger: true, disabled: dis, onClick: () => executeInstanceDeregister(inst.serviceId, inst.instanceId, label) },
      ]);
      return;
    }
    const opBtn = e.target.closest("[data-inst-op]");
    if (!opBtn) return;
    const op = opBtn.dataset.instOp;
    const serviceId = opBtn.dataset.svc;
    const instanceId = opBtn.dataset.inst;
    const label = opBtn.dataset.label;
    if (op === "DEREGISTER") executeInstanceDeregister(serviceId, instanceId, label);
    else executeInstanceStatusChange(serviceId, instanceId, label, op);
  };
  $("#instances-tbody").addEventListener("click", handleInstOpEvent);
  $("#svc-detail-body").addEventListener("click", handleInstOpEvent);

  // Config list & editor actions
  $("#config-list").addEventListener("click", (e) => {
    const item = e.target.closest(".config-item");
    if (!item) return;
    selectConfig(item.dataset.kvId, true);
  });

  const editor = $("#cfg-ed-value");
  editor.addEventListener("input", () => {
    hideValidationBar();
    updateEditorState();
  });
  editor.addEventListener("scroll", syncEditorScroll);
  editor.addEventListener("click", renderCodeHighlightAndGutter);
  editor.addEventListener("keyup", (e) => {
    if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End", "PageUp", "PageDown"].includes(e.key)) {
      renderCodeHighlightAndGutter();
    }
  });
  editor.addEventListener("keydown", (e) => {
    if (e.key === "Tab" && !state.readOnly) {
      e.preventDefault();
      const start = editor.selectionStart;
      const end = editor.selectionEnd;
      if (e.shiftKey) {
        const lineStart = editor.value.lastIndexOf("\n", start - 1) + 1;
        if (editor.value.slice(lineStart, lineStart + 2) === "  ") {
          editor.value = editor.value.slice(0, lineStart) + editor.value.slice(lineStart + 2);
          editor.selectionStart = Math.max(lineStart, start - 2);
          editor.selectionEnd = Math.max(lineStart, end - 2);
        }
      } else {
        editor.value = editor.value.slice(0, start) + "  " + editor.value.slice(end);
        editor.selectionStart = editor.selectionEnd = start + 2;
      }
      updateEditorState();
    }
  });

  $("#btn-cfg-copy").addEventListener("click", () => copyText($("#cfg-ed-value").value));
  $("#btn-cfg-format").addEventListener("click", formatCurrentConfig);
  $("#btn-cfg-preview-diff").addEventListener("click", () => setConfigDiffMode(!state.configDiffMode));
  $("#btn-cfg-clone").addEventListener("click", () => {
    if (state.selectedConfig) openNewConfigModal(state.selectedConfig);
  });
  $("#btn-cfg-save").addEventListener("click", saveCurrentConfig);
  $("#btn-cfg-discard").addEventListener("click", () => {
    if (!state.selectedConfig) return;
    $("#cfg-ed-value").value = state.configOriginalValue;
    hideValidationBar();
    setConfigDiffMode(false);
    updateEditorState();
  });
  $("#btn-cfg-toggle").addEventListener("click", async () => {
    if (!state.selectedConfig) return;
    const isEnabled = String(state.selectedConfig.status || "enabled").toLowerCase() === "enabled";
    const nextStatus = isEnabled ? "disabled" : "enabled";
    try {
      const updated = await rpc("localcse/updateConfig", { kvId: state.selectedConfig.id, status: nextStatus });
      state.selectedConfig = { ...state.selectedConfig, status: updated.status || nextStatus };
      showToast(t("savedOk"), "ok");
      await refreshAll(true);
    } catch (err) {
      showToast(err.message || String(err), "err");
    }
  });
  $("#btn-cfg-delete").addEventListener("click", () => {
    if (!state.selectedConfig) return;
    const { id, key } = state.selectedConfig;
    confirmAction(t("delete"), t("confirmDeleteConfig")(key), async () => {
      await rpc("localcse/deleteConfig", { kvId: id });
      showToast(t("deletedOk"), "ok");
      clearConfigSelection();
      await refreshAll();
    }, true);
  });
  $("#btn-cfg-history").addEventListener("click", () => {
    if (!state.selectedConfig) return;
    switchTab("history");
    loadHistoryFor(state.selectedConfig.id);
  });

  // History tab events
  $("#hist-config-select").addEventListener("change", (e) => loadHistoryFor(e.target.value));
  $("#hist-timeline-list").addEventListener("click", (e) => {
    const item = e.target.closest(".timeline-item");
    if (!item) return;
    state.selectedHistoryRev = Number(item.dataset.histRev);
    renderHistoryTimeline();
    renderHistoryDiff();
  });
  const setHistMode = (mode) => {
    state.historyViewMode = mode;
    $("#btn-hist-mode-diff").classList.toggle("active", mode === "diff");
    $("#btn-hist-mode-full").classList.toggle("active", mode === "full");
    $("#btn-hist-mode-raw").classList.toggle("active", mode === "raw");
    renderHistoryDiff();
  };
  $("#btn-hist-mode-diff").addEventListener("click", () => setHistMode("diff"));
  $("#btn-hist-mode-full").addEventListener("click", () => setHistMode("full"));
  $("#btn-hist-mode-raw").addEventListener("click", () => setHistMode("raw"));
  $("#btn-hist-copy").addEventListener("click", () => {
    const hist = state.historyItems.find((h) => Number(h.update_revision) === Number(state.selectedHistoryRev));
    if (hist) copyText(hist.value ?? "");
  });
  $("#btn-hist-rollback").addEventListener("click", () => {
    if (!state.historyConfigId || !state.selectedHistoryRev) return;
    const cfg = state.configs.find((c) => c.id === state.historyConfigId);
    confirmAction(t("rollback"), t("confirmRollback")(cfg?.key || state.historyConfigId, state.selectedHistoryRev), async () => {
      await rpc("localcse/rollbackConfig", { kvId: state.historyConfigId, revision: state.selectedHistoryRev });
      showToast(t("rollbackOk"), "ok");
      state.configDirty = false;
      await refreshAll();
      await loadHistoryFor(state.historyConfigId);
    });
  });
}

async function init() {
  bindEvents();
  await window.dbxPlugin.ready;
  applyLocale();

  if (window.dbxPlugin.capabilities?.storage) {
    try {
      const [savedTab, savedAuto] = await Promise.all([
        window.dbxPlugin.storage.get("lastTab"),
        window.dbxPlugin.storage.get("autoRefreshSecs"),
      ]);
      if (typeof savedTab === "string" && ["services", "instances", "configs", "history"].includes(savedTab)) {
        switchTab(savedTab);
      }
      if ([0, 5, 15, 30].includes(Number(savedAuto))) {
        $("#auto-refresh-select").value = String(savedAuto);
        setAutoRefresh(Number(savedAuto));
      }
    } catch {
      // ignore storage read failure
    }
  }

  const handleContext = async (ctx) => {
    const nextConnId = ctx?.connectionId || ctx?.id || "";
    if (nextConnId && nextConnId !== state.connectionId) {
      state.contextGeneration += 1;
      const gen = state.contextGeneration;
      state.connectionId = nextConnId;
      state.loading = false;
      await reopenSession(nextConnId);
      if (state.connectionId !== nextConnId || state.contextGeneration !== gen) return;
      refreshAll(false);
    }
  };
  handleContext(window.dbxPlugin.context);
  if (typeof window.dbxPlugin.onContext === "function") {
    window.dbxPlugin.onContext(handleContext);
  }
}

init().catch((err) => {
  showErrorBanner(err?.message || String(err));
});
