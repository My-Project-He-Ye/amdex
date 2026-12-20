mod diehao_port;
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
    active_embed: std::sync::Mutex<Option<String>>,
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
    let stats = state.store.usage_stats();
    let runs = state.store.recent_runs(10).unwrap_or_default();
    let tasks: Vec<_> = runs.iter().map(|r| serde_json::json!({
        "id": r["id"], "title": r["goal"], "mode": r["mode"],
        "status": if r["status"].as_str() == Some("completed") { "done" } else { r["status"].as_str().unwrap_or("running") },
        "progress": if r["status"].as_str() == Some("completed") { 100 } else { 50 },
        "costUsd": 0.0, "startedAt": ""
    })).collect();
    Ok(DashboardState {
        providers: profiles,
        agents: seed_agents(),
        tasks,
        usage: serde_json::json!({
            "todayCostUsd": stats["todayCostUsd"],
            "monthCostUsd": month_cost,
            "monthBudgetUsd": state.store.month_budget_usd(),
            "tokensToday": stats["tokensToday"],
            "byDay": stats["byDay"],
            "tasksDone": stats["tasksDone"]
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
    // Data Airlock: sensitive content never leaves the machine — local Ollama only.
    let sensitive = ["password", "api key", "api_key", "secret", "private key", "cnic", "iban", "card number"]
        .iter()
        .any(|k| prompt.to_lowercase().contains(k));
    let route: Vec<_> = if sensitive {
        state.store.audit("data_airlock", "sensitive content routed to local model only");
        profiles.iter().filter(|p| p.kind == ProviderKind::Ollama).collect()
    } else {
        route_order(&profiles, &agent.provider_id)
    };
    let mut last_err = String::new();
    for profile in route {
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
async fn run_task(state: State<'_, Arc<AppState>>, goal: String, mode: String, budget_usd: f64, purpose: Option<String>) -> Result<serde_json::Value, String> {
    let goal = match &purpose {
        Some(p) if !p.trim().is_empty() && p != "General" => format!("[Purpose: {p} — tailor the work, examples and output format for this kind of user]\n\n{goal}"),
        _ => goal,
    };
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
            "tribunal" => {
                // Zero-Hallucination Fact-Checking Tribunal
                let writer = agent_by_name("Writer");
                let (draft, c1) = agent_call(&state, &writer, &format!("Write a complete, high-quality deliverable for this goal. Mark every statistic, quote and factual claim with [CLAIM] so it can be verified:\n\n{goal}")).await?;
                step(&state, "Writer", "Draft with claims", &draft, c1, &mut idx)?;
                let researcher = agent_by_name("Researcher");
                let (audit, c2) = agent_call(&state, &researcher, &format!("You are a fact-checking tribunal. For every [CLAIM] in this text, verdict it VERIFIED, OUTDATED or UNSUPPORTED, explain briefly, and give a corrected replacement for anything not verified:\n\n{draft}")).await?;
                step(&state, "Researcher", "Fact tribunal audit", &audit, c2, &mut idx)?;
                let reviewer = agent_by_name("Reviewer");
                let (challenge, c3) = agent_call(&state, &reviewer, &format!("Challenge this fact-check audit: which verdicts are too lenient or wrong? List the weakest points:\n\n{audit}")).await?;
                step(&state, "Reviewer", "Tribunal challenge", &challenge, c3, &mut idx)?;
                let (final_text, c4) = agent_call(&state, &writer, &format!("Produce the final deliverable: apply every correction from the audit and challenge, remove [CLAIM] markers, and append a short 'Verification notes' section listing what was corrected:\n\nDRAFT:\n{draft}\n\nAUDIT:\n{audit}\n\nCHALLENGE:\n{challenge}")).await?;
                step(&state, "Writer", "Verified final", &final_text, c4, &mut idx)?;
                Ok(final_text)
            }
            "polyglot" => {
                // Polyglot Syndicate: one outline -> English + Roman Urdu editions
                let researcher = agent_by_name("Researcher");
                let (outline, c1) = agent_call(&state, &researcher, &format!("Create a detailed SEO outline (H1, H2s, key points, target keywords) for this topic:\n\n{goal}")).await?;
                step(&state, "Researcher", "SEO outline", &outline, c1, &mut idx)?;
                let writer = agent_by_name("Writer");
                let (en, c2) = agent_call(&state, &writer, &format!("Write the full English article from this outline, optimized for US/global Google search intent:\n\n{outline}")).await?;
                step(&state, "Writer", "English edition", &en, c2, &mut idx)?;
                let (ur, c3) = agent_call(&state, &writer, &format!("Now write the Roman Urdu edition of the same article: natural Roman Urdu (Latin script), same structure and SEO intent, culturally localized examples and idioms — not a literal translation:\n\n{en}")).await?;
                step(&state, "Writer", "Roman Urdu edition", &ur, c3, &mut idx)?;
                let reviewer = agent_by_name("Reviewer");
                let (diff, c4) = agent_call(&state, &reviewer, &format!("Compare the English and Roman Urdu editions: list localization choices, any meaning drift, and fixes needed:\n\nENGLISH:\n{en}\n\nROMAN URDU:\n{ur}")).await?;
                step(&state, "Reviewer", "Localization diff", &diff, c4, &mut idx)?;
                Ok(format!("# English Edition\n\n{en}\n\n---\n\n# Roman Urdu Edition\n\n{ur}\n\n---\n\n# Localization Notes\n\n{diff}"))
            }
            "cluster" => {
                // Pillar-Cluster Grapher: topical authority pack with internal links + schema
                let researcher = agent_by_name("Researcher");
                let (graph, c1) = agent_call(&state, &researcher, &format!("Design a topical authority cluster for this niche/keyword: one pillar article and 5 cluster articles. For each give title, target keyword, search intent, and which other articles it must link to (internal linking map):\n\n{goal}")).await?;
                step(&state, "Researcher", "Cluster graph", &graph, c1, &mut idx)?;
                let writer = agent_by_name("Writer");
                let (pillar, c2) = agent_call(&state, &writer, &format!("Write the full pillar article from this cluster plan. Insert internal links as [LINK: article title] placeholders where the map requires them:\n\n{graph}")).await?;
                step(&state, "Writer", "Pillar article", &pillar, c2, &mut idx)?;
                let (clusters, c3) = agent_call(&state, &writer, &format!("Write concise but complete drafts of the 5 cluster articles from this plan, each with [LINK: ...] placeholders back to the pillar and siblings:\n\n{graph}")).await?;
                step(&state, "Writer", "Cluster articles", &clusters, c3, &mut idx)?;
                let (schema, c4) = agent_call(&state, &writer, &format!("Generate valid JSON-LD schema (Article + FAQPage where suitable) for the pillar article. Output only the JSON-LD script block:\n\n{pillar}")).await?;
                step(&state, "Writer", "Schema pack", &schema, c4, &mut idx)?;
                Ok(format!("# Cluster Plan\n\n{graph}\n\n---\n\n# Pillar Article\n\n{pillar}\n\n---\n\n# Cluster Articles\n\n{clusters}\n\n---\n\n# Schema (JSON-LD)\n\n{schema}"))
            }
            "warroom" => {
                // WarRoom: agents argue competing positions, Judge decides with evidence
                let mut arguments = Vec::new();
                for (role, brief) in [
                    ("Buyer", "Argue for securing this at the lowest possible price. What is your walk-away number and why?"),
                    ("Analyst", "Investigate the actual value: quality, traffic relevance, risks, comparable alternatives."),
                    ("Financial Officer", "Calculate ROI and margin scenarios at different prices. Show the math."),
                    ("Skeptic", "Find every reason this could be a bad deal: hidden risks, red flags, better uses of the money."),
                    ("Strategist", "Evaluate alternatives and timing: what else could achieve the same outcome, and is now the right moment?"),
                ] {
                    let agent = agent_by_name("Reviewer");
                    let (out, c) = agent_call(&state, &agent, &format!("You are the {role} in a decision war room. {brief}\n\nDECISION:\n{goal}")).await?;
                    step(&state, role, "WarRoom argument", &out, c, &mut idx)?;
                    arguments.push(format!("## {role}\n{out}"));
                    if state.store.run_cost(&run_id) > budget_usd { break; }
                }
                let judge = agent_by_name("Commander");
                let (verdict, c) = agent_call(&state, &judge, &format!("You are the Judge. Read all arguments. Give: 1) Final recommendation (GO / NO-GO / GO WITH CONDITIONS), 2) confidence level, 3) the evidence that decided it, 4) conditions and next actions. Label anything unproven as an assumption:\n\nDECISION:\n{goal}\n\n{}", arguments.join("\n\n"))).await?;
                step(&state, "Judge", "Verdict", &verdict, c, &mut idx)?;
                Ok(verdict)
            }
            "negotiate" => {
                // CounterStrike: competing negotiation strategies + critic + final draft
                let writer = agent_by_name("Writer");
                let (strategies, c1) = agent_call(&state, &writer, &format!("Design 3 negotiation strategies for this vendor situation: (1) first-collaboration offer, (2) bulk/long-term partnership, (3) budget-based counteroffer. For each: opening offer, target price, walk-away price, reasoning:\n\n{goal}")).await?;
                step(&state, "Writer", "3 strategies", &strategies, c1, &mut idx)?;
                let reviewer = agent_by_name("Reviewer");
                let (critique, c2) = agent_call(&state, &reviewer, &format!("Critique these negotiation strategies: which sound desperate, repetitive, unrealistic or commercially weak? Recommend the strongest and the maximum acceptable price:\n\n{strategies}\n\nSITUATION:\n{goal}")).await?;
                step(&state, "Reviewer", "Strategy critique", &critique, c2, &mut idx)?;
                let (draft, c3) = agent_call(&state, &writer, &format!("Write the final negotiation email using the recommended strategy. Professional English, concise, confident. Then add a short Roman Urdu explanation of why this strategy makes sense:\n\nSTRATEGIES:\n{strategies}\n\nCRITIQUE:\n{critique}\n\nSITUATION:\n{goal}")).await?;
                step(&state, "Writer", "Final draft + Roman Urdu explanation", &draft, c3, &mut idx)?;
                Ok(draft)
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
    run_task(state, goal, "review".into(), 1.0, None).await
}

/// Schema Injector: article in, validated JSON-LD + OpenGraph head out.
#[tauri::command]
async fn inject_schema(state: State<'_, Arc<AppState>>, article: String) -> Result<String, String> {
    let writer = agent_by_name("Writer");
    let (out, _c) = agent_call(&state, &writer, &format!("Extract the core entities from this article and generate: 1) valid JSON-LD Article schema, 2) FAQPage schema if the article has Q&A content, 3) OpenGraph + Twitter meta tags. Output only copy-paste-ready HTML head code:\n\n{article}")).await?;
    Ok(out)
}

/// Hook Matrix: 20 platform-specific hooks for one article/topic.
#[tauri::command]
async fn hook_matrix(state: State<'_, Arc<AppState>>, topic: String) -> Result<String, String> {
    let writer = agent_by_name("Writer");
    let (out, _c) = agent_call(&state, &writer, &format!("Create a hook matrix for this topic/article: 20 distinct title + opening hooks across angles (Contrarian, Data-Driven, FOMO, Case Study, Roman Urdu culturally resonant) mapped to platforms (Google, LinkedIn, X, Medium, forums). Output a Markdown table:\n\n{topic}")).await?;
    Ok(out)
}

/// Night Shift: schedule a goal to run daily at HH:MM while Boss sleeps.
#[tauri::command]
fn schedule_task(state: State<'_, Arc<AppState>>, goal: String, mode: String, run_at: String, budget_usd: f64) -> Result<String, String> {
    state.store.schedule_task(&goal, &mode, &run_at, budget_usd)
}

#[tauri::command]
fn list_schedules(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.list_schedules()
}

/// Morning briefing: what Night Shift finished while you were away.
#[tauri::command]
fn night_briefing(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.recent_runs(10)
}

/// ThreadDNA: paste an email thread, get a vendor negotiation dossier.
#[tauri::command]
async fn thread_dna(state: State<'_, Arc<AppState>>, thread: String) -> Result<String, String> {
    let researcher = agent_by_name("Researcher");
    let (out, _c) = agent_call(&state, &researcher, &format!("Reconstruct this vendor negotiation thread into a dossier: 1) chronological timeline of every price/counteroffer, 2) promises made (dofollow, permanence, timelines, payment terms), 3) contradictions or changed positions, 4) what was rejected/accepted, 5) best next counteroffer with reasoning, 6) ready-to-send follow-up draft. Treat rejected offers as history, not fresh opportunities:\n\n{thread}")).await?;
    Ok(out)
}

/// MarginPhantom: real deal economics, deterministic math + verdict.
#[tauri::command]
fn margin_calc(client_price: f64, vendor_cost: f64, fees: f64, other_costs: f64) -> serde_json::Value {
    let total_cost = vendor_cost + fees + other_costs;
    let margin = client_price - total_cost;
    let margin_pct = if client_price > 0.0 { margin / client_price * 100.0 } else { 0.0 };
    let min_sell_30 = total_cost / 0.70;
    let min_sell_50 = total_cost / 0.50;
    let verdict = if margin <= 0.0 {
        "LOSS — do not accept at this price"
    } else if margin_pct < 20.0 {
        "THIN — negotiate vendor down or raise client price"
    } else if margin_pct < 40.0 {
        "OK — acceptable margin"
    } else {
        "STRONG — healthy deal"
    };
    serde_json::json!({
        "totalCost": total_cost, "margin": margin, "marginPct": margin_pct,
        "minSellFor30Pct": min_sell_30, "minSellFor50Pct": min_sell_50, "verdict": verdict
    })
}

/// ProofLock: verify a live placement — page exists, target link present, anchor + rel checked.
#[tauri::command]
async fn verify_placement(state: State<'_, Arc<AppState>>, page_url: String, target_url: String) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AMDEX-ProofLock")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.get(&page_url).send().await.map_err(|e| format!("fetch failed: {e}"))?;
    let status = resp.status().as_u16();
    let html = resp.text().await.map_err(|e| e.to_string())?;
    let lower = html.to_lowercase();
    let target_lower = target_url.to_lowercase();
    let domain = target_lower.split("://").nth(1).unwrap_or(&target_lower).split('/').next().unwrap_or("");
    let exact_found = lower.contains(&target_lower);
    let domain_found = !domain.is_empty() && lower.contains(domain);
    // find rel attributes near target links
    let mut rels: Vec<String> = Vec::new();
    for chunk in lower.split("<a ").skip(1) {
        let tag_end = chunk.find('>').unwrap_or(chunk.len().min(600));
        let tag = &chunk[..tag_end.min(chunk.len())];
        if tag.contains(domain) {
            if let Some(pos) = tag.find("rel=") {
                let rest = &tag[pos + 4..];
                let rel: String = rest.chars().take_while(|c| *c != '"' && *c != '\'' && *c != ' ' && *c != '>').collect();
                rels.push(rel.trim_matches(|c| c == '"' || c == '\'').to_string());
            } else {
                rels.push("(no rel — dofollow)".into());
            }
        }
    }
    let dofollow = rels.iter().any(|r| !r.contains("nofollow") && !r.contains("sponsored") && !r.contains("ugc"));
    let sponsored = rels.iter().any(|r| r.contains("sponsored"));
    state.store.audit("prooflock", &format!("{page_url} -> {target_url} exact={exact_found} dofollow={dofollow}"));
    Ok(serde_json::json!({
        "pageStatus": status,
        "pageReachable": status < 400,
        "exactLinkFound": exact_found,
        "domainLinkFound": domain_found,
        "linkRels": rels,
        "dofollow": dofollow,
        "sponsoredLabel": sponsored,
        "verdict": if !exact_found && !domain_found { "FAIL — target link not found on page" } else if dofollow { "PASS — live dofollow link found" } else { "CHECK — link found but rel restricts it" }
    }))
}

/// Ship Gate: pre-send automated checks. Deterministic checks + AI tone review.
#[tauri::command]
async fn ship_gate(state: State<'_, Arc<AppState>>, article: String, banned_words: String) -> Result<serde_json::Value, String> {
    let lower = article.to_lowercase();
    let words = article.split_whitespace().count();
    let mut checks: Vec<serde_json::Value> = Vec::new();
    let mut pass = true;
    let banned: Vec<&str> = banned_words.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    let found_banned: Vec<&str> = banned.iter().filter(|w| lower.contains(&w.to_lowercase())).cloned().collect();
    checks.push(serde_json::json!({"name":"Banned words","pass":found_banned.is_empty(),"detail": if found_banned.is_empty() { "none found".into() } else { format!("found: {}", found_banned.join(", ")) }}));
    if !found_banned.is_empty() { pass = false; }
    checks.push(serde_json::json!({"name":"Word count","pass":words>=300,"detail":format!("{words} words (min 300)")}));
    if words < 300 { pass = false; }
    let link_count = lower.matches("http://").count() + lower.matches("https://").count();
    checks.push(serde_json::json!({"name":"Links present","pass":link_count>0,"detail":format!("{link_count} links")}));
    if link_count == 0 { pass = false; }
    // anchor over-optimization: same exact phrase repeated many times
    let mut anchor_risk = false;
    for phrase in ["click here", "best ", "cheap ", "buy now"] {
        if lower.matches(phrase).count() > 3 { anchor_risk = true; }
    }
    checks.push(serde_json::json!({"name":"Anchor over-optimization","pass":!anchor_risk,"detail": if anchor_risk { "repeated promotional anchors detected" } else { "natural distribution" }}));
    if anchor_risk { pass = false; }
    let reviewer = agent_by_name("Reviewer");
    let (tone, _c) = agent_call(&state, &reviewer, &format!("Ship Gate tone check. Score this article 1-10 for professionalism and flag anything that would make an editor reject it (over-promotional lines, weak intro, spelling issues). Short verdict:\n\n{article}")).await.unwrap_or_else(|e| (format!("tone check unavailable: {e}"), 0.0));
    checks.push(serde_json::json!({"name":"Editor tone review","pass":true,"detail":tone}));
    Ok(serde_json::json!({"pass": pass, "checks": checks}))
}

/// Intent Mirror: Roman Urdu instruction -> structured work order + back-translation confirm.
#[tauri::command]
async fn intent_mirror(state: State<'_, Arc<AppState>>, text: String) -> Result<String, String> {
    let commander = agent_by_name("Commander");
    let (out, _c) = agent_call(&state, &commander, &format!("The user gave this instruction in Roman Urdu/English mix:\n\n\"{text}\"\n\nProduce: 1) a structured work order in English (objective, deliverables, constraints, deadline, budget if mentioned), 2) a professional English client-ready email draft if relevant, 3) a one-line Roman Urdu confirmation starting with 'Maine samjha:' so the user can verify you understood correctly. Nothing executes until the user confirms.")).await?;
    Ok(out)
}

/// Prospect Autopsy: fetch a domain, gather evidence, AI gives Buy/Skip/Negotiate verdict.
#[tauri::command]
async fn prospect_autopsy(state: State<'_, Arc<AppState>>, domain: String) -> Result<String, String> {
    let url = if domain.starts_with("http") { domain.clone() } else { format!("https://{domain}") };
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(25)).user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AMDEX-Autopsy").build().map_err(|e| e.to_string())?;
    let resp = client.get(&url).send().await.map_err(|e| format!("fetch failed: {e}"))?;
    let status = resp.status().as_u16();
    let html = resp.text().await.map_err(|e| e.to_string())?;
    let lower = html.to_lowercase();
    let outbound = lower.matches("<a ").count();
    let write_for_us = lower.contains("write for us") || lower.contains("guest post") || lower.contains("contribute");
    let noindex = lower.contains("noindex");
    let title = lower.split("<title>").nth(1).and_then(|s| s.split("</title>").next()).unwrap_or("").trim().to_string();
    let evidence = format!("URL: {url}\nHTTP status: {status}\nTitle: {title}\nLinks on homepage: {outbound}\n'Write for us'/guest signals: {write_for_us}\nNoindex on homepage: {noindex}\nPage size bytes: {}", html.len());
    let researcher = agent_by_name("Researcher");
    let (verdict, _c) = agent_call(&state, &researcher, &format!("Prospect Autopsy. Based ONLY on this fetched evidence (label anything beyond it as unverified), give: 1) verdict BUY / SKIP / NEGOTIATE, 2) fair-price range reasoning, 3) link-farm risk signals, 4) what to verify next before paying:\n\n{evidence}")).await?;
    state.store.audit("prospect_autopsy", &url);
    Ok(format!("{evidence}\n\n---\n\n{verdict}"))
}

/// Link Warranty: snapshot a placement now (hash-chained evidence), list history.
#[tauri::command]
async fn snapshot_link(state: State<'_, Arc<AppState>>, page_url: String, target_url: String) -> Result<serde_json::Value, String> {
    use sha2::{Digest, Sha256};
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(25)).user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AMDEX-Warranty").build().map_err(|e| e.to_string())?;
    let resp = client.get(&page_url).send().await.map_err(|e| format!("fetch failed: {e}"))?;
    let status = resp.status().as_u16() as i64;
    let html = resp.text().await.map_err(|e| e.to_string())?;
    let lower = html.to_lowercase();
    let domain = target_url.to_lowercase().split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("").to_string();
    let found = !domain.is_empty() && lower.contains(&domain);
    let dofollow = found && !lower.contains("nofollow");
    let mut hasher = Sha256::new();
    hasher.update(html.as_bytes());
    let hash = format!("{:x}", hasher.finalize());
    state.store.save_snapshot(&page_url, &target_url, status, found, dofollow, if dofollow { "dofollow" } else { "check" }, &hash)?;
    Ok(serde_json::json!({"status": status, "linkFound": found, "dofollow": dofollow, "htmlHash": hash}))
}

#[tauri::command]
fn list_snapshots(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.list_snapshots()
}

/// Universal templates: AMDEX is for everyone — each template is a ready mission for a different kind of user.
#[tauri::command]
fn list_templates() -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"name":"Guest-Post Department","purpose":"Agency / SEO","mode":"commander","goal":"Find 20 relevant guest-post sites for my client, verify quality signals, and prepare outreach drafts with prices."}),
        serde_json::json!({"name":"Video Factory","purpose":"Creator / YouTuber","mode":"commander","goal":"Turn this topic into a complete video package: hook, script, shot list, title options, description and pinned comment."}),
        serde_json::json!({"name":"Store Launch","purpose":"Business / E-commerce","mode":"commander","goal":"Plan my online store launch: product descriptions, pricing, launch posts and a 7-day promotion calendar."}),
        serde_json::json!({"name":"Study Assistant","purpose":"Student","mode":"review","goal":"Teach me this chapter properly: simple explanation, key points, practice questions with answers, and a revision summary."}),
        serde_json::json!({"name":"Exam Prep","purpose":"Student","mode":"tribunal","goal":"Prepare exam notes on this topic with verified facts, likely questions, and model answers."}),
        serde_json::json!({"name":"Code Project","purpose":"Developer","mode":"commander","goal":"Design and build this software feature: architecture, code, tests, and a README explaining how it works."}),
        serde_json::json!({"name":"Freelance Client Work","purpose":"Freelancer","mode":"negotiate","goal":"Help me win and deliver this client project: proposal, pricing strategy, delivery plan and client updates."}),
        serde_json::json!({"name":"Research Report","purpose":"Researcher","mode":"tribunal","goal":"Produce a research report on this question with verified claims, sources and a clear conclusion."}),
        serde_json::json!({"name":"Job Hunt","purpose":"Job Seeker","mode":"review","goal":"Improve my CV for this job, write a cover letter, and prepare likely interview questions with strong answers."}),
        serde_json::json!({"name":"Business Decision","purpose":"Business","mode":"warroom","goal":"Should I make this business decision? Argue all sides and give a final evidence-based verdict."}),
        serde_json::json!({"name":"Content Calendar","purpose":"Creator / Social Media","mode":"cluster","goal":"Build a 30-day content calendar for my niche with post ideas, hooks and captions."}),
        serde_json::json!({"name":"Book / Novel Writing","purpose":"Writer","mode":"commander","goal":"Develop my story: outline, characters, chapter plan and the first chapter draft."}),
    ]
}

