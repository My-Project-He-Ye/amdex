import type { Agent, ChatMessage, DashboardState, Note, ProviderProfile } from "./types";

// Tauri bridge with a browser fallback so the UI also runs standalone for design review.
async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const w = window as unknown as { __TAURI_INTERNALS__?: unknown };
  if (w.__TAURI_INTERNALS__) {
    const { invoke: tauriInvoke } = await import("@tauri-apps/api/core");
    return tauriInvoke<T>(cmd, args);
  }
  throw new Error("browser-fallback");
}

const mockProviders: ProviderProfile[] = [
  { id: "p-openai", kind: "openai", name: "OpenAI", baseUrl: "https://api.openai.com/v1", model: "gpt-5", hasKey: true, healthy: true, latencyMs: 212 },
  { id: "p-gemini", kind: "gemini", name: "Gemini", baseUrl: "https://generativelanguage.googleapis.com", model: "gemini-2.5-pro", hasKey: true, healthy: true, latencyMs: 188 },
  { id: "p-anthropic", kind: "anthropic", name: "Claude", baseUrl: "https://api.anthropic.com", model: "claude-sonnet-4-5", hasKey: true, healthy: true, latencyMs: 240 },
  { id: "p-openrouter", kind: "openrouter", name: "OpenRouter", baseUrl: "https://openrouter.ai/api/v1", model: "auto", hasKey: false, healthy: false, latencyMs: null },
  { id: "p-ollama", kind: "ollama", name: "Ollama Local", baseUrl: "http://127.0.0.1:11434", model: "llama3.1", hasKey: true, healthy: true, latencyMs: 34 },
];

const mockAgents: Agent[] = [
  { id: "a-commander", name: "Commander", role: "Task delegation & synthesis", instructions: "Break goals into subtasks, dispatch, synthesize.", providerId: "p-openai", model: "gpt-5", status: "running", hue: 252 },
  { id: "a-researcher", name: "Researcher", role: "Web research & sources", instructions: "Gather verified sources with citations.", providerId: "p-gemini", model: "gemini-2.5-pro", status: "running", hue: 330 },
  { id: "a-writer", name: "Writer", role: "Drafting & polish", instructions: "Write clear, premium copy.", providerId: "p-anthropic", model: "claude-sonnet-4-5", status: "awaiting_approval", hue: 282 },
  { id: "a-reviewer", name: "Reviewer", role: "Quality & fact check", instructions: "Verify claims, flag risks.", providerId: "p-openai", model: "gpt-5-mini", status: "idle", hue: 200 },
];

const mockState: DashboardState = {
  providers: mockProviders,
  agents: mockAgents,
  tasks: [
    { id: "t1", title: "Content pipeline — launch brief", mode: "commander", status: "running", progress: 62, costUsd: 0.41, startedAt: "19:02" },
    { id: "t2", title: "Competitor research digest", mode: "parallel", status: "awaiting_approval", progress: 88, costUsd: 0.23, startedAt: "18:47" },
    { id: "t3", title: "Support triage summary", mode: "review", status: "done", progress: 100, costUsd: 0.12, startedAt: "18:15" },
  ],
  usage: { todayCostUsd: 0.84, monthCostUsd: 4.28, monthBudgetUsd: 20, tokensToday: 182400, byDay: [0.3, 0.5, 0.42, 0.7, 0.62, 0.88, 0.84] },
  activity: [
    { id: "e1", text: "Commander dispatched 3 subtasks", at: "19:04" },
    { id: "e2", text: "Researcher added 4 sources to Notebook", at: "19:01" },
    { id: "e3", text: "Writer draft saved — awaiting your review", at: "18:58" },
    { id: "e4", text: "Encrypted backup completed", at: "18:30" },
  ],
};

export async function getDashboard(): Promise<DashboardState> {
  try { return await invoke<DashboardState>("get_dashboard"); } catch { return mockState; }
}

export async function sendChat(agentId: string, content: string): Promise<ChatMessage> {
  try {
    return await invoke<ChatMessage>("send_chat", { agentId, content });
  } catch {
    await new Promise((r) => setTimeout(r, 700));
    return { id: `m-${Date.now()}`, role: "assistant", agentName: "Commander", content: "Demo reply (browser preview). In the desktop app this runs through your configured provider with cost tracking and audit logging.", costUsd: 0.002 };
  }
}

