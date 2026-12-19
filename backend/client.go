package main

import (
	"bytes"
	"context"
	"crypto/tls"
	"encoding/base64"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"sort"
	"strconv"
	"strings"
	"time"
)

const maxResponseBytes = 8 * 1024 * 1024

// FlexibleInt64 unmarshals either JSON integer or numeric string (Kie timestamps vary by version).
type FlexibleInt64 int64

func (f *FlexibleInt64) UnmarshalJSON(data []byte) error {
	trimmed := bytes.TrimSpace(data)
	if len(trimmed) == 0 || bytes.Equal(trimmed, []byte("null")) {
		*f = 0
		return nil
	}
	if trimmed[0] == '"' {
		var s string
		if err := json.Unmarshal(trimmed, &s); err != nil {
			return err
		}
		s = strings.TrimSpace(s)
		if s == "" {
			*f = 0
			return nil
		}
		n, err := strconv.ParseInt(s, 10, 64)
		if err != nil {
			return err
		}
		*f = FlexibleInt64(n)
		return nil
	}
	var n int64
	if err := json.Unmarshal(trimmed, &n); err != nil {
		return err
	}
	*f = FlexibleInt64(n)
	return nil
}

// LocalCSEClient communicates with Huawei LocalCSE ServiceCenter v4 and Kie v1 REST APIs.
type LocalCSEClient struct {
	settings   ConnectionSettings
	httpClient *http.Client
}

func NewLocalCSEClient(settings ConnectionSettings) *LocalCSEClient {
	transport := http.DefaultTransport.(*http.Transport).Clone()
	if settings.Scheme == "https" {
		transport.TLSClientConfig = &tls.Config{
			InsecureSkipVerify: settings.InsecureTLS, //nolint:gosec // user-controlled option for local/self-signed CSE
			ServerName:         settings.LogicalHost,
		}
	}
	return &LocalCSEClient{
		settings: settings,
		httpClient: &http.Client{
			Timeout:   settings.Timeout,
			Transport: transport,
		},
	}
}

func (c *LocalCSEClient) Settings() ConnectionSettings {
	return c.settings
}

func (c *LocalCSEClient) governURL(path string) string {
	return fmt.Sprintf("%s%s/v4/%s/govern%s",
		c.settings.BaseURL(),
		c.settings.APIPrefix,
		url.PathEscape(c.settings.Project),
		path,
	)
}

func (c *LocalCSEClient) registryURL(path string) string {
	return fmt.Sprintf("%s%s/v4/%s/registry%s",
		c.settings.BaseURL(),
		c.settings.APIPrefix,
		url.PathEscape(c.settings.Project),
		path,
	)
}

func (c *LocalCSEClient) kieURL(path string) string {
	return fmt.Sprintf("%s%s/v1/%s/kie%s",
		c.settings.BaseURL(),
		c.settings.APIPrefix,
		url.PathEscape(c.settings.Project),
		path,
	)
}