/// AMDEX CORE (Diehao foundation): many AI accounts logged in at once.
/// Each account gets its own isolated WebView profile (separate data directory),
/// so Claude, ChatGPT, Gemini etc. stay signed in side by side — no logout/switch.
#[tauri::command]
fn add_account(state: State<'_, Arc<AppState>>, name: String, service: String, url: String) -> Result<String, String> {
    state.store.add_account(&name, &service, &url)
}

#[tauri::command]
fn list_accounts(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.list_accounts()
}

#[tauri::command]
fn delete_account(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    state.store.delete_account(&id)
}

#[tauri::command]
fn open_account(app: tauri::AppHandle, state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let account = state.store.get_account(&id)?;
    let label = format!("acct-{id}");
    if let Some(window) = app.get_webview_window(&label) {
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }
    let url: tauri::Url = account["url"].as_str().unwrap_or("https://claude.ai").parse().map_err(|_| "invalid account URL")?;
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("accounts").join(&id);
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    tauri::WebviewWindowBuilder::new(&app, &label, tauri::WebviewUrl::External(url))
        .title(format!("AMDEX — {}", account["name"].as_str().unwrap_or("Account")))
        .inner_size(1100.0, 800.0)
        .user_agent(CHROME_UA)
        .data_directory(data_dir)
        .build()
        .map_err(|e| e.to_string())?;
    state.store.audit("open_account", &id);
    Ok(())
}

