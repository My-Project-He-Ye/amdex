import { useEffect, useState } from "react";
import {
  askKnowledge, createSkill, exportRun, hookMatrix, injectSchema, listSchedules, listSkills,
  mirrorApply, mirrorList, mirrorPropose, nightBriefing, runSkill, runTask, scheduleTask,
  type MirrorChange, type RunResult, type Schedule, type Skill, type BriefingRun,
} from "../lib/api";

/* ---------- Goal Autopilot: goal in, finished work out ---------- */
export function AutopilotPanel() {
  const [goal, setGoal] = useState("");
  const [mode, setMode] = useState("commander");
  const [budget, setBudget] = useState("1");
  const [busy, setBusy] = useState(false);
  const [run, setRun] = useState<RunResult | null>(null);
  const [error, setError] = useState("");

  async function start() {
    if (!goal.trim() || busy) return;
    setBusy(true); setError(""); setRun(null);
    try {
      const r = await runTask(goal.trim(), mode, parseFloat(budget) || 1);
      setRun(r);
    } catch (e) {
      setError(String(e));
    }
    setBusy(false);
  }

  async function download() {
    if (!run) return;
    const md = await exportRun(run.id);
    const blob = new Blob([md], { type: "text/markdown" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url; a.download = "amdex-result.md"; a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <div className="canvas">
      <div className="section-title">Goal Autopilot — kaam karne wala feature</div>
      <div className="muted">Goal likho, budget set karo. Agents plan banayenge, kaam karenge, aur tayyar result denge — sirf chat nahi, asal deliverable.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={goal} onChange={(e) => setGoal(e.target.value)} placeholder="Goal: e.g. Write a guest-post outreach plan for RankingCraft"
          style={{ flex: 1, minWidth: 220, border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" }} />
        <select value={mode} onChange={(e) => setMode(e.target.value)} style={{ border: "1px solid var(--border)", borderRadius: 12, padding: "10px", background: "var(--card)", color: "var(--text)" }}>
          <option value="commander">Commander</option>
          <option value="parallel">Parallel</option>
          <option value="review">Review</option>
          <option value="tribunal">Fact Tribunal</option>
          <option value="polyglot">EN + Roman Urdu</option>
          <option value="cluster">Pillar-Cluster SEO</option>
        </select>
        <input value={budget} onChange={(e) => setBudget(e.target.value)} title="Budget USD" style={{ width: 76, border: "1px solid var(--border)", borderRadius: 12, padding: "10px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" onClick={start} disabled={busy}>{busy ? "Agents kaam kar rahe hain…" : "Run"}</button>
      </div>
      {error && <div className="card" style={{ marginTop: 10, color: "#DC2626" }}>{error}</div>}
      {run && (
        <div style={{ marginTop: 12 }}>
          {run.steps.map((s) => (
            <div key={s.idx} className="card" style={{ marginBottom: 8 }}>
              <div className="row"><b>{s.agent}</b><span className="tag">{s.title.toUpperCase()}</span><span className="spacer" /><span className="muted">${s.costUsd.toFixed(3)}</span></div>
              <div className="muted" style={{ marginTop: 5, whiteSpace: "pre-wrap" }}>{s.output.slice(0, 400)}{s.output.length > 400 ? "…" : ""}</div>
            </div>
          ))}
          <div className="card" style={{ borderColor: "var(--vio)" }}>
            <div className="row"><span className="name">Final Result</span><span className="spacer" /><span className="muted">Total ${run.costUsd.toFixed(3)}</span></div>
            <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{run.result}</div>
            <button className="btn grad" style={{ marginTop: 10 }} onClick={download}>Download result (.md)</button>
          </div>
        </div>
      )}
    </div>
  );
}

/* ---------- Ask Your Knowledge ---------- */
export function KnowledgePanel() {
  const [q, setQ] = useState("");
  const [ans, setAns] = useState<{ answer: string; citations: string[] } | null>(null);
  const [busy, setBusy] = useState(false);
  async function ask() {
    if (!q.trim()) return;
    setBusy(true);
    setAns(await askKnowledge(q.trim()));
    setBusy(false);
  }
  return (
    <div className="canvas">
      <div className="section-title">Apni Knowledge se poochho</div>
      <div className="muted">Jawab sirf aap ke Notebook notes se ayega, citations ke saath — andaza nahi, saboot.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
        <input value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => e.key === "Enter" && ask()} placeholder="e.g. Launch brief mein kya decide hua tha?"
          style={{ flex: 1, border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" onClick={ask} disabled={busy}>{busy ? "Dhoond raha hai…" : "Ask"}</button>
      </div>
      {ans && (
        <div className="card" style={{ marginTop: 10 }}>
          <div style={{ whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{ans.answer}</div>
          <div style={{ marginTop: 8 }}>{ans.citations.map((c) => <span key={c} className="tag" style={{ marginRight: 6 }}>{c}</span>)}</div>
        </div>
      )}
    </div>
  );
}

/* ---------- Reality Mirror (functional) ---------- */
export function MirrorPanel() {
  const [changes, setChanges] = useState<MirrorChange[]>([]);
  const [path, setPath] = useState("notes/result.md");
  const [content, setContent] = useState("");
  const [msg, setMsg] = useState("");
  async function refresh() { setChanges(await mirrorList()); }
  useEffect(() => { refresh(); }, []);
  async function propose() {
    if (!content.trim()) return;
    await mirrorPropose(path, content);
    setContent("");
    refresh();
  }
  async function apply(id: string) {
    const where = await mirrorApply(id);
    setMsg(`Applied: ${where}`);
    refresh();
  }
  return (
    <div className="canvas">
      <div className="section-title">Reality Mirror — pehle twin, phir asal</div>
      <div className="muted">Agent pehle change tajweez karta hai. Aap dekho, phir Apply dabao — tab asal file banti hai. Galti ka risk zero.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={path} onChange={(e) => setPath(e.target.value)} style={{ width: 170, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <input value={content} onChange={(e) => setContent(e.target.value)} placeholder="File content (agent proposal)" style={{ flex: 1, minWidth: 180, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn" onClick={propose}>Propose</button>
      </div>
      {changes.map((c) => (
        <div key={c.id} className="row" style={{ marginTop: 9 }}>
          <code style={{ fontSize: 12 }}>{c.path}</code>
          <span className="tag">{c.applied ? "APPLIED" : c.risk.toUpperCase()}</span>
          <span className="spacer" />
          {!c.applied && <button className="btn grad" onClick={() => apply(c.id)}>Apply</button>}
        </div>
      ))}
      {msg && <div className="muted" style={{ marginTop: 8 }}>{msg}</div>}
    </div>
  );
}

/* ---------- Skill Forge ---------- */
export function SkillPanel() {
  const [skills, setSkills] = useState<Skill[]>([]);
  const [name, setName] = useState("");
  const [chain, setChain] = useState("");
  const [input, setInput] = useState("");
  const [result, setResult] = useState<RunResult | null>(null);
  const [busy, setBusy] = useState(false);
  async function refresh() { setSkills(await listSkills()); }
  useEffect(() => { refresh(); }, []);
  async function save() {
    if (!name.trim() || !chain.trim()) return;
    await createSkill(name.trim(), "Boss skill", chain.trim());
    setName(""); setChain("");
    refresh();
  }
  async function run(id: string) {
    setBusy(true);
    setResult(await runSkill(id, input || "Run this skill now."));
    setBusy(false);
  }
  return (
    <div className="canvas">
      <div className="section-title">Skill Forge — ek dafa sikhao, hamesha kaam</div>
      <div className="muted">Apna tareeqa likho (steps), skill ban jayegi. Phir ek click par agents wohi kaam kar denge.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Skill name: Vendor Check" style={{ width: 180, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <input value={chain} onChange={(e) => setChain(e.target.value)} placeholder="Steps: 1) Site check 2) Rate verify 3) Draft banao" style={{ flex: 1, minWidth: 200, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn" onClick={save}>Save Skill</button>
      </div>
      <input value={input} onChange={(e) => setInput(e.target.value)} placeholder="Skill input: e.g. computertech.co" style={{ width: "100%", marginTop: 8, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
      {skills.map((s) => (
        <div key={s.id} className="row" style={{ marginTop: 9 }}>
          <span className="name">{s.name}</span>
          <span className="muted">{s.promptChain.slice(0, 60)}</span>
          <span className="spacer" />
          <button className="btn grad" onClick={() => run(s.id)} disabled={busy}>{busy ? "Chal raha hai…" : "Run"}</button>
        </div>
      ))}
      {result && (
        <div className="card" style={{ marginTop: 10 }}>
          <div className="name">Skill Result · ${result.costUsd.toFixed(3)}</div>
          <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{result.result}</div>
        </div>
      )}
    </div>
  );
}

/* ---------- SEO Tools: Schema Injector + Hook Matrix ---------- */
export function SeoToolsPanel() {
  const [text, setText] = useState("");
  const [out, setOut] = useState("");
  const [busy, setBusy] = useState(false);
  async function run(kind: "schema" | "hooks") {
    if (!text.trim()) return;
    setBusy(true);
    setOut(kind === "schema" ? await injectSchema(text) : await hookMatrix(text));
    setBusy(false);
  }
  return (
    <div className="canvas">
      <div className="section-title">SEO Work Tools</div>
      <div className="muted">Article paste karo: Schema Injector tayyar JSON-LD + meta tags dega. Hook Matrix 20 platform-wise titles/hooks banayega.</div>
      <textarea value={text} onChange={(e) => setText(e.target.value)} placeholder="Article ya topic yahan paste karo…" rows={4}
        style={{ width: "100%", marginTop: 10, border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" }} />
      <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
        <button className="btn grad" onClick={() => run("schema")} disabled={busy}>Schema banao</button>
        <button className="btn" onClick={() => run("hooks")} disabled={busy}>Hook Matrix banao</button>
      </div>
      {out && <pre className="card" style={{ marginTop: 10, whiteSpace: "pre-wrap", fontSize: 12.5, lineHeight: 1.5 }}>{out}</pre>}
    </div>
  );
}

/* ---------- Night Shift ---------- */
export function NightShiftPanel() {
  const [goal, setGoal] = useState("");
  const [time, setTime] = useState("02:00");
  const [schedules, setSchedules] = useState<Schedule[]>([]);
  const [briefing, setBriefing] = useState<BriefingRun[]>([]);
  async function refresh() {
    setSchedules(await listSchedules());
    setBriefing(await nightBriefing());
  }
  useEffect(() => { refresh(); }, []);
  async function add() {
    if (!goal.trim()) return;
    await scheduleTask(goal.trim(), "commander", time, 1);
    setGoal("");
    refresh();
  }
  return (
    <div className="canvas">
      <div className="section-title">Night Shift — sote hue kaam</div>
      <div className="muted">Goal aur time set karo. Raat ko agents kaam karenge, subah briefing mein tayyar result milega.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={goal} onChange={(e) => setGoal(e.target.value)} placeholder="Raat ka goal: e.g. Kal ke liye 3 vendor drafts tayyar karo" style={{ flex: 1, minWidth: 200, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <input value={time} onChange={(e) => setTime(e.target.value)} style={{ width: 84, border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" onClick={add}>Schedule</button>
      </div>
      {schedules.map((s) => (
        <div key={s.id} className="row" style={{ marginTop: 8 }}>
          <span className="tag">{s.runAt}</span><span>{s.goal}</span>
        </div>
      ))}
      {briefing.length > 0 && (
        <>
          <div className="section-title" style={{ marginTop: 14 }}>Subah ki Briefing</div>
          {briefing.map((b) => (
            <div key={b.id} className="row" style={{ marginTop: 6 }}>
              <span className="tag">{b.status.toUpperCase()}</span><span>{b.goal}</span><span className="spacer" /><span className="muted">${b.costUsd.toFixed(3)}</span>
            </div>
          ))}
        </>
      )}
    </div>
  );
}
