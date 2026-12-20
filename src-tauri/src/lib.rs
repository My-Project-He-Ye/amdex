mod providers;
mod store;

use providers::{route_order, ChatTurn, ProviderClient, ProviderKind, ProviderProfile};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::Store;
use tauri::{Manager, State};

pub struct AppState {
    store: Store,
    client: ProviderClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDto {
    pub id: String,
    pub name: String,
    pub role: String,
    pub instructions: String,
    pub provider_id: String,
    pub model: String,
    pub status: String,
    pub hue: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub providers: Vec<ProviderProfile>,
    pub agents: Vec<AgentDto>,
    pub tasks: Vec<serde_json::Value>,
    pub usage: serde_json::Value,
    pub activity: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageDto {
    pub id: String,
    pub role: String,
    pub agent_name: Option<String>,
    pub content: String,
    pub cost_usd: Option<f64>,
}

fn keyring_entry(provider_id: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new("AMDEX", provider_id).map_err(|e| e.to_string())
}

fn load_key(provider_id: &str) -> Option<String> {
    keyring_entry(provider_id).ok()?.get_password().ok()
}

/// Privacy Shield: redact common secret shapes before text leaves the machine.
pub fn redact_secrets(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for token in input.split_inclusive(|c: char| c.is_whitespace()) {
        let trimmed = token.trim();
        let looks_secret = trimmed.starts_with("sk-")
            || trimmed.starts_with("sk-ant-")
            || trimmed.starts_with("AIza")
            || trimmed.starts_with("ghp_")
            || trimmed.starts_with("github_pat_")
            || trimmed.starts_with("xoxb-")
            || (trimmed.len() >= 32 && trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') && trimmed.chars().any(|c| c.is_ascii_digit()) && trimmed.chars().any(|c| c.is_ascii_alphabetic()) && trimmed.contains('-'));
        if looks_secret && trimmed.len() >= 16 {
            out.push_str("[REDACTED]");
            if token.ends_with(|c: char| c.is_whitespace()) {
                out.push(' ');
            }
        } else {
            out.push_str(token);
        }
    }
    out
}

fn seed_profiles() -> Vec<ProviderProfile> {
    vec![
        ProviderProfile { id: "p-openai".into(), kind: ProviderKind::OpenAi, name: "OpenAI".into(), base_url: ProviderKind::OpenAi.default_base_url().into(), model: "gpt-5".into(), has_key: load_key("p-openai").is_some(), healthy: false, latency_ms: None },
        ProviderProfile { id: "p-gemini".into(), kind: ProviderKind::Gemini, name: "Gemini".into(), base_url: ProviderKind::Gemini.default_base_url().into(), model: "gemini-2.5-pro".into(), has_key: load_key("p-gemini").is_some(), healthy: false, latency_ms: None },
        ProviderProfile { id: "p-anthropic".into(), kind: ProviderKind::Anthropic, name: "Claude".into(), base_url: ProviderKind::Anthropic.default_base_url().into(), model: "claude-sonnet-4-5".into(), has_key: load_key("p-anthropic").is_some(), healthy: false, latency_ms: None },
        ProviderProfile { id: "p-openrouter".into(), kind: ProviderKind::OpenRouter, name: "OpenRouter".into(), base_url: ProviderKind::OpenRouter.default_base_url().into(), model: "auto".into(), has_key: load_key("p-openrouter").is_some(), healthy: false, latency_ms: None },
        ProviderProfile { id: "p-ollama".into(), kind: ProviderKind::Ollama, name: "Ollama Local".into(), base_url: ProviderKind::Ollama.default_base_url().into(), model: "llama3.1".into(), has_key: true, healthy: false, latency_ms: None },
    ]
}

fn seed_agents() -> Vec<AgentDto> {
    vec![
        AgentDto { id: "a-commander".into(), name: "Commander".into(), role: "Task delegation & synthesis".into(), instructions: "Break the user's goal into subtasks, dispatch them to specialist agents, and synthesize a final answer. Ask for approval before any sensitive action.".into(), provider_id: "p-openai".into(), model: "gpt-5".into(), status: "idle".into(), hue: 252 },
        AgentDto { id: "a-researcher".into(), name: "Researcher".into(), role: "Web research & sources".into(), instructions: "Gather verified information with citations. Prefer primary sources.".into(), provider_id: "p-gemini".into(), model: "gemini-2.5-pro".into(), status: "idle".into(), hue: 330 },
        AgentDto { id: "a-writer".into(), name: "Writer".into(), role: "Drafting & polish".into(), instructions: "Write clear, premium copy matched to the requested tone.".into(), provider_id: "p-anthropic".into(), model: "claude-sonnet-4-5".into(), status: "idle".into(), hue: 282 },
        AgentDto { id: "a-reviewer".into(), name: "Reviewer".into(), role: "Quality & fact check".into(), instructions: "Verify claims, flag risks and inconsistencies, suggest fixes.".into(), provider_id: "p-openai".into(), model: "gpt-5-mini".into(), status: "idle".into(), hue: 200 },
    ]
}

#[tauri::command]
async fn get_dashboard(state: State<'_, Arc<AppState>>) -> Result<DashboardState, String> {
    let mut profiles = seed_profiles();
    for p in profiles.iter_mut() {
        let key = load_key(&p.id);
        let (healthy, latency) = state.client.health(p, key.as_deref()).await;
        p.healthy = healthy;
        p.latency_ms = latency;
    }
    let month_cost = state.store.month_cost_usd();
    Ok(DashboardState {
        providers: profiles,
        agents: seed_agents(),
        tasks: vec![],
        usage: serde_json::json!({
            "todayCostUsd": 0.0,
            "monthCostUsd": month_cost,
            "monthBudgetUsd": state.store.month_budget_usd(),
            "tokensToday": 0,
            "byDay": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        }),
        activity: vec![],
    })
}

#[tauri::command]
async fn send_chat(state: State<'_, Arc<AppState>>, agent_id: String, content: String) -> Result<ChatMessageDto, String> {
    // Cost Governor: hard stop at the monthly budget.
    if state.store.month_cost_usd() >= state.store.month_budget_usd() {
        return Err("Monthly budget reached. Raise the budget in Settings to continue.".into());
    }
    let agents = seed_agents();
    let agent = agents.iter().find(|a| a.id == agent_id).cloned().unwrap_or_else(|| agents[0].clone());
    let profiles = seed_profiles();
    // Smart router with fallback chain across healthy providers.
    let mut last_err = String::new();
    for profile in route_order(&profiles, &agent.provider_id) {
        let key = load_key(&profile.id);
        let safe = redact_secrets(&content);
        let turns = vec![ChatTurn { role: "user".into(), content: safe }];
        match state.client.chat(profile, key.as_deref(), &agent.instructions, &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                state.store.audit("chat", &format!("agent={} provider={} cost={:.4}", agent.name, profile.name, outcome.cost_usd));
                return Ok(ChatMessageDto {
                    id: uuid::Uuid::new_v4().to_string(),
                    role: "assistant".into(),
                    agent_name: Some(agent.name.clone()),
                    content: outcome.text,
                    cost_usd: Some(outcome.cost_usd),
                });
            }
            Err(e) => last_err = e,
        }
    }
    Err(format!("No provider could complete the request. Add an API key in Accounts & Providers, or start Ollama locally. Last error: {last_err}"))
}

#[tauri::command]
fn list_notes(state: State<'_, Arc<AppState>>) -> Result<Vec<store::Note>, String> {
    state.store.list_notes()
}

#[tauri::command]
fn save_provider_key(provider_id: String, api_key: String) -> Result<(), String> {
    keyring_entry(&provider_id)?.set_password(&api_key).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir().expect("app data dir");
            std::fs::create_dir_all(&dir).expect("create app data dir");
            let store = Store::open(&dir.join("amdex.db")).expect("open store");
            app.manage(Arc::new(AppState { store, client: ProviderClient::new() }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_dashboard, send_chat, list_notes, save_provider_key])
        .run(tauri::generate_context!())
        .expect("error while running AMDEX");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_shield_redacts_keys() {
        let out = redact_secrets("my key is sk-1234567890abcdef please use it");
        assert!(!out.contains("sk-1234"));
        assert!(out.contains("[REDACTED]"));
    }

    #[test]
    fn privacy_shield_keeps_normal_text() {
        let out = redact_secrets("write a summary of the meeting notes");
        assert_eq!(out, "write a summary of the meeting notes");
    }
}
