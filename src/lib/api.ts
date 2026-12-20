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

export async function saveProviderKey(providerId: string, apiKey: string): Promise<void> {
  // Keys go to the OS credential store via the Rust backend; never persisted in the frontend.
  await invoke("save_provider_key", { providerId, apiKey });
}