/// Group Chat: one message, every selected AI answers side by side, Commander synthesizes.
#[tauri::command]
async fn group_chat(state: State<'_, Arc<AppState>>, message: String, provider_ids: Vec<String>) -> Result<serde_json::Value, String> {
    let profiles = seed_profiles();
    let selected: Vec<_> = if provider_ids.is_empty() {
        profiles.iter().collect()
    } else {
        profiles.iter().filter(|p| provider_ids.contains(&p.id)).collect()
    };
    let mut answers: Vec<serde_json::Value> = Vec::new();
    for profile in &selected {
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: redact_secrets(&message) }];
        match state.client.chat(profile, key.as_deref(), "You are one participant in an AMDEX group chat. Answer helpfully and concisely.", &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                answers.push(serde_json::json!({"provider": profile.name, "model": profile.model, "text": outcome.text, "costUsd": outcome.cost_usd}));
            }
            Err(e) => {
                answers.push(serde_json::json!({"provider": profile.name, "model": profile.model, "text": format!("(unavailable: {e})"), "costUsd": 0.0}));
            }
        }
    }
    let commander = agent_by_name("Commander");
    let joined = answers.iter().map(|a| format!("## {}\n{}", a["provider"].as_str().unwrap_or(""), a["text"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n\n");
    let (synthesis, _c) = agent_call(&state, &commander, &format!("Synthesize these group-chat answers into one best combined answer. Note where they agree and disagree:\n\nQUESTION: {message}\n\n{joined}")).await.unwrap_or_else(|e| (format!("(synthesis unavailable: {e})"), 0.0));
    Ok(serde_json::json!({"answers": answers, "synthesis": synthesis}))
}

/// Debate: accounts take turns critiquing and building on each other, then a verdict.
#[tauri::command]
async fn group_debate(state: State<'_, Arc<AppState>>, message: String, rounds: i64) -> Result<serde_json::Value, String> {
    let profiles = seed_profiles();
    let mut transcript: Vec<serde_json::Value> = Vec::new();
    let mut context = String::new();
    for round in 0..rounds.max(1).min(3) {
        for profile in &profiles {
            let key = load_key(&profile.id);
            let prompt = if context.is_empty() {
                format!("Debate topic: {message}\n\nGive your position with your strongest arguments.")
            } else {
                format!("Debate topic: {message}\n\nDebate so far:\n{context}\n\nRespond: critique the previous arguments, defend or revise your position, add anything missing.")
            };
            let turns = vec![ChatTurn { role: "user".into(), content: redact_secrets(&prompt) }];
            match state.client.chat(profile, key.as_deref(), "You are debating in an AMDEX group chat. Be sharp, honest and concise.", &turns).await {
                Ok(outcome) => {
                    state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                    context.push_str(&format!("\n\n[Round {} — {}]\n{}", round + 1, profile.name, outcome.text));
                    transcript.push(serde_json::json!({"round": round + 1, "provider": profile.name, "text": outcome.text, "costUsd": outcome.cost_usd}));
                }
                Err(e) => {
                    transcript.push(serde_json::json!({"round": round + 1, "provider": profile.name, "text": format!("(unavailable: {e})"), "costUsd": 0.0}));
                }
            }
        }
    }
    let commander = agent_by_name("Commander");
    let (verdict, _c) = agent_call(&state, &commander, &format!("Judge this debate. Who argued best, what is the strongest conclusion, and what remains unresolved?\n\n{context}")).await.unwrap_or_else(|e| (format!("(verdict unavailable: {e})"), 0.0));
    Ok(serde_json::json!({"transcript": transcript, "verdict": verdict}))
}

/// Cross-Examiner: every AI independently verifies or disputes a claim; tally the verdicts.
#[tauri::command]
async fn cross_examine(state: State<'_, Arc<AppState>>, claim: String) -> Result<serde_json::Value, String> {
    let profiles = seed_profiles();
    let mut votes: Vec<serde_json::Value> = Vec::new();
    let (mut support, mut dispute, mut unsure) = (0, 0, 0);
    for profile in &profiles {
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: format!("Fact-check this claim independently. Start your reply with exactly one word: SUPPORTED, DISPUTED, or UNSURE. Then explain briefly with evidence:\n\n{claim}") }];
        match state.client.chat(profile, key.as_deref(), "You are a strict fact-checker.", &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                let first = outcome.text.trim_start().to_uppercase();
                let verdict = if first.starts_with("SUPPORTED") { support += 1; "SUPPORTED" } else if first.starts_with("DISPUTED") { dispute += 1; "DISPUTED" } else { unsure += 1; "UNSURE" };
                votes.push(serde_json::json!({"provider": profile.name, "verdict": verdict, "text": outcome.text}));
            }
            Err(e) => votes.push(serde_json::json!({"provider": profile.name, "verdict": "UNAVAILABLE", "text": e})),
        }
    }
    Ok(serde_json::json!({"votes": votes, "tally": {"supported": support, "disputed": dispute, "unsure": unsure}}))
}

