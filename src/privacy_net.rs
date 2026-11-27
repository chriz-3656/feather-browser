//! Private-window-only network anonymity, proxy/Tor routing, IP rotation, and encrypted DNS.
//!
//! Normal browser windows bypass this module completely so baseline speed and memory stay
//! unchanged. When a Private Window (`Ctrl+Shift+N`) configures Tor, a custom SOCKS5/HTTP proxy,
//! or Encrypted DNS (`DoH`), [`PrivateProxyRelay`] provides a lightweight local SOCKS5 endpoint on
//! `127.0.0.1` that handles remote DNS (`ATYP = 0x03`), SOCKS5 circuit isolation for Tor exit IP
//! rotation, HTTP `CONNECT` tunneling, and cached `DoH` resolution without heavy async crates.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};

const DNS_CACHE_TTL: Duration = Duration::from_secs(180);
const IO_TIMEOUT: Duration = Duration::from_secs(15);
const DOH_TIMEOUT_SECS: &str = "3";

/// Proxy routing mode applied exclusively to Private Windows (`Ctrl+Shift+N`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PrivateProxyMode {
    /// Direct connection (or local `DoH` relay when a `DoH` provider is enabled).
    #[default]
    Direct,
    /// Route through a Tor SOCKS5 proxy (default `127.0.0.1:9050`) with isolation credentials.
    Tor,
    /// Route through a user-supplied SOCKS5 proxy.
    Socks5,
    /// Route through a user-supplied HTTP `CONNECT` proxy.
    Http,
}

impl PrivateProxyMode {
    /// Stable lowercase identifier used in JSON settings and UI selects.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Tor => "tor",
            Self::Socks5 => "socks5",
            Self::Http => "http",
        }
    }

    /// Parse a serialized proxy mode string cleanly, defaulting to [`Self::Direct`].
    #[must_use]
    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "tor" => Self::Tor,
            "socks5" => Self::Socks5,
            "http" => Self::Http,
            _ => Self::Direct,
        }
    }
}

/// Encrypted DNS-over-HTTPS resolver preset for Private Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DohProvider {
    /// Use system / upstream proxy DNS resolution (recommended when Tor is active).
    #[default]
    Off,
    /// Cloudflare `DoH` JSON endpoint (`https://1.1.1.1/dns-query`).
    Cloudflare,
    /// Quad9 `DoH` JSON endpoint (`https://9.9.9.9:5053/dns-query`).
    Quad9,
    /// User-specified `DoH` endpoint supporting `application/dns-json`.
    Custom,
}

impl DohProvider {
    /// Stable lowercase identifier used in JSON settings and UI selects.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Cloudflare => "cloudflare",
            Self::Quad9 => "quad9",
            Self::Custom => "custom",
        }
    }

    /// Parse a serialized `DoH` preset string cleanly, defaulting to [`Self::Off`].
    #[must_use]
    pub fn from_key(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "cloudflare" => Self::Cloudflare,
            "quad9" => Self::Quad9,
            "custom" => Self::Custom,
            _ => Self::Off,
        }
    }
}

/// Network anonymity and DNS configuration scoped to Private Windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivateNetworkConfig {
    /// Proxy/Tor routing mode for Private Windows.
    #[serde(default)]
    pub proxy_mode: PrivateProxyMode,
    /// Upstream proxy host (defaults to `127.0.0.1` for Tor).
    #[serde(default = "default_proxy_host")]
    pub proxy_host: String,
    /// Upstream proxy port (defaults to `9050` for Tor).
    #[serde(default = "default_tor_port")]
    pub proxy_port: u16,
    /// Optional Tor `ControlPort` used for `SIGNAL NEWNYM` circuit renewal (defaults to `9051`).
    #[serde(default = "default_tor_control_port")]
    pub tor_control_port: u16,
    /// Encrypted DNS-over-HTTPS provider for direct Private connections.
    #[serde(default)]
    pub doh_provider: DohProvider,
    /// Custom HTTPS `DoH` JSON endpoint when `doh_provider == DohProvider::Custom`.
    #[serde(default)]
    pub doh_custom_url: String,
    /// Disable WebRTC in Private Windows to prevent real local/WAN IP leaks.
    #[serde(default = "default_true")]
    pub block_webrtc: bool,
}

fn default_proxy_host() -> String {
    "127.0.0.1".to_string()
}

const fn default_tor_port() -> u16 {
    9050
}