export async function listNotes(): Promise<Note[]> {
  try { return await invoke<Note[]>("list_notes"); } catch {
    return [
      { id: "n1", title: "Launch brief — key points", body: "Premium positioning, Windows first, official APIs only.", tags: ["amdex", "launch"], pinned: true, updatedAt: "19:01" },
      { id: "n2", title: "Provider pricing notes", body: "Compare per-task cost across providers weekly.", tags: ["cost"], pinned: false, updatedAt: "18:20" },
    ];
  }
}

export interface RunStep { idx: number; agent: string; title: string; output: string; costUsd: number }
export interface RunResult { id: string; goal: string; mode: string; status: string; result: string; costUsd: number; steps: RunStep[] }

export async function runTask(goal: string, mode: string, budgetUsd: number, purpose?: string): Promise<RunResult> {
  try {
    return await invoke<RunResult>("run_task", { goal, mode, budgetUsd, purpose: purpose ?? null });
  } catch {
    await new Promise((r) => setTimeout(r, 900));
    return {
      id: `run-${Date.now()}`, goal, mode, status: "done", costUsd: 0.012,
      result: `Demo result (browser preview). In the desktop app, agents execute this goal step by step and produce the real deliverable here.\n\nGoal: ${goal}`,
      steps: [
        { idx: 0, agent: "Commander", title: "Plan", output: "Split goal into research + deliverable.", costUsd: 0.003 },
        { idx: 1, agent: "Researcher", title: "Research", output: "Gathered key facts with sources.", costUsd: 0.004 },
        { idx: 2, agent: "Writer", title: "Deliverable", output: "Produced the first complete draft.", costUsd: 0.005 },
      ],
    };
  }
}

export async function exportRun(runId: string): Promise<string> {
  try { return await invoke<string>("export_run", { runId }); }
  catch { return "# AMDEX Run\n\nDemo export (browser preview)."; }
}

export async function askKnowledge(question: string): Promise<{ answer: string; citations: string[] }> {
  try { return await invoke("ask_knowledge", { question }); }
  catch { return { answer: "Demo: in the desktop app I answer from your Notebook notes and cite them.", citations: ["Launch brief — key points"] }; }
}

export interface MirrorChange { id: string; path: string; content: string; risk: string; applied: boolean }
export async function mirrorList(): Promise<MirrorChange[]> {
  try { return await invoke<MirrorChange[]>("mirror_list"); } catch { return []; }
}
export async function mirrorPropose(path: string, content: string): Promise<string> {
  try { return await invoke<string>("mirror_propose", { path, content }); } catch { return `demo-${Date.now()}`; }
}
export async function mirrorApply(id: string): Promise<string> {
  try { return await invoke<string>("mirror_apply", { id }); } catch { return "(demo) workspace/" + id; }
}

export interface Skill { id: string; name: string; description: string; promptChain: string }
export async function listSkills(): Promise<Skill[]> {
  try { return await invoke<Skill[]>("list_skills"); } catch { return []; }
}
export async function createSkill(name: string, description: string, promptChain: string): Promise<string> {
  try { return await invoke<string>("create_skill", { name, description, promptChain }); } catch { return `demo-${Date.now()}`; }
}
export async function runSkill(skillId: string, input: string): Promise<RunResult> {
  try { return await invoke<RunResult>("run_skill", { skillId, input }); }
  catch { return runTask(`Skill run: ${input}`, "review", 1); }
}

export async function injectSchema(article: string): Promise<string> {
  try { return await invoke<string>("inject_schema", { article }); } catch { return "<!-- Demo schema (desktop app generates real JSON-LD) -->"; }
}
export async function hookMatrix(topic: string): Promise<string> {
  try { return await invoke<string>("hook_matrix", { topic }); } catch { return "| Angle | Hook |\n|---|---|\n| Demo | Desktop app generates 20 real hooks |"; }
}
export interface Schedule { id: string; goal: string; mode: string; runAt: string; budgetUsd: number; lastRunDay: string }
export async function scheduleTask(goal: string, mode: string, runAt: string, budgetUsd: number): Promise<string> {
  try { return await invoke<string>("schedule_task", { goal, mode, runAt, budgetUsd }); } catch { return `demo-${Date.now()}`; }
}
export async function listSchedules(): Promise<Schedule[]> {
  try { return await invoke<Schedule[]>("list_schedules"); } catch { return []; }
}
export interface BriefingRun { id: string; goal: string; mode: string; status: string; costUsd: number; createdAt: number }
export async function nightBriefing(): Promise<BriefingRun[]> {
  try { return await invoke<BriefingRun[]>("night_briefing"); } catch { return []; }
}

