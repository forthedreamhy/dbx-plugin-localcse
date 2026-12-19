package main

import (
	"context"
	"encoding/json"
	"fmt"
	"strings"

	dbxpluginsdk "github.com/t8y2/dbx/plugins/sdk/go/dbx-plugin-sdk"
)

type mcpToolDefinition struct {
	Name        string         `json:"name"`
	Description string         `json:"description"`
	InputSchema map[string]any `json:"inputSchema"`
	Annotations map[string]any `json:"annotations"`
}

func connProp() map[string]any {
	return map[string]any{
		"type":        "string",
		"description": "DBX connection ID (automatically bound by the host).",
	}
}

func schemaObj(props map[string]any, required []string) map[string]any {
	merged := map[string]any{
		"connectionId": connProp(),
	}
	for k, v := range props {
		merged[k] = v
	}
	schema := map[string]any{
		"type":       "object",
		"properties": merged,
	}
	if len(required) > 0 {
		schema["required"] = required
	}
	return schema
}

func readAnnotations() map[string]any {
	return map[string]any{
		"readOnlyHint":    true,
		"destructiveHint": false,
	}
}

func writeAnnotations() map[string]any {
	return map[string]any{
		"readOnlyHint":    false,
		"destructiveHint": false,
	}
}

func destructiveAnnotations() map[string]any {
	return map[string]any{
		"readOnlyHint":    false,
		"destructiveHint": true,
	}
}

