import { useEffect, useMemo, useRef, useState } from "react";
import { getDashboard, listNotes, saveProviderKey, sendChat } from "./lib/api";
import { AgentDna, Constellation, NightShift, TimeTravel } from "./components/Signature";
import { AmbientOrb, Arena, DreamLab, MeetingRoom, MoneyRadar, RealityMirror } from "./components/Wave2";
import { AccountsPanel, AuditorPanel, AutopilotPanel, BusinessPanel, DeckPanel, DiehaoPanel, GroupChatPanel, KnowledgePanel, MirrorPanel, NightShiftPanel, QualityPanel, RelayPanel, SeoToolsPanel, SkillPanel } from "./components/Work";
import type { Agent, ChatMessage, DashboardState, Note } from "./lib/types";

const NAV = [
  "Dashboard", "AI Workspace", "My Agents", "Agent Groups", "Accounts & Providers",
  "Workflows", "Browser Companion", "Global Notebook", "Tasks & History",
  "Usage & Analytics", "Integrations", "Backups & Sync", "Settings",
];

function useTilt<T extends HTMLElement>() {
  const ref = useRef<T | null>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const move = (e: MouseEvent) => {
      const r = el.getBoundingClientRect();
      const x = (e.clientX - r.left) / r.width - 0.5;
      const y = (e.clientY - r.top) / r.height - 0.5;
      el.style.transform = `rotateY(${x * 9}deg) rotateX(${-y * 9}deg) translateZ(4px)`;
      el.style.setProperty("--mx", `${(x + 0.5) * 100}%`);
      el.style.setProperty("--my", `${(y + 0.5) * 100}%`);
    };
    const leave = () => { el.style.transform = ""; };
    el.addEventListener("mousemove", move);
    el.addEventListener("mouseleave", leave);
    return () => { el.removeEventListener("mousemove", move); el.removeEventListener("mouseleave", leave); };
  }, []);
  return ref;
}

function ProviderKeyForm({ providerId, onSaved }: { providerId: string; onSaved: () => void }) {
  const [key, setKey] = useState("");
  const [msg, setMsg] = useState("");
  return (
    <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap", alignItems: "center" }}>
      <input type="password" value={key} onChange={(e) => setKey(e.target.value)} placeholder="API key paste karo (sirf app mein save hogi)"
        style={{ flex: 1, minWidth: 220, border: "1px solid var(--border)", borderRadius: 10, padding: "8px 10px", background: "var(--card)", color: "var(--text)" }} />
      <button className="btn grad" onClick={async () => { if (!key.trim()) return; await saveProviderKey(providerId, key.trim()); setKey(""); setMsg("Save ho gaya ✓"); onSaved(); }}>Key save karo</button>
      {msg && <span className="muted">{msg}</span>}
    </div>
  );
}

function StatCard({ label, value, hint }: { label: string; value: string; hint?: string }) {
  const ref = useTilt<HTMLDivElement>();
  return (
    <div className="card" ref={ref}>
      <div className="lab">{label}</div>
      <div className="val">{value}</div>
      {hint && <div className="muted">{hint}</div>}
    </div>
  );
}

function AgentCard({ agent, selected, onSelect, index }: { agent: Agent; selected: boolean; onSelect: () => void; index: number }) {
  const ref = useTilt<HTMLDivElement>();
  const prog = agent.status === "running" ? 62 : agent.status === "awaiting_approval" ? 88 : 100;
  return (
    <div className={`card agent ${selected ? "sel" : ""}`} ref={ref} onClick={onSelect} style={{ animationDelay: `${index * 60}ms` }}>
      <div className={`orb ${agent.status}`} style={{ background: `linear-gradient(135deg,hsl(${agent.hue} 85% 62%),hsl(${(agent.hue + 50) % 360} 85% 58%))` }} />
      <div className="name">{agent.name}</div>
      <div className="role">{agent.role}</div>
      <div className="bar"><i style={{ width: `${prog}%` }} /></div>
      <div className="role" style={{ marginTop: 6 }}>
        {agent.status === "running" ? "Running…" : agent.status === "awaiting_approval" ? "Awaiting your approval" : "Ready"} · {agent.model}
      </div>
    </div>
  );
}