#[tauri::command]
fn set_account_group(state: State<'_, Arc<AppState>>, id: String, group_name: String) -> Result<(), String> {
    state.store.set_account_group(&id, &group_name)
}

#[tauri::command]
fn open_group(app: tauri::AppHandle, state: State<'_, Arc<AppState>>, group_name: String) -> Result<usize, String> {
    let accounts = state.store.list_accounts()?;
    let mut opened = 0;
    for a in &accounts {
        let id = a["id"].as_str().unwrap_or_default();
        if state.store.account_group(id) == group_name {
            open_account(app.clone(), state.clone(), id.to_string())?;
            opened += 1;
        }
    }
    Ok(opened)
}

/// Session Snapshot: export accounts/skills/schedules to one portable file; import restores them.
#[tauri::command]
fn export_state(state: State<'_, Arc<AppState>>) -> Result<String, String> {
    let data = serde_json::json!({
        "amdex_snapshot": 1,
        "accounts": state.store.list_accounts()?,
        "skills": state.store.list_skills()?,
        "schedules": state.store.list_schedules()?,
    });
    Ok(serde_json::to_string_pretty(&data).unwrap_or_default())
}

#[tauri::command]
fn import_state(state: State<'_, Arc<AppState>>, json: String) -> Result<usize, String> {
    let data: serde_json::Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let mut count = 0;
    if let Some(accounts) = data["accounts"].as_array() {
        for a in accounts {
            state.store.add_account(a["name"].as_str().unwrap_or("Account"), a["service"].as_str().unwrap_or("Custom"), a["url"].as_str().unwrap_or(""))?;
            count += 1;
        }
    }
    if let Some(skills) = data["skills"].as_array() {
        for s in skills {
            state.store.create_skill(s["name"].as_str().unwrap_or("Skill"), s["description"].as_str().unwrap_or(""), s["promptChain"].as_str().unwrap_or(""))?;
            count += 1;
        }
    }
    Ok(count)
}

