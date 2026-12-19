package main

import (
	"context"
	"encoding/json"
	"fmt"
	"strings"
	"sync"

	dbxpluginsdk "github.com/t8y2/dbx/plugins/sdk/go/dbx-plugin-sdk"
)

const (
	pluginID      = "io.github.forthedreamhy.localcse"
	pluginVersion = "0.1.0"
)

type localCSEPlugin struct {
	mutex   sync.RWMutex
	clients map[string]*LocalCSEClient
}

func newLocalCSEPlugin() *localCSEPlugin {
	return &localCSEPlugin{
		clients: make(map[string]*LocalCSEClient),
	}
}

func (p *localCSEPlugin) Handle(
	_ dbxpluginsdk.RequestContext,
	method string,
	params json.RawMessage,
	_ *dbxpluginsdk.Emitter,
) (any, *dbxpluginsdk.PluginError) {
	ctx := context.Background()

	switch method {
	case "connection/test":
		return p.handleConnectionTest(ctx, params)
	case "connection/connect":
		return p.handleConnectionConnect(ctx, params)
	case "connection/disconnect":
		return p.handleConnectionDisconnect(params)
	case "mcp/tools":
		return p.handleMCPTools(), nil
	case "mcp/call":
		return p.handleMCPCall(ctx, params)

	// Workbench RPC methods
	case "localcse/getOverview":
		return p.handleGetOverview(ctx, params)
	case "localcse/listServices":
		return p.handleListServices(ctx, params)
	case "localcse/getService":
		return p.handleGetService(ctx, params)
	case "localcse/getSchema":
		return p.handleGetSchema(ctx, params)
	case "localcse/createService":
		return p.handleCreateService(ctx, params)
	case "localcse/deleteService":
		return p.handleDeleteService(ctx, params)
	case "localcse/listInstances":
		return p.handleListInstances(ctx, params)
	case "localcse/updateInstanceStatus":
		return p.handleUpdateInstanceStatus(ctx, params)
	case "localcse/deregisterInstance":
		return p.handleDeregisterInstance(ctx, params)
	case "localcse/listConfigs":
		return p.handleListConfigs(ctx, params)
	case "localcse/getConfig":
		return p.handleGetConfig(ctx, params)
	case "localcse/createConfig":
		return p.handleCreateConfig(ctx, params)
	case "localcse/updateConfig":
		return p.handleUpdateConfig(ctx, params)
	case "localcse/deleteConfig":
		return p.handleDeleteConfig(ctx, params)
	case "localcse/getConfigHistory":
		return p.handleGetConfigHistory(ctx, params)
	case "localcse/rollbackConfig":
		return p.handleRollbackConfig(ctx, params)
	default:
		return nil, dbxpluginsdk.MethodNotFound(method)
	}
}

func (p *localCSEPlugin) handleConnectionTest(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	settings, err := parseLifecycle(params)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32602, err.Error())
	}
	client := NewLocalCSEClient(settings)
	overview, err := client.GetOverview(ctx)
	if err != nil {
		return map[string]any{
			"success": false,
			"message": err.Error(),
		}, nil
	}
	msg := fmt.Sprintf(
		"Connected to LocalCSE (%s): %d apps, %d services (%d online), %d instances",
		settings.DisplayEndpoint(),
		overview.Statistics.Apps.Count,
		overview.Statistics.Services.Count,
		overview.Statistics.Services.OnlineCount,
		overview.Statistics.Instances.Count,
	)
	if overview.KieAvailable {
		msg += fmt.Sprintf(", %d configs", overview.ConfigTotal)
	} else if overview.KieError != "" {
		msg += fmt.Sprintf(" (Kie warning: %s)", overview.KieError)
	}
	return map[string]any{
		"success":  true,
		"message":  msg,
		"overview": overview,
	}, nil
}