export async function threadDna(thread: string): Promise<string> {
  try { return await invoke<string>("thread_dna", { thread }); } catch { return "Demo dossier (desktop app reconstructs the full negotiation history)."; }
}
export interface MarginResult { totalCost: number; margin: number; marginPct: number; minSellFor30Pct: number; minSellFor50Pct: number; verdict: string }
export async function marginCalc(clientPrice: number, vendorCost: number, fees: number, otherCosts: number): Promise<MarginResult> {
  try { return await invoke<MarginResult>("margin_calc", { clientPrice, vendorCost, fees, otherCosts }); }
  catch {
    const totalCost = vendorCost + fees + otherCosts; const margin = clientPrice - totalCost;
    return { totalCost, margin, marginPct: clientPrice ? margin / clientPrice * 100 : 0, minSellFor30Pct: totalCost / 0.7, minSellFor50Pct: totalCost / 0.5, verdict: margin <= 0 ? "LOSS" : "OK" };
  }
}
export interface ProofResult { pageStatus: number; pageReachable: boolean; exactLinkFound: boolean; domainLinkFound: boolean; linkRels: string[]; dofollow: boolean; sponsoredLabel: boolean; verdict: string }
export async function verifyPlacement(pageUrl: string, targetUrl: string): Promise<ProofResult> {
  try { return await invoke<ProofResult>("verify_placement", { pageUrl, targetUrl }); }
  catch { return { pageStatus: 0, pageReachable: false, exactLinkFound: false, domainLinkFound: false, linkRels: [], dofollow: false, sponsoredLabel: false, verdict: "Demo — desktop app fetches the live page and checks the link." }; }
}

export interface ShipCheck { name: string; pass: boolean; detail: string }
export async function shipGate(article: string, bannedWords: string): Promise<{ pass: boolean; checks: ShipCheck[] }> {
  try { return await invoke("ship_gate", { article, bannedWords }); }
  catch { return { pass: false, checks: [{ name: "Demo", pass: false, detail: "Desktop app runs real checks." }] }; }
}
export async function intentMirror(text: string): Promise<string> {
  try { return await invoke<string>("intent_mirror", { text }); } catch { return "Maine samjha: (demo) desktop app Roman Urdu ko work order mein badalta hai."; }
}
export async function prospectAutopsy(domain: string): Promise<string> {
  try { return await invoke<string>("prospect_autopsy", { domain }); } catch { return "Demo verdict — desktop app fetches the site and gives Buy/Skip/Negotiate."; }
}
export async function snapshotLink(pageUrl: string, targetUrl: string): Promise<{ status: number; linkFound: boolean; dofollow: boolean; htmlHash: string }> {
  try { return await invoke("snapshot_link", { pageUrl, targetUrl }); } catch { return { status: 0, linkFound: false, dofollow: false, htmlHash: "demo" }; }
}

export interface Template { name: string; purpose: string; mode: string; goal: string }
export async function listTemplates(): Promise<Template[]> {
  try { return await invoke<Template[]>("list_templates"); }
  catch {
    return [
      { name: "Study Assistant", purpose: "Student", mode: "review", goal: "Teach me this chapter properly: simple explanation, key points, practice questions with answers." },
      { name: "Video Factory", purpose: "Creator / YouTuber", mode: "commander", goal: "Turn this topic into a complete video package: hook, script, titles, description." },
      { name: "Code Project", purpose: "Developer", mode: "commander", goal: "Design and build this software feature: architecture, code, tests, README." },
      { name: "Business Decision", purpose: "Business", mode: "warroom", goal: "Should I make this business decision? Argue all sides and give a verdict." },
    ];
  }
}