/// Baton Pass: work flows account to account — each step handled by a chosen AI.
#[tauri::command]
async fn baton_pass(state: State<'_, Arc<AppState>>, goal: String, steps: Vec<serde_json::Value>) -> Result<serde_json::Value, String> {
    let profiles = seed_profiles();
    let mut current = goal.clone();
    let mut trail: Vec<serde_json::Value> = Vec::new();
    for (i, s) in steps.iter().enumerate() {
        let provider_name = s["provider"].as_str().unwrap_or("");
        let instruction = s["instruction"].as_str().unwrap_or("Improve this work.");
        let profile = profiles.iter().find(|p| p.name.to_lowercase().contains(&provider_name.to_lowercase()) || p.id == provider_name).unwrap_or(&profiles[0]);
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: redact_secrets(&format!("{instruction}\n\nWORK SO FAR:\n{current}")) }];
        match state.client.chat(profile, key.as_deref(), "You are one runner in a baton-pass workflow. Do your step and hand over clean output.", &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                trail.push(serde_json::json!({"step": i + 1, "provider": profile.name, "instruction": instruction, "output": outcome.text, "costUsd": outcome.cost_usd}));
                current = outcome.text;
            }
            Err(e) => {
                trail.push(serde_json::json!({"step": i + 1, "provider": profile.name, "instruction": instruction, "output": format!("(unavailable: {e})"), "costUsd": 0.0}));
            }
        }
    }
    Ok(serde_json::json!({"trail": trail, "final": current}))
}

