import { useEffect, useRef, useState } from "react";
import type { Agent } from "../lib/types";

/* ---------- Agent Constellation ---------- */
const LINKS: [number, number][] = [[0, 1], [0, 2], [0, 3], [1, 3], [2, 3]];
const POS = [
  { x: 0.5, y: 0.3, r: 30 },
  { x: 0.18, y: 0.62, r: 22 },
  { x: 0.82, y: 0.62, r: 22 },
  { x: 0.5, y: 0.84, r: 19 },
];

export function Constellation({ agents, selected, onSelect }: { agents: Agent[]; selected: number; onSelect: (i: number) => void }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stateRef = useRef({ selected, agents });
  stateRef.current = { selected, agents };

  useEffect(() => {
    const cv = canvasRef.current;
    if (!cv) return;
    let raf = 0;
    const t0 = performance.now();
    const draw = (now: number) => {
      const { selected: sel, agents: ags } = stateRef.current;
      const dpr = window.devicePixelRatio || 1;
      const w = cv.clientWidth, h = cv.clientHeight;
      if (cv.width !== w * dpr) { cv.width = w * dpr; cv.height = h * dpr; }
      const ctx = cv.getContext("2d");
      if (!ctx) return;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);
      const t = (now - t0) / 1000;
      const pos = (i: number) => ({ x: POS[i].x * w, y: POS[i].y * h + Math.sin(t * 1.4 + i * 1.7) * 4, r: POS[i].r });
      LINKS.forEach(([a, b], li) => {
        const pa = pos(a), pb = pos(b);
        ctx.strokeStyle = "rgba(139,92,246,.35)";
        ctx.lineWidth = 1.6;
        ctx.beginPath(); ctx.moveTo(pa.x, pa.y); ctx.lineTo(pb.x, pb.y); ctx.stroke();
        const p = (t * 0.35 + li * 0.23) % 1;
        ctx.fillStyle = "#EC4899";
        ctx.beginPath(); ctx.arc(pa.x + (pb.x - pa.x) * p, pa.y + (pb.y - pa.y) * p, 3.4, 0, Math.PI * 2); ctx.fill();
      });
      ags.slice(0, 4).forEach((a, i) => {
        const { x, y, r } = pos(i);
        const g = ctx.createRadialGradient(x - r * 0.3, y - r * 0.35, 2, x, y, r * 1.15);
        g.addColorStop(0, "#ffffff");
        g.addColorStop(0.35, `hsl(${a.hue} 85% 62%)`);
        g.addColorStop(1, `hsl(${(a.hue + 50) % 360} 85% 58%)`);
        ctx.shadowColor = `hsl(${a.hue} 85% 60%)`;
        ctx.shadowBlur = i === sel ? 26 : 14;
        ctx.fillStyle = g;
        ctx.beginPath(); ctx.arc(x, y, r, 0, Math.PI * 2); ctx.fill();
        ctx.shadowBlur = 0;
        if (i === sel) {
          ctx.strokeStyle = "#8B5CF6"; ctx.lineWidth = 2;
          ctx.beginPath(); ctx.arc(x, y, r + 7 + Math.sin(t * 3) * 2, 0, Math.PI * 2); ctx.stroke();
        }
        ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue("--text") || "#1E293B";
        ctx.font = "700 11px Inter,system-ui";
        ctx.textAlign = "center";
        ctx.fillText(a.name, x, y + r + 16);
      });
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    const onClick = (e: MouseEvent) => {
      const r = cv.getBoundingClientRect();
      const mx = e.clientX - r.left, my = e.clientY - r.top;
      POS.forEach((p, i) => {
        const dx = mx - p.x * r.width, dy = my - p.y * r.height;
        if (Math.sqrt(dx * dx + dy * dy) < p.r + 14) onSelect(i);
      });
    };
    cv.addEventListener("click", onClick);
    return () => { cancelAnimationFrame(raf); cv.removeEventListener("click", onClick); };
  }, [onSelect]);

  return (
    <div className="canvas">
      <div className="section-title">Agent Constellation</div>
      <div className="muted">Light trails are live delegations. Click an orb to inspect its agent.</div>
      <canvas ref={canvasRef} style={{ width: "100%", height: 250, display: "block", cursor: "pointer" }} />
    </div>
  );
}

/* ---------- Time-Travel Runs ---------- */
const STEPS = ["Plan", "Research", "Draft", "Review", "Approve", "Publish"];
const STEP_DETAIL = [
  "Commander split the goal into 3 subtasks and assigned owners.",
  "Researcher verified 4 sources with citations (Notebook nodes linked).",
  "Writer produced draft v2 using Claude Sonnet.",
  "Reviewer flagged 2 claims; both were fixed with sources.",
  "Waiting for your approval — one swipe in Pocket Commander.",
  "Published to Notebook and export bundle.",
];

