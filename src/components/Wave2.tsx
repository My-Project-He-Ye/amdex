import { useEffect, useState } from "react";
import { listNotes, mirrorApply, mirrorList, planAudit, runTask, type RunStep } from "../lib/api";
import type { Agent } from "../lib/types";

/* ---------- Meeting Room Live ---------- */
export function MeetingRoom({ agents }: { agents: Agent[] }) {
  const [goal, setGoal] = useState("");
  const [steps, setSteps] = useState<RunStep[]>([]);
  const [finalText, setFinalText] = useState("");
  const [busy, setBusy] = useState(false);
  async function start() {
    if (!goal.trim()) return;
    setBusy(true); setSteps([]); setFinalText("");
    try {
      const r = await runTask(goal.trim(), "commander", 0.5);
      setSteps(r.steps);
      setFinalText(r.result);
    } catch (e) {
      setFinalText(`Meeting nahi chali: ${String(e)} — API key check karo.`);
    }
    setBusy(false);
  }
  const speaking = steps.length ? steps[steps.length - 1].agent : "";
  return (
    <div className="canvas">
      <div className="section-title">Meeting Room Live</div>
      <div className="muted">Asal meeting: goal do, Commander agents ko kaam baantta hai, har step yahan live dikhta hai. Koi demo transcript nahi.</div>
      <div style={{ display: "flex", gap: 8, margin: "10px 0", flexWrap: "wrap" }}>
        <input value={goal} onChange={(e) => setGoal(e.target.value)} placeholder="Meeting ka goal likho…" style={{ flex: 1, minWidth: 220, border: "1px solid var(--border)", borderRadius: 10, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" disabled={busy} onClick={start}>{busy ? "Meeting chal rahi hai…" : "Meeting shuru karo"}</button>
      </div>
      <div style={{ display: "flex", gap: 10, flexWrap: "wrap" }}>
        {agents.map((a) => (
          <div key={a.id} className="card" style={{ flex: 1, minWidth: 120, textAlign: "center", outline: speaking === a.name ? "2px solid var(--vio)" : "none" }}>
            <div className={`orb ${a.status}`} style={{ margin: "0 auto 8px", background: `linear-gradient(135deg,hsl(${a.hue} 85% 62%),hsl(${(a.hue + 50) % 360} 85% 58%))` }} />
            <div className="name">{a.name}</div>
            <div className="muted">{speaking === a.name ? "Bol raha hai…" : a.role}</div>
          </div>
        ))}
      </div>
      {steps.map((t, i) => (
        <div key={i} className="card" style={{ marginTop: 10 }}>
          <b>{t.agent}</b> <span className="tag">{t.title}</span>
          <div className="muted" style={{ marginTop: 4, whiteSpace: "pre-wrap" }}>{t.output.slice(0, 800)}</div>
        </div>
      ))}
      {finalText && <div className="card" style={{ marginTop: 10 }}><b>Final faisla</b><div className="muted" style={{ marginTop: 4, whiteSpace: "pre-wrap" }}>{finalText.slice(0, 1500)}</div></div>}
    </div>
  );
}

/* ---------- Agent Arena (real wins) ---------- */
export function Arena({ agents }: { agents: Agent[] }) {
  const [winMap] = useState<Record<string, number>>(() => { try { return JSON.parse(localStorage.getItem("amdex-wins") || "{}"); } catch { return {}; } });
  const wins = (name: string) => winMap[name] ?? Object.entries(winMap).find(([k]) => name.toLowerCase().includes(k.toLowerCase().split(" ")[0]))?.[1] ?? 0;
  const max = Math.max(1, ...agents.map((a) => wins(a.name)));
  return (
    <div className="canvas">
      <div className="section-title">Agent Arena</div>
      <div className="muted">Scores asal jeet se aate hain (Blind Duel votes + runs) — demo numbers nahi. Jeetne ke liye Group Chat mein Blind Duel chalao.</div>
      {agents.map((a) => (
        <div key={a.id} className="row" style={{ marginTop: 10 }}>
          <div className="orb" style={{ width: 30, height: 30, margin: 0, background: `linear-gradient(135deg,hsl(${a.hue} 85% 62%),hsl(${(a.hue + 50) % 360} 85% 58%))` }} />
          <span style={{ width: 130, fontSize: 13 }}><b>{a.name}</b><br /><span className="muted">{a.model}</span></span>
          <div className="bar" style={{ flex: 1 }}><i style={{ width: `${(wins(a.name) / max) * 100}%` }} /></div>
          <span className="tag">{wins(a.name)} wins</span>
        </div>
      ))}
      {Object.keys(winMap).length === 0 && <div className="muted" style={{ marginTop: 8 }}>Abhi koi jeet record nahi — pehla Blind Duel chalao.</div>}
    </div>
  );
}

/* ---------- Dream Lab + Money Radar (real data) ---------- */
export function DreamLab() {
  const [ideas, setIdeas] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [kept, setKept] = useState<number[]>([]);
  async function dream() {
    setBusy(true);
    try {
      const notes = await listNotes();
      const context = notes.length ? notes.map((n) => `${n.title}: ${n.body.slice(0, 200)}`).join("\n") : "No notes yet.";
      const r = await runTask(`From these notes, propose 3 concrete money/work ideas with next steps:\n${context}`, "review", 0.5);
      setIdeas(r.result.split("\n").filter((l: string) => l.trim().length > 10).slice(0, 6));
    } catch (e) {
      setIdeas([`Idea nahi bana: ${String(e)} — pehle Accounts & Providers mein API key lagao.`]);
    }
    setBusy(false);
  }
  return (
    <div className="canvas">
      <div className="section-title">Dream Lab</div>
      <div className="muted">Aap ke asal Notebook notes se naye ideas — koi demo data nahi. Pehle Notebook mein kuch notes hon to ideas behtar honge.</div>
      <button className="btn grad" style={{ marginTop: 10 }} disabled={busy} onClick={dream}>{busy ? "Soch raha hai…" : "Notes se ideas banao"}</button>
      {ideas.map((d, i) => (
        <div key={i} className="card" style={{ marginTop: 10, opacity: kept.includes(i) ? 0.65 : 1 }}>
          <div className="row"><span style={{ fontSize: 13.5 }}>{d}</span><span className="spacer" />
            <button className="btn" onClick={() => setKept((k) => (k.includes(i) ? k.filter((x) => x !== i) : [...k, i]))}>{kept.includes(i) ? "Kept ✓" : "Keep"}</button>
          </div>
        </div>
      ))}
    </div>
  );
}

export function MoneyRadar() {
  const [audit, setAudit] = useState<{ providers: { provider: string; model: string; monthCostUsd: number }[]; monthBudgetUsd: number; monthSpentUsd: number } | null>(null);
  useEffect(() => { planAudit().then(setAudit); }, []);
  const pct = audit && audit.monthBudgetUsd > 0 ? Math.round((audit.monthSpentUsd / audit.monthBudgetUsd) * 100) : 0;
  return (
    <div className="canvas">
      <div className="section-title">Money Radar</div>
      <div className="muted">Asal kharcha, asal budget — koi demo numbers nahi.</div>
      {audit ? (
        <>
          <div className="row" style={{ marginTop: 10 }}>
            <span className="tag">{pct >= 90 ? "ALERT" : pct >= 60 ? "WATCH" : "HEALTHY"}</span>
            <span style={{ fontSize: 13 }}>Is mahine ${audit.monthSpentUsd.toFixed(2)} / ${audit.monthBudgetUsd.toFixed(2)} budget ({pct}%)</span>
          </div>
          {audit.providers.filter((p) => p.monthCostUsd > 0).map((p) => (
            <div key={p.provider} className="row" style={{ marginTop: 8 }}>
              <span className="tag">SPEND</span>
              <span style={{ fontSize: 13 }}>{p.provider}: ${p.monthCostUsd.toFixed(2)} is mahine</span>
            </div>
          ))}
          {audit.monthSpentUsd === 0 && <div className="muted" style={{ marginTop: 8 }}>Abhi tak koi kharcha nahi hua — pehla run chalao, yahan asal numbers aayenge.</div>}
        </>
      ) : <div className="muted" style={{ marginTop: 8 }}>Loading…</div>}
    </div>
  );
}

/* ---------- Reality Mirror (real changes) ---------- */
export function RealityMirror() {
  const [changes, setChanges] = useState<{ id: string; path: string; applied: boolean }[]>([]);
  async function refresh() {
    const list = await mirrorList();
    setChanges(list.map((c) => ({ id: c.id, path: c.path, applied: c.applied })));
  }
  useEffect(() => { refresh(); }, []);
  return (
    <div className="canvas">
      <div className="section-title">Reality Mirror</div>
      <div className="muted">Agents pehle twin mein kaam karte hain. Asal file tabhi badalti hai jab aap Apply dabao — ye asal pending changes hain, demo nahi.</div>
      {changes.length === 0 && <div className="muted" style={{ marginTop: 8 }}>Abhi koi pending change nahi. Dashboard ke Mirror panel se pehla change propose karo.</div>}
      {changes.map((c) => (
        <div key={c.id} className="row" style={{ marginTop: 9 }}>
          <code style={{ fontSize: 12 }}>{c.path}</code>
          <span className="spacer" />
          <span className="tag">{c.applied ? "APPLIED" : "PENDING"}</span>
          {!c.applied && <button className="btn grad" onClick={async () => { await mirrorApply(c.id); refresh(); }}>Apply</button>}
        </div>
      ))}
    </div>
  );
}

/* ---------- Ambient Orb (desktop companion preview) ---------- */
export function AmbientOrb({ agents, onOpen }: { agents: Agent[]; onOpen: () => void }) {
  const running = agents.filter((a) => a.status === "running").length;
  const needs = agents.filter((a) => a.status === "awaiting_approval").length;
  return (
    <div
      onClick={onOpen}
      title="AMDEX Ambient Orb — click to open"
      style={{
        position: "fixed", right: 22, bottom: 22, width: 62, height: 62, borderRadius: "50%", cursor: "pointer", zIndex: 60,
        background: "radial-gradient(circle at 32% 28%, #ffffff, #8B5CF6 45%, #EC4899 100%)",
        boxShadow: needs ? "0 0 0 6px rgba(245,158,11,.35), 0 14px 30px rgba(139,92,246,.5)" : "0 14px 30px rgba(139,92,246,.5)",
        display: "flex", alignItems: "center", justifyContent: "center", color: "#fff", fontWeight: 900, fontSize: 15,
        animation: "breathe 3.2s ease-in-out infinite",
      }}
    >
      {needs ? "!" : running}
    </div>
  );
}
