package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"

	dbxpluginsdk "github.com/t8y2/dbx/plugins/sdk/go/dbx-plugin-sdk"
)

type mockLocalCSE struct {
	mu             sync.Mutex
	instanceStatus string
	configValue    string
	configStatus   string
	deletedService string
	deletedConfig  string
	deregistered   string
}

func newMockLocalCSEServer(t *testing.T) (*httptest.Server, *mockLocalCSE) {
	t.Helper()
	state := &mockLocalCSE{
		instanceStatus: "UP",
		configValue:    "server:\n  port: 8080\n",
		configStatus:   "enabled",
	}

	mux := http.NewServeMux()
	mux.HandleFunc("/api/v4/default/govern/microservices", func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("x-domain-name") != "default" {
			http.Error(w, "missing x-domain-name", http.StatusBadRequest)
			return
		}
		state.mu.Lock()
		instStatus := state.instanceStatus
		state.mu.Unlock()

		if r.URL.Query().Get("options") == "statistics" {
			w.Header().Set("Server", "SERVICECENTER/0.0.1")
			_ = json.NewEncoder(w).Encode(map[string]any{
				"statistics": map[string]any{
					"services":  map[string]any{"count": 1, "onlineCount": 1},
					"instances": map[string]any{"count": 1, "countByDomain": 1},
					"apps":      map[string]any{"count": 1},
				},
			})
			return
		}
		_ = json.NewEncoder(w).Encode(map[string]any{
			"allServicesDetail": []map[string]any{
				{
					"microService": map[string]any{
						"serviceId":    "svc-001",
						"appId":        "demo-app",
						"serviceName":  "xt-ops",
						"version":      "1.0.0",
						"environment":  "development",
						"status":       "UP",
						"schemas":      []string{"ops-api"},
						"timestamp":    "1700000000",
						"modTimestamp": "1700000100",
						"framework":    map[string]any{"name": "springCloud", "version": "2023.0"},
					},
					"instances": []map[string]any{
						{
							"instanceId":   "inst-001",
							"serviceId":    "svc-001",
							"hostName":     "node-01",
							"endpoints":    []string{"rest://10.0.0.1:8080"},
							"status":       instStatus,
							"timestamp":    "1700000000",
							"modTimestamp": "1700000100",
						},
					},
				},
			},
		})
	})

	mux.HandleFunc("/api/v4/default/govern/microservices/svc-001", func(w http.ResponseWriter, r *http.Request) {
		state.mu.Lock()
		instStatus := state.instanceStatus
		state.mu.Unlock()
		_ = json.NewEncoder(w).Encode(map[string]any{
			"service": map[string]any{
				"microService": map[string]any{
					"serviceId":   "svc-001",
					"appId":       "demo-app",
					"serviceName": "xt-ops",
					"version":     "1.0.0",
					"environment": "development",
					"status":      "UP",
					"schemas":     []string{"ops-api"},
				},
				"instances": []map[string]any{
					{
						"instanceId": "inst-001",
						"serviceId":  "svc-001",
						"hostName":   "node-01",
						"endpoints":  []string{"rest://10.0.0.1:8080"},
						"status":     instStatus,
					},
				},
			},
		})
	})

	mux.HandleFunc("/api/v4/default/registry/microservices", func(w http.ResponseWriter, r *http.Request) {
		if r.Method == http.MethodPost {
			_ = json.NewEncoder(w).Encode(map[string]any{"serviceId": "svc-new-002"})
			return
		}
		http.NotFound(w, r)
	})

	mux.HandleFunc("/api/v4/default/registry/microservices/svc-001", func(w http.ResponseWriter, r *http.Request) {
		if r.Method == http.MethodDelete {
			state.mu.Lock()
			state.deletedService = "svc-001"
			state.mu.Unlock()
			w.WriteHeader(http.StatusOK)
			return
		}
		http.NotFound(w, r)
	})

	mux.HandleFunc("/api/v4/default/registry/microservices/svc-001/schemas/ops-api", func(w http.ResponseWriter, r *http.Request) {
		_ = json.NewEncoder(w).Encode(map[string]any{
			"schema":  "openapi: 3.0.0\ninfo:\n  title: xt-ops\n",
			"summary": "abc123",
		})
	})

	mux.HandleFunc("/api/v4/default/registry/microservices/svc-001/instances/inst-001/status", func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPut {
			http.Error(w, "method not allowed", http.StatusMethodNotAllowed)
			return
		}
		state.mu.Lock()
		state.instanceStatus = r.URL.Query().Get("value")
		state.mu.Unlock()
		w.WriteHeader(http.StatusOK)
	})

	mux.HandleFunc("/api/v4/default/registry/microservices/svc-001/instances/inst-001", func(w http.ResponseWriter, r *http.Request) {
		if r.Method == http.MethodDelete {
			state.mu.Lock()
			state.deregistered = "inst-001"
			state.mu.Unlock()
			w.WriteHeader(http.StatusOK)
			return
		}
		http.NotFound(w, r)
	})

	mux.HandleFunc("/api/v1/default/kie/kv", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("x-kie-revision", "12")
		state.mu.Lock()
		val := state.configValue
		st := state.configStatus
		state.mu.Unlock()

		if r.Method == http.MethodPost {
			var body map[string]any
			_ = json.NewDecoder(r.Body).Decode(&body)
			_ = json.NewEncoder(w).Encode(map[string]any{
				"id":              "kv-new",
				"key":             body["key"],
				"value":           body["value"],
				"value_type":      body["value_type"],
				"status":          body["status"],
				"labels":          body["labels"],
				"create_revision": 13,
				"update_revision": 13,
				"create_time":     1700000200,
				"update_time":     1700000200,
			})
			return
		}
		_ = json.NewEncoder(w).Encode(map[string]any{
			"total": 1,
			"data": []map[string]any{
				{
					"id":              "kv-001",
					"key":             "com_xt_ops",
					"value":           val,
					"value_type":      "yaml",
					"status":          st,
					"labels":          map[string]string{"app": "demo-app", "service": "xt-ops", "environment": "development"},
					"create_revision": 1,
					"update_revision": 12,
					"create_time":     "1700000000",
					"update_time":     1700000100,
				},
			},
		})
	})

	mux.HandleFunc("/api/v1/default/kie/kv/kv-001", func(w http.ResponseWriter, r *http.Request) {
		state.mu.Lock()
		defer state.mu.Unlock()
		switch r.Method {
		case http.MethodGet:
			_ = json.NewEncoder(w).Encode(map[string]any{
				"id":              "kv-001",
				"key":             "com_xt_ops",
				"value":           state.configValue,
				"value_type":      "yaml",
				"status":          state.configStatus,
				"labels":          map[string]string{"app": "demo-app", "service": "xt-ops", "environment": "development"},
				"create_revision": 1,
				"update_revision": 12,
				"create_time":     1700000000,
				"update_time":     1700000100,
			})
		case http.MethodPut:
			var body map[string]any
			_ = json.NewDecoder(r.Body).Decode(&body)
			if v, ok := body["value"].(string); ok {
				state.configValue = v
			}
			if s, ok := body["status"].(string); ok {
				state.configStatus = s
			}
			_ = json.NewEncoder(w).Encode(map[string]any{
				"id":              "kv-001",
				"key":             "com_xt_ops",
				"value":           state.configValue,
				"value_type":      "yaml",
				"status":          state.configStatus,
				"update_revision": 13,
			})
		case http.MethodDelete:
			state.deletedConfig = "kv-001"
			w.WriteHeader(http.StatusNoContent)
		}
	})

	mux.HandleFunc("/api/v1/default/kie/revision/kv-001", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("x-kie-revision", "12")
		_ = json.NewEncoder(w).Encode(map[string]any{
			"total": 2,
			"data": []map[string]any{
				{
					"id":              "kv-001",
					"key":             "com_xt_ops",
					"value":           "server:\n  port: 8080\n",
					"value_type":      "yaml",
					"status":          "enabled",
					"update_revision": 12,
					"update_time":     1700000100,
				},
				{
					"id":              "kv-001",
					"key":             "com_xt_ops",
					"value":           "server:\n  port: 7070\n",
					"value_type":      "yaml",
					"status":          "enabled",
					"update_revision": 5,
					"update_time":     1699990000,
				},
			},
		})
	})

	return httptest.NewServer(mux), state
}