const fn default_tor_control_port() -> u16 {
    9051
}

const fn default_true() -> bool {
    true
}

impl Default for PrivateNetworkConfig {
    fn default() -> Self {
        Self {
            proxy_mode: PrivateProxyMode::Direct,
            proxy_host: default_proxy_host(),
            proxy_port: default_tor_port(),
            tor_control_port: default_tor_control_port(),
            doh_provider: DohProvider::Off,
            doh_custom_url: String::new(),
            block_webrtc: true,
        }
    }
}

impl PrivateNetworkConfig {
    /// Normalize host/port/DoH values into safe bounded defaults.
    pub fn sanitize(&mut self) {
        let trimmed_host = self.proxy_host.trim();
        if trimmed_host.is_empty() || trimmed_host.chars().any(char::is_whitespace) {
            self.proxy_host = default_proxy_host();
        } else {
            self.proxy_host = trimmed_host.to_string();
        }
        if self.proxy_port == 0 {
            self.proxy_port = default_tor_port();
        }
        if self.tor_control_port == 0 {
            self.tor_control_port = default_tor_control_port();
        }
        self.doh_custom_url = self.doh_custom_url.trim().to_string();
        if self.doh_provider == DohProvider::Custom && !self.doh_custom_url.starts_with("https://")
        {
            self.doh_provider = DohProvider::Off;
            self.doh_custom_url.clear();
        }
    }

    /// Returns `true` when Private Windows should route via [`PrivateProxyRelay`].
    #[must_use]
    pub const fn needs_local_relay(&self) -> bool {
        !matches!(self.proxy_mode, PrivateProxyMode::Direct)
            || !matches!(self.doh_provider, DohProvider::Off)
    }

    /// Resolve the active `DoH` endpoint URL, or `None` when disabled or routed via Tor/proxy.
    #[must_use]
    pub fn active_doh_url(&self) -> Option<&str> {
        if !matches!(self.proxy_mode, PrivateProxyMode::Direct) {
            // Proxy/Tor resolves domains remotely to avoid leaking clearnet DNS queries.
            return None;
        }
        match self.doh_provider {
            DohProvider::Off => None,
            DohProvider::Cloudflare => Some("https://1.1.1.1/dns-query"),
            DohProvider::Quad9 => Some("https://9.9.9.9:5053/dns-query"),
            DohProvider::Custom => (!self.doh_custom_url.is_empty()).then_some(&self.doh_custom_url),
        }
    }

    /// Format a short badge label describing the active Private network route.
    #[must_use]
    pub fn badge_label(&self, circuit_generation: u64) -> String {
        match self.proxy_mode {
            PrivateProxyMode::Tor => format!("Tor c#{circuit_generation}"),
            PrivateProxyMode::Socks5 => format!("SOCKS5 c#{circuit_generation}"),
            PrivateProxyMode::Http => "HTTP Proxy".to_string(),
            PrivateProxyMode::Direct => match self.doh_provider {
                DohProvider::Off => String::new(),
                DohProvider::Cloudflare => "DoH 1.1.1.1".to_string(),
                DohProvider::Quad9 => "DoH Quad9".to_string(),
                DohProvider::Custom => "DoH Custom".to_string(),
            },
        }
    }
}

/// Target address extracted from a SOCKS5 `CONNECT` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocksTarget {
    /// Raw IP socket address.
    Ip(IpAddr, u16),
    /// Domain name preserved intact for remote DNS (`Tor` / upstream `SOCKS5` / `DoH`).
    Domain(String, u16),
}

impl SocksTarget {
    /// Format `"host:port"` cleanly, bracketing IPv6 addresses.
    #[must_use]
    pub fn host_port_string(&self) -> String {
        match self {
            Self::Ip(IpAddr::V6(v6), port) => format!("[{v6}]:{port}"),
            Self::Ip(ip, port) => format!("{ip}:{port}"),
            Self::Domain(host, port) => format!("{host}:{port}"),
        }
    }
}

type DnsCache = Arc<Mutex<HashMap<String, (IpAddr, Instant)>>>;

/// In-process local SOCKS5 relay used strictly by Private Windows.
///
/// Lazy initialization ensures zero background threads or sockets are created while only
/// standard browser windows are open or when Private Windows run in direct mode without `DoH`.
pub struct PrivateProxyRelay {
    config: Arc<RwLock<PrivateNetworkConfig>>,
    generation: Arc<AtomicU64>,
    dns_cache: DnsCache,
    local_port: Option<u16>,
    running: Arc<AtomicBool>,
}