func (c *LocalCSEClient) doJSON(ctx context.Context, method string, rawURL string, body any, extraHeaders map[string]string, out any) (http.Header, error) {
	var bodyReader io.Reader
	if body != nil {
		encoded, err := json.Marshal(body)
		if err != nil {
			return nil, fmt.Errorf("failed to marshal request body: %w", err)
		}
		bodyReader = bytes.NewReader(encoded)
	}
	req, err := http.NewRequestWithContext(ctx, method, rawURL, bodyReader)
	if err != nil {
		return nil, fmt.Errorf("failed to build request: %w", err)
	}
	req.Header.Set("Accept", "application/json")
	req.Header.Set("x-domain-name", c.settings.Domain)
	if body != nil {
		req.Header.Set("Content-Type", "application/json;charset=UTF-8")
	}
	switch c.settings.AuthType {
	case "bearer":
		if c.settings.Token != "" {
			tok := c.settings.Token
			if !strings.HasPrefix(strings.ToLower(tok), "bearer ") {
				tok = "Bearer " + tok
			}
			req.Header.Set("Authorization", tok)
		}
	case "basic":
		if c.settings.Username != "" {
			creds := base64.StdEncoding.EncodeToString([]byte(c.settings.Username + ":" + c.settings.Password))
			req.Header.Set("Authorization", "Basic "+creds)
		}
	}
	for k, v := range extraHeaders {
		req.Header.Set(k, v)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("request to LocalCSE failed: %w", err)
	}
	defer resp.Body.Close()

	respBytes, err := io.ReadAll(io.LimitReader(resp.Body, maxResponseBytes+1))
	if err != nil {
		return resp.Header, fmt.Errorf("failed reading response: %w", err)
	}
	if len(respBytes) > maxResponseBytes {
		return resp.Header, fmt.Errorf("response exceeded %d bytes limit", maxResponseBytes)
	}

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		msg := extractRemoteError(respBytes)
		if msg == "" {
			msg = http.StatusText(resp.StatusCode)
		}
		return resp.Header, fmt.Errorf("LocalCSE HTTP %d: %s", resp.StatusCode, msg)
	}

	if out != nil && len(bytes.TrimSpace(respBytes)) > 0 {
		if err := json.Unmarshal(respBytes, out); err != nil {
			return resp.Header, fmt.Errorf("failed decoding LocalCSE JSON response: %w", err)
		}
	}
	return resp.Header, nil
}

func extractRemoteError(body []byte) string {
	trimmed := bytes.TrimSpace(body)
	if len(trimmed) == 0 {
		return ""
	}
	var obj map[string]any
	if err := json.Unmarshal(trimmed, &obj); err == nil {
		parts := []string{}
		for _, k := range []string{"errorCode", "code", "errorMessage", "message", "detail"} {
			if v, ok := obj[k]; ok && v != nil {
				s := strings.TrimSpace(fmt.Sprintf("%v", v))
				if s != "" && s != "<nil>" {
					parts = append(parts, s)
				}
			}
		}
		if len(parts) > 0 {
			return strings.Join(parts, ": ")
		}
	}
	s := string(trimmed)
	if len(s) > 400 {
		return s[:400] + "..."
	}
	return s
}

// --- ServiceCenter Models ---

type StatisticsResponse struct {
	Statistics ClusterStatistics `json:"statistics"`
}

type ClusterStatistics struct {
	Services struct {
		Count       int `json:"count"`
		OnlineCount int `json:"onlineCount"`
	} `json:"services"`
	Instances struct {
		Count         int `json:"count"`
		CountByDomain int `json:"countByDomain"`
	} `json:"instances"`
	Apps struct {
		Count int `json:"count"`
	} `json:"apps"`
}

type FrameworkInfo struct {
	Name    string `json:"name,omitempty"`
	Version string `json:"version,omitempty"`
}

type MicroService struct {
	ServiceID    string            `json:"serviceId,omitempty"`
	AppID        string            `json:"appId,omitempty"`
	ServiceName  string            `json:"serviceName,omitempty"`
	Version      string            `json:"version,omitempty"`
	Environment  string            `json:"environment,omitempty"`
	Description  string            `json:"description,omitempty"`
	Level        string            `json:"level,omitempty"`
	Status       string            `json:"status,omitempty"`
	Schemas      []string          `json:"schemas,omitempty"`
	Properties   map[string]string `json:"properties,omitempty"`
	Framework    *FrameworkInfo    `json:"framework,omitempty"`
	Timestamp    string            `json:"timestamp,omitempty"`
	ModTimestamp string            `json:"modTimestamp,omitempty"`
}

type HealthCheck struct {
	Mode     string `json:"mode,omitempty"`
	Port     int    `json:"port,omitempty"`
	Interval int    `json:"interval,omitempty"`
	Times    int    `json:"times,omitempty"`
}

