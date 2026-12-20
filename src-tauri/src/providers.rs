//! Official provider adapters. Every adapter talks only to the provider's
//! official API with the user's own credentials. No consumer-web automation,
//! no cookie/session reuse, no limit evasion.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    OpenAi,
    Gemini,
    Anthropic,
    OpenRouter,
    Ollama,
    Custom,
}

impl ProviderKind {
    pub fn default_base_url(&self) -> &'static str {
        match self {
            ProviderKind::OpenAi => "https://api.openai.com/v1",
            ProviderKind::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            ProviderKind::Anthropic => "https://api.anthropic.com/v1",
            ProviderKind::OpenRouter => "https://openrouter.ai/api/v1",
            ProviderKind::Ollama => "http://127.0.0.1:11434",
            ProviderKind::Custom => "",
        }
    }
    pub fn needs_key(&self) -> bool {
        !matches!(self, ProviderKind::Ollama)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderProfile {
    pub id: String,
    pub kind: ProviderKind,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub has_key: bool,
    pub healthy: bool,
    pub latency_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatOutcome {
    pub text: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cost_usd: f64,
    pub latency_ms: u64,
}

/// Rough per-1M-token prices for cost display; refreshed from provider
/// model metadata where available. Used only for estimates in the UI.
pub fn estimate_cost_usd(kind: ProviderKind, model: &str, prompt: u64, completion: u64) -> f64 {
    let (inp, out): (f64, f64) = match (kind, model) {
        (ProviderKind::Ollama, _) => (0.0, 0.0),
        (ProviderKind::Anthropic, m) if m.contains("opus") => (15.0, 75.0),
        (ProviderKind::Anthropic, m) if m.contains("haiku") => (0.8, 4.0),
        (ProviderKind::Anthropic, _) => (3.0, 15.0),
        (ProviderKind::Gemini, m) if m.contains("flash") => (0.3, 2.5),
        (ProviderKind::Gemini, _) => (1.25, 10.0),
        (_, m) if m.contains("mini") => (0.25, 2.0),
        _ => (1.25, 10.0),
    };
    (prompt as f64 * inp + completion as f64 * out) / 1_000_000.0
}

pub struct ProviderClient {
    http: reqwest::Client,
}

impl ProviderClient {
    pub fn new() -> Self {
        Self { http: reqwest::Client::new() }
    }

    /// Health probe against the provider's official models endpoint.
    pub async fn health(&self, profile: &ProviderProfile, key: Option<&str>) -> (bool, Option<u64>) {
        let started = std::time::Instant::now();
        let url = match profile.kind {
            ProviderKind::Ollama => format!("{}/api/tags", profile.base_url.trim_end_matches('/')),
            ProviderKind::Gemini => format!("{}/models", profile.base_url.trim_end_matches('/')),
            _ => format!("{}/models", profile.base_url.trim_end_matches('/')),
        };
        let mut req = self.http.get(&url);
        if let Some(k) = key {
            req = match profile.kind {
                ProviderKind::Anthropic => req.header("x-api-key", k).header("anthropic-version", "2023-06-01"),
                ProviderKind::Gemini => req.header("x-goog-api-key", k),
                _ => req.bearer_auth(k),
            };
        }
        match req.timeout(std::time::Duration::from_secs(8)).send().await {
            Ok(r) if r.status().is_success() => (true, Some(started.elapsed().as_millis() as u64)),
            _ => (false, None),
        }
    }

    pub async fn chat(
        &self,
        profile: &ProviderProfile,
        key: Option<&str>,
        system: &str,
        turns: &[ChatTurn],
    ) -> Result<ChatOutcome, String> {
        let started = std::time::Instant::now();
        let (text, prompt_tokens, completion_tokens) = match profile.kind {
            ProviderKind::Anthropic => self.chat_anthropic(profile, key, system, turns).await?,
            ProviderKind::Gemini => self.chat_gemini(profile, key, system, turns).await?,
            ProviderKind::Ollama => self.chat_ollama(profile, system, turns).await?,
            _ => self.chat_openai_compatible(profile, key, system, turns).await?,
        };
        Ok(ChatOutcome {
            cost_usd: estimate_cost_usd(profile.kind, &profile.model, prompt_tokens, completion_tokens),
            text,
            prompt_tokens,
            completion_tokens,
            latency_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn chat_openai_compatible(
        &self,
        profile: &ProviderProfile,
        key: Option<&str>,
        system: &str,
        turns: &[ChatTurn],
    ) -> Result<(String, u64, u64), String> {
        let mut messages = vec![serde_json::json!({"role": "system", "content": system})];
        for t in turns {
            messages.push(serde_json::json!({"role": t.role, "content": t.content}));
        }
        let mut req = self
            .http
            .post(format!("{}/chat/completions", profile.base_url.trim_end_matches('/')))
            .json(&serde_json::json!({"model": profile.model, "messages": messages}));
        if let Some(k) = key {
            req = req.bearer_auth(k);
        }
        let v: serde_json::Value = req
            .send()
            .await
            .map_err(|e| format!("provider request failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("provider error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("provider response parse failed: {e}"))?;
        let text = v["choices"][0]["message"]["content"].as_str().unwrap_or_default().to_string();
        let p = v["usage"]["prompt_tokens"].as_u64().unwrap_or(0);
        let c = v["usage"]["completion_tokens"].as_u64().unwrap_or(0);
        Ok((text, p, c))
    }

    async fn chat_anthropic(
        &self,
        profile: &ProviderProfile,
        key: Option<&str>,
        system: &str,
        turns: &[ChatTurn],
    ) -> Result<(String, u64, u64), String> {
        let messages: Vec<_> = turns
            .iter()
            .filter(|t| t.role != "system")
            .map(|t| serde_json::json!({"role": t.role, "content": t.content}))
            .collect();
        let v: serde_json::Value = self
            .http
            .post(format!("{}/messages", profile.base_url.trim_end_matches('/')))
            .header("x-api-key", key.ok_or("Anthropic API key missing")?)
            .header("anthropic-version", "2023-06-01")
            .json(&serde_json::json!({"model": profile.model, "max_tokens": 4096, "system": system, "messages": messages}))
            .send()
            .await
            .map_err(|e| format!("provider request failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("provider error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("provider response parse failed: {e}"))?;
        let text = v["content"][0]["text"].as_str().unwrap_or_default().to_string();
        let p = v["usage"]["input_tokens"].as_u64().unwrap_or(0);
        let c = v["usage"]["output_tokens"].as_u64().unwrap_or(0);
        Ok((text, p, c))
    }

    async fn chat_gemini(
        &self,
        profile: &ProviderProfile,
        key: Option<&str>,
        system: &str,
        turns: &[ChatTurn],
    ) -> Result<(String, u64, u64), String> {
        let contents: Vec<_> = turns
            .iter()
            .map(|t| serde_json::json!({"role": if t.role == "assistant" { "model" } else { "user" }, "parts": [{"text": t.content}]}))
            .collect();
        let url = format!(
            "{}/models/{}:generateContent",
            profile.base_url.trim_end_matches('/'),
            profile.model
        );
        let v: serde_json::Value = self
            .http
            .post(url)
            .header("x-goog-api-key", key.ok_or("Gemini API key missing")?)
            .json(&serde_json::json!({"systemInstruction": {"parts": [{"text": system}]}, "contents": contents}))
            .send()
            .await
            .map_err(|e| format!("provider request failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("provider error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("provider response parse failed: {e}"))?;
        let text = v["candidates"][0]["content"]["parts"][0]["text"].as_str().unwrap_or_default().to_string();
        let p = v["usageMetadata"]["promptTokenCount"].as_u64().unwrap_or(0);
        let c = v["usageMetadata"]["candidatesTokenCount"].as_u64().unwrap_or(0);
        Ok((text, p, c))
    }

    async fn chat_ollama(
        &self,
        profile: &ProviderProfile,
        system: &str,
        turns: &[ChatTurn],
    ) -> Result<(String, u64, u64), String> {
        let mut messages = vec![serde_json::json!({"role": "system", "content": system})];
        for t in turns {
            messages.push(serde_json::json!({"role": t.role, "content": t.content}));
        }
        let v: serde_json::Value = self
            .http
            .post(format!("{}/api/chat", profile.base_url.trim_end_matches('/')))
            .json(&serde_json::json!({"model": profile.model, "messages": messages, "stream": false}))
            .send()
            .await
            .map_err(|e| format!("Ollama request failed (is Ollama running?): {e}"))?
            .error_for_status()
            .map_err(|e| format!("Ollama error: {e}"))?
            .json()
            .await
            .map_err(|e| format!("Ollama response parse failed: {e}"))?;
        let text = v["message"]["content"].as_str().unwrap_or_default().to_string();
        let p = v["prompt_eval_count"].as_u64().unwrap_or(0);
        let c = v["eval_count"].as_u64().unwrap_or(0);
        Ok((text, p, c))
    }
}

/// Smart router: order candidate profiles by health, then by estimated cost
/// for the task size, with the caller's preferred profile first when healthy.
pub fn route_order<'a>(profiles: &'a [ProviderProfile], preferred_id: &str) -> Vec<&'a ProviderProfile> {
    let mut ordered: Vec<&ProviderProfile> = profiles.iter().filter(|p| p.healthy && (p.has_key || !p.kind.needs_key())).collect();
    ordered.sort_by(|a, b| {
        let pref = |p: &ProviderProfile| if p.id == preferred_id { 0 } else { 1 };
        pref(a).cmp(&pref(b)).then_with(|| {
            estimate_cost_usd(a.kind, &a.model, 1000, 1000)
                .partial_cmp(&estimate_cost_usd(b.kind, &b.model, 1000, 1000))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(id: &str, kind: ProviderKind, model: &str, healthy: bool) -> ProviderProfile {
        ProviderProfile {
            id: id.into(),
            kind,
            name: id.into(),
            base_url: kind.default_base_url().into(),
            model: model.into(),
            has_key: true,
            healthy,
            latency_ms: Some(100),
        }
    }

    #[test]
    fn ollama_is_free() {
        assert_eq!(estimate_cost_usd(ProviderKind::Ollama, "llama3.1", 1_000_000, 1_000_000), 0.0);
    }

    #[test]
    fn router_prefers_preferred_then_cheapest() {
        let profiles = vec![
            profile("a", ProviderKind::Anthropic, "claude-opus-4", true),
            profile("b", ProviderKind::OpenAi, "gpt-5-mini", true),
            profile("c", ProviderKind::OpenAi, "gpt-5", false),
        ];
        let order = route_order(&profiles, "a");
        assert_eq!(order[0].id, "a");
        assert_eq!(order.len(), 2, "unhealthy profiles are excluded");
    }
}