func makeLifecycleForServer(t *testing.T, serverURL string, readOnly bool) map[string]any {
	t.Helper()
	parsed, err := url.Parse(serverURL)
	if err != nil {
		t.Fatalf("parse server url: %v", err)
	}
	port, err := strconv.Atoi(parsed.Port())
	if err != nil {
		t.Fatalf("parse port: %v", err)
	}
	return map[string]any{
		"provider": map[string]any{
			"id":           "io.github.forthedreamhy.localcse.connection",
			"databaseType": "localcse",
		},
		"connection": map[string]any{
			"id":        "conn-1",
			"name":      "Mock LocalCSE",
			"host":      parsed.Hostname(),
			"port":      port,
			"read_only": readOnly,
			"external_config": map[string]any{
				"scheme":       "http",
				"api_prefix":   "/api",
				"project":      "default",
				"domain":       "default",
				"auth_type":    "none",
				"timeout_secs": 5,
			},
			"connection_secrets": map[string]any{},
		},
		"runtime": map[string]any{
			"host": parsed.Hostname(),
			"port": port,
		},
	}
}

func mustMarshal(t *testing.T, v any) json.RawMessage {
	t.Helper()
	b, err := json.Marshal(v)
	if err != nil {
		t.Fatalf("marshal: %v", err)
	}
	return b
}