impl PrivateProxyRelay {
    /// Create a relay controller initialized with `initial` settings without starting threads yet.
    #[must_use]
    pub fn new(initial: PrivateNetworkConfig) -> Self {
        Self {
            config: Arc::new(RwLock::new(initial)),
            generation: Arc::new(AtomicU64::new(1)),
            dns_cache: Arc::new(Mutex::new(HashMap::new())),
            local_port: None,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Update live Private-window network config (flushing cached DNS when `DoH` settings change).
    pub fn update_config(&mut self, mut next: PrivateNetworkConfig) {
        next.sanitize();
        if let Ok(mut guard) = self.config.write() {
            if guard.doh_provider != next.doh_provider
                || guard.doh_custom_url != next.doh_custom_url
            {
                if let Ok(mut cache) = self.dns_cache.lock() {
                    cache.clear();
                }
            }
            *guard = next;
        }
    }

    /// Return the current circuit isolation counter (`c#1`, `c#2`, ...).
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// Rotate Private-window exit identity (`IsolateSOCKSAuth` generation + Tor `SIGNAL NEWNYM`).
    #[must_use]
    pub fn rotate_identity(&self) -> u64 {
        let next = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        if let Ok(guard) = self.config.read() {
            if matches!(guard.proxy_mode, PrivateProxyMode::Tor) {
                let addr = format!("{}:{}", guard.proxy_host, guard.tor_control_port);
                let _ = send_tor_newnym(&addr);
            }
        }
        next
    }

    /// Ensure the relay listener is started if required by `config`, and return `wry::ProxyConfig`.
    pub fn wry_proxy_config(&mut self) -> Option<wry::ProxyConfig> {
        let needs = self.config.read().is_ok_and(|c| c.needs_local_relay());
        if !needs {
            return None;
        }
        let port = self.ensure_started()?;
        Some(wry::ProxyConfig::Socks5(wry::ProxyEndpoint {
            host: "127.0.0.1".to_string(),
            port: port.to_string(),
        }))
    }

    fn ensure_started(&mut self) -> Option<u16> {
        if let Some(p) = self.local_port {
            return Some(p);
        }
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(err) => {
                tracing::warn!(%err, "Failed to bind PrivateProxyRelay on loopback");
                return None;
            }
        };
        let port = listener.local_addr().ok()?.port();
        if listener.set_nonblocking(true).is_err() {
            return None;
        }
        self.local_port = Some(port);
        self.running.store(true, Ordering::Relaxed);

        let running = Arc::clone(&self.running);
        let cfg = Arc::clone(&self.config);
        let generation = Arc::clone(&self.generation);
        let dns_cache = Arc::clone(&self.dns_cache);

        thread::Builder::new()
            .name("feather-priv-relay".to_string())
            .spawn(move || {
                tracing::info!(port, "Started PrivateProxyRelay SOCKS5 listener");
                while running.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let cfg_c = Arc::clone(&cfg);
                            let gen_c = Arc::clone(&generation);
                            let cache_c = Arc::clone(&dns_cache);
                            thread::spawn(move || {
                                if let Err(err) =
                                    handle_socks_client(stream, &cfg_c, &gen_c, &cache_c)
                                {
                                    tracing::debug!(%err, "PrivateProxyRelay client ended");
                                }
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(15));
                        }
                        Err(err) => {
                            tracing::warn!(%err, "PrivateProxyRelay accept error");
                            thread::sleep(Duration::from_millis(50));
                        }
                    }
                }
            })
            .ok()?;

        Some(port)
    }
}

impl Drop for PrivateProxyRelay {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

fn send_tor_newnym(control_addr: &str) -> std::io::Result<()> {
    let addr: SocketAddr = control_addr
        .parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(450))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(450)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(450)));
    stream.write_all(b"AUTHENTICATE \"\"\r\nSIGNAL NEWNYM\r\nQUIT\r\n")?;
    let mut buf = [0_u8; 128];
    let _ = stream.read(&mut buf);
    Ok(())
}

