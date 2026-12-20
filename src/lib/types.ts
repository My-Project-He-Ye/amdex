export type ProviderKind = "openai" | "gemini" | "anthropic" | "openrouter" | "ollama" | "custom";

export interface ProviderProfile {
  id: string;
  kind: ProviderKind;
  name: string;
  baseUrl: string;
  model: string;
  hasKey: boolean;
  healthy: boolean;
  latencyMs: number | null;
}

export type AgentStatus = "idle" | "running" | "awaiting_approval" | "error";

export interface Agent {
  id: string;
  name: string;
  role: string;
  instructions: string;
  providerId: string;
  model: string;
  status: AgentStatus;
  hue: number;
}

export interface TaskRun {
  id: string;
  title: string;
  mode: "parallel" | "review" | "relay" | "commander";
  status: "queued" | "running" | "awaiting_approval" | "done" | "failed";
  progress: number;
  costUsd: number;
  startedAt: string;
}

export interface UsageSummary {
  todayCostUsd: number;
  monthCostUsd: number;
  monthBudgetUsd: number;
  tokensToday: number;
  byDay: number[];
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant" | "system";
  agentName?: string;
  content: string;
  costUsd?: number;
}

export interface Note {
  id: string;
  title: string;
  body: string;
  tags: string[];
  pinned: boolean;
  updatedAt: string;
}

export interface DashboardState {
  providers: ProviderProfile[];
  agents: Agent[];
  tasks: TaskRun[];
  usage: UsageSummary;
  activity: { id: string; text: string; at: string }[];
}
