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

async fn agent_call(state: &AppState, agent: &AgentDto, prompt: &str) -> Result<(String, f64), String> {
    if state.store.month_cost_usd() >= state.store.month_budget_usd() {
        return Err("Monthly budget reached.".into());
    }
    let profiles = seed_profiles();
    let mut last_err = String::new();
    for profile in route_order(&profiles, &agent.provider_id) {
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: redact_secrets(prompt) }];
        match state.client.chat(profile, key.as_deref(), &agent.instructions, &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                return Ok((outcome.text, outcome.cost_usd));
            }
            Err(e) => last_err = e,
        }
    }
    Err(format!("No provider available for {}: {last_err}", agent.name))
}

fn agent_by_name(name: &str) -> AgentDto {
    seed_agents().into_iter().find(|a| a.name == name).unwrap_or_else(|| seed_agents()[0].clone())
}

/// Goal Autopilot: real multi-step work. Modes: parallel, review, commander.
/// Every step is recorded (Time-Travel), costs are tracked, budget stops the run.
#[tauri::command]
async fn run_task(state: State<'_, Arc<AppState>>, goal: String, mode: String, budget_usd: f64) -> Result<serde_json::Value, String> {
    let run_id = state.store.create_run(&goal, &mode, None, None)?;
    let mut idx = 0i64;
    let mut step = |state: &AppState, agent: &str, title: &str, output: &str, cost: f64, idx: &mut i64| -> Result<(), String> {
        state.store.add_step(&run_id, *idx, agent, title, output, cost)?;
        *idx += 1;
        Ok(())
    };
    let result: Result<String, String> = async {
        match mode.as_str() {
            "review" => {
                let writer = agent_by_name("Writer");
                let (draft, c1) = agent_call(&state, &writer, &format!("Produce a complete, high-quality deliverable for this goal:\n\n{goal}")).await?;
                step(&state, "Writer", "Draft", &draft, c1, &mut idx)?;
                if state.store.run_cost(&run_id) > budget_usd { return Ok(draft); }
                let reviewer = agent_by_name("Reviewer");
                let (critique, c2) = agent_call(&state, &reviewer, &format!("Critique this deliverable for accuracy, gaps and risks. Be specific:\n\n{draft}")).await?;
                step(&state, "Reviewer", "Critique", &critique, c2, &mut idx)?;
                let (final_text, c3) = agent_call(&state, &writer, &format!("Revise the deliverable using this critique. Output only the improved deliverable:\n\nCRITIQUE:\n{critique}\n\nDRAFT:\n{draft}")).await?;
                step(&state, "Writer", "Revision", &final_text, c3, &mut idx)?;
                Ok(final_text)
            }
            "commander" => {
                let commander = agent_by_name("Commander");
                let (plan, c0) = agent_call(&state, &commander, &format!("Break this goal into 2-3 concrete subtasks with owners (Researcher, Writer). Reply with the plan only:\n\n{goal}")).await?;
                step(&state, "Commander", "Plan", &plan, c0, &mut idx)?;
                let researcher = agent_by_name("Researcher");
                let (research, c1) = agent_call(&state, &researcher, &format!("Execute the research part of this plan. Provide verified findings with sources where possible:\n\nGOAL: {goal}\nPLAN:\n{plan}")).await?;
                step(&state, "Researcher", "Research", &research, c1, &mut idx)?;
                if state.store.run_cost(&run_id) > budget_usd { return Ok(research); }
                let writer = agent_by_name("Writer");
                let (draft, c2) = agent_call(&state, &writer, &format!("Produce the final deliverable for the goal using this research:\n\nGOAL: {goal}\nRESEARCH:\n{research}")).await?;
                step(&state, "Writer", "Deliverable", &draft, c2, &mut idx)?;
                let (final_text, c3) = agent_call(&state, &commander, &format!("Synthesize and polish this deliverable. Output only the final version:\n\n{draft}")).await?;
                step(&state, "Commander", "Synthesis", &final_text, c3, &mut idx)?;
                Ok(final_text)
            }
            _ => {
                // parallel
                let mut outputs = Vec::new();
                for name in ["Researcher", "Writer", "Reviewer"] {
                    let agent = agent_by_name(name);
                    let (out, c) = agent_call(&state, &agent, &format!("Work on this goal from your specialist angle. Be concrete and useful:\n\n{goal}")).await?;
                    step(&state, name, "Parallel work", &out, c, &mut idx)?;
                    outputs.push(format!("## {name}\n{out}"));
                    if state.store.run_cost(&run_id) > budget_usd { break; }
                }
                let commander = agent_by_name("Commander");
                let (final_text, c) = agent_call(&state, &commander, &format!("Merge these specialist outputs into one final deliverable. Keep the best parts, remove duplication:\n\n{}", outputs.join("\n\n"))).await?;
                step(&state, "Commander", "Synthesis", &final_text, c, &mut idx)?;
                Ok(final_text)
            }
        }
    }
    .await;
    match result {
        Ok(text) => {
            state.store.finish_run(&run_id, "done", &text)?;
            state.store.audit("run_task", &format!("run={run_id} mode={mode} cost={:.4}", state.store.run_cost(&run_id)));
            state.store.get_run(&run_id)
        }
        Err(e) => {
            state.store.finish_run(&run_id, "failed", &e)?;
            Err(e)
        }
    }
}

#[tauri::command]
fn get_run(state: State<'_, Arc<AppState>>, run_id: String) -> Result<serde_json::Value, String> {
    state.store.get_run(&run_id)
}