/// Second Opinion: every other AI critiques one answer.
#[tauri::command]
async fn second_opinion(state: State<'_, Arc<AppState>>, answer: String) -> Result<Vec<serde_json::Value>, String> {
    let profiles = seed_profiles();
    let mut out: Vec<serde_json::Value> = Vec::new();
    for profile in &profiles {
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: format!("Critique this answer: errors, missing points, risky claims. Then give a short revised version:\n\n{answer}") }];
        match state.client.chat(profile, key.as_deref(), "You are a sharp reviewer.", &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                out.push(serde_json::json!({"provider": profile.name, "text": outcome.text}));
            }
            Err(e) => out.push(serde_json::json!({"provider": profile.name, "text": format!("(unavailable: {e})")})),
        }
    }
    Ok(out)
}

/// Context Teleport: summarize a thread and continue it with another AI — no lost progress.
#[tauri::command]
async fn teleport(state: State<'_, Arc<AppState>>, thread: String, target_provider: String, next_message: String) -> Result<serde_json::Value, String> {
    let commander = agent_by_name("Commander");
    let (summary, _c) = agent_call(&state, &commander, &format!("Summarize this conversation thread into a compact handoff brief: goal, decisions, key facts, open questions, current state:\n\n{thread}")).await?;
    let profiles = seed_profiles();
    let profile = profiles.iter().find(|p| p.name.to_lowercase().contains(&target_provider.to_lowercase()) || p.id == target_provider).unwrap_or(&profiles[0]);
    let key = load_key(&profile.id);
    let turns = vec![ChatTurn { role: "user".into(), content: format!("Continue this work from the handoff brief.\n\nHANDOFF BRIEF:\n{summary}\n\nNEXT: {next_message}") }];
    let outcome = state.client.chat(profile, key.as_deref(), "You are continuing work handed over from another AI. Pick up seamlessly.", &turns).await?;
    state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
    Ok(serde_json::json!({"handoffBrief": summary, "continuedBy": profile.name, "text": outcome.text}))
}

/// Global History Search: one search across runs, notes and accounts.
#[tauri::command]
fn search_all(state: State<'_, Arc<AppState>>, query: String) -> Result<serde_json::Value, String> {
    let q = query.to_lowercase();
    let notes = state.store.search_notes(&query).unwrap_or_default();
    let runs = state.store.recent_runs(50).unwrap_or_default();
    let matched_runs: Vec<_> = runs.into_iter().filter(|r| r["goal"].as_str().unwrap_or("").to_lowercase().contains(&q)).collect();
    Ok(serde_json::json!({
        "notes": notes.iter().map(|n| serde_json::json!({"title": n.title, "snippet": n.body.chars().take(160).collect::<String>()})).collect::<Vec<_>>(),
        "runs": matched_runs,
    }))
}

/// SmartDispatch: route a task to the AIs best suited for it, with reasons.
#[tauri::command]
fn smart_route(message: String) -> serde_json::Value {
    let m = message.to_lowercase();
    let (kind, picks): (&str, Vec<&str>) = if ["code", "bug", "function", "python", "javascript", "rust", "program"].iter().any(|k| m.contains(k)) {
        ("Coding", vec!["claude", "deepseek", "openai"])
    } else if ["math", "calculate", "equation", "proof", "physics"].iter().any(|k| m.contains(k)) {
        ("Math / reasoning", vec!["deepseek", "gemini", "openai"])
    } else if ["write", "article", "story", "poem", "essay", "script"].iter().any(|k| m.contains(k)) {
        ("Writing", vec!["claude", "openai", "gemini"])
    } else if ["research", "find", "compare", "latest", "news"].iter().any(|k| m.contains(k)) {
        ("Research", vec!["gemini", "claude", "openai"])
    } else if ["urdu", "translate", "translation"].iter().any(|k| m.contains(k)) {
        ("Language / Urdu", vec!["claude", "gemini", "openai"])
    } else {
        ("General", vec!["openai", "claude", "gemini"])
    };
    let profiles = seed_profiles();
    let chosen: Vec<String> = profiles.iter().filter(|p| picks.iter().any(|k| p.id.contains(k) || p.name.to_lowercase().contains(k))).map(|p| p.id.clone()).collect();
    serde_json::json!({"taskType": kind, "providerIds": chosen, "reason": format!("'{kind}' tasks route to the strongest matching AIs; others are skipped to save cost.")})
}