type MicroServiceInstance struct {
	InstanceID   string            `json:"instanceId,omitempty"`
	ServiceID    string            `json:"serviceId,omitempty"`
	Endpoints    []string          `json:"endpoints,omitempty"`
	HostName     string            `json:"hostName,omitempty"`
	Status       string            `json:"status,omitempty"`
	Properties   map[string]string `json:"properties,omitempty"`
	HealthCheck  *HealthCheck      `json:"healthCheck,omitempty"`
	Timestamp    string            `json:"timestamp,omitempty"`
	ModTimestamp string            `json:"modTimestamp,omitempty"`
	Version      string            `json:"version,omitempty"`
}

type SchemaInfo struct {
	SchemaID string `json:"schemaId,omitempty"`
	Schema   string `json:"schema,omitempty"`
	Summary  string `json:"summary,omitempty"`
}

type ServiceDetail struct {
	MicroService MicroService           `json:"microService"`
	Instances    []MicroServiceInstance `json:"instances,omitempty"`
	SchemaInfos  []SchemaInfo           `json:"schemaInfos,omitempty"`
	Providers    []MicroService         `json:"providers,omitempty"`
	Consumers    []MicroService         `json:"consumers,omitempty"`
}

type AllServicesDetailResponse struct {
	AllServicesDetail []ServiceDetail `json:"allServicesDetail"`
}

type SingleServiceDetailResponse struct {
	Service ServiceDetail `json:"service"`
}

type InstanceWithService struct {
	InstanceID   string            `json:"instanceId"`
	ServiceID    string            `json:"serviceId"`
	AppID        string            `json:"appId"`
	ServiceName  string            `json:"serviceName"`
	Environment  string            `json:"environment"`
	Version      string            `json:"version"`
	HostName     string            `json:"hostName"`
	Endpoints    []string          `json:"endpoints"`
	Status       string            `json:"status"`
	Properties   map[string]string `json:"properties,omitempty"`
	HealthCheck  *HealthCheck      `json:"healthCheck,omitempty"`
	Timestamp    string            `json:"timestamp,omitempty"`
	ModTimestamp string            `json:"modTimestamp,omitempty"`
}

type CreateServiceRequest struct {
	AppID            string         `json:"appId"`
	ServiceName      string         `json:"serviceName"`
	Version          string         `json:"version"`
	Environment      string         `json:"environment,omitempty"`
	Description      string         `json:"description,omitempty"`
	Level            string         `json:"level,omitempty"`
	Status           string         `json:"status,omitempty"`
	FrameworkName    string         `json:"frameworkName,omitempty"`
	FrameworkVersion string         `json:"frameworkVersion,omitempty"`
	Properties       map[string]string `json:"properties,omitempty"`
}

type ServiceFilter struct {
	AppID       string
	ServiceName string
	Environment string
	Version     string
	Search      string
}

type InstanceFilter struct {
	ServiceID   string
	AppID       string
	ServiceName string
	Status      string
	Search      string
}

// --- Kie Config Center Models ---

type KieKV struct {
	ID             string            `json:"id,omitempty"`
	Key            string            `json:"key"`
	Value          string            `json:"value"`
	ValueType      string            `json:"value_type,omitempty"`
	Status         string            `json:"status,omitempty"`
	Labels         map[string]string `json:"labels,omitempty"`
	LabelFormat    string            `json:"label_format,omitempty"`
	CreateRevision int64             `json:"create_revision,omitempty"`
	UpdateRevision int64             `json:"update_revision,omitempty"`
	CreateTime     FlexibleInt64     `json:"create_time,omitempty"`
	UpdateTime     FlexibleInt64     `json:"update_time,omitempty"`
}

type KieListResponse struct {
	Total    int     `json:"total"`
	Revision string  `json:"revision,omitempty"`
	Data     []KieKV `json:"data"`
}

type ConfigFilter struct {
	Key         string
	Status      string
	App         string
	Service     string
	Environment string
	Label       string
	Search      string
}