fn handle_socks_client(
    mut client: TcpStream,
    cfg: &Arc<RwLock<PrivateNetworkConfig>>,
    generation: &Arc<AtomicU64>,
    dns_cache: &DnsCache,
) -> std::io::Result<()> {
    let _ = client.set_nodelay(true);
    let _ = client.set_read_timeout(Some(IO_TIMEOUT));
    let _ = client.set_write_timeout(Some(IO_TIMEOUT));

    // 1. SOCKS5 client greeting: VER(1) NMETHODS(1) METHODS(N)
    let mut hdr = [0_u8; 2];
    client.read_exact(&mut hdr)?;
    if hdr[0] != 0x05 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Unsupported SOCKS version",
        ));
    }
    let mut methods = vec![0_u8; hdr[1] as usize];
    client.read_exact(&mut methods)?;
    client.write_all(&[0x05, 0x00])?;

    // 2. SOCKS5 request: VER CMD RSV ATYP DST.ADDR DST.PORT
    let target = read_socks5_request(&mut client)?;
    let snapshot = cfg
        .read()
        .map_or_else(|_| PrivateNetworkConfig::default(), |c| c.clone());
    let cur_gen = generation.load(Ordering::Relaxed);

    let upstream = match connect_upstream(&snapshot, &target, cur_gen, dns_cache) {
        Ok(s) => s,
        Err(err) => {
            let _ = client.write_all(&[0x05, 0x05, 0x00, 0x01, 0, 0, 0, 0, 0, 0]);
            return Err(err);
        }
    };

    client.write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])?;
    splice_bidirectional(client, upstream);
    Ok(())
}

fn read_socks5_request(client: &mut TcpStream) -> std::io::Result<SocksTarget> {
    let mut req = [0_u8; 4];
    client.read_exact(&mut req)?;
    if req[0] != 0x05 || req[1] != 0x01 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Only SOCKS5 CONNECT is supported",
        ));
    }
    let target = match req[3] {
        0x01 => {
            let mut b = [0_u8; 4];
            client.read_exact(&mut b)?;
            let port = read_u16_be(client)?;
            SocksTarget::Ip(IpAddr::V4(Ipv4Addr::from(b)), port)
        }
        0x04 => {
            let mut b = [0_u8; 16];
            client.read_exact(&mut b)?;
            let port = read_u16_be(client)?;
            SocksTarget::Ip(IpAddr::V6(Ipv6Addr::from(b)), port)
        }
        0x03 => {
            let mut len_buf = [0_u8; 1];
            client.read_exact(&mut len_buf)?;
            let mut dom = vec![0_u8; len_buf[0] as usize];
            client.read_exact(&mut dom)?;
            let host = String::from_utf8(dom)
                .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "Bad domain"))?;
            let port = read_u16_be(client)?;
            SocksTarget::Domain(host, port)
        }
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unsupported ATYP",
            ));
        }
    };
    Ok(target)
}

fn read_u16_be(r: &mut TcpStream) -> std::io::Result<u16> {
    let mut p = [0_u8; 2];
    r.read_exact(&mut p)?;
    Ok(u16::from_be_bytes(p))
}

fn connect_upstream(
    cfg: &PrivateNetworkConfig,
    target: &SocksTarget,
    circuit_gen: u64,
    dns_cache: &DnsCache,
) -> std::io::Result<TcpStream> {
    match cfg.proxy_mode {
        PrivateProxyMode::Tor | PrivateProxyMode::Socks5 => {
            let proxy_addr = format!("{}:{}", cfg.proxy_host, cfg.proxy_port);
            let isolate = matches!(cfg.proxy_mode, PrivateProxyMode::Tor) || circuit_gen > 1;
            connect_via_upstream_socks5(&proxy_addr, target, isolate, circuit_gen)
        }
        PrivateProxyMode::Http => {
            let proxy_addr = format!("{}:{}", cfg.proxy_host, cfg.proxy_port);
            connect_via_http_proxy(&proxy_addr, target)
        }
        PrivateProxyMode::Direct => connect_direct_with_doh(cfg, target, dns_cache),
    }
}