function WorkflowCanvas({ tasks }: { tasks: { id: string; title: string; mode: string; status: string; progress: number }[] }) {
  const latest = tasks[0];
  return (
    <div className="canvas">
      <div className="section-title">Live Workflow</div>
      {latest ? (
        <>
          <div className="nodes">
            <span className="node">Commander<small>plan</small></span><span className="arrow">→</span>
            <span className="node">Agents<small>{latest.mode}</small></span><span className="arrow">→</span>
            <span className="node">Result<small>{latest.status} · {latest.progress}%</small></span>
          </div>
          <div className="muted" style={{ marginTop: 10 }}>Latest run: {latest.title}</div>
        </>
      ) : (
        <div className="muted">Abhi koi run nahi hua. Goal Autopilot mein pehla goal chalao — yahan live workflow dikhega.</div>
      )}
    </div>
  );
}

export default function App() {
  const [view, setView] = useState("Dashboard");
  const [dark, setDark] = useState(false);
  const [data, setData] = useState<DashboardState | null>(null);
  const [notes, setNotes] = useState<Note[]>([]);
  const [sel, setSel] = useState(0);
  const [palette, setPalette] = useState(false);
  const [query, setQuery] = useState("");
  const [messages, setMessages] = useState<ChatMessage[]>([
    { id: "m0", role: "assistant", agentName: "Commander", content: "Welcome to AMDEX. Tell me the goal — I will plan it, dispatch the right agents, and bring you the result for approval." },
  ]);
  const [input, setInput] = useState("");
  const [sending, setSending] = useState(false);

  const reload = () => { getDashboard().then(setData); listNotes().then(setNotes); };
  useEffect(() => { reload(); }, []);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); setPalette((p) => !p); }
      if (e.key === "Escape") setPalette(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const agent = data?.agents[sel];
  const paletteItems = useMemo(() => {
    const items = [
      ...NAV.map((n) => ({ label: `Go to ${n}`, action: () => setView(n) })),
      ...(data?.agents.map((a, i) => ({ label: `Open agent ${a.name}`, action: () => { setSel(i); setView("AI Workspace"); } })) ?? []),
      { label: "New task", action: () => setView("Workflows") },
      { label: "Toggle theme", action: () => setDark((d) => !d) },
    ];
    return items.filter((i) => i.label.toLowerCase().includes(query.toLowerCase()));
  }, [data, query]);

  async function onSend() {
    const text = input.trim();
    if (!text || sending) return;
    setInput("");
    setMessages((m) => [...m, { id: `u-${Date.now()}`, role: "user", content: text }]);
    setSending(true);
    const reply = await sendChat(agent?.id ?? "a-commander", text);
    setMessages((m) => [...m, reply]);
    setSending(false);
  }

  return (
    <div className={`app ${dark ? "dark" : ""}`}>
      <div className="orb-bg" style={{ width: 280, height: 280, background: "#C4B5FD", top: -60, left: "8%" }} />
      <div className="orb-bg" style={{ width: 220, height: 220, background: "#FBCFE8", top: 40, right: "6%", animationDelay: "-6s" }} />
      <header className="topbar">
        <div className="logo"><span className="logo-mark">A</span>AMDEX</div>
        <div className="search" onClick={() => setPalette(true)}>Search agents, tasks, notes…&nbsp;&nbsp;Ctrl K</div>
        <button className="btn" onClick={() => setDark((d) => !d)}>{dark ? "Light" : "Dark"}</button>
        <button className="btn grad" onClick={() => setView("Workflows")}>+ New Task</button>
      </header>

      <div className="shell">
        <nav className="nav">
          {NAV.map((n) => (
            <button key={n} className={view === n ? "on" : ""} onClick={() => setView(n)}>
              <span className="dot" /><span className="lbl">{n}</span>
            </button>
          ))}
        </nav>

        <main className="main">
          {view === "AI Workspace" ? (
            <>
              <h1>AI Workspace</h1>
              <div className="sub">Talking to <span className="grad-text">{agent?.name ?? "Commander"}</span> · {agent?.model} · Privacy Shield on</div>
              <div className="chat">
                {messages.map((m) => (
                  <div key={m.id} className={`msg ${m.role}`}>
                    {m.agentName && <div className="who">{m.agentName.toUpperCase()}</div>}
                    {m.content}
                    {m.costUsd !== undefined && <div className="who" style={{ marginTop: 6 }}>COST ${m.costUsd.toFixed(3)}</div>}
                  </div>
                ))}
                {sending && <div className="msg assistant"><div className="who">THINKING</div>Working on it…</div>}
              </div>
              <div className="composer">
                <input value={input} onChange={(e) => setInput(e.target.value)} onKeyDown={(e) => e.key === "Enter" && onSend()} placeholder="Give AMDEX a goal…" />
                <button className="btn grad" onClick={onSend}>Send</button>
              </div>
            </>
          ) : view === "Integrations" ? (
            <>
              <h1>Integrations</h1>
              <div className="sub">Skills aur safe file work — yahan asal kaam hota hai.</div>
              <BusinessPanel />
              <QualityPanel />
              <SkillPanel />
              <SeoToolsPanel />
              <MirrorPanel />
            </>
          ) : view === "Global Notebook" ? (
            <>
              <h1>Global Notebook</h1>
              <KnowledgePanel />
              <div className="sub">Markdown notes your agents can read — with your permission, confirmation, and Undo.</div>
              {notes.map((n) => (
                <div key={n.id} className="card" style={{ marginBottom: 12 }}>
                  <div className="row"><span className="name">{n.title}</span>{n.pinned && <span className="tag">PINNED</span>}<span className="spacer" /><span className="muted">{n.updatedAt}</span></div>
                  <div className="muted" style={{ marginTop: 6 }}>{n.body}</div>
                  <div style={{ marginTop: 8 }}>{n.tags.map((t) => <span key={t} className="tag" style={{ marginRight: 6 }}>{t}</span>)}</div>
                </div>
              ))}
            </>
          ) : view === "Accounts & Providers" ? (
            <>
              <h1>Accounts & Providers</h1>
              <div className="sub">Official APIs only. Keys live in your OS credential store — never in plain text.</div>
              {data?.providers.map((p) => (
                <div key={p.id} className="card" style={{ marginBottom: 12 }}>
                  <div className="row">
                    <span className="name">{p.name}</span>
                    <span className="tag">{p.healthy ? "CONNECTED" : "SETUP NEEDED"}</span>
                    <span className="spacer" />
                    <span className="muted">{p.model}{p.latencyMs ? ` · ${p.latencyMs}ms` : ""}</span>
                  </div>
                  <div className="muted" style={{ marginTop: 6 }}>{p.hasKey ? "API key saved securely" : "No key yet — add one to activate"} · {p.baseUrl}</div>
                  <ProviderKeyForm providerId={p.id} onSaved={reload} />
                </div>
              ))}
            </>
          ) : view === "Usage & Analytics" ? (
            <>
              <h1>Usage & Analytics</h1>
              <div className="sub">Real numbers from official provider usage — no guessing.</div>
              <div className="stats">
                <StatCard label="Cost today" value={`$${data?.usage.todayCostUsd.toFixed(2) ?? "0.00"}`} />
                <StatCard label="This month" value={`$${data?.usage.monthCostUsd.toFixed(2) ?? "0.00"}`} hint={`of $${data?.usage.monthBudgetUsd} budget`} />
                <StatCard label="Tokens today" value={((data?.usage.tokensToday ?? 0) / 1000).toFixed(0) + "k"} />
                <StatCard label="Tasks done" value={String((data?.usage as unknown as { tasksDone?: number })?.tasksDone ?? 0)} hint="real runs" />
              </div>
              <div className="canvas">
                <div className="section-title">Daily cost — last 7 days</div>
                <div className="usage">{data?.usage.byDay.map((v, i) => <i key={i} style={{ height: `${Math.max(8, v * 70)}px`, animationDelay: `${i * 60}ms` }} />)}</div>
              </div>
            </>
          ) : (
            <>
              <h1>{view === "Dashboard" ? "Good evening, Boss" : view}</h1>
              <div className="sub">Your AI workspace is <span className="grad-text">running beautifully</span> — {data?.agents.filter((a) => a.status === "running").length ?? 0} agents active, everything within budget.</div>
              {data && <Constellation agents={data.agents} selected={sel} onSelect={setSel} />}
              {view === "Workflows" && <><TimeTravel /><RealityMirror /></>}
              {view === "Tasks & History" && <NightShift onApprove={() => setSel(2)} />}
              {view === "Agent Groups" && data && <MeetingRoom agents={data.agents} />}
              {view === "My Agents" && data && <Arena agents={data.agents} />}
              {view === "Dashboard" && <><AccountsPanel /><GroupChatPanel /><DeckPanel /><RelayPanel /><DiehaoPanel /><AuditorPanel /><AutopilotPanel /><NightShiftPanel /><DreamLab /><MoneyRadar /></>}
              {view === "Accounts & Providers" && <AccountsPanel />}
              {view === "AI Workspace" && <GroupChatPanel />}
              {view === "Workflows" && <AutopilotPanel />}
              <div className="stats">
                <StatCard label="Providers" value={`${data?.providers.filter((p) => p.healthy).length ?? 0} online`} />
                <StatCard label="Active agents" value={String(data?.agents.length ?? 0)} />
                <StatCard label="Running tasks" value={String(data?.tasks.filter((t) => t.status === "running").length ?? 0)} />
                <StatCard label="Cost today" value={`$${data?.usage.todayCostUsd.toFixed(2) ?? "0.00"}`} hint={`$${data?.usage.monthCostUsd.toFixed(2)} this month`} />
              </div>
              <div className="section-title">Agents</div>
              <div className="agents">
                {data?.agents.map((a, i) => <AgentCard key={a.id} agent={a} index={i} selected={sel === i} onSelect={() => setSel(i)} />)}
              </div>
              <WorkflowCanvas tasks={data?.tasks ?? []} />
              <div className="section-title">Tasks</div>
              {data?.tasks.map((t) => (
                <div key={t.id} className="card" style={{ marginBottom: 10 }}>
                  <div className="row"><span className="name">{t.title}</span><span className="tag">{t.mode.toUpperCase()}</span><span className="spacer" /><span className="muted">${t.costUsd.toFixed(2)} · {t.startedAt}</span></div>
                  <div className="bar"><i style={{ width: `${t.progress}%` }} /></div>
                  <div className="muted" style={{ marginTop: 6 }}>{t.status === "awaiting_approval" ? "Awaiting your approval" : t.status} · {t.progress}%</div>
                </div>
              ))}
            </>
          )}
        </main>

        <aside className="right">
          {agent && (
            <>
              <div className={`orb ${agent.status}`} style={{ background: `linear-gradient(135deg,hsl(${agent.hue} 85% 62%),hsl(${(agent.hue + 50) % 360} 85% 58%))` }} />
              <div className="name">{agent.name}</div>
              <div className="role">{agent.role}</div>
              <div style={{ marginTop: 8 }}><span className="tag">{agent.status.replace("_", " ").toUpperCase()}</span></div>
              <div className="muted" style={{ marginTop: 10 }}>{agent.instructions}</div>
              <button className="btn grad" style={{ marginTop: 12, width: "100%" }} onClick={() => setView("AI Workspace")}>Chat with {agent.name}</button>
              <AgentDna agent={agent} />
            </>
          )}
          <div className="section-title" style={{ marginTop: 18 }}>Recent activity</div>
          <div className="feed">
            {data?.activity.map((e) => <div key={e.id}><b>{e.at}</b> · {e.text}</div>)}
          </div>
        </aside>
      </div>

      {data && <AmbientOrb agents={data.agents} onOpen={() => setView("Dashboard")} />}
      {palette && (
        <div className="palette" onClick={() => setPalette(false)}>
          <div className="palette-box" onClick={(e) => e.stopPropagation()}>
            <input autoFocus value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Type a command…" />
            <div style={{ marginTop: 8 }}>
              {paletteItems.slice(0, 8).map((i) => (
                <div key={i.label} className="palette-item" onClick={() => { i.action(); setPalette(false); setQuery(""); }}>{i.label}</div>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