type CreateConfigRequest struct {
	Key       string            `json:"key"`
	Value     string            `json:"value"`
	ValueType string            `json:"value_type,omitempty"`
	Status    string            `json:"status,omitempty"`
	Labels    map[string]string `json:"labels,omitempty"`
}

type UpdateConfigRequest struct {
	Value  *string `json:"value,omitempty"`
	Status *string `json:"status,omitempty"`
}

type OverviewResult struct {
	Connection    map[string]any    `json:"connection"`
	Statistics    ClusterStatistics `json:"statistics"`
	ConfigTotal   int               `json:"configTotal"`
	KieRevision   string            `json:"kieRevision,omitempty"`
	ServerHeader  string            `json:"server,omitempty"`
	KieAvailable  bool              `json:"kieAvailable"`
	KieError      string            `json:"kieError,omitempty"`
	CheckedAtUnix int64             `json:"checkedAtUnix"`
}

// --- ServiceCenter Methods ---

func (c *LocalCSEClient) GetOverview(ctx context.Context) (*OverviewResult, error) {
	stats, headers, err := c.GetStatistics(ctx)
	if err != nil {
		return nil, err
	}
	res := &OverviewResult{
		Connection:    c.settings.Summary(),
		Statistics:    stats,
		ServerHeader:  headers.Get("Server"),
		CheckedAtUnix: time.Now().Unix(),
	}
	configs, cfgErr := c.ListConfigs(ctx, ConfigFilter{})
	if cfgErr == nil {
		res.KieAvailable = true
		res.ConfigTotal = configs.Total
		res.KieRevision = configs.Revision
	} else {
		res.KieAvailable = false
		res.KieError = cfgErr.Error()
	}
	return res, nil
}

func (c *LocalCSEClient) GetStatistics(ctx context.Context) (ClusterStatistics, http.Header, error) {
	var resp StatisticsResponse
	u := c.governURL("/microservices?options=statistics")
	headers, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp)
	if err != nil {
		return ClusterStatistics{}, headers, err
	}
	return resp.Statistics, headers, nil
}

func (c *LocalCSEClient) ListServices(ctx context.Context, filter ServiceFilter, options string) ([]ServiceDetail, error) {
	if strings.TrimSpace(options) == "" {
		options = "all"
	}
	q := url.Values{}
	q.Set("options", options)
	u := c.governURL("/microservices?" + q.Encode())
	var resp AllServicesDetailResponse
	if _, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp); err != nil {
		return nil, err
	}
	filtered := make([]ServiceDetail, 0, len(resp.AllServicesDetail))
	for _, item := range resp.AllServicesDetail {
		ms := item.MicroService
		if filter.AppID != "" && !strings.EqualFold(ms.AppID, filter.AppID) {
			continue
		}
		if filter.ServiceName != "" && !containsFold(ms.ServiceName, filter.ServiceName) {
			continue
		}
		if filter.Environment != "" && !strings.EqualFold(ms.Environment, filter.Environment) {
			continue
		}
		if filter.Version != "" && !containsFold(ms.Version, filter.Version) {
			continue
		}
		if filter.Search != "" {
			if !containsFold(ms.ServiceName, filter.Search) &&
				!containsFold(ms.AppID, filter.Search) &&
				!containsFold(ms.Version, filter.Search) &&
				!containsFold(ms.Environment, filter.Search) &&
				!strings.EqualFold(ms.ServiceID, filter.Search) {
				continue
			}
		}
		if item.Instances == nil {
			item.Instances = []MicroServiceInstance{}
		}
		filtered = append(filtered, item)
	}
	sort.Slice(filtered, func(i, j int) bool {
		if filtered[i].MicroService.AppID != filtered[j].MicroService.AppID {
			return filtered[i].MicroService.AppID < filtered[j].MicroService.AppID
		}
		if filtered[i].MicroService.ServiceName != filtered[j].MicroService.ServiceName {
			return filtered[i].MicroService.ServiceName < filtered[j].MicroService.ServiceName
		}
		return filtered[i].MicroService.Version < filtered[j].MicroService.Version
	})
	return filtered, nil
}