fn connect_via_upstream_socks5(
    proxy_addr: &str,
    target: &SocksTarget,
    isolate_auth: bool,
    circuit_gen: u64,
) -> std::io::Result<TcpStream> {
    let mut sock = connect_host_port(proxy_addr)?;
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(IO_TIMEOUT));
    let _ = sock.set_write_timeout(Some(IO_TIMEOUT));

    if isolate_auth {
        sock.write_all(&[0x05, 0x02, 0x02, 0x00])?;
    } else {
        sock.write_all(&[0x05, 0x01, 0x00])?;
    }

    let mut chosen = [0_u8; 2];
    sock.read_exact(&mut chosen)?;
    if chosen[0] != 0x05 || chosen[1] == 0xFF {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "Upstream SOCKS5 rejected auth methods",
        ));
    }
    if chosen[1] == 0x02 {
        let cred = format!("feather_{circuit_gen}");
        let cred_bytes = cred.as_bytes();
        let len = u8::try_from(cred_bytes.len()).unwrap_or(16);
        let mut auth = Vec::with_capacity(3 + 2 * (len as usize));
        auth.push(0x01);
        auth.push(len);
        auth.extend_from_slice(&cred_bytes[..len as usize]);
        auth.push(len);
        auth.extend_from_slice(&cred_bytes[..len as usize]);
        sock.write_all(&auth)?;
        let mut ack = [0_u8; 2];
        sock.read_exact(&mut ack)?;
        if ack[1] != 0x00 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Upstream SOCKS5 rejected isolation credentials",
            ));
        }
    }

    let mut connect_pkt = vec![0x05, 0x01, 0x00];
    match target {
        SocksTarget::Ip(IpAddr::V4(v4), port) => {
            connect_pkt.push(0x01);
            connect_pkt.extend_from_slice(&v4.octets());
            connect_pkt.extend_from_slice(&port.to_be_bytes());
        }
        SocksTarget::Ip(IpAddr::V6(v6), port) => {
            connect_pkt.push(0x04);
            connect_pkt.extend_from_slice(&v6.octets());
            connect_pkt.extend_from_slice(&port.to_be_bytes());
        }
        SocksTarget::Domain(host, port) => {
            let hb = host.as_bytes();
            let len = u8::try_from(hb.len()).map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "Domain exceeds 255 bytes")
            })?;
            connect_pkt.push(0x03);
            connect_pkt.push(len);
            connect_pkt.extend_from_slice(hb);
            connect_pkt.extend_from_slice(&port.to_be_bytes());
        }
    }
    sock.write_all(&connect_pkt)?;

    let mut rep = [0_u8; 4];
    sock.read_exact(&mut rep)?;
    if rep[0] != 0x05 || rep[1] != 0x00 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("Upstream SOCKS5 CONNECT error code {}", rep[1]),
        ));
    }
    match rep[3] {
        0x01 => {
            let mut b = [0_u8; 6];
            sock.read_exact(&mut b)?;
        }
        0x04 => {
            let mut b = [0_u8; 18];
            sock.read_exact(&mut b)?;
        }
        0x03 => {
            let mut l = [0_u8; 1];
            sock.read_exact(&mut l)?;
            let mut b = vec![0_u8; l[0] as usize + 2];
            sock.read_exact(&mut b)?;
        }
        _ => {}
    }
    Ok(sock)
}

fn connect_via_http_proxy(proxy_addr: &str, target: &SocksTarget) -> std::io::Result<TcpStream> {
    let mut sock = connect_host_port(proxy_addr)?;
    let _ = sock.set_nodelay(true);
    let _ = sock.set_read_timeout(Some(IO_TIMEOUT));
    let _ = sock.set_write_timeout(Some(IO_TIMEOUT));

    let hp = target.host_port_string();
    let req = format!("CONNECT {hp} HTTP/1.1\r\nHost: {hp}\r\nProxy-Connection: keep-alive\r\n\r\n");
    sock.write_all(req.as_bytes())?;

    let mut buf = [0_u8; 2048];
    let mut total = 0;
    loop {
        if total >= buf.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP proxy response too large",
            ));
        }
        let n = sock.read(&mut buf[total..])?;
        if n == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "HTTP proxy closed before CONNECT reply",
            ));
        }
        total += n;
        if buf[..total].windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    let head = String::from_utf8_lossy(&buf[..total]);
    let status_ok = head
        .lines()
        .next()
        .is_some_and(|line| line.contains(" 200"));
    if !status_ok {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            "HTTP proxy CONNECT failed",
        ));
    }
    Ok(sock)
}

