import { useEffect, useState } from "react";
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

/* ---------- Dream Lab + Money Radar ---------- */
export function DreamLab() {
  const [kept, setKept] = useState<number[]>([]);
  const dreams = [
    { title: "Idea: bundle SEO audit + guest posts as one product", note: "Dreamed from your RankingCraft notes · est. margin $149/post" },
    { title: "Pre-researched: 6 new vendors under $40", note: "Verified rates saved to Notebook · 2 flagged RED" },
    { title: "Experiment: Writer with higher creativity trait", note: "Eval score +6 vs current · ready to apply" },
  ];
  return (
    <div className="canvas">
      <div className="section-title">Dream Lab</div>
      <div className="muted">While idle, agents dream: ideas, pre-research, experiments — all inside your budget. Keep what you love.</div>
      {dreams.map((d, i) => (
        <div key={i} className="card" style={{ marginTop: 10, opacity: kept.includes(i) ? 0.65 : 1 }}>
          <div className="row"><span className="name">{d.title}</span><span className="spacer" />
            <button className="btn" onClick={() => setKept((k) => (k.includes(i) ? k.filter((x) => x !== i) : [...k, i]))}>{kept.includes(i) ? "Kept ✓" : "Keep"}</button>
          </div>
          <div className="muted" style={{ marginTop: 4 }}>{d.note}</div>
        </div>
      ))}
    </div>
  );
}

export function MoneyRadar() {
  const alerts = [
    { text: "Vendor rate drop: ComputerTech $50 → your $40 counter pending", tag: "OPPORTUNITY" },
    { text: "Token deal: OpenRouter credits +10% this week", tag: "SAVE" },
    { text: "Budget pace: 21% used, 11 days left — on track", tag: "HEALTHY" },
  ];
  return (
    <div className="canvas">
      <div className="section-title">Money Radar</div>
      <div className="muted">Agents watch costs and opportunities so money never leaks quietly.</div>
      {alerts.map((a, i) => (
        <div key={i} className="row" style={{ marginTop: 10 }}>
          <span className="tag">{a.tag}</span>
          <span style={{ fontSize: 13 }}>{a.text}</span>
        </div>
      ))}
    </div>
  );
}

/* ---------- Reality Mirror ---------- */
export function RealityMirror() {
  const [applied, setApplied] = useState(false);
  const changes = [
    { file: "launch-brief.md", change: "Create draft (Writer v3)", risk: "Safe" },
    { file: "vendors.csv", change: "Update 6 rates from research", risk: "Safe" },
    { file: "outreach/", change: "Add 3 draft emails (unsent)", risk: "Needs approval" },
  ];
  return (
    <div className="canvas">
      <div className="section-title">Reality Mirror</div>
      <div className="muted">Agents work in a twin of your PC first. You see the exact diff — nothing touches real files until you approve.</div>
      {changes.map((c, i) => (
        <div key={i} className="row" style={{ marginTop: 9 }}>
          <code style={{ fontSize: 12 }}>{c.file}</code>
          <span style={{ fontSize: 13 }}>{c.change}</span>
          <span className="spacer" />
          <span className="tag">{applied ? "APPLIED" : c.risk.toUpperCase()}</span>
        </div>
      ))}
      <button className="btn grad" style={{ marginTop: 12 }} onClick={() => setApplied(true)} disabled={applied}>
        {applied ? "Applied to real PC ✓" : "Apply to real PC"}
      </button>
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