func (p *localCSEPlugin) handleConnectionConnect(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	settings, err := parseLifecycle(params)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32602, err.Error())
	}
	if settings.ID == "" {
		return nil, dbxpluginsdk.NewError(-32602, "Missing connection id")
	}
	client := NewLocalCSEClient(settings)
	if _, _, err := client.GetStatistics(ctx); err != nil {
		return nil, dbxpluginsdk.NewError(-32000, fmt.Sprintf("Failed to connect to LocalCSE (%s): %v", settings.DisplayEndpoint(), err))
	}
	p.mutex.Lock()
	p.clients[settings.ID] = client
	p.mutex.Unlock()
	return map[string]any{
		"success": true,
		"summary": settings.Summary(),
	}, nil
}

func (p *localCSEPlugin) handleConnectionDisconnect(params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var payload struct {
		Connection struct {
			ID string `json:"id"`
		} `json:"connection"`
		ConnectionID string `json:"connectionId"`
	}
	if err := json.Unmarshal(params, &payload); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid disconnect parameters")
	}
	id := strings.TrimSpace(payload.Connection.ID)
	if id == "" {
		id = strings.TrimSpace(payload.ConnectionID)
	}
	if id != "" {
		p.mutex.Lock()
		delete(p.clients, id)
		p.mutex.Unlock()
	}
	return map[string]any{"success": true}, nil
}

func (p *localCSEPlugin) getClient(connectionID string) (*LocalCSEClient, *dbxpluginsdk.PluginError) {
	id := strings.TrimSpace(connectionID)
	if id == "" {
		return nil, dbxpluginsdk.NewError(-32602, "Missing connectionId")
	}
	p.mutex.RLock()
	client, ok := p.clients[id]
	p.mutex.RUnlock()
	if !ok {
		return nil, dbxpluginsdk.NewError(-32002, "Connection is not active")
	}
	return client, nil
}

func ensureWritable(client *LocalCSEClient) *dbxpluginsdk.PluginError {
	if client.Settings().ReadOnly {
		return dbxpluginsdk.NewError(-32003, "Connection is read-only; write operations are disabled")
	}
	return nil
}

// --- Workbench RPC handlers ---

func (p *localCSEPlugin) handleGetOverview(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	overview, err := client.GetOverview(ctx)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return overview, nil
}

func (p *localCSEPlugin) handleListServices(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		AppID        string `json:"appId"`
		ServiceName  string `json:"serviceName"`
		Environment  string `json:"environment"`
		Version      string `json:"version"`
		Search       string `json:"search"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	services, err := client.ListServices(ctx, ServiceFilter{
		AppID:       req.AppID,
		ServiceName: req.ServiceName,
		Environment: req.Environment,
		Version:     req.Version,
		Search:      req.Search,
	}, "all")
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{
		"total":    len(services),
		"services": services,
	}, nil
}

func (p *localCSEPlugin) handleGetService(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	detail, err := client.GetServiceDetail(ctx, req.ServiceID)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return detail, nil
}

func (p *localCSEPlugin) handleGetSchema(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
		SchemaID     string `json:"schemaId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	info, err := client.GetServiceSchema(ctx, req.ServiceID, req.SchemaID)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return info, nil
}

func (p *localCSEPlugin) handleCreateService(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		CreateServiceRequest
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	serviceID, err := client.CreateService(ctx, req.CreateServiceRequest)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{
		"success":   true,
		"serviceId": serviceID,
	}, nil
}

func (p *localCSEPlugin) handleDeleteService(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
		Force        *bool  `json:"force"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	force := true
	if req.Force != nil {
		force = *req.Force
	}
	if err := client.DeleteService(ctx, req.ServiceID, force); err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{"success": true}, nil
}

func (p *localCSEPlugin) handleListInstances(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
		AppID        string `json:"appId"`
		ServiceName  string `json:"serviceName"`
		Status       string `json:"status"`
		Search       string `json:"search"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	instances, err := client.ListInstances(ctx, InstanceFilter{
		ServiceID:   req.ServiceID,
		AppID:       req.AppID,
		ServiceName: req.ServiceName,
		Status:      req.Status,
		Search:      req.Search,
	})
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{
		"total":     len(instances),
		"instances": instances,
	}, nil
}