fn connect_direct_with_doh(
    cfg: &PrivateNetworkConfig,
    target: &SocksTarget,
    dns_cache: &DnsCache,
) -> std::io::Result<TcpStream> {
    match target {
        SocksTarget::Ip(ip, port) => {
            let sock = TcpStream::connect_timeout(&SocketAddr::new(*ip, *port), IO_TIMEOUT)?;
            let _ = sock.set_nodelay(true);
            Ok(sock)
        }
        SocksTarget::Domain(host, port) => {
            if let Some(doh_url) = cfg.active_doh_url() {
                if !host.eq_ignore_ascii_case("localhost") && !is_local_domain(host) {
                    if let Some(ip) = lookup_doh_cached(host, doh_url, dns_cache) {
                        if let Ok(sock) =
                            TcpStream::connect_timeout(&SocketAddr::new(ip, *port), IO_TIMEOUT)
                        {
                            let _ = sock.set_nodelay(true);
                            return Ok(sock);
                        }
                    }
                }
            }
            let addr = format!("{host}:{port}");
            connect_host_port(&addr)
        }
    }
}

fn is_local_domain(host: &str) -> bool {
    std::path::Path::new(host)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("local"))
}

fn connect_host_port(addr: &str) -> std::io::Result<TcpStream> {
    let mut last_err = None;
    for resolved in addr.to_socket_addrs()? {
        match TcpStream::connect_timeout(&resolved, IO_TIMEOUT) {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                return Ok(s);
            }
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::AddrNotAvailable, "No resolved address")
    }))
}

fn lookup_doh_cached(host: &str, doh_url: &str, dns_cache: &DnsCache) -> Option<IpAddr> {
    let key = host.to_ascii_lowercase();
    if let Ok(cache) = dns_cache.lock() {
        if let Some((ip, expires)) = cache.get(&key) {
            if Instant::now() < *expires {
                return Some(*ip);
            }
        }
    }

    let ip = query_doh_json(host, doh_url)?;
    if let Ok(mut cache) = dns_cache.lock() {
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(key, (ip, Instant::now() + DNS_CACHE_TTL));
    }
    Some(ip)
}

