use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SshBridgeConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_mode")]
    pub transport_mode: String, // "direct" | "payload" | "proxy" | "ssl" | "ssl_payload" | "ws" | "ssl_ws"
    #[serde(default)]
    pub payload: String,
    #[serde(default)]
    pub proxy: String, // "host:port", "host:port@user:pass", or "user:pass@host:port"
    #[serde(default)]
    pub sni: String,
    #[serde(default)]
    pub ws_host: String,
    #[serde(default = "default_ws_path")]
    pub ws_path: String,
    #[serde(default = "default_udpgw_port")]
    pub udpgw_port: u16,
    #[serde(default = "default_pool_size")]
    pub pool_size: usize,
    #[serde(default = "default_udp_mtu")]
    pub udp_mtu: usize,
    #[serde(default)]
    pub enhanced: bool,
    #[serde(default = "default_pool_prewarm")]
    pub pool_prewarm: bool,
    #[serde(default)]
    pub tls_fragment_enabled: bool,
    #[serde(default = "default_tls_fragment_size")]
    pub tls_fragment_size: usize,
    #[serde(default = "default_tls_fragment_count")]
    pub tls_fragment_count: u8,
    #[serde(default)]
    pub rr_blob_base64: String,
}

fn default_mode() -> String {
    "direct".to_string()
}

fn default_ws_path() -> String {
    "/".to_string()
}

fn default_udpgw_port() -> u16 {
    7300
}

fn default_pool_size() -> usize {
    1
}

fn default_udp_mtu() -> usize {
    1480
}

fn default_pool_prewarm() -> bool {
    true
}

fn default_tls_fragment_size() -> usize {
    40
}

fn default_tls_fragment_count() -> u8 {
    6
}

#[derive(Debug, Clone)]
pub struct ParsedProxy {
    pub host: String,
    pub port: u16,
    pub auth: Option<String>,
}

impl SshBridgeConfig {
    pub fn effective_pool_size(&self) -> usize {
        let base = self.pool_size.clamp(1, 8);
        if self.enhanced && base < 2 { 2 } else { base }
    }

    pub fn effective_sni(&self) -> String {
        if !self.sni.trim().is_empty() {
            self.sni.trim().to_string()
        } else if !self.ws_host.trim().is_empty() {
            self.ws_host.trim().to_string()
        } else {
            self.host.trim().to_string()
        }
    }

    pub fn effective_ws_host(&self) -> String {
        if !self.ws_host.trim().is_empty() {
            self.ws_host.trim().to_string()
        } else if !self.sni.trim().is_empty() {
            self.sni.trim().to_string()
        } else {
            self.host.trim().to_string()
        }
    }

    pub fn effective_tls_fragment(&self) -> Option<(usize, u8)> {
        if !self.tls_fragment_enabled {
            return None;
        }
        Some((self.tls_fragment_size.clamp(10, 256), self.tls_fragment_count.clamp(1, 20)))
    }

    pub fn parsed_proxy(&self) -> Option<ParsedProxy> {
        self.parsed_proxies().into_iter().next()
    }

    pub fn parsed_proxies(&self) -> Vec<ParsedProxy> {
        let raw = self.proxy.trim();
        if raw.is_empty() {
            return Vec::new();
        }
        let default_port = if self.transport_mode.contains("ssl") { 443 } else { 80 };
        let mut out = Vec::new();
        for token in raw.split(|c| c == ',' || c == ';' || c == '\n') {
            let item = token.trim();
            if item.is_empty() {
                continue;
            }
            let cleaned = item
                .strip_prefix("http://")
                .or_else(|| item.strip_prefix("https://"))
                .unwrap_or(item);
            let (host_part, auth) = if let Some((left, right)) = cleaned.split_once('@') {
                let left_is_host_port = parse_host_port(left, default_port).1;
                let right_is_host_port = parse_host_port(right, default_port).1;
                if left_is_host_port && !right_is_host_port {
                    (left, Some(right.to_string()))
                } else {
                    (right, Some(left.to_string()))
                }
            } else {
                (cleaned, None)
            };
            let ((host, port), _) = parse_host_port(host_part, default_port);
            if !host.is_empty() {
                out.push(ParsedProxy { host, port, auth });
            }
        }
        out
    }

    pub fn dial_hosts(&self) -> Vec<(String, u16)> {
        let mut out = Vec::new();
        for token in self.host.split(|c| c == ',' || c == ';' || c == '\n') {
            let item = token.trim();
            if item.is_empty() {
                continue;
            }
            let ((h, p), _) = parse_host_port(item, self.port);
            if !h.is_empty() {
                out.push((h, p));
            }
        }
        if out.is_empty() && !self.host.trim().is_empty() {
            out.push((self.host.trim().to_string(), self.port));
        }
        out
    }
}

fn parse_host_port(input: &str, default_port: u16) -> ((String, u16), bool) {
    let trimmed = input.trim();
    if let Some(rest) = trimmed.strip_prefix('[') {
        if let Some((ip, after)) = rest.split_once(']') {
            if let Some(port_str) = after.strip_prefix(':') {
                if let Ok(port) = port_str.parse::<u16>() {
                    return ((ip.to_string(), port), true);
                }
            }
            return ((ip.to_string(), default_port), false);
        }
    }
    if let Some((h, p)) = trimmed.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return ((h.trim().to_string(), port), true);
        }
    }
    ((trimmed.to_string(), default_port), false)
}
