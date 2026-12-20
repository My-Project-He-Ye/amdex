//! Modules adapted from the Diehao / Multi-Agent Account Manager project
//! (https://github.com/ldjx7/multi-agent-account-manager), Apache-2.0.
//! Concepts ported: MCP bridge (mcp_bridge.rs), Computer Use tools with
//! risk tiers (desktop_tools.rs), encrypted backup (sync_bundle.rs).
//! These are AMDEX implementations informed by that design; see NOTICE.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

/// Minimal MCP stdio client: spawn a server, initialize, list/call tools.
pub struct McpClient {
    child: Child,
    next_id: u64,
}

impl McpClient {
    pub fn spawn(command_line: &str) -> Result<Self, String> {
        let mut parts = command_line.split_whitespace();
        let program = parts.next().ok_or("empty MCP server command")?;
        let args: Vec<&str> = parts.collect();
        let child = Command::new(program)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("MCP server start failed: {e}"))?;
        let mut client = Self { child, next_id: 1 };
        client.request("initialize", serde_json::json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name": "AMDEX", "version": "0.1.0"}
        }))?;
        client.notify("notifications/initialized", serde_json::json!({}))?;
        Ok(client)
    }

    fn send(&mut self, value: &serde_json::Value) -> Result<(), String> {
        let stdin = self.child.stdin.as_mut().ok_or("MCP stdin closed")?;
        writeln!(stdin, "{}", serde_json::to_string(value).unwrap_or_default()).map_err(|e| e.to_string())?;
        stdin.flush().map_err(|e| e.to_string())
    }

    fn notify(&mut self, method: &str, params: serde_json::Value) -> Result<(), String> {
        self.send(&serde_json::json!({"jsonrpc": "2.0", "method": method, "params": params}))
    }

    fn request(&mut self, method: &str, params: serde_json::Value) -> Result<serde_json::Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let stdout = self.child.stdout.as_mut().ok_or("MCP stdout closed")?;
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            let n = reader.read_line(&mut line).map_err(|e| e.to_string())?;
            if n == 0 {
                return Err("MCP server closed the connection".into());
            }
            let msg: serde_json::Value = match serde_json::from_str(line.trim()) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if msg["id"].as_u64() == Some(id) {
                if let Some(err) = msg.get("error") {
                    return Err(format!("MCP error: {err}"));
                }
                return Ok(msg["result"].clone());
            }
        }
    }

    pub fn list_tools(&mut self) -> Result<serde_json::Value, String> {
        self.request("tools/list", serde_json::json!({}))
    }

    pub fn call_tool(&mut self, name: &str, arguments: serde_json::Value) -> Result<serde_json::Value, String> {
        self.request("tools/call", serde_json::json!({"name": name, "arguments": arguments}))
    }
}

impl Drop for McpClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

/// Computer Use risk classification (adapted from Diehao desktop_tools tiers).
pub fn classify_shell(command: &str) -> &'static str {
    let c = command.to_lowercase();
    const BLOCKED: &[&str] = &[
        "format ", "del /s", "rm -rf /", "rm -rf ~", "shutdown", "reg delete",
        "cipher /w", "diskpart", "mkfs", ":(){", "rd /s /q c:",
    ];
    if BLOCKED.iter().any(|b| c.contains(b)) {
        return "blocked";
    }
    const RISKY: &[&str] = &["del ", "rm ", "move ", "ren ", "install", "curl", "wget", "powershell", "net user", "sc "];
    if RISKY.iter().any(|b| c.contains(b)) {
        return "approval";
    }
    "safe"
}

pub fn run_shell(command: &str, approved: bool) -> Result<String, String> {
    match classify_shell(command) {
        "blocked" => Err("This command is on the AMDEX safety blocklist and will not run.".into()),
        "approval" if !approved => Err("This command needs your approval first (tick Approve).".into()),
        _ => {
            let output = if cfg!(target_os = "windows") {
                Command::new("cmd").args(["/C", command]).output()
            } else {
                Command::new("sh").args(["-c", command]).output()
            }
            .map_err(|e| e.to_string())?;
            let mut text = String::from_utf8_lossy(&output.stdout).to_string();
            let err = String::from_utf8_lossy(&output.stderr).to_string();
            if !err.trim().is_empty() {
                text.push_str("\n[stderr]\n");
                text.push_str(&err);
            }
            Ok(text.chars().take(8000).collect())
        }
    }
}

/// Encrypted backup: AES-256-GCM with PBKDF2-HMAC-SHA256 key derivation
/// (same approach as Diehao sync_bundle). Format: base64(salt|nonce|ciphertext).
pub fn encrypt_backup(plaintext: &str, password: &str) -> Result<String, String> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    use base64::{engine::general_purpose::STANDARD, Engine};
    use rand::RngCore;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), &salt, 120_000, &mut key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_bytes()).map_err(|e| e.to_string())?;
    let mut blob = Vec::new();
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce_bytes);
    blob.extend_from_slice(&ciphertext);
    Ok(STANDARD.encode(blob))
}

pub fn decrypt_backup(encoded: &str, password: &str) -> Result<String, String> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    use base64::{engine::general_purpose::STANDARD, Engine};
    let blob = STANDARD.decode(encoded.trim()).map_err(|e| e.to_string())?;
    if blob.len() < 29 {
        return Err("backup file is too short or corrupted".into());
    }
    let (salt, rest) = blob.split_at(16);
    let (nonce_bytes, ciphertext) = rest.split_at(12);
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), salt, 120_000, &mut key);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let plaintext = cipher.decrypt(Nonce::from_slice(nonce_bytes), ciphertext).map_err(|_| "wrong password or corrupted backup")?;
    String::from_utf8(plaintext).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_classification() {
        assert_eq!(classify_shell("echo hello"), "safe");
        assert_eq!(classify_shell("del file.txt"), "approval");
        assert_eq!(classify_shell("format c:"), "blocked");
    }

    #[test]
    fn backup_roundtrip() {
        let enc = encrypt_backup("{\"hello\":\"amdex\"}", "test-password").unwrap();
        let dec = decrypt_backup(&enc, "test-password").unwrap();
        assert_eq!(dec, "{\"hello\":\"amdex\"}");
        assert!(decrypt_backup(&enc, "wrong").is_err());
    }
}