fn query_doh_json(host: &str, doh_url: &str) -> Option<IpAddr> {
    let sep = if doh_url.contains('?') { '&' } else { '?' };
    let url = format!("{doh_url}{sep}name={host}&type=A");
    let out = Command::new("curl")
        .args([
            "-fsS",
            "--max-time",
            DOH_TIMEOUT_SECS,
            "-H",
            "accept: application/dns-json",
            &url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let body = String::from_utf8(out.stdout).ok()?;
    parse_doh_json_ip(&body)
}

/// Extract the first resolved `A` or `AAAA` IP address from a `DoH` `application/dns-json` response.
#[must_use]
pub fn parse_doh_json_ip(json_body: &str) -> Option<IpAddr> {
    let v: serde_json::Value = serde_json::from_str(json_body).ok()?;
    let answers = v.get("Answer")?.as_array()?;
    for ans in answers {
        let rr_type = ans.get("type").and_then(serde_json::Value::as_u64);
        if matches!(rr_type, Some(1 | 28)) {
            if let Some(data) = ans.get("data").and_then(serde_json::Value::as_str) {
                if let Ok(ip) = data.trim().parse::<IpAddr>() {
                    return Some(ip);
                }
            }
        }
    }
    None
}

fn splice_bidirectional(a: TcpStream, b: TcpStream) {
    let (Ok(mut a_r), Ok(mut b_w)) = (a.try_clone(), b.try_clone()) else {
        return;
    };
    let mut a_w = a;
    let mut b_r = b;

    let t1 = thread::spawn(move || {
        let _ = std::io::copy(&mut a_r, &mut b_w);
        let _ = b_w.shutdown(Shutdown::Write);
    });
    let _ = std::io::copy(&mut b_r, &mut a_w);
    let _ = a_w.shutdown(Shutdown::Write);
    let _ = t1.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_doh_json_extracts_a_record() {
        let sample = r#"{
            "Status": 0,
            "Answer": [
                {"name": "example.com.", "type": 5, "TTL": 60, "data": "alias.example.net."},
                {"name": "alias.example.net.", "type": 1, "TTL": 300, "data": "93.184.216.34"}
            ]
        }"#;
        assert_eq!(
            parse_doh_json_ip(sample),
            Some("93.184.216.34".parse::<IpAddr>().unwrap())
        );
        assert_eq!(parse_doh_json_ip("{}"), None);
    }

    #[test]
    fn sanitize_and_badges_behave_consistently() {
        let mut cfg = PrivateNetworkConfig {
            proxy_mode: PrivateProxyMode::Tor,
            proxy_host: "  ".to_string(),
            proxy_port: 0,
            tor_control_port: 0,
            doh_provider: DohProvider::Custom,
            doh_custom_url: "http://insecure.example/dns".to_string(),
            block_webrtc: true,
        };
        cfg.sanitize();
        assert_eq!(cfg.proxy_host, "127.0.0.1");
        assert_eq!(cfg.proxy_port, 9050);
        assert_eq!(cfg.tor_control_port, 9051);
        assert_eq!(cfg.doh_provider, DohProvider::Off);
        assert_eq!(cfg.badge_label(3), "Tor c#3");
        assert!(cfg.needs_local_relay());
    }

    #[test]
    fn socks5_relay_forwards_and_rotates_tor_isolation_credentials() {
        // 1. Mock backend echo server
        let backend = TcpListener::bind("127.0.0.1:0").unwrap();
        let backend_port = backend.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in backend.incoming().flatten().take(2) {
                let mut s = stream;
                let mut buf = [0_u8; 64];
                if let Ok(n) = s.read(&mut buf) {
                    let _ = s.write_all(&buf[..n]);
                }
            }
        });

        // 2. Mock upstream Tor SOCKS5 server recording received usernames
        let seen_users: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let seen_c = Arc::clone(&seen_users);
        let upstream = TcpListener::bind("127.0.0.1:0").unwrap();
        let up_port = upstream.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in upstream.incoming().flatten().take(2) {
                let mut cli = stream;
                let mut hdr = [0_u8; 2];
                cli.read_exact(&mut hdr).unwrap();
                let mut methods = vec![0_u8; hdr[1] as usize];
                cli.read_exact(&mut methods).unwrap();
                // Require SOCKS5 user/pass auth (0x02)
                cli.write_all(&[0x05, 0x02]).unwrap();
                let mut v = [0_u8; 2];
                cli.read_exact(&mut v).unwrap();
                let mut u = vec![0_u8; v[1] as usize];
                cli.read_exact(&mut u).unwrap();
                let mut plen = [0_u8; 1];
                cli.read_exact(&mut plen).unwrap();
                let mut p = vec![0_u8; plen[0] as usize];
                cli.read_exact(&mut p).unwrap();
                seen_c
                    .lock()
                    .unwrap()
                    .push(String::from_utf8(u).unwrap());
                cli.write_all(&[0x01, 0x00]).unwrap();

                let target = read_socks5_request(&mut cli).unwrap();
                let _ = target;
                let target_sock = TcpStream::connect(("127.0.0.1", backend_port)).unwrap();
                cli.write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
                    .unwrap();
                splice_bidirectional(cli, target_sock);
            }
        });

        let mut relay = PrivateProxyRelay::new(PrivateNetworkConfig {
            proxy_mode: PrivateProxyMode::Tor,
            proxy_host: "127.0.0.1".to_string(),
            proxy_port: up_port,
            tor_control_port: 65500,
            doh_provider: DohProvider::Off,
            doh_custom_url: String::new(),
            block_webrtc: true,
        });
        let wry::ProxyConfig::Socks5(ep) = relay.wry_proxy_config().expect("relay enabled") else {
            panic!("expected socks5 proxy config");
        };
        let relay_port: u16 = ep.port.parse().unwrap();

        let call_once = |msg: &[u8]| {
            let mut s = TcpStream::connect(("127.0.0.1", relay_port)).unwrap();
            s.write_all(&[0x05, 0x01, 0x00]).unwrap();
            let mut m = [0_u8; 2];
            s.read_exact(&mut m).unwrap();
            let host = b"onion.example";
            let mut req = vec![0x05, 0x01, 0x00, 0x03, u8::try_from(host.len()).unwrap()];
            req.extend_from_slice(host);
            req.extend_from_slice(&backend_port.to_be_bytes());
            s.write_all(&req).unwrap();
            let mut rep = [0_u8; 10];
            s.read_exact(&mut rep).unwrap();
            assert_eq!(rep[1], 0x00);
            s.write_all(msg).unwrap();
            let mut out = vec![0_u8; msg.len()];
            s.read_exact(&mut out).unwrap();
            assert_eq!(out.as_slice(), msg);
        };

        call_once(b"circuit1");
        assert_eq!(relay.rotate_identity(), 2);
        call_once(b"circuit2");

        let users = seen_users.lock().unwrap().clone();
        assert_eq!(users, vec!["feather_1".to_string(), "feather_2".to_string()]);
    }
}