func (c *LocalCSEClient) GetServiceDetail(ctx context.Context, serviceID string) (*ServiceDetail, error) {
	id := strings.TrimSpace(serviceID)
	if id == "" {
		return nil, fmt.Errorf("serviceId is required")
	}
	u := c.governURL("/microservices/" + url.PathEscape(id) + "?options=all")
	var resp SingleServiceDetailResponse
	if _, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp); err != nil {
		return nil, err
	}
	if resp.Service.Instances == nil {
		resp.Service.Instances = []MicroServiceInstance{}
	}
	if resp.Service.Providers == nil {
		resp.Service.Providers = []MicroService{}
	}
	if resp.Service.Consumers == nil {
		resp.Service.Consumers = []MicroService{}
	}
	if resp.Service.SchemaInfos == nil {
		resp.Service.SchemaInfos = []SchemaInfo{}
	}
	return &resp.Service, nil
}

func (c *LocalCSEClient) GetServiceSchema(ctx context.Context, serviceID, schemaID string) (*SchemaInfo, error) {
	serviceID = strings.TrimSpace(serviceID)
	schemaID = strings.TrimSpace(schemaID)
	if serviceID == "" || schemaID == "" {
		return nil, fmt.Errorf("serviceId and schemaId are required")
	}
	u := c.registryURL("/microservices/" + url.PathEscape(serviceID) + "/schemas/" + url.PathEscape(schemaID))
	var resp struct {
		Schema  string `json:"schema"`
		Summary string `json:"summary"`
	}
	if _, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp); err != nil {
		return nil, err
	}
	return &SchemaInfo{
		SchemaID: schemaID,
		Schema:   resp.Schema,
		Summary:  resp.Summary,
	}, nil
}

func (c *LocalCSEClient) CreateService(ctx context.Context, req CreateServiceRequest) (string, error) {
	if strings.TrimSpace(req.AppID) == "" || strings.TrimSpace(req.ServiceName) == "" || strings.TrimSpace(req.Version) == "" {
		return "", fmt.Errorf("appId, serviceName, and version are required")
	}
	svc := map[string]any{
		"appId":       strings.TrimSpace(req.AppID),
		"serviceName": strings.TrimSpace(req.ServiceName),
		"version":     strings.TrimSpace(req.Version),
		"environment": strings.TrimSpace(req.Environment),
		"description": req.Description,
	}
	if req.Level != "" {
		svc["level"] = req.Level
	}
	if req.Status != "" {
		svc["status"] = req.Status
	}
	if req.FrameworkName != "" || req.FrameworkVersion != "" {
		svc["framework"] = map[string]string{
			"name":    strings.TrimSpace(req.FrameworkName),
			"version": strings.TrimSpace(req.FrameworkVersion),
		}
	}
	if len(req.Properties) > 0 {
		svc["properties"] = req.Properties
	}
	var resp struct {
		ServiceID string `json:"serviceId"`
	}
	u := c.registryURL("/microservices")
	if _, err := c.doJSON(ctx, http.MethodPost, u, map[string]any{"service": svc}, nil, &resp); err != nil {
		return "", err
	}
	return resp.ServiceID, nil
}

func (c *LocalCSEClient) DeleteService(ctx context.Context, serviceID string, force bool) error {
	serviceID = strings.TrimSpace(serviceID)
	if serviceID == "" {
		return fmt.Errorf("serviceId is required")
	}
	q := url.Values{}
	if force {
		q.Set("force", "true")
	} else {
		q.Set("force", "false")
	}
	u := c.registryURL("/microservices/" + url.PathEscape(serviceID) + "?" + q.Encode())
	_, err := c.doJSON(ctx, http.MethodDelete, u, nil, nil, nil)
	return err
}