export function TimeTravel() {
  const [step, setStep] = useState(3);
  const [branches, setBranches] = useState<string[]>([]);
  return (
    <div className="canvas">
      <div className="section-title">Time-Travel Runs</div>
      <div className="muted">Scrub the run like a video. Fork any step to try another model — branches stay comparable.</div>
      <div style={{ display: "flex", gap: 6, margin: "12px 0", flexWrap: "wrap" }}>
        {STEPS.map((s, i) => (
          <div key={s} onClick={() => setStep(i)} style={{
            flex: 1, minWidth: 70, textAlign: "center", padding: "8px 4px", borderRadius: 12, cursor: "pointer",
            fontSize: 11.5, fontWeight: 700, border: "1px solid var(--border)",
            background: i === step ? "linear-gradient(135deg,var(--ind),var(--vio))" : "var(--card)",
            color: i === step ? "#fff" : i < step ? "var(--text)" : "var(--muted)",
            transform: i === step ? "translateY(-3px)" : "none",
            boxShadow: i === step ? "0 10px 20px rgba(139,92,246,.35)" : "none",
            transition: "all .25s",
          }}>{s}</div>
        ))}
      </div>
      <input type="range" min={0} max={5} step={1} value={step} onChange={(e) => setStep(parseInt(e.target.value, 10))} style={{ width: "100%", accentColor: "var(--vio)" }} />
      <div className="card" style={{ marginTop: 10 }}>
        <div className="name">Step: {STEPS[step]}</div>
        <div className="muted" style={{ marginTop: 4 }}>{STEP_DETAIL[step]}</div>
        <div style={{ marginTop: 10, display: "flex", gap: 8 }}>
          <button className="btn grad" onClick={() => setBranches((b) => [...b, `${STEPS[step]} → alt model`])}>Fork from this step</button>
          <button className="btn" onClick={() => setBranches([])}>Reset branches</button>
        </div>
        {branches.map((b, i) => <span key={i} className="tag" style={{ margin: "8px 6px 0 0" }}>Branch: {b}</span>)}
      </div>
    </div>
  );
}

/* ---------- Night Shift ---------- */
export function NightShift({ onApprove }: { onApprove: () => void }) {
  const [approved, setApproved] = useState(false);
  return (
    <div className="canvas">
      <div className="section-title">Night Shift · Morning Briefing</div>
      <div className="muted">Agents worked overnight inside your budget. Approvals are waiting for you.</div>
      <div style={{ height: 110, borderRadius: 16, background: "linear-gradient(180deg,#FDE68A,#FDBA9B 55%,#F9A8D4)", position: "relative", overflow: "hidden", margin: "10px 0" }}>
        <div style={{ position: "absolute", left: "50%", bottom: -34, width: 110, height: 110, marginLeft: -55, borderRadius: "50%", background: "radial-gradient(circle,#FFF7ED,#FDE68A 60%,rgba(253,230,138,0))" }} />
      </div>
      <div className="stats" style={{ gridTemplateColumns: "repeat(3,1fr)" }}>
        <div className="card"><div className="lab">Tasks done</div><div className="val">3</div></div>
        <div className="card"><div className="lab">Spent overnight</div><div className="val">$0.42</div></div>
        <div className="card"><div className="lab">Needs approval</div><div className="val">{approved ? 0 : 1}</div></div>
      </div>
      <div className="feed">
        <div><b>Researcher</b> finished competitor digest · 12 sources</div>
        <div><b>Writer</b> draft v3 ready · {approved ? "approved by you" : "awaiting your approval"}</div>
        <div><b>Commander</b> queued today: vendor follow-ups at 9:00</div>
      </div>
      {!approved && (
        <button className="btn grad" style={{ marginTop: 12 }} onClick={() => { setApproved(true); onApprove(); }}>
          Approve draft
        </button>
      )}
    </div>
  );
}

/* ---------- Agent DNA ---------- */
export function AgentDna({ agent }: { agent: Agent }) {
  const traits = [
    { name: "Creativity", v: agent.name === "Writer" ? 82 : agent.name === "Commander" ? 55 : 64 },
    { name: "Caution", v: agent.name === "Reviewer" ? 90 : 58 },
    { name: "Speed", v: agent.name === "Researcher" ? 76 : 62 },
    { name: "Evidence strictness", v: agent.name === "Reviewer" ? 94 : agent.name === "Researcher" ? 85 : 60 },
  ];
  return (
    <div className="card" style={{ marginTop: 12 }}>
      <div className="name">{agent.name} · DNA</div>
      <div className="muted">Traits map to temperature, tool policy, and verification depth. Breed two agents to mix traits.</div>
      {traits.map((t) => (
        <div key={t.name} style={{ marginTop: 8 }}>
          <div className="row"><span className="muted">{t.name}</span><span className="spacer" /><b>{t.v}</b></div>
          <div className="bar"><i style={{ width: `${t.v}%` }} /></div>
        </div>
      ))}
    </div>
  );
}