func (p *localCSEPlugin) handleUpdateInstanceStatus(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
		InstanceID   string `json:"instanceId"`
		Status       string `json:"status"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	if err := client.UpdateInstanceStatus(ctx, req.ServiceID, req.InstanceID, req.Status); err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{
		"success":    true,
		"serviceId":  req.ServiceID,
		"instanceId": req.InstanceID,
		"status":     strings.ToUpper(strings.TrimSpace(req.Status)),
	}, nil
}

func (p *localCSEPlugin) handleDeregisterInstance(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		ServiceID    string `json:"serviceId"`
		InstanceID   string `json:"instanceId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	if err := client.DeregisterInstance(ctx, req.ServiceID, req.InstanceID); err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{"success": true}, nil
}

func (p *localCSEPlugin) handleListConfigs(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		Key          string `json:"key"`
		Status       string `json:"status"`
		App          string `json:"app"`
		Service      string `json:"service"`
		Environment  string `json:"environment"`
		Label        string `json:"label"`
		Search       string `json:"search"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	list, err := client.ListConfigs(ctx, ConfigFilter{
		Key:         req.Key,
		Status:      req.Status,
		App:         req.App,
		Service:     req.Service,
		Environment: req.Environment,
		Label:       req.Label,
		Search:      req.Search,
	})
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return list, nil
}

func (p *localCSEPlugin) handleGetConfig(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		KvID         string `json:"kvId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	kv, err := client.GetConfig(ctx, req.KvID)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return kv, nil
}

func (p *localCSEPlugin) handleCreateConfig(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string            `json:"connectionId"`
		Key          string            `json:"key"`
		Value        string            `json:"value"`
		ValueType    string            `json:"valueType"`
		ValueTypeRaw string            `json:"value_type"`
		Status       string            `json:"status"`
		Labels       map[string]string `json:"labels"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	vt := req.ValueType
	if vt == "" {
		vt = req.ValueTypeRaw
	}
	kv, err := client.CreateConfig(ctx, CreateConfigRequest{
		Key:       req.Key,
		Value:     req.Value,
		ValueType: vt,
		Status:    req.Status,
		Labels:    req.Labels,
	})
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return kv, nil
}

func (p *localCSEPlugin) handleUpdateConfig(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string  `json:"connectionId"`
		KvID         string  `json:"kvId"`
		Value        *string `json:"value"`
		Status       *string `json:"status"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	kv, err := client.UpdateConfig(ctx, req.KvID, UpdateConfigRequest{
		Value:  req.Value,
		Status: req.Status,
	})
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return kv, nil
}

func (p *localCSEPlugin) handleDeleteConfig(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		KvID         string `json:"kvId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	if err := client.DeleteConfig(ctx, req.KvID); err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return map[string]any{"success": true}, nil
}

func (p *localCSEPlugin) handleGetConfigHistory(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		KvID         string `json:"kvId"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	history, err := client.GetConfigHistory(ctx, req.KvID)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return history, nil
}

func (p *localCSEPlugin) handleRollbackConfig(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var req struct {
		ConnectionID string `json:"connectionId"`
		KvID         string `json:"kvId"`
		Revision     int64  `json:"revision"`
	}
	if err := json.Unmarshal(params, &req); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid parameters")
	}
	client, pErr := p.getClient(req.ConnectionID)
	if pErr != nil {
		return nil, pErr
	}
	if pErr := ensureWritable(client); pErr != nil {
		return nil, pErr
	}
	kv, err := client.RollbackConfig(ctx, req.KvID, req.Revision)
	if err != nil {
		return nil, dbxpluginsdk.NewError(-32000, err.Error())
	}
	return kv, nil
}
