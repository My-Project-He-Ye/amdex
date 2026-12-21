// AMDEX Channels: Telegram Bot API bridge, WhatsApp Business test send,
// and the Connection Helper (proxy jugaar for regions where Telegram is blocked).
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

static TELEGRAM_RUNNING: AtomicBool = AtomicBool::new(false);
static TELEGRAM_STOP: AtomicBool = AtomicBool::new(false);
static TOR_CHILD: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);
static SINGBOX_CHILD: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);
/// Proxy Chain: the SOCKS port panes currently use (9050 Tor, 9051 WARP backup).
static ACTIVE_PROXY_PORT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(9050);

/// Stop every VPN engine and wait until port 9050 is free. Switching engines
/// without this leaves the old engine holding the port and the new one dies.
async fn kill_all_engines() {
  {
    let mut guard = SINGBOX_CHILD.lock().unwrap();
    if let Some(mut child) = guard.take() {
      let _ = child.kill();
      let _ = child.wait();
    }
  }
  {
    let mut guard = TOR_CHILD.lock().unwrap();
    if let Some(mut child) = guard.take() {
      let _ = child.kill();
      let _ = child.wait();
    }
  }
  for _ in 0..20 {
    if std::net::TcpStream::connect("127.0.0.1:9050").is_err() {
      break;
    }
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
  }
}

fn find_vpn_binary(app: &AppHandle, name: &str) -> Option<std::path::PathBuf> {
  let mut candidates: Vec<std::path::PathBuf> = Vec::new();
  if let Ok(res) = app.path().resource_dir() {
    candidates.push(res.join("vpn").join(name));
    candidates.push(res.join("resources").join("vpn").join(name));
    candidates.push(res.join(name));
  }
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      candidates.push(dir.join("vpn").join(name));
      candidates.push(dir.join("resources").join("vpn").join(name));
      candidates.push(dir.join(name));
    }
  }
  candidates.into_iter().find(|p| p.exists())
}

fn parse_wg_config(text: &str) -> Result<serde_json::Value, String> {
  let mut private_key = String::new();
  let mut address = String::new();
  let mut public_key = String::new();
  let mut endpoint = String::new();
  let mut reserved: Vec<u8> = Vec::new();
  let mut preshared = String::new();
  for line in text.lines() {
    let line = line.trim();
    if let Some((k, v)) = line.split_once('=') {
      let v = v.trim().to_string();
      match k.trim() {
        "PrivateKey" => private_key = v,
        "Address" => address = v,
        "PublicKey" => public_key = v,
        "Endpoint" => endpoint = v,
        "PresharedKey" => preshared = v,
        "Reserved" => {
          reserved = v.split(',').filter_map(|x| x.trim().parse::<u8>().ok()).collect();
        }
        _ => {}
      }
    }
  }
  if private_key.is_empty() || public_key.is_empty() || endpoint.is_empty() {
    return Err("WireGuard config incomplete (PrivateKey/PublicKey/Endpoint missing).".to_string());
  }
  let (server, port) = endpoint
    .rsplit_once(':')
    .ok_or_else(|| "WireGuard Endpoint invalid.".to_string())?;
  let port: u16 = port.trim().parse().map_err(|_| "WireGuard Endpoint port invalid.".to_string())?;
  // sing-box WireGuard is happiest with an IP server: resolve hostnames now.
  let server_host = server.trim().trim_matches(|c| c == '[' || c == ']').to_string();
  let server_ip = if server_host.parse::<std::net::IpAddr>().is_ok() {
    server_host.clone()
  } else {
    use std::net::ToSocketAddrs;
    match (server_host.as_str(), port).to_socket_addrs() {
      Ok(mut it) => it
        .find(|a| a.is_ipv4())
        .map(|a| a.ip().to_string())
        .unwrap_or(server_host.clone()),
      Err(_) => server_host.clone(),
    }
  };
  let addrs: Vec<String> = address
    .split(',')
    .map(|a| a.trim().to_string())
    .filter(|a| !a.is_empty())
    .collect();
  let mut out = serde_json::json!({
    "type": "wireguard",
    "tag": "wg-out",
    "server": server_ip,
    "server_port": port,
    "local_address": if addrs.is_empty() { vec!["172.16.0.2/32".to_string()] } else { addrs },
    "private_key": private_key,
    "peer_public_key": public_key,
    "mtu": 1280
  });
  if reserved.len() == 3 {
    out["reserved"] = serde_json::json!(reserved);
  }
  if !preshared.is_empty() {
    out["pre_shared_key"] = serde_json::json!(preshared);
  }
  Ok(out)
}

fn singbox_config(wg_outbound: serde_json::Value, listen_port: u16) -> String {
  serde_json::json!({
    "log": { "level": "warn" },
    "dns": {
      "servers": [
        { "type": "udp", "tag": "remote", "server": "1.1.1.1", "detour": "wg-out" },
        { "type": "local", "tag": "local" }
      ],
      "final": "remote",
      "strategy": "prefer_ipv4"
    },
    "inbounds": [
      { "type": "socks", "tag": "socks-in", "listen": "127.0.0.1", "listen_port": listen_port }
    ],
    "outbounds": [wg_outbound, { "type": "direct", "tag": "direct" }],
    "route": { "final": "wg-out", "default_domain_resolver": "local" }
  })
  .to_string()
}

