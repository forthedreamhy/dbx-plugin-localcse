package main

import (
	"encoding/json"
	"fmt"
	"net"
	"strconv"
	"strings"
	"time"
)

// ConnectionSettings holds the resolved connection parameters for a LocalCSE target.
type ConnectionSettings struct {
	ID          string
	Name        string
	LogicalHost string
	LogicalPort int
	DialHost    string
	DialPort    int
	Scheme      string
	APIPrefix   string
	Project     string
	Domain      string
	AuthType    string
	Username    string
	Password    string
	Token       string
	Timeout     time.Duration
	InsecureTLS bool
	ReadOnly    bool
}

type lifecyclePayload struct {
	Provider   map[string]any     `json:"provider"`
	Connection connectionPayload  `json:"connection"`
	Runtime    *runtimeEndpoint   `json:"runtime"`
}

type connectionPayload struct {
	ID                string         `json:"id"`
	Name              string         `json:"name"`
	Host              string         `json:"host"`
	Port              int            `json:"port"`
	Username          string         `json:"username"`
	Password          string         `json:"password"`
	ReadOnly          bool           `json:"read_only"`
	ExternalConfig    map[string]any `json:"external_config"`
	ConnectionSecrets map[string]any `json:"connection_secrets"`
}

type runtimeEndpoint struct {
	Host string `json:"host"`
	Port int    `json:"port"`
}

func parseLifecycle(raw json.RawMessage) (ConnectionSettings, error) {
	var payload lifecyclePayload
	if err := json.Unmarshal(raw, &payload); err != nil {
		return ConnectionSettings{}, fmt.Errorf("invalid connection lifecycle payload: %w", err)
	}
	return settingsFromLifecycle(payload)
}

func settingsFromLifecycle(payload lifecyclePayload) (ConnectionSettings, error) {
	conn := payload.Connection
	ext := conn.ExternalConfig
	if ext == nil {
		ext = map[string]any{}
	}
	secrets := conn.ConnectionSecrets
	if secrets == nil {
		secrets = map[string]any{}
	}

	logicalHost := strings.TrimSpace(conn.Host)
	logicalPort := conn.Port
	dialHost := logicalHost
	dialPort := logicalPort
	if payload.Runtime != nil {
		if h := strings.TrimSpace(payload.Runtime.Host); h != "" {
			dialHost = h
		}
		if payload.Runtime.Port > 0 {
			dialPort = payload.Runtime.Port
		}
	}
	if dialHost == "" {
		return ConnectionSettings{}, fmt.Errorf("host is required")
	}
	if dialPort <= 0 || dialPort > 65535 {
		return ConnectionSettings{}, fmt.Errorf("port must be between 1 and 65535")
	}

	scheme := strings.ToLower(strings.TrimSpace(getString(ext, "scheme", "http")))
	if scheme != "http" && scheme != "https" {
		return ConnectionSettings{}, fmt.Errorf("unsupported scheme %q (expected http or https)", scheme)
	}

	apiPrefix := normalizePrefix(getString(ext, "api_prefix", "/api"))
	project := strings.TrimSpace(getString(ext, "project", "default"))
	if project == "" {
		project = "default"
	}
	domain := strings.TrimSpace(getString(ext, "domain", "default"))
	if domain == "" {
		domain = "default"
	}

	authType := strings.ToLower(strings.TrimSpace(getString(ext, "auth_type", "none")))
	if authType == "" {
		authType = "none"
	}
	token := strings.TrimSpace(getString(secrets, "token", ""))
	if token == "" {
		token = strings.TrimSpace(getString(ext, "token", ""))
	}

	timeoutSecs := getInt(ext, "timeout_secs", 15)
	if timeoutSecs <= 0 {
		timeoutSecs = 15
	}
	if timeoutSecs > 120 {
		timeoutSecs = 120
	}

	name := strings.TrimSpace(conn.Name)
	if name == "" {
		name = net.JoinHostPort(logicalHost, strconv.Itoa(logicalPort))
	}

	return ConnectionSettings{
		ID:          strings.TrimSpace(conn.ID),
		Name:        name,
		LogicalHost: logicalHost,
		LogicalPort: logicalPort,
		DialHost:    dialHost,
		DialPort:    dialPort,
		Scheme:      scheme,
		APIPrefix:   apiPrefix,
		Project:     project,
		Domain:      domain,
		AuthType:    authType,
		Username:    strings.TrimSpace(conn.Username),
		Password:    conn.Password,
		Token:       token,
		Timeout:     time.Duration(timeoutSecs) * time.Second,
		InsecureTLS: getBool(ext, "insecure_tls", false),
		ReadOnly:    conn.ReadOnly,
	}, nil
}

func (s ConnectionSettings) BaseURL() string {
	return fmt.Sprintf("%s://%s", s.Scheme, net.JoinHostPort(s.DialHost, strconv.Itoa(s.DialPort)))
}

func (s ConnectionSettings) DisplayEndpoint() string {
	host := s.LogicalHost
	port := s.LogicalPort
	if host == "" {
		host = s.DialHost
	}
	if port <= 0 {
		port = s.DialPort
	}
	return fmt.Sprintf("%s://%s%s", s.Scheme, net.JoinHostPort(host, strconv.Itoa(port)), s.APIPrefix)
}

func (s ConnectionSettings) Summary() map[string]any {
	return map[string]any{
		"connectionId": s.ID,
		"name":         s.Name,
		"endpoint":     s.DisplayEndpoint(),
		"project":      s.Project,
		"domain":       s.Domain,
		"authType":     s.AuthType,
		"readOnly":     s.ReadOnly,
	}
}

func normalizePrefix(prefix string) string {
	p := strings.TrimSpace(prefix)
	if p == "" || p == "/" {
		return ""
	}
	if !strings.HasPrefix(p, "/") {
		p = "/" + p
	}
	return strings.TrimRight(p, "/")
}

func getString(m map[string]any, key string, fallback string) string {
	v, ok := m[key]
	if !ok || v == nil {
		return fallback
	}
	switch t := v.(type) {
	case string:
		return t
	default:
		return fmt.Sprintf("%v", t)
	}
}

func getInt(m map[string]any, key string, fallback int) int {
	v, ok := m[key]
	if !ok || v == nil {
		return fallback
	}
	switch t := v.(type) {
	case float64:
		return int(t)
	case int:
		return t
	case int64:
		return int(t)
	case json.Number:
		if n, err := t.Int64(); err == nil {
			return int(n)
		}
	case string:
		if n, err := strconv.Atoi(strings.TrimSpace(t)); err == nil {
			return n
		}
	}
	return fallback
}

func getBool(m map[string]any, key string, fallback bool) bool {
	v, ok := m[key]
	if !ok || v == nil {
		return fallback
	}
	switch t := v.(type) {
	case bool:
		return t
	case string:
		b, err := strconv.ParseBool(strings.TrimSpace(t))
		if err == nil {
			return b
		}
	}
	return fallback
}