/// Time-Travel fork: copy steps up to `step_idx`, then re-run synthesis from there.
#[tauri::command]
async fn fork_run(state: State<'_, Arc<AppState>>, run_id: String, step_idx: i64) -> Result<serde_json::Value, String> {
    let original = state.store.get_run(&run_id)?;
    let goal = original["goal"].as_str().unwrap_or_default().to_string();
    let new_id = state.store.create_run(&goal, "fork", Some(&run_id), Some(step_idx))?;
    let mut idx = state.store.copy_steps_upto(&run_id, &new_id, step_idx)?;
    let commander = agent_by_name("Commander");
    let context = original["steps"].as_array().map(|arr| {
        arr.iter().filter(|s| s["idx"].as_i64().unwrap_or(0) <= step_idx)
            .map(|s| format!("## {} — {}\n{}", s["agent"].as_str().unwrap_or(""), s["title"].as_str().unwrap_or(""), s["output"].as_str().unwrap_or("")))
            .collect::<Vec<_>>().join("\n\n")
    }).unwrap_or_default();
    let (text, c) = agent_call(&state, &commander, &format!("Continue from this forked point and produce the final deliverable for the goal:\n\nGOAL: {goal}\n\nWORK SO FAR:\n{context}")).await?;
    state.store.add_step(&new_id, idx, "Commander", "Fork synthesis", &text, c)?;
    idx += 1;
    let _ = idx;
    state.store.finish_run(&new_id, "done", &text)?;
    state.store.get_run(&new_id)
}

/// Export a run as a Markdown work product (frontend saves it as a file).
#[tauri::command]
fn export_run(state: State<'_, Arc<AppState>>, run_id: String) -> Result<String, String> {
    let run = state.store.get_run(&run_id)?;
    let mut md = format!("# {}\n\nMode: {} · Cost: ${:.4}\n\n", run["goal"].as_str().unwrap_or("AMDEX Run"), run["mode"].as_str().unwrap_or(""), run["costUsd"].as_f64().unwrap_or(0.0));
    if let Some(steps) = run["steps"].as_array() {
        for s in steps {
            md.push_str(&format!("## {} — {}\n\n{}\n\n", s["agent"].as_str().unwrap_or(""), s["title"].as_str().unwrap_or(""), s["output"].as_str().unwrap_or("")));
        }
    }
    md.push_str(&format!("## Final Result\n\n{}\n", run["result"].as_str().unwrap_or("")));
    Ok(md)
}

/// Ask your own knowledge: answers from Notebook notes with citations.
#[tauri::command]
async fn ask_knowledge(state: State<'_, Arc<AppState>>, question: String) -> Result<serde_json::Value, String> {
    let notes = state.store.search_notes(&question)?;
    if notes.is_empty() {
        return Ok(serde_json::json!({"answer": "No notes matched. Add notes to the Global Notebook and I will answer from them with citations.", "citations": []}));
    }
    let context = notes.iter().map(|n| format!("[{}] {}\n{}", n.title, n.title, n.body)).collect::<Vec<_>>().join("\n\n");
    let researcher = agent_by_name("Researcher");
    let (answer, cost) = agent_call(&state, &researcher, &format!("Answer the question using ONLY these notes. Cite note titles in [brackets] for every claim. If notes do not contain the answer, say so.\n\nNOTES:\n{context}\n\nQUESTION: {question}")).await?;
    Ok(serde_json::json!({"answer": answer, "costUsd": cost, "citations": notes.iter().map(|n| n.title.clone()).collect::<Vec<_>>()}))
}

/// Reality Mirror: propose file changes, apply only on explicit approval.
#[tauri::command]
fn mirror_propose(state: State<'_, Arc<AppState>>, path: String, content: String) -> Result<String, String> {
    if path.contains("..") || path.starts_with('/') || path.contains(':') {
        return Err("Unsafe path rejected.".into());
    }
    let risk = if path.ends_with(".md") || path.ends_with(".txt") || path.ends_with(".csv") { "Safe" } else { "Needs approval" };
    state.store.mirror_add(&path, &content, risk)
}

#[tauri::command]
fn mirror_list(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.mirror_list()
}

#[tauri::command]
fn mirror_apply(app: tauri::AppHandle, state: State<'_, Arc<AppState>>, id: String) -> Result<String, String> {
    let changes = state.store.mirror_list()?;
    let change = changes.iter().find(|c| c["id"].as_str() == Some(id.as_str())).ok_or("change not found")?;
    let rel = change["path"].as_str().unwrap_or_default();
    if rel.contains("..") || rel.starts_with('/') || rel.contains(':') {
        return Err("Unsafe path rejected.".into());
    }
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("workspace");
    let target = base.join(rel);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&target, change["content"].as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
    state.store.mirror_mark_applied(&id)?;
    state.store.audit("mirror_apply", rel);
    Ok(target.display().to_string())
}

/// Skill Forge: save a reusable prompt chain and run it as real work.
#[tauri::command]
fn create_skill(state: State<'_, Arc<AppState>>, name: String, description: String, prompt_chain: String) -> Result<String, String> {
    state.store.create_skill(&name, &description, &prompt_chain)
}

#[tauri::command]
fn list_skills(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.list_skills()
}

#[tauri::command]
async fn run_skill(state: State<'_, Arc<AppState>>, skill_id: String, input: String) -> Result<serde_json::Value, String> {
    let skill = state.store.get_skill(&skill_id)?;
    let chain = skill["promptChain"].as_str().unwrap_or_default().to_string();
    let goal = format!("Skill: {}\n\nInstructions:\n{}\n\nInput:\n{}", skill["name"].as_str().unwrap_or("Skill"), chain, input);
    run_task(state, goal, "review".into(), 1.0).await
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
        .invoke_handler(tauri::generate_handler![get_dashboard, send_chat, list_notes, save_provider_key, run_task, get_run, fork_run, export_run, ask_knowledge, mirror_propose, mirror_list, mirror_apply, create_skill, list_skills, run_skill])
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
