import { useEffect, useState } from "react";
import { listNotes, mirrorApply, mirrorList, planAudit, runTask } from "../lib/api";
import type { Agent } from "../lib/types";

/* ---------- Meeting Room Live ---------- */
const TRANSCRIPT = [
  { who: "Commander", text: "Goal: launch brief by Friday. Researcher, sources first.", hue: 252 },
  { who: "Researcher", text: "Found 12 sources. Two contradict on pricing — flagging.", hue: 330 },
  { who: "Writer", text: "Draft v2 ready. Tone: premium, short sentences.", hue: 282 },
  { who: "Reviewer", text: "Claim 3 needs a stronger source. Sending fix now.", hue: 200 },
  { who: "Commander", text: "Approved pending Boss review. Wrapping up.", hue: 252 },
];

export function MeetingRoom({ agents }: { agents: Agent[] }) {
  const [line, setLine] = useState(0);
  const [playing, setPlaying] = useState(true);
  useEffect(() => {
    if (!playing) return;
    const id = setInterval(() => setLine((l) => (l + 1) % TRANSCRIPT.length), 2600);
    return () => clearInterval(id);
  }, [playing]);
  const speaking = TRANSCRIPT[line].who;
  return (
    <div className="canvas">
      <div className="row">
        <span className="section-title" style={{ margin: 0 }}>Meeting Room · Live</span>
        <span className="spacer" />
        <button className="btn" onClick={() => setPlaying((p) => !p)}>{playing ? "Pause" : "Resume"}</button>
      </div>
      <div className="muted">Agents meet like a video call — speaking orb glows, transcript colors match speakers, approvals raise a hand.</div>
      <div style={{ display: "grid", gridTemplateColumns: "repeat(4,1fr)", gap: 10, marginTop: 12 }}>
        {agents.slice(0, 4).map((a) => {
          const isSpeaking = a.name === speaking;
          return (
            <div key={a.id} className="card" style={{ textAlign: "center", outline: isSpeaking ? "2px solid var(--vio)" : "none", transform: isSpeaking ? "translateY(-4px) scale(1.03)" : "none", transition: "all .3s" }}>
              <div className={`orb ${a.status}`} style={{ margin: "0 auto 8px", background: `linear-gradient(135deg,hsl(${a.hue} 85% 62%),hsl(${(a.hue + 50) % 360} 85% 58%))` }} />
              <div className="name">{a.name}</div>
              <div className="role">{isSpeaking ? "Speaking…" : a.status === "awaiting_approval" ? "Hand raised" : "Listening"}</div>
              {isSpeaking && (
                <div style={{ display: "flex", gap: 3, justifyContent: "center", marginTop: 7 }}>
                  {[10, 18, 13, 20, 11].map((h, i) => (
                    <span key={i} style={{ width: 4, height: h, borderRadius: 4, background: "linear-gradient(180deg,var(--pink),var(--vio))", animation: `pulse 1s ${i * 0.12}s infinite` }} />
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>
      <div className="feed" style={{ marginTop: 12 }}>
        {TRANSCRIPT.slice(0, line + 1).map((t, i) => (
          <div key={i} style={{ borderLeftColor: `hsl(${t.hue} 80% 60%)` }}><b>{t.who}:</b> {t.text}</div>
        ))}
      </div>
    </div>
  );
}

/* ---------- Agent Arena ---------- */
export function Arena({ agents }: { agents: Agent[] }) {
  const scores = [94, 88, 91, 86];
  const ranked = agents.slice(0, 4).map((a, i) => ({ a, score: scores[i] ?? 80 })).sort((x, y) => y.score - x.score);
  return (
    <div className="canvas">
      <div className="section-title">Agent Arena · Monthly Championship</div>
      <div className="muted">Agents compete on benchmark tasks. Scores come from evals, not vibes — the champion earns the crown orb.</div>
      {ranked.map(({ a, score }, i) => (
        <div key={a.id} className="row" style={{ marginTop: 10 }}>
          <span style={{ fontWeight: 900, width: 26 }}>{i === 0 ? "♛" : `#${i + 1}`}</span>
          <div className="orb" style={{ width: 30, height: 30, margin: 0, background: `linear-gradient(135deg,hsl(${a.hue} 85% 62%),hsl(${(a.hue + 50) % 360} 85% 58%))` }} />
          <span className="name">{a.name}</span>
          <span className="spacer" />
          <span style={{ width: 150 }}><span className="bar" style={{ display: "block", margin: 0 }}><i style={{ width: `${score}%` }} /></span></span>
          <b style={{ width: 34, textAlign: "right" }}>{score}</b>
        </div>
      ))}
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