func TestManifestMCPToolsParity(t *testing.T) {
	manifestPath := filepath.Join("..", "manifest.json")
	raw, err := os.ReadFile(manifestPath)
	if err != nil {
		t.Fatalf("read manifest.json: %v", err)
	}
	var manifest struct {
		ID            string `json:"id"`
		Version       string `json:"version"`
		Contributions []struct {
			Type          string `json:"type"`
			ExternalTools bool   `json:"external_tools"`
			Tools         map[string]struct {
				Toolset string `json:"toolset"`
				Access  string `json:"access"`
			} `json:"tools"`
		} `json:"contributions"`
	}
	if err := json.Unmarshal(raw, &manifest); err != nil {
		t.Fatalf("unmarshal manifest: %v", err)
	}
	if manifest.ID != pluginID || manifest.Version != pluginVersion {
		t.Fatalf("manifest identity mismatch: %s@%s vs %s@%s", manifest.ID, manifest.Version, pluginID, pluginVersion)
	}

	var manifestTools map[string]struct {
		Toolset string `json:"toolset"`
		Access  string `json:"access"`
	}
	for _, c := range manifest.Contributions {
		if c.Type == "mcp" {
			if !c.ExternalTools {
				t.Fatalf("expected external_tools=true in manifest mcp contribution")
			}
			manifestTools = c.Tools
		}
	}
	if len(manifestTools) == 0 {
		t.Fatalf("manifest missing mcp.tools declarations")
	}

	p := newLocalCSEPlugin()
	res := p.handleMCPTools()
	tools, ok := res["tools"].([]mcpToolDefinition)
	if !ok {
		t.Fatalf("unexpected tools type")
	}
	if len(tools) != len(manifestTools) {
		t.Fatalf("tool count mismatch: handler=%d manifest=%d", len(tools), len(manifestTools))
	}
	for _, tool := range tools {
		decl, exists := manifestTools[tool.Name]
		if !exists {
			t.Errorf("mcp/tools lists %q without manifest mcp.tools declaration", tool.Name)
			continue
		}
		props, _ := tool.InputSchema["properties"].(map[string]any)
		if _, hasConn := props["connectionId"]; !hasConn {
			t.Errorf("tool %q missing connectionId property for host binding", tool.Name)
		}
		ro, _ := tool.Annotations["readOnlyHint"].(bool)
		if decl.Access == "read" && !ro {
			t.Errorf("read tool %q must set readOnlyHint=true", tool.Name)
		}
		if decl.Access != "read" && ro {
			t.Errorf("non-read tool %q must not set readOnlyHint=true", tool.Name)
		}
	}
}