func (c *LocalCSEClient) ListInstances(ctx context.Context, filter InstanceFilter) ([]InstanceWithService, error) {
	if filter.ServiceID != "" {
		detail, err := c.GetServiceDetail(ctx, filter.ServiceID)
		if err != nil {
			return nil, err
		}
		return flattenInstances([]ServiceDetail{*detail}, filter), nil
	}
	services, err := c.ListServices(ctx, ServiceFilter{
		AppID:       filter.AppID,
		ServiceName: filter.ServiceName,
	}, "instances")
	if err != nil {
		return nil, err
	}
	return flattenInstances(services, filter), nil
}

func flattenInstances(services []ServiceDetail, filter InstanceFilter) []InstanceWithService {
	out := make([]InstanceWithService, 0)
	for _, svc := range services {
		ms := svc.MicroService
		for _, inst := range svc.Instances {
			if filter.Status != "" && !strings.EqualFold(inst.Status, filter.Status) {
				continue
			}
			if filter.Search != "" {
				matched := containsFold(inst.HostName, filter.Search) ||
					strings.EqualFold(inst.InstanceID, filter.Search) ||
					containsFold(ms.ServiceName, filter.Search) ||
					containsFold(ms.AppID, filter.Search) ||
					containsFold(inst.Status, filter.Search)
				if !matched {
					for _, ep := range inst.Endpoints {
						if containsFold(ep, filter.Search) {
							matched = true
							break
						}
					}
				}
				if !matched {
					continue
				}
			}
			endpoints := inst.Endpoints
			if endpoints == nil {
				endpoints = []string{}
			}
			version := inst.Version
			if version == "" {
				version = ms.Version
			}
			out = append(out, InstanceWithService{
				InstanceID:   inst.InstanceID,
				ServiceID:    ms.ServiceID,
				AppID:        ms.AppID,
				ServiceName:  ms.ServiceName,
				Environment:  ms.Environment,
				Version:      version,
				HostName:     inst.HostName,
				Endpoints:    endpoints,
				Status:       inst.Status,
				Properties:   inst.Properties,
				HealthCheck:  inst.HealthCheck,
				Timestamp:    inst.Timestamp,
				ModTimestamp: inst.ModTimestamp,
			})
		}
	}
	return out
}

var validInstanceStatuses = map[string]bool{
	"UP":           true,
	"DOWN":         true,
	"OUTOFSERVICE": true,
	"STARTING":     true,
	"TESTING":      true,
}

func (c *LocalCSEClient) UpdateInstanceStatus(ctx context.Context, serviceID, instanceID, status string) error {
	serviceID = strings.TrimSpace(serviceID)
	instanceID = strings.TrimSpace(instanceID)
	status = strings.ToUpper(strings.TrimSpace(status))
	if serviceID == "" || instanceID == "" {
		return fmt.Errorf("serviceId and instanceId are required")
	}
	if !validInstanceStatuses[status] {
		return fmt.Errorf("invalid instance status %q (expected UP, DOWN, OUTOFSERVICE, STARTING, or TESTING)", status)
	}
	q := url.Values{}
	q.Set("value", status)
	u := c.registryURL("/microservices/" + url.PathEscape(serviceID) + "/instances/" + url.PathEscape(instanceID) + "/status?" + q.Encode())
	_, err := c.doJSON(ctx, http.MethodPut, u, nil, nil, nil)
	return err
}

func (c *LocalCSEClient) DeregisterInstance(ctx context.Context, serviceID, instanceID string) error {
	serviceID = strings.TrimSpace(serviceID)
	instanceID = strings.TrimSpace(instanceID)
	if serviceID == "" || instanceID == "" {
		return fmt.Errorf("serviceId and instanceId are required")
	}
	u := c.registryURL("/microservices/" + url.PathEscape(serviceID) + "/instances/" + url.PathEscape(instanceID))
	_, err := c.doJSON(ctx, http.MethodDelete, u, nil, nil, nil)
	return err
}