func (p *localCSEPlugin) handleMCPTools() map[string]any {
	tools := []mcpToolDefinition{
		{
			Name:        "get_overview",
			Description: "Get Huawei LocalCSE cluster statistics including apps count, microservices count (total/online), instances count, and Kie configurations total.",
			InputSchema: schemaObj(map[string]any{}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "list_services",
			Description: "List microservices registered in LocalCSE ServiceCenter with optional filters by app_id, service_name, environment, version, or free-text search.",
			InputSchema: schemaObj(map[string]any{
				"app_id":            map[string]any{"type": "string", "description": "Optional exact application ID filter."},
				"service_name":      map[string]any{"type": "string", "description": "Optional microservice name substring filter."},
				"environment":       map[string]any{"type": "string", "description": "Optional environment filter (e.g. development, testing, production, acceptance)."},
				"version":           map[string]any{"type": "string", "description": "Optional version filter."},
				"search":            map[string]any{"type": "string", "description": "Optional free-text search across service name, app, version, and ID."},
				"include_instances": map[string]any{"type": "boolean", "description": "Include full instance arrays for each service (default: false; summary counts are always included)."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "get_service",
			Description: "Get detailed information for a LocalCSE microservice, including instances, schema IDs, providers, consumers, and metadata. Identify by service_id or service_name.",
			InputSchema: schemaObj(map[string]any{
				"service_id":   map[string]any{"type": "string", "description": "Exact microservice ID."},
				"service_name": map[string]any{"type": "string", "description": "Microservice name (used when service_id is omitted)."},
				"app_id":       map[string]any{"type": "string", "description": "Optional app_id to disambiguate service_name."},
				"version":      map[string]any{"type": "string", "description": "Optional version to disambiguate service_name."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "get_schema",
			Description: "Fetch a microservice's OpenAPI / Swagger schema contract content by service_id and schema_id.",
			InputSchema: schemaObj(map[string]any{
				"service_id": map[string]any{"type": "string", "description": "Microservice ID."},
				"schema_id":  map[string]any{"type": "string", "description": "Schema ID listed on the microservice."},
			}, []string{"service_id", "schema_id"}),
			Annotations: readAnnotations(),
		},
		{
			Name:        "list_instances",
			Description: "List microservice instances in LocalCSE with endpoints, hostnames, health check config, and status (UP/DOWN/OUTOFSERVICE/STARTING/TESTING).",
			InputSchema: schemaObj(map[string]any{
				"service_id":   map[string]any{"type": "string", "description": "Optional exact microservice ID."},
				"app_id":       map[string]any{"type": "string", "description": "Optional app ID filter."},
				"service_name": map[string]any{"type": "string", "description": "Optional microservice name filter."},
				"status":       map[string]any{"type": "string", "description": "Optional instance status filter.", "enum": []string{"UP", "DOWN", "OUTOFSERVICE", "STARTING", "TESTING"}},
				"search":       map[string]any{"type": "string", "description": "Optional free-text search over hostName, endpoints, instanceId, or serviceName."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "create_service",
			Description: "Register a new microservice entry in LocalCSE ServiceCenter.",
			InputSchema: schemaObj(map[string]any{
				"app_id":            map[string]any{"type": "string", "description": "Application ID."},
				"service_name":      map[string]any{"type": "string", "description": "Microservice name."},
				"version":           map[string]any{"type": "string", "description": "Microservice semantic version (e.g. 1.0.0)."},
				"environment":       map[string]any{"type": "string", "description": "Optional environment (e.g. development, testing, production, acceptance)."},
				"description":       map[string]any{"type": "string", "description": "Optional description."},
				"framework_name":    map[string]any{"type": "string", "description": "Optional framework name (e.g. springCloud, Java-Chassis, Go-Chassis)."},
				"framework_version": map[string]any{"type": "string", "description": "Optional framework version."},
			}, []string{"app_id", "service_name", "version"}),
			Annotations: writeAnnotations(),
		},
		{
			Name:        "update_instance_status",
			Description: "Update the status of a microservice instance in LocalCSE (UP = online, DOWN = offline, OUTOFSERVICE = isolated, TESTING = probing, STARTING).",
			InputSchema: schemaObj(map[string]any{
				"service_id":  map[string]any{"type": "string", "description": "Microservice ID owning the instance."},
				"instance_id": map[string]any{"type": "string", "description": "Instance ID to update."},
				"status":      map[string]any{"type": "string", "description": "Target instance status.", "enum": []string{"UP", "DOWN", "OUTOFSERVICE", "STARTING", "TESTING"}},
			}, []string{"service_id", "instance_id", "status"}),
			Annotations: writeAnnotations(),
		},
		{
			Name:        "delete_service",
			Description: "Delete a microservice from LocalCSE ServiceCenter. Set force=true to remove it even if instances or dependencies exist.",
			InputSchema: schemaObj(map[string]any{
				"service_id": map[string]any{"type": "string", "description": "Microservice ID to delete."},
				"force":      map[string]any{"type": "boolean", "description": "Force delete even with active instances (default: true)."},
			}, []string{"service_id"}),
			Annotations: destructiveAnnotations(),
		},
		{
			Name:        "deregister_instance",
			Description: "Deregister and remove a microservice instance from LocalCSE ServiceCenter.",
			InputSchema: schemaObj(map[string]any{
				"service_id":  map[string]any{"type": "string", "description": "Microservice ID owning the instance."},
				"instance_id": map[string]any{"type": "string", "description": "Instance ID to deregister."},
			}, []string{"service_id", "instance_id"}),
			Annotations: destructiveAnnotations(),
		},
		{
			Name:        "list_configs",
			Description: "List Kie configuration items in LocalCSE with optional filters by key, status, app, service, environment, label (k=v), or free-text search.",
			InputSchema: schemaObj(map[string]any{
				"key":           map[string]any{"type": "string", "description": "Optional key substring filter."},
				"status":        map[string]any{"type": "string", "description": "Optional status filter.", "enum": []string{"enabled", "disabled"}},
				"app":           map[string]any{"type": "string", "description": "Optional labels.app exact filter."},
				"service":       map[string]any{"type": "string", "description": "Optional labels.service exact filter."},
				"environment":   map[string]any{"type": "string", "description": "Optional labels.environment exact filter."},
				"label":         map[string]any{"type": "string", "description": "Optional label filter (key=value or substring)."},
				"search":        map[string]any{"type": "string", "description": "Optional free-text search over key, labels, and content."},
				"include_value": map[string]any{"type": "boolean", "description": "Include full config value text in list output (default: false to save tokens; use get_config for full content)."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "get_config",
			Description: "Get a single LocalCSE Kie configuration item with its full content, labels, format, status, and revision metadata. Identify by kv_id or key (+ optional app/service/environment).",
			InputSchema: schemaObj(map[string]any{
				"kv_id":       map[string]any{"type": "string", "description": "Kie KV UUID."},
				"key":         map[string]any{"type": "string", "description": "Exact config key (used when kv_id is omitted)."},
				"app":         map[string]any{"type": "string", "description": "Optional labels.app to disambiguate key."},
				"service":     map[string]any{"type": "string", "description": "Optional labels.service to disambiguate key."},
				"environment": map[string]any{"type": "string", "description": "Optional labels.environment to disambiguate key."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "config_history",
			Description: "List historical revisions of a LocalCSE Kie configuration item by kv_id (or exact key).",
			InputSchema: schemaObj(map[string]any{
				"kv_id":          map[string]any{"type": "string", "description": "Kie KV UUID."},
				"key":            map[string]any{"type": "string", "description": "Exact config key (used when kv_id is omitted)."},
				"app":            map[string]any{"type": "string", "description": "Optional labels.app to disambiguate key."},
				"service":        map[string]any{"type": "string", "description": "Optional labels.service to disambiguate key."},
				"environment":    map[string]any{"type": "string", "description": "Optional labels.environment to disambiguate key."},
				"include_values": map[string]any{"type": "boolean", "description": "Include full content of each historical revision (default: true)."},
			}, nil),
			Annotations: readAnnotations(),
		},
		{
			Name:        "create_config",
			Description: "Create a new Kie configuration item in LocalCSE with key, content, format (yaml/json/properties/text/ini/xml), status, and scope labels.",
			InputSchema: schemaObj(map[string]any{
				"key":         map[string]any{"type": "string", "description": "Configuration item key (1-128 chars)."},
				"value":       map[string]any{"type": "string", "description": "Configuration content."},
				"value_type":  map[string]any{"type": "string", "description": "Configuration format.", "enum": []string{"yaml", "json", "properties", "text", "ini", "xml"}},
				"status":      map[string]any{"type": "string", "description": "Initial status (default: enabled).", "enum": []string{"enabled", "disabled"}},
				"app":         map[string]any{"type": "string", "description": "Convenience scope label: labels.app."},
				"service":     map[string]any{"type": "string", "description": "Convenience scope label: labels.service."},
				"environment": map[string]any{"type": "string", "description": "Convenience scope label: labels.environment."},
				"labels":      map[string]any{"type": "object", "description": "Optional custom key-value labels map (merged with app/service/environment)."},
			}, []string{"key", "value"}),
			Annotations: writeAnnotations(),
		},
		{
			Name:        "update_config",
			Description: "Update an existing LocalCSE Kie configuration item's content (value) and/or status (enabled/disabled). Identify by kv_id or exact key.",
			InputSchema: schemaObj(map[string]any{
				"kv_id":       map[string]any{"type": "string", "description": "Kie KV UUID."},
				"key":         map[string]any{"type": "string", "description": "Exact config key (used when kv_id is omitted)."},
				"app":         map[string]any{"type": "string", "description": "Optional labels.app to disambiguate key."},
				"service":     map[string]any{"type": "string", "description": "Optional labels.service to disambiguate key."},
				"environment": map[string]any{"type": "string", "description": "Optional labels.environment to disambiguate key."},
				"value":       map[string]any{"type": "string", "description": "New configuration content (optional if only toggling status)."},
				"status":      map[string]any{"type": "string", "description": "New status (optional if only updating value).", "enum": []string{"enabled", "disabled"}},
			}, nil),
			Annotations: writeAnnotations(),
		},
		{
			Name:        "rollback_config",
			Description: "Rollback a LocalCSE Kie configuration item to a specific historical update_revision number.",
			InputSchema: schemaObj(map[string]any{
				"kv_id":    map[string]any{"type": "string", "description": "Kie KV UUID."},
				"revision": map[string]any{"type": "integer", "description": "Target historical update_revision number from config_history.", "minimum": 1},
			}, []string{"kv_id", "revision"}),
			Annotations: writeAnnotations(),
		},
		{
			Name:        "delete_config",
			Description: "Permanently delete a LocalCSE Kie configuration item by kv_id.",
			InputSchema: schemaObj(map[string]any{
				"kv_id": map[string]any{"type": "string", "description": "Kie KV UUID to delete."},
			}, []string{"kv_id"}),
			Annotations: destructiveAnnotations(),
		},
	}

	return map[string]any{"tools": tools}
}

func (p *localCSEPlugin) handleMCPCall(ctx context.Context, params json.RawMessage) (any, *dbxpluginsdk.PluginError) {
	var call struct {
		Tool      string          `json:"tool"`
		Arguments map[string]any  `json:"arguments"`
		Lifecycle json.RawMessage `json:"lifecycle"`
	}
	if err := json.Unmarshal(params, &call); err != nil {
		return nil, dbxpluginsdk.NewError(-32602, "Invalid mcp/call parameters")
	}
	tool := strings.TrimSpace(call.Tool)
	if tool == "" {
		return nil, dbxpluginsdk.NewError(-32602, "Missing tool name")
	}
	args := call.Arguments
	if args == nil {
		args = map[string]any{}
	}

	client, err := p.resolveMCPClient(call.Lifecycle, args)
	if err != nil {
		return mcpErrorResult(err.Error()), nil
	}

	data, callErr := p.dispatchMCPTool(ctx, client, tool, args)
	if callErr != nil {
		return mcpErrorResult(callErr.Error()), nil
	}
	return mcpJSONResult(data), nil
}

func (p *localCSEPlugin) resolveMCPClient(lifecycleRaw json.RawMessage, args map[string]any) (*LocalCSEClient, error) {
	// Prefer the host-generated lifecycle payload (always fresh for external dbx-mcp cold calls & tunnels).
	trimmed := strings.TrimSpace(string(lifecycleRaw))
	if trimmed != "" && trimmed != "null" && trimmed != "{}" {
		settings, err := parseLifecycle(lifecycleRaw)
		if err != nil {
			return nil, err
		}
		return NewLocalCSEClient(settings), nil
	}
	// Fallback to already-connected session by connectionId.
	connID := strings.TrimSpace(getString(args, "connectionId", ""))
	if connID != "" {
		p.mutex.RLock()
		client, ok := p.clients[connID]
		p.mutex.RUnlock()
		if ok {
			return client, nil
		}
	}
	return nil, fmt.Errorf("no LocalCSE connection lifecycle or active session available; select a LocalCSE connection")
}

func (p *localCSEPlugin) dispatchMCPTool(ctx context.Context, client *LocalCSEClient, tool string, args map[string]any) (any, error) {
	isWrite := false
	switch tool {
	case "create_service", "update_instance_status", "delete_service", "deregister_instance",
		"create_config", "update_config", "rollback_config", "delete_config":
		isWrite = true
	}
	if isWrite && client.Settings().ReadOnly {
		return nil, fmt.Errorf("connection %q is read-only; write tool %q is blocked", client.Settings().Name, tool)
	}

	switch tool {
	case "get_overview":
		return client.GetOverview(ctx)

	case "list_services":
		services, err := client.ListServices(ctx, ServiceFilter{
			AppID:       getString(args, "app_id", ""),
			ServiceName: getString(args, "service_name", ""),
			Environment: getString(args, "environment", ""),
			Version:     getString(args, "version", ""),
			Search:      getString(args, "search", ""),
		}, "instances")
		if err != nil {
			return nil, err
		}
		includeInstances := getBool(args, "include_instances", false)
		items := make([]map[string]any, 0, len(services))
		for _, svc := range services {
			upCount := 0
			for _, inst := range svc.Instances {
				if strings.EqualFold(inst.Status, "UP") {
					upCount++
				}
			}
			entry := map[string]any{
				"serviceId":     svc.MicroService.ServiceID,
				"appId":         svc.MicroService.AppID,
				"serviceName":   svc.MicroService.ServiceName,
				"version":       svc.MicroService.Version,
				"environment":   svc.MicroService.Environment,
				"status":        svc.MicroService.Status,
				"level":         svc.MicroService.Level,
				"framework":     svc.MicroService.Framework,
				"schemas":       svc.MicroService.Schemas,
				"instanceCount": len(svc.Instances),
				"upCount":       upCount,
				"timestamp":     svc.MicroService.Timestamp,
				"modTimestamp":  svc.MicroService.ModTimestamp,
			}
			if includeInstances {
				entry["instances"] = svc.Instances
			}
			items = append(items, entry)
		}
		return map[string]any{
			"total":    len(items),
			"services": items,
		}, nil

	case "get_service":
		serviceID, err := resolveServiceID(ctx, client, args)
		if err != nil {
			return nil, err
		}
		return client.GetServiceDetail(ctx, serviceID)

	case "get_schema":
		return client.GetServiceSchema(ctx, getString(args, "service_id", ""), getString(args, "schema_id", ""))

	case "list_instances":
		instances, err := client.ListInstances(ctx, InstanceFilter{
			ServiceID:   getString(args, "service_id", ""),
			AppID:       getString(args, "app_id", ""),
			ServiceName: getString(args, "service_name", ""),
			Status:      getString(args, "status", ""),
			Search:      getString(args, "search", ""),
		})
		if err != nil {
			return nil, err
		}
		return map[string]any{
			"total":     len(instances),
			"instances": instances,
		}, nil

	case "create_service":
		serviceID, err := client.CreateService(ctx, CreateServiceRequest{
			AppID:            getString(args, "app_id", ""),
			ServiceName:      getString(args, "service_name", ""),
			Version:          getString(args, "version", ""),
			Environment:      getString(args, "environment", ""),
			Description:      getString(args, "description", ""),
			FrameworkName:    getString(args, "framework_name", ""),
			FrameworkVersion: getString(args, "framework_version", ""),
		})
		if err != nil {
			return nil, err
		}
		return map[string]any{
			"success":   true,
			"serviceId": serviceID,
		}, nil

	case "update_instance_status":
		serviceID := getString(args, "service_id", "")
		instanceID := getString(args, "instance_id", "")
		status := strings.ToUpper(strings.TrimSpace(getString(args, "status", "")))
		if err := client.UpdateInstanceStatus(ctx, serviceID, instanceID, status); err != nil {
			return nil, err
		}
		return map[string]any{
			"success":    true,
			"serviceId":  serviceID,
			"instanceId": instanceID,
			"status":     status,
		}, nil

	case "delete_service":
		serviceID := getString(args, "service_id", "")
		force := getBool(args, "force", true)
		if err := client.DeleteService(ctx, serviceID, force); err != nil {
			return nil, err
		}
		return map[string]any{
			"success":   true,
			"serviceId": serviceID,
			"force":     force,
		}, nil

	case "deregister_instance":
		serviceID := getString(args, "service_id", "")
		instanceID := getString(args, "instance_id", "")
		if err := client.DeregisterInstance(ctx, serviceID, instanceID); err != nil {
			return nil, err
		}
		return map[string]any{
			"success":    true,
			"serviceId":  serviceID,
			"instanceId": instanceID,
		}, nil

	case "list_configs":
		list, err := client.ListConfigs(ctx, ConfigFilter{
			Key:         getString(args, "key", ""),
			Status:      getString(args, "status", ""),
			App:         getString(args, "app", ""),
			Service:     getString(args, "service", ""),
			Environment: getString(args, "environment", ""),
			Label:       getString(args, "label", ""),
			Search:      getString(args, "search", ""),
		})
		if err != nil {
			return nil, err
		}
		includeValue := getBool(args, "include_value", false)
		items := make([]map[string]any, 0, len(list.Data))
		for _, kv := range list.Data {
			entry := map[string]any{
				"id":              kv.ID,
				"key":             kv.Key,
				"value_type":      kv.ValueType,
				"status":          kv.Status,
				"labels":          kv.Labels,
				"create_revision": kv.CreateRevision,
				"update_revision": kv.UpdateRevision,
				"create_time":     kv.CreateTime,
				"update_time":     kv.UpdateTime,
				"value_length":    len(kv.Value),
			}
			if includeValue {
				entry["value"] = kv.Value
			}
			items = append(items, entry)
		}
		return map[string]any{
			"total":    list.Total,
			"revision": list.Revision,
			"configs":  items,
		}, nil

	case "get_config":
		kvID, err := resolveConfigID(ctx, client, args)
		if err != nil {
			return nil, err
		}
		return client.GetConfig(ctx, kvID)

	case "config_history":
		kvID, err := resolveConfigID(ctx, client, args)
		if err != nil {
			return nil, err
		}
		history, err := client.GetConfigHistory(ctx, kvID)
		if err != nil {
			return nil, err
		}
		includeValues := getBool(args, "include_values", true)
		if !includeValues {
			stripped := make([]map[string]any, 0, len(history.Data))
			for _, item := range history.Data {
				stripped = append(stripped, map[string]any{
					"id":              item.ID,
					"key":             item.Key,
					"value_type":      item.ValueType,
					"status":          item.Status,
					"labels":          item.Labels,
					"create_revision": item.CreateRevision,
					"update_revision": item.UpdateRevision,
					"create_time":     item.CreateTime,
					"update_time":     item.UpdateTime,
					"value_length":    len(item.Value),
				})
			}
			return map[string]any{
				"total":    history.Total,
				"revision": history.Revision,
				"history":  stripped,
			}, nil
		}
		return map[string]any{
			"total":    history.Total,
			"revision": history.Revision,
			"history":  history.Data,
		}, nil

	case "create_config":
		labels := extractStringMap(args["labels"])
		if app := strings.TrimSpace(getString(args, "app", "")); app != "" {
			labels["app"] = app
		}
		if svc := strings.TrimSpace(getString(args, "service", "")); svc != "" {
			labels["service"] = svc
		}
		if env := strings.TrimSpace(getString(args, "environment", "")); env != "" {
			labels["environment"] = env
		}
		return client.CreateConfig(ctx, CreateConfigRequest{
			Key:       getString(args, "key", ""),
			Value:     getString(args, "value", ""),
			ValueType: getString(args, "value_type", "text"),
			Status:    getString(args, "status", "enabled"),
			Labels:    labels,
		})

	case "update_config":
		kvID, err := resolveConfigID(ctx, client, args)
		if err != nil {
			return nil, err
		}
		var req UpdateConfigRequest
		if rawVal, exists := args["value"]; exists && rawVal != nil {
			s := fmt.Sprintf("%v", rawVal)
			req.Value = &s
		}
		if rawStatus, exists := args["status"]; exists && rawStatus != nil {
			s := strings.TrimSpace(fmt.Sprintf("%v", rawStatus))
			if s != "" {
				req.Status = &s
			}
		}
		return client.UpdateConfig(ctx, kvID, req)

	case "rollback_config":
		kvID := getString(args, "kv_id", "")
		rev := int64(getInt(args, "revision", 0))
		return client.RollbackConfig(ctx, kvID, rev)

	case "delete_config":
		kvID := getString(args, "kv_id", "")
		if err := client.DeleteConfig(ctx, kvID); err != nil {
			return nil, err
		}
		return map[string]any{
			"success": true,
			"kvId":    kvID,
		}, nil

	default:
		return nil, fmt.Errorf("unknown LocalCSE MCP tool: %s", tool)
	}
}

func resolveServiceID(ctx context.Context, client *LocalCSEClient, args map[string]any) (string, error) {
	if id := strings.TrimSpace(getString(args, "service_id", "")); id != "" {
		return id, nil
	}
	name := strings.TrimSpace(getString(args, "service_name", ""))
	if name == "" {
		return "", fmt.Errorf("either service_id or service_name is required")
	}
	appID := strings.TrimSpace(getString(args, "app_id", ""))
	version := strings.TrimSpace(getString(args, "version", ""))
	services, err := client.ListServices(ctx, ServiceFilter{AppID: appID, Version: version}, "instances")
	if err != nil {
		return "", err
	}
	var matches []ServiceDetail
	for _, svc := range services {
		if strings.EqualFold(svc.MicroService.ServiceName, name) {
			matches = append(matches, svc)
		}
	}
	if len(matches) == 0 {
		return "", fmt.Errorf("microservice %q not found", name)
	}
	if len(matches) > 1 {
		choices := make([]string, 0, len(matches))
		for _, m := range matches {
			choices = append(choices, fmt.Sprintf("%s (app=%s, version=%s, id=%s)", m.MicroService.ServiceName, m.MicroService.AppID, m.MicroService.Version, m.MicroService.ServiceID))
		}
		return "", fmt.Errorf("multiple microservices match %q; specify service_id, app_id, or version: %s", name, strings.Join(choices, "; "))
	}
	return matches[0].MicroService.ServiceID, nil
}

func resolveConfigID(ctx context.Context, client *LocalCSEClient, args map[string]any) (string, error) {
	if id := strings.TrimSpace(getString(args, "kv_id", "")); id != "" {
		return id, nil
	}
	key := strings.TrimSpace(getString(args, "key", ""))
	if key == "" {
		return "", fmt.Errorf("either kv_id or key is required")
	}
	list, err := client.ListConfigs(ctx, ConfigFilter{
		App:         strings.TrimSpace(getString(args, "app", "")),
		Service:     strings.TrimSpace(getString(args, "service", "")),
		Environment: strings.TrimSpace(getString(args, "environment", "")),
	})
	if err != nil {
		return "", err
	}
	var matches []KieKV
	for _, kv := range list.Data {
		if kv.Key == key {
			matches = append(matches, kv)
		}
	}
	if len(matches) == 0 {
		return "", fmt.Errorf("config key %q not found", key)
	}
	if len(matches) > 1 {
		choices := make([]string, 0, len(matches))
		for _, m := range matches {
			choices = append(choices, fmt.Sprintf("id=%s labels=%v", m.ID, m.Labels))
		}
		return "", fmt.Errorf("multiple configs match key %q; specify kv_id or labels (app/service/environment): %s", key, strings.Join(choices, "; "))
	}
	return matches[0].ID, nil
}

func extractStringMap(raw any) map[string]string {
	out := map[string]string{}
	if m, ok := raw.(map[string]any); ok {
		for k, v := range m {
			k = strings.TrimSpace(k)
			if k == "" || v == nil {
				continue
			}
			out[k] = fmt.Sprintf("%v", v)
		}
	}
	return out
}

func mcpJSONResult(data any) map[string]any {
	encoded, err := json.MarshalIndent(data, "", "  ")
	if err != nil {
		return mcpErrorResult(fmt.Sprintf("failed to encode tool result: %v", err))
	}
	return map[string]any{
		"content": []map[string]any{
			{"type": "text", "text": string(encoded)},
		},
		"isError": false,
	}
}

func mcpErrorResult(message string) map[string]any {
	return map[string]any{
		"content": []map[string]any{
			{"type": "text", "text": message},
		},
		"isError": true,
	}
}