func TestSidecarProtocolAndMCPFlow(t *testing.T) {
	srv, mockState := newMockLocalCSEServer(t)
	defer srv.Close()

	p := newLocalCSEPlugin()
	lifecycle := makeLifecycleForServer(t, srv.URL, false)

	// 1. JSON-RPC handshake over stdio-jsonl using dbx-plugin-sdk Server
	initReq := `{"jsonrpc":"2.0","id":1,"method":"plugin/initialize","params":{"host":{"protocolVersions":[1]}}}` + "\n"
	var out bytes.Buffer
	var errBuf bytes.Buffer
	sdkServer := dbxpluginsdk.NewServer(dbxpluginsdk.Metadata{
		ID:           pluginID,
		Version:      pluginVersion,
		Capabilities: []string{"connections"},
	}, p).WithIO(strings.NewReader(initReq), &out, &errBuf)
	if err := sdkServer.Serve(); err != nil {
		t.Fatalf("sdk serve error: %v", err)
	}
	if !strings.Contains(out.String(), `"protocolVersion":1`) || !strings.Contains(out.String(), pluginID) {
		t.Fatalf("unexpected initialize response: %s", out.String())
	}

	// 2. connection/test
	res, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "connection/test", mustMarshal(t, lifecycle), nil)
	if pErr != nil {
		t.Fatalf("connection/test error: %v", pErr)
	}
	resMap := res.(map[string]any)
	if resMap["success"] != true {
		t.Fatalf("connection/test failed: %+v", resMap)
	}

	// 3. Cold-start MCP call (no connection/connect beforehand, only lifecycle!)
	mcpRes, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "mcp/call", mustMarshal(t, map[string]any{
		"tool":      "list_services",
		"arguments": map[string]any{"include_instances": true},
		"lifecycle": lifecycle,
	}), nil)
	if pErr != nil {
		t.Fatalf("mcp/call list_services error: %v", pErr)
	}
	callOut := mcpRes.(map[string]any)
	if callOut["isError"] != false {
		t.Fatalf("list_services returned error: %+v", callOut)
	}

	// 4. Cold-start MCP get_config by key + rollback_config
	mcpRes, pErr = p.Handle(dbxpluginsdk.RequestContext{}, "mcp/call", mustMarshal(t, map[string]any{
		"tool":      "get_config",
		"arguments": map[string]any{"key": "com_xt_ops"},
		"lifecycle": lifecycle,
	}), nil)
	if pErr != nil || mcpRes.(map[string]any)["isError"] != false {
		t.Fatalf("get_config by key failed: %+v %v", mcpRes, pErr)
	}

	mcpRes, pErr = p.Handle(dbxpluginsdk.RequestContext{}, "mcp/call", mustMarshal(t, map[string]any{
		"tool":      "rollback_config",
		"arguments": map[string]any{"kv_id": "kv-001", "revision": 5},
		"lifecycle": lifecycle,
	}), nil)
	if pErr != nil || mcpRes.(map[string]any)["isError"] != false {
		t.Fatalf("rollback_config failed: %+v %v", mcpRes, pErr)
	}
	if !strings.Contains(mockState.configValue, "7070") {
		t.Fatalf("expected rolled back config value to contain 7070, got %q", mockState.configValue)
	}

	// 5. Read-only connection blocks write MCP tool
	roLifecycle := makeLifecycleForServer(t, srv.URL, true)
	mcpRes, pErr = p.Handle(dbxpluginsdk.RequestContext{}, "mcp/call", mustMarshal(t, map[string]any{
		"tool":      "update_instance_status",
		"arguments": map[string]any{"service_id": "svc-001", "instance_id": "inst-001", "status": "DOWN"},
		"lifecycle": roLifecycle,
	}), nil)
	if pErr != nil {
		t.Fatalf("unexpected rpc error: %v", pErr)
	}
	if mcpRes.(map[string]any)["isError"] != true {
		t.Fatalf("expected read-only connection to reject write MCP call")
	}

	// 6. Workbench lifecycle: connect -> update instance -> schema -> disconnect
	if _, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "connection/connect", mustMarshal(t, lifecycle), nil); pErr != nil {
		t.Fatalf("connection/connect failed: %v", pErr)
	}
	if _, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "localcse/updateInstanceStatus", mustMarshal(t, map[string]any{
		"connectionId": "conn-1",
		"serviceId":    "svc-001",
		"instanceId":   "inst-001",
		"status":       "OUTOFSERVICE",
	}), nil); pErr != nil {
		t.Fatalf("updateInstanceStatus failed: %v", pErr)
	}
	if mockState.instanceStatus != "OUTOFSERVICE" {
		t.Fatalf("expected OUTOFSERVICE, got %s", mockState.instanceStatus)
	}
	schemaRes, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "localcse/getSchema", mustMarshal(t, map[string]any{
		"connectionId": "conn-1",
		"serviceId":    "svc-001",
		"schemaId":     "ops-api",
	}), nil)
	if pErr != nil {
		t.Fatalf("getSchema failed: %v", pErr)
	}
	if !strings.Contains(schemaRes.(*SchemaInfo).Schema, "openapi: 3.0.0") {
		t.Fatalf("unexpected schema: %+v", schemaRes)
	}
	if _, pErr := p.Handle(dbxpluginsdk.RequestContext{}, "connection/disconnect", mustMarshal(t, lifecycle), nil); pErr != nil {
		t.Fatalf("disconnect failed: %v", pErr)
	}
}