// --- Kie Config Center Methods ---

func (c *LocalCSEClient) ListConfigs(ctx context.Context, filter ConfigFilter) (*KieListResponse, error) {
	u := c.kieURL("/kv")
	var resp KieListResponse
	headers, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp)
	if err != nil {
		return nil, err
	}
	if resp.Data == nil {
		resp.Data = []KieKV{}
	}
	filtered := make([]KieKV, 0, len(resp.Data))
	for _, item := range resp.Data {
		if !matchesConfigFilter(item, filter) {
			continue
		}
		if item.Labels == nil {
			item.Labels = map[string]string{}
		}
		filtered = append(filtered, item)
	}
	sort.Slice(filtered, func(i, j int) bool {
		if filtered[i].UpdateTime != filtered[j].UpdateTime {
			return filtered[i].UpdateTime > filtered[j].UpdateTime
		}
		return filtered[i].Key < filtered[j].Key
	})
	return &KieListResponse{
		Total:    len(filtered),
		Revision: headers.Get("x-kie-revision"),
		Data:     filtered,
	}, nil
}

func matchesConfigFilter(item KieKV, filter ConfigFilter) bool {
	if filter.Key != "" && !containsFold(item.Key, filter.Key) {
		return false
	}
	if filter.Status != "" && !strings.EqualFold(item.Status, filter.Status) {
		return false
	}
	if filter.App != "" && !strings.EqualFold(item.Labels["app"], filter.App) {
		return false
	}
	if filter.Service != "" && !strings.EqualFold(item.Labels["service"], filter.Service) {
		return false
	}
	if filter.Environment != "" && !strings.EqualFold(item.Labels["environment"], filter.Environment) {
		return false
	}
	if filter.Label != "" {
		if k, v, ok := strings.Cut(filter.Label, "="); ok {
			if !strings.EqualFold(item.Labels[strings.TrimSpace(k)], strings.TrimSpace(v)) {
				return false
			}
		} else {
			found := false
			for lk, lv := range item.Labels {
				if containsFold(lk, filter.Label) || containsFold(lv, filter.Label) {
					found = true
					break
				}
			}
			if !found {
				return false
			}
		}
	}
	if filter.Search != "" {
		if containsFold(item.Key, filter.Search) || containsFold(item.Value, filter.Search) {
			return true
		}
		for lk, lv := range item.Labels {
			if containsFold(lk, filter.Search) || containsFold(lv, filter.Search) {
				return true
			}
		}
		return false
	}
	return true
}

func (c *LocalCSEClient) GetConfig(ctx context.Context, kvID string) (*KieKV, error) {
	kvID = strings.TrimSpace(kvID)
	if kvID == "" {
		return nil, fmt.Errorf("kvId is required")
	}
	u := c.kieURL("/kv/" + url.PathEscape(kvID))
	var resp KieKV
	if _, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp); err != nil {
		return nil, err
	}
	if resp.Labels == nil {
		resp.Labels = map[string]string{}
	}
	return &resp, nil
}

func (c *LocalCSEClient) CreateConfig(ctx context.Context, req CreateConfigRequest) (*KieKV, error) {
	req.Key = strings.TrimSpace(req.Key)
	if req.Key == "" {
		return nil, fmt.Errorf("key is required")
	}
	if req.ValueType == "" {
		req.ValueType = "text"
	}
	req.ValueType = strings.ToLower(strings.TrimSpace(req.ValueType))
	if req.Status == "" {
		req.Status = "enabled"
	}
	req.Status = strings.ToLower(strings.TrimSpace(req.Status))
	if req.Status != "enabled" && req.Status != "disabled" {
		return nil, fmt.Errorf("invalid config status %q (expected enabled or disabled)", req.Status)
	}
	body := map[string]any{
		"key":        req.Key,
		"value":      req.Value,
		"value_type": req.ValueType,
		"status":     req.Status,
	}
	if len(req.Labels) > 0 {
		body["labels"] = req.Labels
	}
	u := c.kieURL("/kv")
	var resp KieKV
	if _, err := c.doJSON(ctx, http.MethodPost, u, body, nil, &resp); err != nil {
		return nil, err
	}
	if resp.Labels == nil {
		resp.Labels = map[string]string{}
	}
	return &resp, nil
}