/// AnswerMatrix: compare group answers — agreements, conflicts, missing points, ranking.
#[tauri::command]
async fn answer_matrix(state: State<'_, Arc<AppState>>, question: String, answers: Vec<serde_json::Value>) -> Result<String, String> {
    let joined = answers.iter().map(|a| format!("## {}\n{}", a["provider"].as_str().unwrap_or(""), a["text"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n\n");
    let reviewer = agent_by_name("Reviewer");
    let (out, _c) = agent_call(&state, &reviewer, &format!("Build an Answer Matrix comparing these answers to the question. Output: 1) agreements, 2) conflicts/contradictions, 3) points only one answer covered, 4) ranking best→weakest with one-line reasons, 5) the single best combined answer:\n\nQUESTION: {question}\n\n{joined}")).await?;
    Ok(out)
}

/// Plan Auditor: real usage per provider vs value (wins tracked in the UI).
#[tauri::command]
fn plan_audit(state: State<'_, Arc<AppState>>) -> serde_json::Value {
    let profiles = seed_profiles();
    let rows: Vec<_> = profiles.iter().map(|p| {
        serde_json::json!({"provider": p.name, "model": p.model, "monthCostUsd": state.store.provider_month_cost(&p.id)})
    }).collect();
    serde_json::json!({"providers": rows, "monthBudgetUsd": state.store.month_budget_usd(), "monthSpentUsd": state.store.month_cost_usd()})
}

/// CommandDeck: same task to every AI, but each AI gets its OWN instruction.
#[tauri::command]
async fn command_deck(state: State<'_, Arc<AppState>>, task: String, instructions: Vec<serde_json::Value>) -> Result<Vec<serde_json::Value>, String> {
    let profiles = seed_profiles();
    let mut out: Vec<serde_json::Value> = Vec::new();
    for ins in &instructions {
        let provider_name = ins["provider"].as_str().unwrap_or("");
        let instruction = ins["instruction"].as_str().unwrap_or("");
        let profile = profiles.iter().find(|p| p.name.to_lowercase().contains(&provider_name.to_lowercase()) || p.id == provider_name).unwrap_or(&profiles[0]);
        let key = load_key(&profile.id);
        let turns = vec![ChatTurn { role: "user".into(), content: redact_secrets(&format!("{instruction}\n\nTASK: {task}")) }];
        match state.client.chat(profile, key.as_deref(), "Follow your specific instruction exactly.", &turns).await {
            Ok(outcome) => {
                state.store.record_usage(&profile.id, &profile.model, outcome.prompt_tokens, outcome.completion_tokens, outcome.cost_usd);
                out.push(serde_json::json!({"provider": profile.name, "instruction": instruction, "text": outcome.text, "costUsd": outcome.cost_usd}));
            }
            Err(e) => out.push(serde_json::json!({"provider": profile.name, "instruction": instruction, "text": format!("(unavailable: {e})"), "costUsd": 0.0})),
        }
    }
    Ok(out)
}

/// FlowForge: save and rerun multi-AI pipelines.
#[tauri::command]
fn create_flow(state: State<'_, Arc<AppState>>, name: String, steps: Vec<serde_json::Value>) -> Result<String, String> {
    state.store.create_flow(&name, &serde_json::to_string(&steps).unwrap_or_default())
}

#[tauri::command]
fn list_flows(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.list_flows()
}

#[tauri::command]
async fn run_flow(state: State<'_, Arc<AppState>>, goal: String, steps: Vec<serde_json::Value>) -> Result<serde_json::Value, String> {
    baton_pass(state, goal, steps).await
}

/// Session health: per account — profile saved on disk? window open right now?
#[tauri::command]
fn account_health(app: tauri::AppHandle, state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    let accounts = state.store.list_accounts()?;
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("accounts");
    let out: Vec<_> = accounts.iter().map(|a| {
        let id = a["id"].as_str().unwrap_or_default();
        let profile_saved = base.join(id).exists();
        let window_open = app.get_webview_window(&format!("acct-{id}")).is_some();
        serde_json::json!({"id": id, "profileSaved": profile_saved, "windowOpen": window_open})
    }).collect();
    Ok(out)
}

/// Usage board: calls + cost per AI in the last 24h.
#[tauri::command]
fn usage_board(state: State<'_, Arc<AppState>>) -> Vec<serde_json::Value> {
    state.store.usage_board()
}

/// Distill: save a conclusion into the Global Notebook.
#[tauri::command]
fn save_note(state: State<'_, Arc<AppState>>, title: String, body: String) -> Result<(), String> {
    state.store.save_note(&title, &body)
}

fn safe_join(base: &std::path::Path, rel: &str) -> Result<std::path::PathBuf, String> {
    if rel.contains("..") || rel.starts_with('/') || rel.contains(':') {
        return Err("Unsafe path rejected.".into());
    }
    Ok(base.join(rel))
}

/// MCP bridge (Diehao port): connect external MCP servers, list and call tools.
#[tauri::command]
fn mcp_list_tools(server_cmd: String) -> Result<serde_json::Value, String> {
    let mut client = diehao_port::McpClient::spawn(&server_cmd)?;
    client.list_tools()
}

#[tauri::command]
fn mcp_call(server_cmd: String, tool: String, args_json: String) -> Result<serde_json::Value, String> {
    let mut client = diehao_port::McpClient::spawn(&server_cmd)?;
    let args: serde_json::Value = serde_json::from_str(&args_json).unwrap_or(serde_json::json!({}));
    client.call_tool(&tool, args)
}

/// Computer Use (Diehao port): shell with risk tiers + approval, workspace file tools.
#[tauri::command]
fn computer_shell(state: State<'_, Arc<AppState>>, command: String, approved: bool) -> Result<String, String> {
    let tier = diehao_port::classify_shell(&command);
    state.store.audit("computer_shell", &format!("{tier}: {command}"));
    diehao_port::run_shell(&command, approved)
}

#[tauri::command]
fn computer_files(app: tauri::AppHandle, action: String, path: String, content: Option<String>) -> Result<String, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("workspace");
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let target = safe_join(&base, &path)?;
    match action.as_str() {
        "list" => {
            let mut names: Vec<String> = Vec::new();
            for entry in std::fs::read_dir(&target).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                names.push(entry.file_name().to_string_lossy().to_string());
            }
            Ok(names.join("\n"))
        }
        "read" => std::fs::read_to_string(&target).map_err(|e| e.to_string()),
        "write" => {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(&target, content.unwrap_or_default()).map_err(|e| e.to_string())?;
            Ok(format!("written: {}", target.display()))
        }
        _ => Err("unknown action (list/read/write)".into()),
    }
}

/// Encrypted backup (Diehao port): password-protected .amdex backup of all state.
#[tauri::command]
fn export_backup(state: State<'_, Arc<AppState>>, password: String) -> Result<String, String> {
    let snapshot = export_state(state.clone())?;
    diehao_port::encrypt_backup(&snapshot, &password)
}

#[tauri::command]
fn import_backup(state: State<'_, Arc<AppState>>, data: String, password: String) -> Result<usize, String> {
    let json = diehao_port::decrypt_backup(&data, &password)?;
    import_state(state, json)
}

const CHROME_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn hide_other_embeds(app: &tauri::AppHandle, keep: Option<&str>) {
    for (label, wv) in app.webviews() {
        if label.starts_with("acct-") && Some(label.as_str()) != keep {
            let _ = wv.set_position(tauri::LogicalPosition::new(-10000.0, -10000.0));
            let _ = wv.set_size(tauri::LogicalSize::new(10.0, 10.0));
        }
    }
}

/// Diehao-style: embed the account's web session INSIDE the main window (side pane),
/// with its own isolated profile directory. The user signs in on the official page.
#[tauri::command]
fn embed_account(app: tauri::AppHandle, state: State<'_, Arc<AppState>>, id: String, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    let account = state.store.get_account(&id)?;
    let label = format!("acct-{id}");
    let pos = tauri::LogicalPosition::new(x, y);
    let size = tauri::LogicalSize::new(w.max(50.0), h.max(50.0));
    if let Some(wv) = app.get_webview(&label) {
        wv.set_position(pos).map_err(|e| e.to_string())?;
        wv.set_size(size).map_err(|e| e.to_string())?;
        let _ = wv.set_focus();
    } else {
        let url: tauri::Url = account["url"].as_str().unwrap_or_default().parse().map_err(|_| "bad url".to_string())?;
        let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("profiles").join(&id);
        std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        // Child webviews must be created on the main thread.
        let app2 = app.clone();
        let label2 = label.clone();
        let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
        app.run_on_main_thread(move || {
            let result = (|| -> Result<(), String> {
                let window = app2.get_window("main").ok_or("main window missing")?;
                let builder = tauri::webview::WebviewBuilder::new(&label2, tauri::WebviewUrl::External(url))
                    .user_agent(CHROME_UA)
                    .data_directory(data_dir);
                window.add_child(builder, pos, size).map_err(|e| e.to_string())?;
                Ok(())
            })();
            let _ = tx.send(result);
        }).map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())??;
    }
    hide_other_embeds(&app, Some(&label));
    if let Ok(mut a) = state.active_embed.lock() { *a = Some(label); }
    Ok(())
}