export interface Account { id: string; name: string; service: string; url: string; group?: string }
export async function listAccounts(): Promise<Account[]> {
  try { return await invoke<Account[]>("list_accounts"); } catch { return []; }
}
export async function addAccount(name: string, service: string, url: string): Promise<string> {
  try { return await invoke<string>("add_account", { name, service, url }); } catch { return `demo-${Date.now()}`; }
}
export async function deleteAccount(id: string): Promise<void> {
  try { await invoke("delete_account", { id }); } catch { /* demo */ }
}
export async function openAccount(id: string): Promise<void> {
  try { await invoke("open_account", { id }); } catch { /* desktop only */ }
}
export async function openExternal(id: string): Promise<void> {
  try { await invoke("open_external", { id }); } catch { /* desktop only */ }
}
export interface PaneRect { x: number; y: number; w: number; h: number }
export async function embedAccount(id: string, r: PaneRect): Promise<void> {
  try { await invoke("embed_account", { id, x: r.x, y: r.y, w: r.w, h: r.h }); } catch { /* desktop only */ }
}
export async function setPaneRect(r: PaneRect): Promise<void> {
  try { await invoke("set_pane_rect", { x: r.x, y: r.y, w: r.w, h: r.h }); } catch { /* desktop only */ }
}
export async function hideEmbeds(): Promise<void> {
  try { await invoke("hide_embeds"); } catch { /* desktop only */ }
}
export async function closeEmbed(id: string): Promise<void> {
  try { await invoke("close_embed", { id }); } catch { /* desktop only */ }
}
export async function getSetting(key: string): Promise<string | null> {
  try { return await invoke<string | null>("get_setting", { key }); } catch { return null; }
}
export async function setSetting(key: string, value: string): Promise<void> {
  try { await invoke("set_setting", { key, value }); } catch { /* desktop only */ }
}
export interface RecentRun { id: string; goal: string; mode: string; status: string; result: string }
export async function recentRuns(): Promise<RecentRun[]> {
  try { return await invoke<RecentRun[]>("recent_runs"); } catch { return []; }
}
export async function forkRun(runId: string, stepIdx: number): Promise<{ result: string }> {
  try { return await invoke<{ result: string }>("fork_run", { runId, stepIdx }); } catch (e) { return { result: `Fork nahi hua: ${String(e)}` }; }
}
export async function getRun(runId: string): Promise<RunResult | null> {
  try { return await invoke<RunResult>("get_run", { runId }); } catch { return null; }
}
export interface GroupAnswer { provider: string; model: string; text: string; costUsd: number }
export async function groupChat(message: string, providerIds: string[]): Promise<{ answers: GroupAnswer[]; synthesis: string }> {
  try { return await invoke("group_chat", { message, providerIds }); }
  catch (e) {
    return {
      answers: [{ provider: "AMDEX", model: "", text: `Jawab nahi aaya: ${String(e)}. Accounts & Providers mein API key lagao, phir dobara bhejo.`, costUsd: 0 }],
      synthesis: "",
    };
  }
}

export async function setAccountGroup(id: string, groupName: string): Promise<void> {
  try { await invoke("set_account_group", { id, groupName }); } catch { /* demo */ }
}
export async function openGroup(groupName: string): Promise<number> {
  try { return await invoke<number>("open_group", { groupName }); } catch { return 0; }
}
export async function exportState(): Promise<string> {
  try { return await invoke<string>("export_state"); } catch { return JSON.stringify({ amdex_snapshot: 1, accounts: [] }); }
}
export async function importState(json: string): Promise<number> {
  try { return await invoke<number>("import_state", { json }); } catch { return 0; }
}
export interface DebateTurn { round: number; provider: string; text: string; costUsd: number }
export async function groupDebate(message: string, rounds: number): Promise<{ transcript: DebateTurn[]; verdict: string }> {
  try { return await invoke("group_debate", { message, rounds }); }
  catch { return { transcript: [{ round: 1, provider: "Demo", text: "Desktop app runs the real debate.", costUsd: 0 }], verdict: "Demo verdict." }; }
}
export interface CrossVote { provider: string; verdict: string; text: string }
export async function crossExamine(claim: string): Promise<{ votes: CrossVote[]; tally: { supported: number; disputed: number; unsure: number } }> {
  try { return await invoke("cross_examine", { claim }); }
  catch { return { votes: [{ provider: "Demo", verdict: "UNSURE", text: "Desktop app asks every AI to verify." }], tally: { supported: 0, disputed: 0, unsure: 1 } }; }
}

