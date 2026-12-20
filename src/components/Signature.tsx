import { useEffect, useRef, useState } from "react";
import { forkRun, getRun, nightBriefing, recentRuns, type RecentRun, type RunResult } from "../lib/api";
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
  const [runs, setRuns] = useState<RecentRun[]>([]);
  const [run, setRun] = useState<RunResult | null>(null);
  const [step, setStep] = useState(0);
  const [forkOut, setForkOut] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => { recentRuns().then(setRuns); }, []);
  async function open(id: string) {
    const r = await getRun(id);
    setRun(r); setStep(0); setForkOut("");
  }
  const steps = run?.steps ?? [];
  return (
    <div className="canvas">
      <div className="section-title">Time-Travel Runs</div>
      <div className="muted">Apne asal runs ko video ki tarah scrub karo. Kisi step se fork karke doosra jawab banao.</div>
      {runs.length === 0 && <div className="muted" style={{ marginTop: 8 }}>Abhi koi run nahi hua — Goal Autopilot se pehla run chalao.</div>}
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", margin: "10px 0" }}>
        {runs.slice(0, 8).map((r) => (
          <button key={r.id} className="btn" onClick={() => open(r.id)}>{r.goal.slice(0, 34)}…</button>
        ))}
      </div>
      {run && steps.length > 0 && (
        <>
          <div style={{ display: "flex", gap: 6, margin: "12px 0", flexWrap: "wrap" }}>
            {steps.map((s, i) => (
              <div key={i} onClick={() => setStep(i)} style={{
                flex: 1, minWidth: 70, textAlign: "center", padding: "8px 4px", borderRadius: 12, cursor: "pointer",
                fontSize: 11.5, fontWeight: 700, border: "1px solid var(--border)",
                background: i === step ? "linear-gradient(135deg,var(--ind),var(--vio))" : "var(--card)",
                color: i === step ? "#fff" : "var(--text)", transition: "all .25s",
              }}>{s.agent}</div>
            ))}
          </div>
          <input type="range" min={0} max={steps.length - 1} step={1} value={step} onChange={(e) => setStep(parseInt(e.target.value, 10))} style={{ width: "100%", accentColor: "var(--vio)" }} />
          <div className="card" style={{ marginTop: 10 }}>
            <div className="name">{steps[step].agent} · {steps[step].title}</div>
            <div className="muted" style={{ marginTop: 4, whiteSpace: "pre-wrap" }}>{steps[step].output.slice(0, 900)}</div>
            <button className="btn grad" style={{ marginTop: 10 }} disabled={busy} onClick={async () => { setBusy(true); const f = await forkRun(run.id, step); setForkOut(f.result); setBusy(false); }}>
              {busy ? "Fork chal raha hai…" : "Is step se fork karo"}
            </button>
            {forkOut && <div className="muted" style={{ marginTop: 8, whiteSpace: "pre-wrap" }}><b>Fork result:</b> {forkOut.slice(0, 1200)}</div>}
          </div>
        </>
      )}
    </div>
  );
}

/* ---------- Night Shift (real briefing) ---------- */
export function NightShift({ onApprove }: { onApprove: () => void }) {
  const [brief, setBrief] = useState<{ goal: string; mode: string; status: string }[]>([]);
  const [loaded, setLoaded] = useState(false);
  useEffect(() => { nightBriefing().then((b) => { setBrief(b); setLoaded(true); }); }, []);
  return (
    <div className="canvas">
      <div className="section-title">Night Shift · Morning Briefing</div>
      <div className="muted">Raat ko scheduled kaam ke asal results — demo nahi. Schedule Dashboard ke Night Shift panel se lagao.</div>
      <div className="stats" style={{ gridTemplateColumns: "repeat(2,1fr)", marginTop: 10 }}>
        <div className="card"><div className="lab">Briefing results</div><div className="val">{brief.length}</div></div>
        <div className="card"><div className="lab">Status</div><div className="val" style={{ fontSize: 15 }}>{loaded ? (brief.length ? "Results tayyar" : "Koi scheduled run nahi") : "Loading…"}</div></div>
      </div>
      {brief.map((b, i) => (
        <div key={i} className="card" style={{ marginTop: 10 }}>
          <div className="name">{b.goal}</div>
          <div className="muted" style={{ marginTop: 4 }}>{b.mode} · {b.status}</div>
        </div>
      ))}
      {brief.length > 0 && <button className="btn grad" style={{ marginTop: 12 }} onClick={onApprove}>Theek hai, dekha ✓</button>}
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