func (c *LocalCSEClient) UpdateConfig(ctx context.Context, kvID string, req UpdateConfigRequest) (*KieKV, error) {
	kvID = strings.TrimSpace(kvID)
	if kvID == "" {
		return nil, fmt.Errorf("kvId is required")
	}
	body := map[string]any{}
	if req.Value != nil {
		body["value"] = *req.Value
	}
	if req.Status != nil {
		st := strings.ToLower(strings.TrimSpace(*req.Status))
		if st != "enabled" && st != "disabled" {
			return nil, fmt.Errorf("invalid config status %q (expected enabled or disabled)", st)
		}
		body["status"] = st
	}
	if len(body) == 0 {
		return nil, fmt.Errorf("at least one of value or status is required")
	}
	u := c.kieURL("/kv/" + url.PathEscape(kvID))
	var resp KieKV
	if _, err := c.doJSON(ctx, http.MethodPut, u, body, nil, &resp); err != nil {
		return nil, err
	}
	if resp.Labels == nil {
		resp.Labels = map[string]string{}
	}
	return &resp, nil
}

func (c *LocalCSEClient) DeleteConfig(ctx context.Context, kvID string) error {
	kvID = strings.TrimSpace(kvID)
	if kvID == "" {
		return fmt.Errorf("kvId is required")
	}
	u := c.kieURL("/kv/" + url.PathEscape(kvID))
	_, err := c.doJSON(ctx, http.MethodDelete, u, nil, nil, nil)
	return err
}

func (c *LocalCSEClient) GetConfigHistory(ctx context.Context, kvID string) (*KieListResponse, error) {
	kvID = strings.TrimSpace(kvID)
	if kvID == "" {
		return nil, fmt.Errorf("kvId is required")
	}
	u := c.kieURL("/revision/" + url.PathEscape(kvID))
	var resp KieListResponse
	headers, err := c.doJSON(ctx, http.MethodGet, u, nil, nil, &resp)
	if err != nil {
		return nil, err
	}
	if resp.Data == nil {
		resp.Data = []KieKV{}
	}
	sort.Slice(resp.Data, func(i, j int) bool {
		if resp.Data[i].UpdateRevision != resp.Data[j].UpdateRevision {
			return resp.Data[i].UpdateRevision > resp.Data[j].UpdateRevision
		}
		return resp.Data[i].UpdateTime > resp.Data[j].UpdateTime
	})
	resp.Revision = headers.Get("x-kie-revision")
	if resp.Total == 0 {
		resp.Total = len(resp.Data)
	}
	return &resp, nil
}

func (c *LocalCSEClient) RollbackConfig(ctx context.Context, kvID string, targetRevision int64) (*KieKV, error) {
	if targetRevision <= 0 {
		return nil, fmt.Errorf("revision must be positive")
	}
	history, err := c.GetConfigHistory(ctx, kvID)
	if err != nil {
		return nil, err
	}
	var target *KieKV
	for i := range history.Data {
		if history.Data[i].UpdateRevision == targetRevision {
			target = &history.Data[i]
			break
		}
	}
	if target == nil {
		return nil, fmt.Errorf("revision %d not found for config %s", targetRevision, kvID)
	}
	val := target.Value
	return c.UpdateConfig(ctx, kvID, UpdateConfigRequest{Value: &val})
}

func containsFold(s, substr string) bool {
	if substr == "" {
		return true
	}
	return strings.Contains(strings.ToLower(s), strings.ToLower(substr))
}