fn find_tor_binary(app: &AppHandle) -> Option<std::path::PathBuf> {
  let mut candidates: Vec<std::path::PathBuf> = Vec::new();
  if let Ok(res) = app.path().resource_dir() {
    candidates.push(res.join("tor").join("tor.exe"));
    candidates.push(res.join("resources").join("tor").join("tor.exe"));
    candidates.push(res.join("tor.exe"));
  }
  if let Ok(exe) = std::env::current_exe() {
    if let Some(dir) = exe.parent() {
      candidates.push(dir.join("tor").join("tor.exe"));
      candidates.push(dir.join("resources").join("tor").join("tor.exe"));
      candidates.push(dir.join("tor.exe"));
    }
  }
  candidates.into_iter().find(|p| p.exists())
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TelegramStatus {
  pub connected: bool,
  pub bot_username: String,
  pub last_error: String,
}

fn tg_client(proxy_url: &str) -> Result<reqwest::Client, String> {
  let mut builder = reqwest::Client::builder()
    .timeout(std::time::Duration::from_secs(40))
    .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36");
  let clean = proxy_url.trim();
  if !clean.is_empty() {
    let proxy = reqwest::Proxy::all(clean).map_err(|e| format!("Invalid proxy URL: {e}"))?;
    builder = builder.proxy(proxy);
  }
  builder.build().map_err(|e| e.to_string())
}

impl SessionManager {
  fn helper_proxy_for_scope(settings: &AppSettings) -> String {
    settings.helper_proxy_url.clone()
  }

  /// Apply the Connection Helper proxy to accounts in the chosen scope.
  pub async fn save_connection_helper(
    self: &Arc<Self>,
    app: &AppHandle,
    proxy_url: String,
    scope: String,
  ) -> Result<ManagerSnapshot, String> {
    let clean = proxy_url.trim().to_string();
    if !clean.is_empty() {
      // Validate early so the user gets a clear error.
      let _ = tg_client(&clean)?;
    }
    let snap = {
      let mut locked = self.inner.lock().await;
      let old_url = locked.store.settings.helper_proxy_url.clone();
      locked.store.settings.helper_proxy_url = clean.clone();
      locked.store.settings.helper_proxy_scope = scope.clone();
      let in_scope = |pid: &str| -> bool {
        match scope.as_str() {
          "all" => true,
          "messaging" => matches!(pid, "whatsapp" | "telegramweb" | "instagram"),
          "telegram" => pid == "telegramweb",
          _ => false,
        }
      };
      for acc in locked.store.accounts.iter_mut() {
        let pid = acc.provider_id.as_str().to_string();
        if in_scope(&pid) {
          acc.proxy_url = if clean.is_empty() { None } else { Some(clean.clone()) };
          acc.proxy_pool_id = None;
          acc.proxy_pool_node_id = None;
        } else if !old_url.is_empty()
          && acc.proxy_url.as_deref() == Some(old_url.as_str())
        {
          acc.proxy_url = None;
        }
      }
      locked.persist_metadata()?;
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    Ok(snap)
  }

  /// Test whether Telegram is reachable (optionally through a proxy).
  pub async fn test_connection(&self, proxy_url: String) -> Result<String, String> {
    let client = tg_client(proxy_url.trim())?;
    let started = std::time::Instant::now();
    let resp = client
      .get("https://api.telegram.org")
      .send()
      .await
      .map_err(|e| format!("Telegram unreachable: {e}"))?;
    let ms = started.elapsed().as_millis();
    Ok(format!(
      "Telegram reachable (HTTP {}, {} ms){}",
      resp.status().as_u16(),
      ms,
      if proxy_url.trim().is_empty() { " — direct" } else { " — via proxy" }
    ))
  }

  /// AMDEX Location & IP Changer: report the public IP + location (direct or via helper proxy).
  /// Multi-source fallback so one blocked provider never breaks the check.
  pub async fn ip_info(self: &Arc<Self>, via_proxy: bool) -> Result<String, String> {
    let proxy = if via_proxy {
      let locked = self.inner.lock().await;
      let p = locked.store.settings.helper_proxy_url.trim().to_string();
      if p.is_empty() { None } else { Some(p) }
    } else {
      None
    };
    let client = tg_client(proxy.as_deref().unwrap_or(""))?;
    let route = if via_proxy && proxy.is_some() { "via proxy" } else { "direct" };
    // 1) ipwho.is
    if let Ok(resp) = client.get("https://ipwho.is/").send().await {
      if resp.status().is_success() {
        if let Ok(v) = resp.json::<serde_json::Value>().await {
          let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("");
          if !ip.is_empty() {
            let country = v.get("country").and_then(|x| x.as_str()).unwrap_or("?");
            let code = v.get("country_code").and_then(|x| x.as_str()).unwrap_or("");
            let city = v.get("city").and_then(|x| x.as_str()).unwrap_or("?");
            let org = v.pointer("/connection/isp").and_then(|x| x.as_str()).unwrap_or("");
            return Ok(format!("{ip} · {city}, {country} ({code}) · {org} · {route}"));
          }
        }
      }
    }
    // 2) ipapi.co
    if let Ok(resp) = client.get("https://ipapi.co/json/").send().await {
      if resp.status().is_success() {
        if let Ok(v) = resp.json::<serde_json::Value>().await {
          let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("");
          if !ip.is_empty() {
            let country = v.get("country_name").and_then(|x| x.as_str()).unwrap_or("?");
            let code = v.get("country_code").and_then(|x| x.as_str()).unwrap_or("");
            let city = v.get("city").and_then(|x| x.as_str()).unwrap_or("?");
            let org = v.get("org").and_then(|x| x.as_str()).unwrap_or("");
            return Ok(format!("{ip} · {city}, {country} ({code}) · {org} · {route}"));
          }
        }
      }
    }
    // 3) ipify (IP only)
    if let Ok(resp) = client.get("https://api.ipify.org?format=json").send().await {
      if resp.status().is_success() {
        if let Ok(v) = resp.json::<serde_json::Value>().await {
          let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("");
          if !ip.is_empty() {
            return Ok(format!("{ip} · location unknown · {route}"));
          }
        }
      }
    }
    Err("IP check failed (all sources unreachable)".to_string())
  }

  /// Quick traffic probe through a specific SOCKS port.
  async fn probe_socks(&self, port: u16) -> Result<String, String> {
    let proxy = reqwest::Proxy::all(format!("socks5://127.0.0.1:{port}")).map_err(|e| e.to_string())?;
    let client = reqwest::Client::builder()
      .timeout(std::time::Duration::from_secs(8))
      .proxy(proxy)
      .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36")
      .build()
      .map_err(|e| e.to_string())?;
    let resp = client.get("https://api.ipify.org?format=json").send().await.map_err(|e| e.to_string())?;
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("");
    if ip.is_empty() { return Err("empty".to_string()); }
    Ok(ip.to_string())
  }

  async fn ensure_warp_profile_text(&self, app: &AppHandle) -> Result<String, String> {
    let wgcf = find_vpn_binary(app, "wgcf.exe").ok_or_else(|| "no wgcf".to_string())?;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vpn").join("warp");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let profile = dir.join("wgcf-profile.conf");
    if !profile.exists() {
      for args in [["register", "--accept-tos"].as_slice(), ["generate"].as_slice()] {
        let out = std::process::Command::new(&wgcf).args(args).current_dir(&dir).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err("wgcf failed".to_string()); }
      }
    }
    std::fs::read_to_string(&profile).map_err(|e| e.to_string())
  }

  /// Proxy Chain backup: WARP sing-box on port 9051 (best effort).
  async fn start_backup_warp(self: &Arc<Self>, app: &AppHandle) -> Result<(), String> {
    let wgcf = find_vpn_binary(app, "wgcf.exe").ok_or_else(|| "no wgcf".to_string())?;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vpn").join("warp");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let profile = dir.join("wgcf-profile.conf");
    if !profile.exists() {
      for args in [["register", "--accept-tos"].as_slice(), ["generate"].as_slice()] {
        let out = std::process::Command::new(&wgcf).args(args).current_dir(&dir).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err("wgcf failed".to_string()); }
      }
    }
    let text = std::fs::read_to_string(&profile).map_err(|e| e.to_string())?;
    let base = parse_wg_config(&text)?;
    for port_try in [2408u16, 500, 4500] {
      let mut wg = base.clone();
      wg["server_port"] = serde_json::json!(port_try);
      if self.start_singbox(app, wg, 9051).await.is_err() { continue; }
      for _ in 0..3 {
        if self.probe_socks(9051).await.is_ok() { return Ok(()); }
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
      }
    }
    Err("backup warp unreachable".to_string())
  }

  /// Proxy Chain health: keep panes on a working proxy; fail over automatically.
  /// Zoom the inner web page of one account pane (Boss: app zooms but pane didn't).
  pub async fn set_pane_zoom(&self, app: &AppHandle, provider_id: &str, uuid: &str, factor: f64) -> Result<(), String> {
    let label = {
      let locked = self.inner.lock().await;
      locked
        .warm_pool
        .values()
        .find(|e| e.account_key.provider_id.as_str() == provider_id && e.account_key.uuid == uuid)
        .map(|e| e.webview_label.clone())
    };
    let Some(label) = label else { return Ok(()); };
    if let Some(wv) = app.get_webview(&label) {
      let f = factor.clamp(0.4, 2.5);
      let js = format!("document.documentElement.style.zoom = '{f}'; if (document.body) document.body.style.zoom = '{f}';");
      let _ = wv.eval(&js);
    }
    Ok(())
  }

  /// Quota Guard: scan a pane for provider limit banners.
  pub async fn check_pane_limit(&self, app: &AppHandle, provider_id: &str, uuid: &str) -> Result<String, String> {
    let label = {
      let locked = self.inner.lock().await;
      locked
        .warm_pool
        .values()
        .find(|e| e.account_key.provider_id.as_str() == provider_id && e.account_key.uuid == uuid)
        .map(|e| e.webview_label.clone())
    };
    let Some(label) = label else { return Ok("unknown".to_string()); };
    let Some(wv) = app.get_webview(&label) else { return Ok("unknown".to_string()); };
    let js = "(() => { const t = (document.body ? document.body.innerText : '').toLowerCase(); const pats = [\"you've reached\", \"you have reached\", \"reached your limit\", \"message limit\", \"usage limit\", \"rate limit\", \"too many requests\", \"limit resets\", \"try again later\", \"quota exceeded\", \"out of messages\", \"limit reached\"]; return pats.some((p) => t.includes(p)) ? 'capped' : 'ok'; })()";
    match Self::eval_json_callback(&wv, js).await {
      Some(serde_json::Value::String(v)) => Ok(v),
      _ => Ok("unknown".to_string()),
    }
  }

  /// Lock system: hide/show all account panes (native webviews sit above DOM overlays).
  pub async fn set_panes_visible(&self, app: &AppHandle, visible: bool) -> Result<(), String> {
    let (labels, reload_label): (Vec<String>, Option<String>) = {
      let mut locked = self.inner.lock().await;
      let was_hidden = locked.panes_locked_hidden;
      locked.panes_locked_hidden = !visible;
      let labels = locked.warm_pool.values().map(|e| e.webview_label.clone()).collect();
      let reload_label = if visible && was_hidden {
        locked.active_slot.as_ref().and_then(|slot| {
          let pid = slot.account_key.provider_id.as_str();
          if pid == "whatsapp" || pid == "telegramweb" || pid == "instagram" {
            locked.warm_pool.get(&slot.account_key).map(|e| e.webview_label.clone())
          } else {
            None
          }
        })
      } else {
        None
      };
      Self::apply_desktop_layout_locked(app, &locked);
      (labels, reload_label)
    };
    for label in labels {
      if let Some(wv) = app.get_webview(&label) {
        if visible { let _ = wv.show(); } else { let _ = wv.hide(); }
      }
    }
    if let Some(label) = reload_label {
      if let Some(wv) = app.get_webview(&label) {
        let _ = wv.eval("try{location.reload()}catch(e){}");
      }
    }
    Ok(())
  }

  pub async fn proxy_chain_health(self: &Arc<Self>, app: &AppHandle) -> Result<String, String> {
    let enabled = { self.inner.lock().await.store.settings.vpn_enabled };
    if !enabled { return Ok("off".to_string()); }
    let active = ACTIVE_PROXY_PORT.load(std::sync::atomic::Ordering::SeqCst);
    if self.probe_socks(active).await.is_ok() { return Ok(format!("ok:{active}")); }
    for port in [9050u16, 9051] {
      if port == active { continue; }
      for _ in 0..3 {
        if self.probe_socks(port).await.is_ok() {
          ACTIVE_PROXY_PORT.store(port, std::sync::atomic::Ordering::SeqCst);
          let _ = self.apply_vpn_routing(app).await;
          return Ok(format!("switched:{port}"));
        }
        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
      }
    }
    let _ = self.clear_vpn_routing(app).await;
    Ok("down".to_string())
  }

  /// Fast single-source IP probe through the VPN proxy (8s timeout).
  async fn vpn_quick_ip(&self) -> Result<String, String> {
    let proxy = reqwest::Proxy::all("socks5://127.0.0.1:9050").map_err(|e| e.to_string())?;
    let client = reqwest::Client::builder()
      .timeout(std::time::Duration::from_secs(8))
      .proxy(proxy)
      .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36")
      .build()
      .map_err(|e| e.to_string())?;
    let resp = client
      .get("https://api.ipify.org?format=json")
      .send()
      .await
      .map_err(|e| format!("traffic test failed: {e}"))?;
    let v: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("");
    if ip.is_empty() {
      return Err("traffic test: empty IP".to_string());
    }
    Ok(ip.to_string())
  }

  /// Verify real traffic flows through the VPN proxy before routing any pane.
  async fn vpn_verify_traffic(self: &Arc<Self>, tries: u32) -> Result<String, String> {
    {
      let mut locked = self.inner.lock().await;
      locked.store.settings.helper_proxy_url = "socks5://127.0.0.1:9050".to_string();
    }
    let mut last = String::new();
    for _ in 0..tries {
      match self.vpn_quick_ip().await {
        Ok(_) => {
          // Full location string for display (best effort).
          return Ok(self.ip_info(true).await.unwrap_or_else(|_| "connected".to_string()));
        }
        Err(e) => {
          last = e;
          tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
        }
      }
    }
    Err(last)
  }

  /// VPN Doctor: plain-language diagnosis of every VPN piece.
  pub async fn vpn_doctor(self: &Arc<Self>, app: &AppHandle) -> Result<String, String> {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("Tor engine: {}", if find_tor_binary(app).is_some() { "✅ mila" } else { "❌ nahi mila" }));
    lines.push(format!("sing-box engine: {}", if find_vpn_binary(app, "sing-box.exe").is_some() { "✅ mila" } else { "❌ nahi mila" }));
    lines.push(format!("wgcf (WARP): {}", if find_vpn_binary(app, "wgcf.exe").is_some() { "✅ mila" } else { "❌ nahi mila" }));
    let port_busy = std::net::TcpStream::connect("127.0.0.1:9050").is_ok();
    lines.push(format!("VPN port 9050: {}", if port_busy { "🟢 engine chal raha hai" } else { "⚪ band hai (normal jab VPN off ho)" }));
    match self.ip_info(false).await {
      Ok(ip) => lines.push(format!("Aapka asal IP: {ip}")),
      Err(e) => lines.push(format!("Asal IP check: ❌ {e}")),
    }
    if port_busy {
      match self.vpn_quick_ip().await {
        Ok(ip) => lines.push(format!("VPN ke through IP: ✅ {ip} — VPN kaam kar raha hai!")),
        Err(e) => lines.push(format!("VPN traffic test: ❌ {e} — engine chal raha hai lekin traffic nahi guzar raha. WARP dobara try karein.")),
      }
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vpn");
    if let Ok(log) = std::fs::read_to_string(dir.join("sing-box.log")) {
      let tail = log.lines().rev().take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
      if !tail.trim().is_empty() {
        lines.push(format!("Engine log: {tail}"));
      }
    }
    Ok(lines.join("\n"))
  }

  pub async fn telegram_status(&self) -> TelegramStatus {
    let (token, proxy) = {
      let locked = self.inner.lock().await;
      (
        locked.store.settings.telegram_bot_token.clone(),
        Self::helper_proxy_for_scope(&locked.store.settings),
      )
    };
    if token.trim().is_empty() {
      return TelegramStatus { connected: false, bot_username: String::new(), last_error: String::new() };
    }
    match tg_client(&proxy) {
      Ok(client) => {
        let url = format!("https://api.telegram.org/bot{}/getMe", token.trim());
        match client.get(url).send().await {
          Ok(resp) => match resp.json::<serde_json::Value>().await {
            Ok(v) => {
              let name = v
                .pointer("/result/username")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string();
              TelegramStatus { connected: !name.is_empty(), bot_username: name, last_error: String::new() }
            }
            Err(e) => TelegramStatus { connected: false, bot_username: String::new(), last_error: e.to_string() },
          },
          Err(e) => TelegramStatus { connected: false, bot_username: String::new(), last_error: e.to_string() },
        }
      }
      Err(e) => TelegramStatus { connected: false, bot_username: String::new(), last_error: e },
    }
  }

  pub async fn save_telegram_settings(
    self: &Arc<Self>,
    app: &AppHandle,
    token: String,
    group_id: Option<String>,
    enabled: bool,
  ) -> Result<ManagerSnapshot, String> {
    let snap = {
      let mut locked = self.inner.lock().await;
      locked.store.settings.telegram_bot_token = token.trim().to_string();
      locked.store.settings.telegram_group_id = group_id.filter(|g| !g.trim().is_empty());
      locked.store.settings.telegram_enabled = enabled;
      locked.persist_metadata()?;
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    if enabled && !token.trim().is_empty() {
      self.start_telegram_loop(app.clone());
    } else {
      TELEGRAM_STOP.store(true, Ordering::SeqCst);
    }
    Ok(snap)
  }

  pub fn start_telegram_loop(self: &Arc<Self>, app: AppHandle) {
    if TELEGRAM_RUNNING.swap(true, Ordering::SeqCst) {
      TELEGRAM_STOP.store(false, Ordering::SeqCst);
      return;
    }
    TELEGRAM_STOP.store(false, Ordering::SeqCst);
    let manager = self.clone();
    tauri::async_runtime::spawn(async move {
      loop {
        if TELEGRAM_STOP.load(Ordering::SeqCst) {
          break;
        }
        let (token, group_id, proxy, offset) = {
          let locked = manager.inner.lock().await;
          (
            locked.store.settings.telegram_bot_token.clone(),
            locked.store.settings.telegram_group_id.clone(),
            Self::helper_proxy_for_scope(&locked.store.settings),
            locked.store.settings.telegram_update_offset,
          )
        };
        if token.trim().is_empty() {
          break;
        }
        let client = match tg_client(&proxy) {
          Ok(c) => c,
          Err(_) => {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            continue;
          }
        };
        let url = format!(
          "https://api.telegram.org/bot{}/getUpdates?timeout=25&offset={}",
          token.trim(),
          offset
        );
        let resp = client.get(&url).send().await;
        let body: serde_json::Value = match resp {
          Ok(r) => r.json().await.unwrap_or(serde_json::Value::Null),
          Err(_) => {
            tokio::time::sleep(std::time::Duration::from_secs(8)).await;
            continue;
          }
        };
        let updates = body
          .get("result")
          .and_then(|v| v.as_array())
          .cloned()
          .unwrap_or_default();
        for upd in updates {
          let update_id = upd.get("update_id").and_then(|v| v.as_i64()).unwrap_or(0);
          {
            let mut locked = manager.inner.lock().await;
            if update_id + 1 > locked.store.settings.telegram_update_offset {
              locked.store.settings.telegram_update_offset = update_id + 1;
              let _ = locked.persist_metadata();
            }
          }
          let Some(msg) = upd.get("message") else { continue };
          let chat_id = msg.pointer("/chat/id").and_then(|v| v.as_i64()).unwrap_or(0);
          let text = msg.get("text").and_then(|v| v.as_str()).unwrap_or_default().trim().to_string();
          if chat_id == 0 || text.is_empty() {
            continue;
          }
          let Some(gid) = group_id.clone() else { continue };
          let from_name = msg
            .pointer("/from/first_name")
            .and_then(|v| v.as_str())
            .unwrap_or("Telegram user");
          let content = format!("[Telegram · {from_name}] {text}");
          let mgr2 = manager.clone();
          let app2 = app.clone();
          let token2 = token.clone();
          let proxy2 = proxy.clone();
          tauri::async_runtime::spawn(async move {
            let before_ids: Vec<String> = {
              let locked = mgr2.inner.lock().await;
              locked
                .store
                .group_chats
                .iter()
                .find(|g| g.id == gid)
                .map(|g| g.messages.iter().map(|m| m.id.clone()).collect())
                .unwrap_or_default()
            };
            let sent = mgr2
              .send_group_message_inner(
                &app2,
                gid.clone(),
                content,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
              )
              .await;
            if sent.is_err() {
              return;
            }
            // Wait for the first finished AI reply, then send it back to Telegram.
            for _ in 0..90 {
              tokio::time::sleep(std::time::Duration::from_secs(2)).await;
              let reply = {
                let locked = mgr2.inner.lock().await;
                locked
                  .store
                  .group_chats
                  .iter()
                  .find(|g| g.id == gid)
                  .and_then(|g| {
                    g.messages.iter().find(|m| {
                      !before_ids.contains(&m.id)
                        && m.role != "user"
                        && !m.content.trim().is_empty()
                        && matches!(m.status, crate::storage::GroupReplyStatus::Done)
                    })
                  })
                  .map(|m| m.content.trim().to_string())
              };
              if let Some(text) = reply {
                if let Ok(client) = tg_client(&proxy2) {
                  let url = format!("https://api.telegram.org/bot{}/sendMessage", token2.trim());
                  let _ = client
                    .post(url)
                    .json(&serde_json::json!({ "chat_id": chat_id, "text": text.chars().take(4000).collect::<String>() }))
                    .send()
                    .await;
                }
                break;
              }
            }
          });
        }
      }
      TELEGRAM_RUNNING.store(false, Ordering::SeqCst);
    });
  }

  /// WhatsApp Business Cloud API: send a text message (official Meta Graph API).
  pub async fn whatsapp_send_text(
    &self,
    to_number: String,
    text: String,
  ) -> Result<String, String> {
    let (phone_id, token, proxy) = {
      let locked = self.inner.lock().await;
      (
        locked.store.settings.whatsapp_phone_number_id.clone(),
        locked.store.settings.whatsapp_access_token.clone(),
        Self::helper_proxy_for_scope(&locked.store.settings),
      )
    };
    if phone_id.trim().is_empty() || token.trim().is_empty() {
      return Err("Add your WhatsApp Phone Number ID and Access Token in Settings first.".to_string());
    }
    let client = tg_client(&proxy)?;
    let url = format!("https://graph.facebook.com/v21.0/{}/messages", phone_id.trim());
    let resp = client
      .post(url)
      .bearer_auth(token.trim())
      .json(&serde_json::json!({
        "messaging_product": "whatsapp",
        "to": to_number.trim(),
        "type": "text",
        "text": { "body": text }
      }))
      .send()
      .await
      .map_err(|e| e.to_string())?;
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if status.is_success() {
      Ok("WhatsApp message sent.".to_string())
    } else {
      Err(format!("WhatsApp API error (HTTP {}): {}", status.as_u16(), body.chars().take(300).collect::<String>()))
    }
  }

  pub async fn save_whatsapp_settings(
    self: &Arc<Self>,
    app: &AppHandle,
    phone_number_id: String,
    access_token: String,
  ) -> Result<ManagerSnapshot, String> {
    let snap = {
      let mut locked = self.inner.lock().await;
      locked.store.settings.whatsapp_phone_number_id = phone_number_id.trim().to_string();
      locked.store.settings.whatsapp_access_token = access_token.trim().to_string();
      locked.persist_metadata()?;
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    Ok(snap)
  }
  /// AMDEX VPN — ONE method, zero effort: Tor with automatic bridges.
  /// Tries direct Tor first, then Snowflake bridges (the censorship-proof
  /// transport Tor Browser uses). The user only picks a country.
  pub async fn vpn_connect(self: &Arc<Self>, app: &AppHandle, country: String) -> Result<String, String> {
    kill_all_engines().await;
    let cc = country.trim().to_lowercase();
    let tor = find_tor_binary(app).ok_or_else(|| "VPN engine is not bundled in this build.".to_string())?;
    let data_dir = app
      .path()
      .app_data_dir()
      .map_err(|e| e.to_string())?
      .join("tor-data");
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let torrc = data_dir.join("torrc");
    // Stage Tor runtime files inside the data dir and reference them with
    // RELATIVE torrc paths (Tor runs with cwd = data dir). Tor splits
    // ClientTransportPlugin and Log lines on spaces, so an absolute path
    // containing a space (e.g. C:\Users\HS LAPTOP\...) would break the
    // Snowflake bridge launch and the log file.
    let stage = |src: &std::path::Path, dst: &std::path::Path| {
      let need = match (std::fs::metadata(src), std::fs::metadata(dst)) {
        (Ok(s), Ok(d)) => s.len() != d.len(),
        (Ok(_), Err(_)) => true,
        _ => false,
      };
      if need {
        if let Some(parent) = dst.parent() {
          let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::copy(src, dst);
      }
    };
    if let Some(dir) = tor.parent() {
      stage(&dir.join("geoip"), &data_dir.join("geoip"));
      stage(&dir.join("geoip6"), &data_dir.join("geoip6"));
      stage(
        &dir.join("pluggable_transports").join("snowflake-client.exe"),
        &data_dir.join("pluggable_transports").join("snowflake-client.exe"),
      );
    }
    let snowflake = data_dir
      .join("pluggable_transports")
      .join("snowflake-client.exe");
    let snowflake = if snowflake.exists() { Some(snowflake) } else { None };
    let ice = "stun:stun.l.google.com:19302,stun:stun.antisip.com:3478,stun:stun.bluesip.net:3478,stun:stun.dus.net:3478,stun:stun.epygi.com:3478,stun:stun.sonetel.com:3478,stun:stun.uls.co.za:3478,stun:stun.voipgate.com:3478,stun:stun.voys.nl:3478";
    let bridge_fastly = format!("snowflake 192.0.2.3:80 2B280B23E1107BB62ABFC40DDCC8824814F80A72 fingerprint=2B280B23E1107BB62ABFC40DDCC8824814F80A72 url=https://snowflake-broker.torproject.net.global.prod.fastly.net/ front=cdn.sstatic.net ice={ice} utls-imitate=hellorandomizedalpn");
    let bridge_azure = format!("snowflake 192.0.2.4:80 8838024498816A039FCBBAB14E6F40A0843051FA fingerprint=8838024498816A039FCBBAB14E6F40A0843051FA url=https://snowflake-broker.azureedge.net/ fronts=ajax.aspnetcdn.com ice={ice} utls-imitate=hellorandomizedalpn");

    // (label, extra torrc lines, verify tries)
    let mut attempts: Vec<(&str, String, u32)> = vec![("Direct", String::new(), 40)];
    if snowflake.is_some() {
      let plugin = "UseBridges 1\nClientTransportPlugin snowflake exec pluggable_transports/snowflake-client.exe\n".to_string();
      attempts.push(("Snowflake bridge", format!("{plugin}Bridge {bridge_fastly}\nBridge {bridge_azure}\n"), 70));
    }

    let mut last_err = String::new();
    for (label, extra, tries) in &attempts {
      // All torrc paths are relative to the data dir (Tor's cwd), so spaces
      // in the install or profile path can never break parsing.
      let mut conf = String::from(
        "SocksPort 127.0.0.1:9050\nDataDirectory .\nClientOnly 1\nAvoidDiskWrites 1\nLog notice file tor.log\n",
      );
      if data_dir.join("geoip").exists() {
        conf.push_str("GeoIPFile geoip\n");
      }
      if data_dir.join("geoip6").exists() {
        conf.push_str("GeoIPv6File geoip6\n");
      }
      if cc.len() == 2 {
        conf.push_str(&format!("ExitNodes {{{cc}}}\nStrictNodes 0\n"));
      }
      conf.push_str(extra);
      std::fs::write(&torrc, conf).map_err(|e| e.to_string())?;
      kill_all_engines().await;
      let mut cmd = std::process::Command::new(&tor);
      cmd.current_dir(&data_dir);
      cmd.arg("-f").arg(&torrc);
      cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
      #[cfg(windows)]
      {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
      }
      match cmd.spawn() {
        Ok(child) => {
          let mut guard = TOR_CHILD.lock().unwrap();
          *guard = Some(child);
        }
        Err(e) => {
          last_err = format!("Tor start nahi hua: {e}");
          continue;
        }
      }
      // Wait for the SOCKS port, then verify REAL traffic before routing panes.
      let mut ready = false;
      for _ in 0..120 {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        if std::net::TcpStream::connect("127.0.0.1:9050").is_ok() {
          ready = true;
          break;
        }
        let alive = {
          let mut guard = TOR_CHILD.lock().unwrap();
          match guard.as_mut() {
            Some(c) => c.try_wait().map(|st| st.is_none()).unwrap_or(false),
            None => false,
          }
        };
        if !alive {
          break;
        }
      }
      if !ready {
        last_err = format!("{label}: engine start nahi hua");
        continue;
      }
      match self.vpn_verify_traffic(*tries).await {
        Ok(ip) => {
          {
            let mut locked = self.inner.lock().await;
            locked.store.settings.vpn_country = cc.clone();
            locked.store.settings.vpn_engine = "tor".to_string();
            locked.store.settings.vpn_enabled = true;
            let _ = locked.persist_metadata();
          }
          ACTIVE_PROXY_PORT.store(9050, std::sync::atomic::Ordering::SeqCst);
          self.apply_vpn_routing(app).await?;
          {
            let mgr = Arc::clone(self);
            let app2 = app.clone();
            tokio::spawn(async move { let _ = mgr.start_backup_warp(&app2).await; });
          }
          return Ok(format!(
            "AMDEX VPN connected ({}) · {ip}",
            if cc.is_empty() { "any country".to_string() } else { cc.to_uppercase() }
          ));
        }
        Err(e) => {
          last_err = format!("{label}: {e}");
          continue;
        }
      }
    }
    // Final attempt: WARP (fast, works where Tor is blocked).
    kill_all_engines().await;
    if let Ok(profile_text) = self.ensure_warp_profile_text(app).await {
      if let Ok(base) = parse_wg_config(&profile_text) {
        for port_try in [2408u16, 500, 4500, 1701] {
          let mut wg = base.clone();
          wg["server_port"] = serde_json::json!(port_try);
          kill_all_engines().await;
          if self.start_singbox(app, wg, 9050).await.is_err() { continue; }
          if let Ok(ip) = self.vpn_verify_traffic(10).await {
            {
              let mut locked = self.inner.lock().await;
              locked.store.settings.vpn_country = cc.clone();
              locked.store.settings.vpn_engine = "warp".to_string();
              locked.store.settings.vpn_enabled = true;
              let _ = locked.persist_metadata();
            }
            ACTIVE_PROXY_PORT.store(9050, std::sync::atomic::Ordering::SeqCst);
            self.apply_vpn_routing(app).await?;
            return Ok(format!("AMDEX VPN connected (WARP) · {ip}"));
          }
        }
      }
    }
    // All paths failed: never leave panes on a dead tunnel.
    kill_all_engines().await;
    {
      let mut locked = self.inner.lock().await;
      locked.store.settings.vpn_enabled = false;
      let _ = locked.persist_metadata();
    }
    let _ = self.clear_vpn_routing(app).await;
    let tail = std::fs::read_to_string(data_dir.join("tor.log"))
      .map(|t| t.lines().rev().take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | "))
      .unwrap_or_default();
    Err(format!("VPN connect nahi ho saka. {last_err} {tail} — 🩺 VPN Doctor dabayein."))
  }

  pub async fn vpn_disconnect(self: &Arc<Self>, app: &AppHandle) -> Result<String, String> {
    {
      let mut guard = SINGBOX_CHILD.lock().unwrap();
      if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
      }
    }
    {
      let mut guard = TOR_CHILD.lock().unwrap();
      if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
      }
    }
    {
      let mut locked = self.inner.lock().await;
      locked.store.settings.vpn_enabled = false;
      let _ = locked.persist_metadata();
    }
    self.clear_vpn_routing(app).await?;
    Ok("AMDEX VPN disconnected. Direct connection restored.".to_string())
  }

  pub async fn vpn_status(&self) -> String {
    let running = {
      let mut guard = TOR_CHILD.lock().unwrap();
      let tor_on = match guard.as_mut() {
        Some(c) => c.try_wait().map(|s| s.is_none()).unwrap_or(false),
        None => false,
      };
      let mut guard2 = SINGBOX_CHILD.lock().unwrap();
      let sb_on = match guard2.as_mut() {
        Some(c) => c.try_wait().map(|s| s.is_none()).unwrap_or(false),
        None => false,
      };
      tor_on || sb_on
    };
    if !running {
      return "off".to_string();
    }
    let cc = {
      let locked = self.inner.lock().await;
      locked.store.settings.vpn_country.clone()
    };
    format!("on:{}", cc)
  }

  pub fn vpn_resume(self: &Arc<Self>, app: AppHandle) {
    let mgr = Arc::clone(self);
    tauri::async_runtime::spawn(async move {
      let (enabled, cc, engine) = {
        let locked = mgr.inner.lock().await;
        (
          locked.store.settings.vpn_enabled,
          locked.store.settings.vpn_country.clone(),
          locked.store.settings.vpn_engine.clone(),
        )
      };
      if enabled {
        // Startup panes must not inherit a dead tunnel: go direct first,
        // the connect calls below re-route only after traffic verifies.
        let _ = mgr.clear_vpn_routing(&app).await;
        match engine.as_str() {
          "warp" => { let _ = mgr.vpn_connect_warp(&app).await; }
          "wg" => { let _ = mgr.vpn_connect_wg(&app, String::new()).await; }
          _ => { let _ = mgr.vpn_connect(&app, cc).await; }
        }
      }
    });
  }

  /// Route only the providers the user picked for VPN through Tor.
  pub async fn apply_vpn_routing(self: &Arc<Self>, app: &AppHandle) -> Result<ManagerSnapshot, String> {
    // Dead-tunnel guard: never point panes at a proxy that is not listening.
    let active_port = ACTIVE_PROXY_PORT.load(std::sync::atomic::Ordering::SeqCst);
    if std::net::TcpStream::connect(("127.0.0.1", active_port)).is_err() {
      return self.clear_vpn_routing(app).await;
    }
    let snap = {
      let mut locked = self.inner.lock().await;
      let tor_engine = locked.store.settings.vpn_engine == "tor";
      let mut picked: Vec<String> = locked
        .store
        .settings
        .vpn_providers
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
      if tor_engine && !picked.iter().any(|p| p == "telegramweb") {
        picked.push("telegramweb".to_string());
      }
      locked.store.settings.helper_proxy_url = format!("socks5://127.0.0.1:{active_port}");
      locked.store.settings.helper_proxy_scope = "custom".to_string();
      let mut changed: Vec<AccountKey> = Vec::new();
      for acc in locked.store.accounts.iter_mut() {
        let pid = acc.provider_id.as_str().to_string();
        // Tor exit IPs trigger WhatsApp/Telegram/Instagram verification and are
        // WhatsApp/Instagram stay direct (verification risk); Telegram MUST
        // ride the VPN or it cannot connect from Pakistan at all.
        let messaging_on_tor = tor_engine && matches!(pid.as_str(), "whatsapp" | "instagram");
        if !messaging_on_tor && picked.iter().any(|p| p == &pid) {
          // Telegram panes are always restarted on route apply: a pane that
          // loaded direct (timeout page) must reload through the VPN.
          if pid == "telegramweb" || acc.proxy_url.as_deref() != Some("socks5://127.0.0.1:9050") {
            changed.push(AccountKey { provider_id: acc.provider_id.clone(), uuid: acc.uuid.clone() });
          }
          acc.proxy_url = Some("socks5://127.0.0.1:9050".to_string());
          acc.proxy_pool_id = None;
          acc.proxy_pool_node_id = None;
        } else if acc.proxy_url.as_deref() == Some("socks5://127.0.0.1:9050") {
          changed.push(AccountKey { provider_id: acc.provider_id.clone(), uuid: acc.uuid.clone() });
          acc.proxy_url = None;
        }
      }
      // WebView2 keeps the proxy from creation time: restart changed panes so
      // the new route applies immediately.
      for key in changed {
        if let Some(entry) = locked.warm_pool.remove(&key) {
          Self::close_warm_entry(app, entry);
        }
      }
      locked.persist_metadata()?;
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    Ok(snap)
  }

  pub async fn clear_vpn_routing(self: &Arc<Self>, app: &AppHandle) -> Result<ManagerSnapshot, String> {
    let snap = {
      let mut locked = self.inner.lock().await;
      if locked.store.settings.helper_proxy_url == "socks5://127.0.0.1:9050" {
        locked.store.settings.helper_proxy_url = String::new();
        locked.store.settings.helper_proxy_scope = "off".to_string();
      }
      let mut changed: Vec<AccountKey> = Vec::new();
      for acc in locked.store.accounts.iter_mut() {
        if acc.proxy_url.as_deref() == Some("socks5://127.0.0.1:9050") {
          changed.push(AccountKey { provider_id: acc.provider_id.clone(), uuid: acc.uuid.clone() });
          acc.proxy_url = None;
        }
      }
      for key in changed {
        if let Some(entry) = locked.warm_pool.remove(&key) {
          Self::close_warm_entry(app, entry);
        }
      }
      locked.persist_metadata()?;
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    Ok(snap)
  }

  pub async fn save_vpn_providers(
    self: &Arc<Self>,
    app: &AppHandle,
    providers: Vec<String>,
  ) -> Result<ManagerSnapshot, String> {
    let vpn_on = {
      let mut locked = self.inner.lock().await;
      locked.store.settings.vpn_providers = providers.join(",");
      locked.persist_metadata()?;
      locked.store.settings.vpn_enabled
    };
    if vpn_on {
      self.apply_vpn_routing(app).await
    } else {
      Ok(self.get_snapshot().await)
    }
  }

  async fn start_singbox(&self, app: &AppHandle, wg_outbound: serde_json::Value, listen_port: u16) -> Result<(), String> {
    let singbox = find_vpn_binary(app, "sing-box.exe")
      .ok_or_else(|| "VPN engine (sing-box) is not bundled in this build.".to_string())?;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vpn");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cfg_path = dir.join(format!("sing-box-{listen_port}.json"));
    std::fs::write(&cfg_path, singbox_config(wg_outbound, listen_port)).map_err(|e| e.to_string())?;
    {
      let mut guard = SINGBOX_CHILD.lock().unwrap();
      if let Some(mut child) = guard.take() {
        let _ = child.kill();
        let _ = child.wait();
      }
    }
    let log_path = dir.join("sing-box.log");
    let log_file = std::fs::File::create(&log_path).ok();
    let mut cmd = std::process::Command::new(&singbox);
    cmd.arg("run").arg("-c").arg(&cfg_path);
    cmd.stdout(std::process::Stdio::null());
    match log_file {
      Some(f) => { cmd.stderr(f); }
      None => { cmd.stderr(std::process::Stdio::null()); }
    }
    #[cfg(windows)]
    {
      use std::os::windows::process::CommandExt;
      cmd.creation_flags(0x08000000);
    }
    let child = cmd.spawn().map_err(|e| format!("Could not start VPN engine: {e}"))?;
    {
      let mut guard = SINGBOX_CHILD.lock().unwrap();
      *guard = Some(child);
    }
    for _ in 0..60 {
      tokio::time::sleep(std::time::Duration::from_millis(500)).await;
      if std::net::TcpStream::connect(("127.0.0.1", listen_port)).is_ok() {
        return Ok(());
      }
      let alive = {
        let mut guard = SINGBOX_CHILD.lock().unwrap();
        match guard.as_mut() {
          Some(c) => c.try_wait().map(|s| s.is_none()).unwrap_or(false),
          None => false,
        }
      };
      if !alive {
        break;
      }
    }
    Err("VPN engine did not start. The config may be invalid or the server unreachable.".to_string())
  }

  /// AMDEX VPN (WARP): one-click fast VPN via Cloudflare WARP (wgcf registration).
  pub async fn vpn_connect_warp(self: &Arc<Self>, app: &AppHandle) -> Result<String, String> {
    kill_all_engines().await;
    let wgcf = find_vpn_binary(app, "wgcf.exe")
      .ok_or_else(|| "WARP engine (wgcf) is not bundled in this build.".to_string())?;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vpn").join("warp");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let profile = dir.join("wgcf-profile.conf");
    if !profile.exists() {
      let run = |args: &[&str]| -> Result<(), String> {
        let out = std::process::Command::new(&wgcf)
          .args(args)
          .current_dir(&dir)
          .output()
          .map_err(|e| e.to_string())?;
        if out.status.success() {
          Ok(())
        } else {
          Err(format!("wgcf {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).chars().take(200).collect::<String>()))
        }
      };
      run(&["register", "--accept-tos"])?;
      run(&["generate"])?;
    }
    let text = std::fs::read_to_string(&profile).map_err(|e| e.to_string())?;
    let base_wg = parse_wg_config(&text)?;
    // Some networks block WARP's default UDP port: try the known alternates.
    let mut verified: Result<String, String> = Err("not tried".to_string());
    for port_try in [2408u16, 500, 4500, 1701, 4443] {
      let mut wg = base_wg.clone();
      wg["server_port"] = serde_json::json!(port_try);
      kill_all_engines().await;
      if self.start_singbox(app, wg, 9050).await.is_err() {
        continue;
      }
      verified = self.vpn_verify_traffic(8).await;
      if verified.is_ok() {
        break;
      }
    }
    let ip = match verified {
      Ok(ip) => ip,
      Err(_) => {
        kill_all_engines().await;
        {
          let mut locked = self.inner.lock().await;
          locked.store.settings.vpn_enabled = false;
          let _ = locked.persist_metadata();
        }
        let _ = self.clear_vpn_routing(app).await;
        return Err("WARP ke saaray ports try kiye, traffic nahi guzra. 🩺 VPN Doctor dabayein, ya Proton config use karein.".to_string());
      }
    };
    {
      let mut locked = self.inner.lock().await;
      locked.store.settings.vpn_engine = "warp".to_string();
      locked.store.settings.vpn_enabled = true;
      let _ = locked.persist_metadata();
    }
    self.apply_vpn_routing(app).await?;
    Ok(format!("AMDEX VPN (WARP) connected · {ip}"))
  }

  /// AMDEX VPN (WireGuard config): Proton Free / any WireGuard config pasted by the user.
  pub async fn vpn_connect_wg(self: &Arc<Self>, app: &AppHandle, config_text: String) -> Result<String, String> {
    kill_all_engines().await;
    let text = if config_text.trim().is_empty() {
      let locked = self.inner.lock().await;
      locked.store.settings.vpn_wg_config.clone()
    } else {
      config_text
    };
    if text.trim().is_empty() {
      return Err("Paste your WireGuard config first (Proton VPN Free → Downloads → WireGuard).".to_string());
    }
    let wg = parse_wg_config(&text)?;
    self.start_singbox(app, wg, 9050).await?;
    let ip = match self.vpn_verify_traffic(25).await {
      Ok(ip) => ip,
      Err(_) => {
        kill_all_engines().await;
        {
          let mut locked = self.inner.lock().await;
          locked.store.settings.vpn_enabled = false;
          let _ = locked.persist_metadata();
        }
        let _ = self.clear_vpn_routing(app).await;
        return Err("WireGuard server se traffic nahi guzra. Config check karein (Proton se fresh config download karein) ya ⚡ WARP use karein.".to_string());
      }
    };
    {
      let mut locked = self.inner.lock().await;
      locked.store.settings.vpn_wg_config = text;
      locked.store.settings.vpn_engine = "wg".to_string();
      locked.store.settings.vpn_enabled = true;
      let _ = locked.persist_metadata();
    }
    self.apply_vpn_routing(app).await?;
    Ok(format!("AMDEX VPN (WireGuard) connected · {ip}"))
  }

}