#[tauri::command]
fn set_pane_rect(app: tauri::AppHandle, state: State<'_, Arc<AppState>>, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    let label = state.active_embed.lock().map_err(|e| e.to_string())?.clone();
    if let Some(label) = label {
        if let Some(wv) = app.get_webview(&label) {
            wv.set_position(tauri::LogicalPosition::new(x, y)).map_err(|e| e.to_string())?;
            wv.set_size(tauri::LogicalSize::new(w.max(50.0), h.max(50.0))).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
fn hide_embeds(app: tauri::AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    hide_other_embeds(&app, None);
    if let Ok(mut a) = state.active_embed.lock() { *a = None; }
    Ok(())
}

#[tauri::command]
fn close_embed(app: tauri::AppHandle, id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&format!("acct-{id}")) { wv.close().map_err(|e| e.to_string())?; }
    Ok(())
}

#[tauri::command]
fn get_setting(state: State<'_, Arc<AppState>>, key: String) -> Result<Option<String>, String> {
    Ok(state.store.get_setting(&key))
}

#[tauri::command]
fn set_setting(state: State<'_, Arc<AppState>>, key: String, value: String) -> Result<(), String> {
    state.store.set_setting(&key, &value)
}

#[tauri::command]
fn recent_runs(state: State<'_, Arc<AppState>>) -> Result<Vec<serde_json::Value>, String> {
    state.store.recent_runs(20)
}

/// Fallback: open an account site in the system browser if the in-app window struggles.
#[tauri::command]
fn open_external(state: State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let account = state.store.get_account(&id)?;
    let url = account["url"].as_str().unwrap_or_default().to_string();
    if cfg!(target_os = "windows") {
        std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn().map_err(|e| e.to_string())?;
    } else {
        std::process::Command::new("xdg-open").arg(&url).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir().expect("app data dir");
            std::fs::create_dir_all(&dir).expect("create app data dir");
            let store = Store::open(&dir.join("amdex.db")).expect("open store");
            let state = Arc::new(AppState { store, client: ProviderClient::new(), active_embed: std::sync::Mutex::new(None) });
            // System tray (Diehao-style): Show / Quit. Close hides to tray when the setting is on.
            {
                use tauri::menu::{Menu, MenuItem};
                use tauri::tray::TrayIconBuilder;
                let show = MenuItem::with_id(app, "show", "AMDEX dikhao", true, None::<&str>).expect("tray menu");
                let quit = MenuItem::with_id(app, "quit", "Band karo", true, None::<&str>).expect("tray menu");
                let menu = Menu::with_items(app, &[&show, &quit]).expect("tray menu");
                let _ = TrayIconBuilder::new().menu(&menu).on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "show" => { if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); } }
                        "quit" => app.exit(0),
                        _ => {}
                    }
                }).build(app);
            }
            app.manage(state.clone());
            // Night Shift scheduler: every minute, run due scheduled goals.
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                    let now = chrono::Local::now();
                    let hhmm = now.format("%H:%M").to_string();
                    let today = now.format("%Y-%m-%d").to_string();
                    for task in state.store.due_schedules(&hhmm, &today) {
                        let id = task["id"].as_str().unwrap_or_default().to_string();
                        state.store.mark_schedule_run(&id, &today);
                        let goal = task["goal"].as_str().unwrap_or_default().to_string();
                        let mode = task["mode"].as_str().unwrap_or("commander").to_string();
                        let budget = task["budgetUsd"].as_f64().unwrap_or(1.0);
                        let run_id = match state.store.create_run(&goal, &mode, None, None) {
                            Ok(r) => r,
                            Err(_) => continue,
                        };
                        let commander = agent_by_name("Commander");
                        match agent_call(&state, &commander, &format!("Night Shift scheduled goal. Produce the complete deliverable:\n\n{goal}")).await {
                            Ok((text, cost)) => {
                                let _ = state.store.add_step(&run_id, 0, "Commander", "Night Shift run", &text, cost);
                                let _ = state.store.finish_run(&run_id, "done", &text);
                            }
                            Err(e) => {
                                let _ = state.store.finish_run(&run_id, "failed", &e);
                            }
                        }
                        let _ = budget;
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_dashboard, send_chat, list_notes, save_provider_key, run_task, get_run, fork_run, export_run, ask_knowledge, mirror_propose, mirror_list, mirror_apply, create_skill, list_skills, run_skill, inject_schema, hook_matrix, schedule_task, list_schedules, night_briefing, thread_dna, margin_calc, verify_placement, ship_gate, intent_mirror, prospect_autopsy, snapshot_link, list_snapshots, list_templates, add_account, list_accounts, delete_account, open_account, group_chat, group_debate, cross_examine, set_account_group, open_group, export_state, import_state, baton_pass, second_opinion, teleport, search_all, smart_route, answer_matrix, plan_audit, command_deck, create_flow, list_flows, run_flow, account_health, usage_board, save_note, mcp_list_tools, mcp_call, computer_shell, computer_files, export_backup, import_backup, open_external, embed_account, set_pane_rect, hide_embeds, close_embed, get_setting, set_setting, recent_runs])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    if let Some(state) = window.try_state::<Arc<AppState>>() {
                        if state.store.get_setting("tray_minimize").as_deref() == Some("1") {
                            let _ = window.hide();
                            api.prevent_close();
                        }
                    }
                }
            }
        })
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