export interface BatonStep { step: number; provider: string; instruction: string; output: string; costUsd: number }
export async function batonPass(goal: string, steps: { provider: string; instruction: string }[]): Promise<{ trail: BatonStep[]; final: string }> {
  try { return await invoke("baton_pass", { goal, steps }); }
  catch { return { trail: [{ step: 1, provider: "Demo", instruction: steps[0]?.instruction || "", output: "Desktop app passes work AI to AI.", costUsd: 0 }], final: "Demo final." }; }
}
export async function secondOpinion(answer: string): Promise<{ provider: string; text: string }[]> {
  try { return await invoke("second_opinion", { answer }); } catch { return [{ provider: "Demo", text: "Desktop app collects critiques from every AI." }]; }
}
export async function teleport(thread: string, targetProvider: string, nextMessage: string): Promise<{ handoffBrief: string; continuedBy: string; text: string }> {
  try { return await invoke("teleport", { thread, targetProvider, nextMessage }); }
  catch { return { handoffBrief: "Demo brief", continuedBy: targetProvider, text: "Desktop app continues the thread with the new AI." }; }
}
export async function searchAll(query: string): Promise<{ notes: { title: string; snippet: string }[]; runs: { id: string; goal: string; status: string }[] }> {
  try { return await invoke("search_all", { query }); } catch { return { notes: [], runs: [] }; }
}

export async function smartRoute(message: string): Promise<{ taskType: string; providerIds: string[]; reason: string }> {
  try { return await invoke("smart_route", { message }); } catch { return { taskType: "General", providerIds: [], reason: "Demo routing." }; }
}
export async function answerMatrix(question: string, answers: GroupAnswer[]): Promise<string> {
  try { return await invoke<string>("answer_matrix", { question, answers }); } catch { return "Demo matrix — desktop app compares agreements, conflicts and rankings."; }
}
export async function planAudit(): Promise<{ providers: { provider: string; model: string; monthCostUsd: number }[]; monthBudgetUsd: number; monthSpentUsd: number }> {
  try { return await invoke("plan_audit"); } catch { return { providers: [], monthBudgetUsd: 20, monthSpentUsd: 0 }; }
}

export async function commandDeck(task: string, instructions: { provider: string; instruction: string }[]): Promise<{ provider: string; instruction: string; text: string; costUsd: number }[]> {
  try { return await invoke("command_deck", { task, instructions }); } catch { return instructions.map((i) => ({ provider: i.provider, instruction: i.instruction, text: "Demo — desktop app runs each AI with its own instruction.", costUsd: 0 })); }
}
export interface Flow { id: string; name: string; steps: { provider: string; instruction: string }[] }
export async function createFlow(name: string, steps: { provider: string; instruction: string }[]): Promise<string> {
  try { return await invoke<string>("create_flow", { name, steps }); } catch { return "demo"; }
}
export async function listFlows(): Promise<Flow[]> {
  try { return await invoke<Flow[]>("list_flows"); } catch { return []; }
}
export async function runFlow(goal: string, steps: { provider: string; instruction: string }[]): Promise<{ trail: BatonStep[]; final: string }> {
  try { return await invoke("run_flow", { goal, steps }); } catch { return batonPass(goal, steps); }
}
export async function accountHealth(): Promise<{ id: string; profileSaved: boolean; windowOpen: boolean }[]> {
  try { return await invoke("account_health"); } catch { return []; }
}
export async function usageBoard(): Promise<{ providerId: string; callsToday: number; costTodayUsd: number }[]> {
  try { return await invoke("usage_board"); } catch { return []; }
}
export async function saveNote(title: string, body: string): Promise<void> {
  try { await invoke("save_note", { title, body }); } catch { /* demo */ }
}

export async function mcpListTools(serverCmd: string): Promise<{ tools?: { name: string; description?: string }[] }> {
  try { return await invoke("mcp_list_tools", { serverCmd }); } catch { return { tools: [{ name: "demo_tool", description: "Desktop app connects real MCP servers." }] }; }
}
export async function mcpCall(serverCmd: string, tool: string, argsJson: string): Promise<unknown> {
  try { return await invoke("mcp_call", { serverCmd, tool, argsJson }); } catch { return { demo: true }; }
}
export async function computerShell(command: string, approved: boolean): Promise<string> {
  try { return await invoke<string>("computer_shell", { command, approved }); } catch (e) { return String(e); }
}
export async function computerFiles(action: string, path: string, content?: string): Promise<string> {
  try { return await invoke<string>("computer_files", { action, path, content: content ?? null }); } catch (e) { return String(e); }
}
export async function exportBackup(password: string): Promise<string> {
  try { return await invoke<string>("export_backup", { password }); } catch { return ""; }
}
export async function importBackup(data: string, password: string): Promise<number> {
  try { return await invoke<number>("import_backup", { data, password }); } catch { return 0; }
}

export async function saveProviderKey(providerId: string, apiKey: string): Promise<void> {
  // Keys go to the OS credential store via the Rust backend; never persisted in the frontend.
  await invoke("save_provider_key", { providerId, apiKey });
}
