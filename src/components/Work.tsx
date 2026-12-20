import { useEffect, useRef, useState } from "react";
import {
  askKnowledge, createSkill, exportRun, hookMatrix, injectSchema, listSchedules, listSkills,
  accountHealth, addAccount, answerMatrix, batonPass, commandDeck, computerFiles, computerShell, createFlow, crossExamine, deleteAccount, exportBackup, exportState, groupChat, groupDebate, importBackup, importState, intentMirror, listAccounts, listFlows, listNotes, listTemplates, marginCalc, mcpCall, mcpListTools, mirrorApply, mirrorList, mirrorPropose, nightBriefing, openAccount, openExternal, openGroup, planAudit, embedAccount, setPaneRect, hideEmbeds, closeEmbed, type PaneRect, prospectAutopsy, runFlow, runSkill, runTask, saveNote, scheduleTask, searchAll, secondOpinion, setAccountGroup, shipGate, smartRoute, teleport, threadDna, usageBoard, verifyPlacement,
  type Account, type BatonStep, type CrossVote, type DebateTurn, type Flow, type GroupAnswer, type MarginResult, type MirrorChange, type ProofResult, type RunResult, type Schedule, type ShipCheck, type Skill, type Template, type BriefingRun,
} from "../lib/api";

/* ---------- Goal Autopilot: goal in, finished work out ---------- */
const PURPOSES = ["General", "Student", "Freelancer", "Creator / YouTuber", "Developer", "Business", "Researcher", "Agency / SEO", "Writer", "Job Seeker"];

export function AutopilotPanel() {
  const [goal, setGoal] = useState("");
  const [mode, setMode] = useState("commander");
  const [budget, setBudget] = useState("1");
  const [purpose, setPurpose] = useState(() => localStorage.getItem("amdex-purpose") || "General");
  const [templates, setTemplates] = useState<Template[]>([]);
  const [busy, setBusy] = useState(false);
  const [run, setRun] = useState<RunResult | null>(null);
  const [error, setError] = useState("");

  useEffect(() => { listTemplates().then(setTemplates); }, []);
  function choosePurpose(p: string) {
    setPurpose(p);
    localStorage.setItem("amdex-purpose", p);
  }
  function useTemplate(t: Template) {
    setGoal(t.goal);
    setMode(t.mode);
    choosePurpose(t.purpose);
  }

  async function start() {
    if (!goal.trim() || busy) return;
    setBusy(true); setError(""); setRun(null);
    try {
      const r = await runTask(goal.trim(), mode, parseFloat(budget) || 1, purpose);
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
      <div className="muted">AMDEX sab ke liye hai — student, freelancer, creator, developer, business, koi bhi. Apna purpose chuno, goal likho, budget set karo. Agents plan banayenge, kaam karenge, aur tayyar result denge — sirf chat nahi, asal deliverable.</div>
      <div style={{ display: "flex", gap: 6, marginTop: 10, flexWrap: "wrap" }}>
        {PURPOSES.map((p) => (
          <button key={p} className="btn" onClick={() => choosePurpose(p)} style={p === purpose ? { background: "var(--grad, #7C3AED)", color: "#fff", borderColor: "transparent" } : undefined}>{p}</button>
        ))}
      </div>
      {templates.length > 0 && (
        <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap" }}>
          <span className="muted" style={{ alignSelf: "center" }}>Templates:</span>
          {templates.map((t) => (
            <button key={t.name} className="btn" onClick={() => useTemplate(t)} title={t.goal}>{t.name}</button>
          ))}
        </div>
      )}
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={goal} onChange={(e) => setGoal(e.target.value)} placeholder="Goal: e.g. Make my exam notes / Write my video script / Build my app feature / Plan my business"
          style={{ flex: 1, minWidth: 220, border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" }} />
        <select value={mode} onChange={(e) => setMode(e.target.value)} style={{ border: "1px solid var(--border)", borderRadius: 12, padding: "10px", background: "var(--card)", color: "var(--text)" }}>
          <option value="commander">Commander</option>
          <option value="parallel">Parallel</option>
          <option value="review">Review</option>
          <option value="tribunal">Fact Tribunal</option>
          <option value="polyglot">EN + Roman Urdu</option>
          <option value="cluster">Pillar-Cluster SEO</option>
          <option value="warroom">WarRoom Decision</option>
          <option value="negotiate">Negotiation (CounterStrike)</option>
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

/* ---------- Business Tools: ThreadDNA, MarginPhantom, ProofLock ---------- */
export function BusinessPanel() {
  const [thread, setThread] = useState("");
  const [dossier, setDossier] = useState("");
  const [client, setClient] = useState("150");
  const [vendor, setVendor] = useState("70");
  const [fees, setFees] = useState("5");
  const [margin, setMargin] = useState<MarginResult | null>(null);
  const [page, setPage] = useState("");
  const [target, setTarget] = useState("");
  const [proof, setProof] = useState<ProofResult | null>(null);
  const [busy, setBusy] = useState(false);
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" } as const;
  return (
    <div className="canvas">
      <div className="section-title">Business Tools — paisa aur saboot</div>
      <div className="muted">Har kisi ke kaam ke tools: ThreadDNA kisi bhi email negotiation ki history + agla counteroffer deta hai. MarginPhantom har deal/service ka asal profit batata hai. ProofLock live page par link ka saboot deta hai.</div>
      <textarea value={thread} onChange={(e) => setThread(e.target.value)} placeholder="Vendor email thread yahan paste karo…" rows={3} style={{ width: "100%", marginTop: 10, ...inputStyle }} />
      <button className="btn grad" style={{ marginTop: 8 }} disabled={busy} onClick={async () => { setBusy(true); setDossier(await threadDna(thread)); setBusy(false); }}>ThreadDNA dossier banao</button>
      {dossier && <pre className="card" style={{ marginTop: 10, whiteSpace: "pre-wrap", fontSize: 12.5, lineHeight: 1.5 }}>{dossier}</pre>}
      <div style={{ display: "flex", gap: 8, marginTop: 14, flexWrap: "wrap", alignItems: "center" }}>
        <span className="muted">Client $</span><input value={client} onChange={(e) => setClient(e.target.value)} style={{ width: 70, ...inputStyle }} />
        <span className="muted">Vendor $</span><input value={vendor} onChange={(e) => setVendor(e.target.value)} style={{ width: 70, ...inputStyle }} />
        <span className="muted">Fees $</span><input value={fees} onChange={(e) => setFees(e.target.value)} style={{ width: 70, ...inputStyle }} />
        <button className="btn" onClick={async () => setMargin(await marginCalc(parseFloat(client) || 0, parseFloat(vendor) || 0, parseFloat(fees) || 0, 0))}>Margin check</button>
      </div>
      {margin && (
        <div className="card" style={{ marginTop: 8 }}>
          <b>{margin.verdict}</b> — Margin ${margin.margin.toFixed(2)} ({margin.marginPct.toFixed(1)}%) · 30% margin ke liye kam az kam ${margin.minSellFor30Pct.toFixed(2)} · 50% ke liye ${margin.minSellFor50Pct.toFixed(2)}
        </div>
      )}
      <div style={{ display: "flex", gap: 8, marginTop: 14, flexWrap: "wrap" }}>
        <input value={page} onChange={(e) => setPage(e.target.value)} placeholder="Placement page URL" style={{ flex: 1, minWidth: 180, ...inputStyle }} />
        <input value={target} onChange={(e) => setTarget(e.target.value)} placeholder="Target URL (client link)" style={{ flex: 1, minWidth: 180, ...inputStyle }} />
        <button className="btn grad" disabled={busy} onClick={async () => { setBusy(true); setProof(await verifyPlacement(page, target)); setBusy(false); }}>ProofLock verify</button>
      </div>
      {proof && (
        <div className="card" style={{ marginTop: 8 }}>
          <b>{proof.verdict}</b> · Page status {proof.pageStatus} · Link mila: {proof.exactLinkFound || proof.domainLinkFound ? "Haan" : "Nahi"} · Dofollow: {proof.dofollow ? "Haan" : "Nahi"}{proof.sponsoredLabel ? " · Sponsored label hai" : ""}
        </div>
      )}
    </div>
  );
}

/* ---------- Quality Gate: Ship Gate, Intent Mirror, Prospect Autopsy, Link Warranty ---------- */
export function QualityPanel() {
  const [article, setArticle] = useState("");
  const [banned, setBanned] = useState("");
  const [gate, setGate] = useState<{ pass: boolean; checks: ShipCheck[] } | null>(null);
  const [urdu, setUrdu] = useState("");
  const [mirror, setMirror] = useState("");
  const [domain, setDomain] = useState("");
  const [verdict, setVerdict] = useState("");
  const [busy, setBusy] = useState(false);
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" } as const;
  return (
    <div className="canvas">
      <div className="section-title">Quality Gate — bhejne se pehle check</div>
      <div className="muted">Ship Gate: article client ko bhejne se pehle banned words, links, anchor risk aur editor tone check. Intent Mirror: Roman Urdu mein bolo, work order + confirmation milegi. Prospect Autopsy: domain do, Buy/Skip/Negotiate verdict saboot ke saath.</div>
      <textarea value={article} onChange={(e) => setArticle(e.target.value)} placeholder="Article yahan paste karo…" rows={3} style={{ width: "100%", marginTop: 10, ...inputStyle }} />
      <div style={{ display: "flex", gap: 8, marginTop: 8, flexWrap: "wrap" }}>
        <input value={banned} onChange={(e) => setBanned(e.target.value)} placeholder="Banned words (comma se)" style={{ flex: 1, minWidth: 160, ...inputStyle }} />
        <button className="btn grad" disabled={busy} onClick={async () => { setBusy(true); setGate(await shipGate(article, banned)); setBusy(false); }}>Ship Gate chalao</button>
      </div>
      {gate && (
        <div className="card" style={{ marginTop: 8 }}>
          <b>{gate.pass ? "✅ PASS — bhej sakte hain" : "⛔ FAIL — pehle theek karo"}</b>
          {gate.checks.map((c) => <div key={c.name} className="muted" style={{ marginTop: 4 }}>{c.pass ? "✓" : "✗"} {c.name}: {c.detail}</div>)}
        </div>
      )}
      <div style={{ display: "flex", gap: 8, marginTop: 12, flexWrap: "wrap" }}>
        <input value={urdu} onChange={(e) => setUrdu(e.target.value)} placeholder="Roman Urdu mein bolo: client ko bolo 3 posts agle hafte tak…" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <button className="btn" disabled={busy} onClick={async () => { setBusy(true); setMirror(await intentMirror(urdu)); setBusy(false); }}>Intent Mirror</button>
      </div>
      {mirror && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12.5, lineHeight: 1.5 }}>{mirror}</pre>}
      <div style={{ display: "flex", gap: 8, marginTop: 12, flexWrap: "wrap" }}>
        <input value={domain} onChange={(e) => setDomain(e.target.value)} placeholder="Domain: example.com" style={{ flex: 1, minWidth: 180, ...inputStyle }} />
        <button className="btn grad" disabled={busy} onClick={async () => { setBusy(true); setVerdict(await prospectAutopsy(domain)); setBusy(false); }}>Prospect Autopsy</button>
      </div>
      {verdict && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12.5, lineHeight: 1.5 }}>{verdict}</pre>}
    </div>
  );
}

/* ---------- AMDEX CORE: Multi-Account Sessions ---------- */
const SERVICE_PRESETS = [
  { service: "Claude", url: "https://claude.ai" },
  { service: "ChatGPT", url: "https://chatgpt.com" },
  { service: "Gemini", url: "https://gemini.google.com" },
  { service: "Grok", url: "https://grok.com" },
  { service: "DeepSeek", url: "https://chat.deepseek.com" },
  { service: "Perplexity", url: "https://www.perplexity.ai" },
  { service: "Custom site", url: "" },
];

export function AccountsPanel() {
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [health, setHealth] = useState<Record<string, { profileSaved: boolean; windowOpen: boolean }>>({});
  const [board, setBoard] = useState<{ providerId: string; callsToday: number; costTodayUsd: number }[]>([]);
  const [name, setName] = useState("");
  const [preset, setPreset] = useState(0);
  const [customUrl, setCustomUrl] = useState("");
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" } as const;
  async function refresh() {
    setAccounts(await listAccounts());
    const h = await accountHealth();
    setHealth(Object.fromEntries(h.map((x) => [x.id, x])));
    setBoard(await usageBoard());
  }
  useEffect(() => { refresh(); }, []);
  async function add() {
    const p = SERVICE_PRESETS[preset];
    const url = p.service === "Custom site" ? customUrl.trim() : p.url;
    if (!url) return;
    const id = await addAccount(name.trim() || p.service, p.service, url);
    setName(""); setCustomUrl("");
    await refresh();
    await openAccount(id);
  }
  return (
    <div className="canvas">
      <div className="section-title">Mere Accounts — sab aik jagah login</div>
      <div className="muted">Har account ki apni alag jagah (isolated profile) hai. Claude, ChatGPT, Gemini — sab aik saath login rahenge. Logout karke switch karne ki zaroorat nahi. Ek hi service ke kai accounts bhi add kar sakte hain. 🟢 window khuli · 🟡 login save · ⚪ abhi login nahi.</div>
      {board.length > 0 && <div className="muted" style={{ marginTop: 6 }}>Aaj ka usage: {board.map((b) => `${b.providerId.replace("p-", "")} ${b.callsToday} calls ($${b.costTodayUsd.toFixed(2)})`).join(" · ")}</div>}
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Account naam: e.g. Claude — Boss" style={{ flex: 1, minWidth: 160, ...inputStyle }} />
        <select value={preset} onChange={(e) => setPreset(parseInt(e.target.value))} style={inputStyle}>
          {SERVICE_PRESETS.map((p, i) => <option key={p.service} value={i}>{p.service}</option>)}
        </select>
        {SERVICE_PRESETS[preset].service === "Custom site" && (
          <input value={customUrl} onChange={(e) => setCustomUrl(e.target.value)} placeholder="https://…" style={{ flex: 1, minWidth: 160, ...inputStyle }} />
        )}
        <button className="btn grad" onClick={add}>Account add karo</button>
      </div>
      {[...new Set(accounts.map((a) => a.group).filter(Boolean))].length > 0 && (
        <div style={{ display: "flex", gap: 6, marginTop: 10, flexWrap: "wrap" }}>
          <span className="muted" style={{ alignSelf: "center" }}>Groups:</span>
          {[...new Set(accounts.map((a) => a.group).filter(Boolean))].map((g) => (
            <button key={g} className="btn" onClick={() => openGroup(g as string)}>Open all: {g}</button>
          ))}
        </div>
      )}
      <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
        <button className="btn" onClick={async () => {
          const data = await exportState();
          const blob = new Blob([data], { type: "application/json" });
          const url = URL.createObjectURL(blob);
          const a = document.createElement("a"); a.href = url; a.download = "amdex-snapshot.amdex"; a.click();
          URL.revokeObjectURL(url);
        }}>Snapshot export (.amdex)</button>
        <label className="btn" style={{ cursor: "pointer" }}>
          Snapshot import
          <input type="file" accept=".amdex,.json" style={{ display: "none" }} onChange={async (e) => {
            const f = e.target.files?.[0]; if (!f) return;
            await importState(await f.text()); refresh();
          }} />
        </label>
      </div>
      <div className="grid" style={{ marginTop: 12 }}>
        {accounts.map((a) => (
          <div key={a.id} className="card tilt">
            <div className="row"><span className="name">{a.name}</span><span className="tag">{a.service.toUpperCase()}</span><span className="spacer" /><span title={health[a.id]?.windowOpen ? "Window open" : health[a.id]?.profileSaved ? "Login profile saved" : "Not opened yet"}>{health[a.id]?.windowOpen ? "🟢" : health[a.id]?.profileSaved ? "🟡" : "⚪"}</span></div>
            <div className="muted">{health[a.id]?.windowOpen ? "Window khuli hai" : health[a.id]?.profileSaved ? "Login save hai — Open dabao" : "Pehli dafa Open karke login karo"}</div>
            <div className="muted" style={{ marginTop: 4 }}>{a.url}</div>
            <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
              <button className="btn grad" onClick={() => openAccount(a.id)}>Open — login / chat</button>
              <button className="btn" onClick={() => openExternal(a.id)}>Browser mein kholo</button>
              <button className="btn" onClick={async () => { await deleteAccount(a.id); refresh(); }}>Remove</button>
            </div>
            <div style={{ display: "flex", gap: 6, marginTop: 8 }}>
              <input defaultValue={a.group || ""} placeholder="Group: Work / Personal" style={{ flex: 1, border: "1px solid var(--border)", borderRadius: 10, padding: "6px 9px", background: "var(--card)", color: "var(--text)" }}
                onBlur={async (e) => { await setAccountGroup(a.id, e.target.value.trim()); refresh(); }} />
            </div>
          </div>
        ))}
        {accounts.length === 0 && <div className="muted">Abhi koi account nahi. Pehla account add karo — phir Open dabao, wahan apni ID se login karo. Login save rahega.</div>}
      </div>
    </div>
  );
}

/* ---------- Group Chat: sab AI aik saath ---------- */
export function GroupChatPanel() {
  const [message, setMessage] = useState("");
  const [gmode, setGmode] = useState<"all" | "debate" | "examine">("all");
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<{ answers: GroupAnswer[]; synthesis: string } | null>(null);
  const [debate, setDebate] = useState<{ transcript: DebateTurn[]; verdict: string } | null>(null);
  const [exam, setExam] = useState<{ votes: CrossVote[]; tally: { supported: number; disputed: number; unsure: number } } | null>(null);
  const [blind, setBlind] = useState(false);
  const [smart, setSmart] = useState(false);
  const [routeInfo, setRouteInfo] = useState("");
  const [matrix, setMatrix] = useState("");
  const [pack, setPack] = useState("");
  const [notes, setNotes] = useState<{ title: string; body: string }[]>([]);
  useEffect(() => { listNotes().then(setNotes).catch(() => {}); }, []);
  const [voted, setVoted] = useState<number | null>(null);
  const [wins, setWins] = useState<Record<string, number>>(() => JSON.parse(localStorage.getItem("amdex-wins") || "{}"));
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" } as const;
  async function send() {
    if (!message.trim() || busy) return;
    setBusy(true); setResult(null); setDebate(null); setExam(null); setVoted(null); setMatrix("");
    const fullMessage = pack ? `[Shared context pack]\n${pack}\n\n---\n\n${message.trim()}` : message.trim();
    if (gmode === "debate") setDebate(await groupDebate(fullMessage, 2));
    else if (gmode === "examine") setExam(await crossExamine(fullMessage));
    else if (smart) {
      const route = await smartRoute(fullMessage);
      setRouteInfo(`${route.taskType}: ${route.reason}`);
      setResult(await groupChat(fullMessage, route.providerIds));
    } else {
      // @mention routing: "@claude @gemini sawal" -> sirf unhi AI ko jayega
      const mentions = [...fullMessage.matchAll(/@(\w+)/g)].map((m) => m[1].toLowerCase());
      const ids = mentions.length ? ["p-openai", "p-claude", "p-gemini", "p-deepseek", "p-grok"].filter((id) => mentions.some((m) => id.includes(m))) : [];
      if (ids.length) setRouteInfo(`@mention: sirf ${ids.join(", ")} ko bheja`);
      setResult(await groupChat(fullMessage.replace(/@\w+/g, "").trim(), ids));
    }
    setBusy(false);
  }
  function vote(i: number) {
    if (!result || voted !== null) return;
    setVoted(i);
    const name = result.answers[i].provider;
    const next = { ...wins, [name]: (wins[name] || 0) + 1 };
    setWins(next);
    localStorage.setItem("amdex-wins", JSON.stringify(next));
  }
  const topWin = Object.entries(wins).sort((a, b) => b[1] - a[1])[0];
  return (
    <div className="canvas">
      <div className="section-title">Group Chat — sab AI aik saath</div>
      <div className="muted">Teen tareeqay: <b>Sab jawab dein</b> (side by side + Commander synthesis), <b>Debate</b> (AI aapas mein behes karein), <b>Cross-Examine</b> (koi dawa do, sab AI sach/jhoot par vote dein).</div>
      <div style={{ display: "flex", gap: 6, marginTop: 10, flexWrap: "wrap" }}>
        <button className="btn" onClick={() => setGmode("all")} style={gmode === "all" ? { background: "#7C3AED", color: "#fff" } : undefined}>Sab jawab dein</button>
        <button className="btn" onClick={() => setGmode("debate")} style={gmode === "debate" ? { background: "#7C3AED", color: "#fff" } : undefined}>Debate</button>
        <button className="btn" onClick={() => setGmode("examine")} style={gmode === "examine" ? { background: "#7C3AED", color: "#fff" } : undefined}>Cross-Examine</button>
        <span className="spacer" />
        <button className="btn" onClick={() => setSmart(!smart)} style={smart ? { background: "#7C3AED", color: "#fff" } : undefined}>SmartDispatch {smart ? "ON" : "OFF"}</button>
        <button className="btn" onClick={() => setBlind(!blind)}>{blind ? "Naam dikhao" : "Blind vote (naam chhupao)"}</button>
      </div>
      <div style={{ display: "flex", gap: 6, marginTop: 8, flexWrap: "wrap", alignItems: "center" }}>
        <span className="muted">Context Pack (sab AI ko ek hi maloomat):</span>
        <button className="btn" onClick={() => setPack("")} style={!pack ? { background: "#7C3AED", color: "#fff" } : undefined}>None</button>
        {notes.map((n) => (
          <button key={n.title} className="btn" onClick={() => setPack(n.body)} style={pack === n.body ? { background: "#7C3AED", color: "#fff" } : undefined}>{n.title}</button>
        ))}
      </div>
      {routeInfo && <div className="muted" style={{ marginTop: 6 }}>🧭 {routeInfo}</div>}
      <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
        <input value={message} onChange={(e) => setMessage(e.target.value)} onKeyDown={(e) => e.key === "Enter" && send()} placeholder={gmode === "examine" ? "Dawa likho jo check karna hai…" : "Group ko sawal bhejo…"} style={{ flex: 1, ...inputStyle }} />
        <button className="btn grad" onClick={send} disabled={busy}>{busy ? "Chal raha hai…" : "Send"}</button>
      </div>
      {result && (
        <>
          <div className="grid" style={{ marginTop: 12 }}>
            {result.answers.map((a, i) => (
              <div key={i} className="card">
                <div className="row"><span className="name">{blind && voted === null ? `Jawab ${String.fromCharCode(65 + i)}` : a.provider}</span><span className="spacer" /><span className="muted">${a.costUsd.toFixed(3)}</span></div>
                <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{a.text}</div>
                <button className="btn" style={{ marginTop: 8 }} onClick={() => vote(i)} disabled={voted !== null}>{voted === i ? "✓ Aap ka vote" : "Ye best hai"}</button>
              </div>
            ))}
          </div>
          {topWin && <div className="muted" style={{ marginTop: 8 }}>Aap ke votes mein sab se aage: <b>{topWin[0]}</b> ({topWin[1]} jeet)</div>}
          <div className="card" style={{ marginTop: 10, borderColor: "var(--vio)" }}>
            <div className="name">Commander — sab ka best mila kar</div>
            <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{result.synthesis}</div>
            <div style={{ display: "flex", gap: 8, marginTop: 8, flexWrap: "wrap" }}>
              <button className="btn" disabled={busy} onClick={async () => { setBusy(true); setMatrix(await answerMatrix(message, result.answers)); setBusy(false); }}>AnswerMatrix — muqabla karo</button>
              <button className="btn" onClick={async () => { await saveNote(`Group Chat: ${message.slice(0, 60)}`, `Q: ${message}\n\n${result.answers.map((a) => `## ${a.provider}\n${a.text}`).join("\n\n")}\n\n## Commander\n${result.synthesis}`); }}>Notebook mein save karo</button>
              <button className="btn" onClick={() => {
                const md = `# Group Chat\n\n**Q:** ${message}\n\n${result.answers.map((a) => `## ${a.provider}\n${a.text}`).join("\n\n")}\n\n## Commander\n${result.synthesis}`;
                const blob = new Blob([md], { type: "text/markdown" });
                const url = URL.createObjectURL(blob);
                const a = document.createElement("a"); a.href = url; a.download = "amdex-group-chat.md"; a.click();
                URL.revokeObjectURL(url);
              }}>Export .md</button>
            </div>
          </div>
          {matrix && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12.5, lineHeight: 1.5 }}>{matrix}</pre>}
        </>
      )}
      {debate && (
        <>
          {debate.transcript.map((t, i) => (
            <div key={i} className="card" style={{ marginTop: 8 }}>
              <div className="row"><span className="tag">ROUND {t.round}</span><span className="name">{t.provider}</span></div>
              <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{t.text}</div>
            </div>
          ))}
          <div className="card" style={{ marginTop: 10, borderColor: "var(--vio)" }}>
            <div className="name">Judge ka faisla</div>
            <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{debate.verdict}</div>
          </div>
        </>
      )}
      {exam && (
        <>
          <div className="card" style={{ marginTop: 10 }}>
            <b>Vote: {exam.tally.supported} Supported · {exam.tally.disputed} Disputed · {exam.tally.unsure} Unsure</b>
          </div>
          {exam.votes.map((v, i) => (
            <div key={i} className="card" style={{ marginTop: 8 }}>
              <div className="row"><span className="name">{v.provider}</span><span className="tag">{v.verdict}</span></div>
              <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{v.text}</div>
            </div>
          ))}
        </>
      )}
    </div>
  );
}

/* ---------- Relay: Baton Pass, Second Opinion, Teleport, Global Search ---------- */
export function RelayPanel() {
  const [goal, setGoal] = useState("");
  const [trail, setTrail] = useState<BatonStep[]>([]);
  const [finalText, setFinalText] = useState("");
  const [answer, setAnswer] = useState("");
  const [opinions, setOpinions] = useState<{ provider: string; text: string }[]>([]);
  const [thread, setThread] = useState("");
  const [tele, setTele] = useState<{ handoffBrief: string; continuedBy: string; text: string } | null>(null);
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<{ notes: { title: string; snippet: string }[]; runs: { id: string; goal: string; status: string }[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" } as const;
  const defaultSteps = [
    { provider: "Gemini", instruction: "Research this thoroughly and list key facts with sources." },
    { provider: "Claude", instruction: "Draft the complete deliverable from this research." },
    { provider: "ChatGPT", instruction: "Fact-check and polish the draft. Fix errors, tighten wording." },
  ];
  return (
    <div className="canvas">
      <div className="section-title">Relay — AI se AI tak kaam</div>
      <div className="muted"><b>Baton Pass:</b> Gemini research → Claude draft → ChatGPT fact-check, ek ke baad ek. <b>Second Opinion:</b> kisi jawab par sab AI ki tanqeed. <b>Teleport:</b> ek AI ki chat doosri AI se aage barhao, kaam khoye baghair. <b>Global Search:</b> sab history ek search mein.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <input value={goal} onChange={(e) => setGoal(e.target.value)} placeholder="Baton goal: e.g. Write a complete guide on starting a YouTube channel" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <button className="btn grad" disabled={busy} onClick={async () => { setBusy(true); const r = await batonPass(goal, defaultSteps); setTrail(r.trail); setFinalText(r.final); setBusy(false); }}>Baton Pass chalao</button>
      </div>
      {trail.map((t) => (
        <div key={t.step} className="card" style={{ marginTop: 8 }}>
          <div className="row"><span className="tag">STEP {t.step}</span><span className="name">{t.provider}</span><span className="muted">{t.instruction}</span></div>
          <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{t.output.slice(0, 600)}{t.output.length > 600 ? "…" : ""}</div>
        </div>
      ))}
      {finalText && <div className="card" style={{ marginTop: 8, borderColor: "var(--vio)" }}><div className="name">Final</div><div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{finalText}</div></div>}
      <div style={{ display: "flex", gap: 8, marginTop: 12, flexWrap: "wrap" }}>
        <input value={answer} onChange={(e) => setAnswer(e.target.value)} placeholder="Jawab paste karo — sab AI tanqeed karenge" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <button className="btn" disabled={busy} onClick={async () => { setBusy(true); setOpinions(await secondOpinion(answer)); setBusy(false); }}>Second Opinion</button>
      </div>
      {opinions.map((o, i) => (
        <div key={i} className="card" style={{ marginTop: 8 }}><div className="name">{o.provider}</div><div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{o.text}</div></div>
      ))}
      <div style={{ display: "flex", gap: 8, marginTop: 12, flexWrap: "wrap" }}>
        <input value={thread} onChange={(e) => setThread(e.target.value)} placeholder="Purani chat paste karo — doosri AI se aage barhao" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <button className="btn" disabled={busy} onClick={async () => { setBusy(true); setTele(await teleport(thread, "Claude", "Continue from here and finish the work.")); setBusy(false); }}>Teleport to Claude</button>
      </div>
      {tele && <div className="card" style={{ marginTop: 8 }}><div className="name">{tele.continuedBy} ne aage barhaya</div><div className="muted" style={{ marginTop: 4 }}>Handoff: {tele.handoffBrief.slice(0, 300)}</div><div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{tele.text}</div></div>}
      <div style={{ display: "flex", gap: 8, marginTop: 12, flexWrap: "wrap" }}>
        <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Sab history mein search karo…" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <button className="btn" onClick={async () => setFound(await searchAll(query))}>Search</button>
      </div>
      {found && (
        <div style={{ marginTop: 8 }}>
          {found.notes.map((n, i) => <div key={i} className="muted">📓 {n.title} — {n.snippet}</div>)}
          {found.runs.map((r) => <div key={r.id} className="muted">▶ {r.goal} ({r.status})</div>)}
          {found.notes.length === 0 && found.runs.length === 0 && <div className="muted">Kuch nahi mila.</div>}
        </div>
      )}
    </div>
  );
}

/* ---------- Plan Auditor: kis AI par kitna kharcha, kitni jeet ---------- */
export function AuditorPanel() {
  const [audit, setAudit] = useState<{ providers: { provider: string; model: string; monthCostUsd: number }[]; monthBudgetUsd: number; monthSpentUsd: number } | null>(null);
  const wins: Record<string, number> = JSON.parse(localStorage.getItem("amdex-wins") || "{}");
  useEffect(() => { planAudit().then(setAudit); }, []);
  if (!audit) return null;
  return (
    <div className="canvas">
      <div className="section-title">Plan Auditor — paisa kahan ja raha hai</div>
      <div className="muted">Is mahine kharcha ${audit.monthSpentUsd.toFixed(2)} / budget ${audit.monthBudgetUsd.toFixed(2)}. Blind votes mein jo AI jeet-ta hai, wahi paisay ke qabil hai.</div>
      {audit.providers.map((p) => {
        const w = Object.entries(wins).find(([k]) => k.toLowerCase().includes(p.provider.split(" ")[0].toLowerCase()))?.[1] || 0;
        return (
          <div key={p.provider} className="row" style={{ marginTop: 8 }}>
            <span className="name">{p.provider}</span>
            <span className="muted">{p.model}</span>
            <span className="spacer" />
            <span className="tag">${p.monthCostUsd.toFixed(2)}</span>
            <span className="tag">{w} jeet</span>
            <span className="muted">{p.monthCostUsd > 0 && w === 0 ? "⚠ kharcha hai, jeet nahi — review karo" : w > 0 ? "✓ value de raha hai" : "abhi data kam hai"}</span>
          </div>
        );
      })}
    </div>
  );
}

/* ---------- CommandDeck + FlowForge ---------- */
const AI_NAMES = ["Claude", "ChatGPT", "Gemini", "DeepSeek", "Grok"];
export function DeckPanel() {
  const [task, setTask] = useState("");
  const [ins, setIns] = useState<Record<string, string>>({ Claude: "Write the main draft.", ChatGPT: "Give a structured outline with examples.", Gemini: "Research facts and sources.", DeepSeek: "Check logic and numbers.", Grok: "Give the bold, critical take." });
  const [deckOut, setDeckOut] = useState<{ provider: string; instruction: string; text: string; costUsd: number }[]>([]);
  const [flows, setFlows] = useState<Flow[]>([]);
  const [flowName, setFlowName] = useState("");
  const [flowOut, setFlowOut] = useState<{ trail: BatonStep[]; final: string } | null>(null);
  const [busy, setBusy] = useState(false);
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 10, padding: "7px 10px", background: "var(--card)", color: "var(--text)" } as const;
  useEffect(() => { listFlows().then(setFlows); }, []);
  const steps = AI_NAMES.filter((n) => ins[n]?.trim()).map((n) => ({ provider: n, instruction: ins[n] }));
  return (
    <div className="canvas">
      <div className="section-title">CommandDeck — har AI ko apna order</div>
      <div className="muted">Ek task, lekin har AI ko alag instruction: Claude draft likhe, Gemini research kare, DeepSeek numbers check kare. <b>FlowForge:</b> in orders ko naam de kar save karo, phir ek click mein dobara chalao.</div>
      <input value={task} onChange={(e) => setTask(e.target.value)} placeholder="Task: e.g. Plan a 30-day launch for my new store" style={{ width: "100%", marginTop: 10, ...inputStyle }} />
      {AI_NAMES.map((n) => (
        <div key={n} style={{ display: "flex", gap: 8, marginTop: 6, alignItems: "center" }}>
          <span className="tag" style={{ minWidth: 80, textAlign: "center" }}>{n}</span>
          <input value={ins[n] || ""} onChange={(e) => setIns({ ...ins, [n]: e.target.value })} style={{ flex: 1, ...inputStyle }} />
        </div>
      ))}
      <div style={{ display: "flex", gap: 8, marginTop: 10, flexWrap: "wrap" }}>
        <button className="btn grad" disabled={busy} onClick={async () => { setBusy(true); setDeckOut(await commandDeck(task, steps)); setBusy(false); }}>Deck chalao</button>
        <input value={flowName} onChange={(e) => setFlowName(e.target.value)} placeholder="Flow ka naam" style={inputStyle} />
        <button className="btn" onClick={async () => { if (!flowName.trim()) return; await createFlow(flowName.trim(), steps); setFlows(await listFlows()); setFlowName(""); }}>Flow save karo</button>
      </div>
      {deckOut.map((d, i) => (
        <div key={i} className="card" style={{ marginTop: 8 }}>
          <div className="row"><span className="name">{d.provider}</span><span className="muted">{d.instruction}</span></div>
          <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{d.text}</div>
        </div>
      ))}
      {flows.length > 0 && <div className="section-title" style={{ marginTop: 14 }}>Mere Flows</div>}
      {flows.map((f) => (
        <div key={f.id} className="row" style={{ marginTop: 6 }}>
          <span className="name">{f.name}</span><span className="muted">{f.steps.length} steps</span><span className="spacer" />
          <button className="btn" disabled={busy} onClick={async () => { setBusy(true); setFlowOut(await runFlow(task, f.steps)); setBusy(false); }}>Run</button>
        </div>
      ))}
      {flowOut && <div className="card" style={{ marginTop: 8, borderColor: "var(--vio)" }}><div className="name">Flow final</div><div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{flowOut.final}</div></div>}
    </div>
  );
}

/* ---------- Diehao Port: MCP, Computer Use, Encrypted Backup ---------- */
export function DiehaoPanel() {
  const [serverCmd, setServerCmd] = useState("npx -y @modelcontextprotocol/server-filesystem .");
  const [tools, setTools] = useState<{ name: string; description?: string }[]>([]);
  const [toolName, setToolName] = useState("");
  const [toolArgs, setToolArgs] = useState("{}");
  const [toolOut, setToolOut] = useState("");
  const [cmd, setCmd] = useState("");
  const [approved, setApproved] = useState(false);
  const [cmdOut, setCmdOut] = useState("");
  const [filePath, setFilePath] = useState("notes/hello.txt");
  const [fileContent, setFileContent] = useState("");
  const [fileOut, setFileOut] = useState("");
  const [password, setPassword] = useState("");
  const [backupMsg, setBackupMsg] = useState("");
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 10, padding: "8px 10px", background: "var(--card)", color: "var(--text)" } as const;
  return (
    <div className="canvas">
      <div className="section-title">Diehao Power — MCP, Computer Use, Encrypted Backup</div>
      <div className="muted">Original Diehao project se port kiye gaye modules: <b>MCP Bridge</b> (bahari tools jodo), <b>Computer Use</b> (approval ke saath computer par kaam), <b>Encrypted Backup</b> (password se band backup file).</div>
      <div className="section-title" style={{ marginTop: 12 }}>MCP Bridge</div>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
        <input value={serverCmd} onChange={(e) => setServerCmd(e.target.value)} style={{ flex: 1, minWidth: 220, ...inputStyle }} />
        <button className="btn grad" onClick={async () => { const r = await mcpListTools(serverCmd); setTools(r.tools || []); }}>Tools dekho</button>
      </div>
      {tools.map((t) => (
        <div key={t.name} className="row" style={{ marginTop: 6 }}>
          <span className="name">{t.name}</span><span className="muted">{t.description || ""}</span><span className="spacer" />
          <button className="btn" onClick={() => setToolName(t.name)}>Chuno</button>
        </div>
      ))}
      <div style={{ display: "flex", gap: 8, marginTop: 8, flexWrap: "wrap" }}>
        <input value={toolName} onChange={(e) => setToolName(e.target.value)} placeholder="Tool naam" style={inputStyle} />
        <input value={toolArgs} onChange={(e) => setToolArgs(e.target.value)} placeholder='Args JSON: {"path":"."}' style={{ flex: 1, minWidth: 160, ...inputStyle }} />
        <button className="btn" onClick={async () => setToolOut(JSON.stringify(await mcpCall(serverCmd, toolName, toolArgs), null, 2))}>Tool chalao</button>
      </div>
      {toolOut && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12 }}>{toolOut.slice(0, 2000)}</pre>}
      <div className="section-title" style={{ marginTop: 14 }}>Computer Use</div>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap", alignItems: "center" }}>
        <input value={cmd} onChange={(e) => setCmd(e.target.value)} placeholder="Command: e.g. dir / echo hello" style={{ flex: 1, minWidth: 200, ...inputStyle }} />
        <label className="muted"><input type="checkbox" checked={approved} onChange={(e) => setApproved(e.target.checked)} /> Approve (risky commands)</label>
        <button className="btn grad" onClick={async () => setCmdOut(await computerShell(cmd, approved))}>Chalao</button>
      </div>
      {cmdOut && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12 }}>{cmdOut.slice(0, 3000)}</pre>}
      <div style={{ display: "flex", gap: 8, marginTop: 8, flexWrap: "wrap" }}>
        <input value={filePath} onChange={(e) => setFilePath(e.target.value)} style={{ flex: 1, minWidth: 160, ...inputStyle }} />
        <button className="btn" onClick={async () => setFileOut(await computerFiles("list", "."))}>Workspace list</button>
        <button className="btn" onClick={async () => setFileOut(await computerFiles("read", filePath))}>Read</button>
        <button className="btn" onClick={async () => setFileOut(await computerFiles("write", filePath, fileContent))}>Write</button>
      </div>
      <textarea value={fileContent} onChange={(e) => setFileContent(e.target.value)} placeholder="File content (Write ke liye)" style={{ width: "100%", marginTop: 6, minHeight: 60, ...inputStyle }} />
      {fileOut && <pre className="card" style={{ marginTop: 8, whiteSpace: "pre-wrap", fontSize: 12 }}>{fileOut.slice(0, 3000)}</pre>}
      <div className="section-title" style={{ marginTop: 14 }}>Encrypted Backup</div>
      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
        <input type="password" value={password} onChange={(e) => setPassword(e.target.value)} placeholder="Backup password" style={inputStyle} />
        <button className="btn grad" onClick={async () => {
          const data = await exportBackup(password);
          if (!data) { setBackupMsg("Backup nahi bana — desktop app mein chalega."); return; }
          const blob = new Blob([data], { type: "text/plain" });
          const url = URL.createObjectURL(blob);
          const a = document.createElement("a"); a.href = url; a.download = "amdex-backup.amdex"; a.click();
          URL.revokeObjectURL(url);
          setBackupMsg("Encrypted backup download ho gaya.");
        }}>Backup banao</button>
        <label className="btn" style={{ cursor: "pointer" }}>
          Backup restore
          <input type="file" accept=".amdex,.txt" style={{ display: "none" }} onChange={async (e) => {
            const f = e.target.files?.[0]; if (!f) return;
            const n = await importBackup(await f.text(), password);
            setBackupMsg(n > 0 ? `Restore ho gaya: ${n} items.` : "Restore nahi hua — password check karo.");
          }} />
        </label>
      </div>
      {backupMsg && <div className="muted" style={{ marginTop: 6 }}>{backupMsg}</div>}
    </div>
  );
}

/* ---------- Accounts Home (Diehao-style: contacts rail + embedded login screens) ---------- */
export function AccountsHome() {
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [health, setHealth] = useState<Record<string, string>>({});
  const [selected, setSelected] = useState<string>("group");
  const [menu, setMenu] = useState(false);
  const [query, setQuery] = useState("");
  const [customName, setCustomName] = useState("");
  const [customUrl, setCustomUrl] = useState("");
  const [showCustom, setShowCustom] = useState(false);
  const [status, setStatus] = useState("");
  const paneRef = useRef<HTMLDivElement>(null);

  async function refresh() {
    try {
      const list = await listAccounts();
      setAccounts(list);
      const h = await accountHealth();
      setHealth(Object.fromEntries(h.map((x) => [x.id, x.windowOpen ? "open" : x.profileSaved ? "saved" : "new"])));
    } catch (e) {
      setStatus(`Accounts load nahi hue: ${String(e)}`);
    }
  }
  useEffect(() => { refresh(); return () => { hideEmbeds(); }; }, []);

  function rect(): PaneRect | null {
    const el = paneRef.current;
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { x: r.left, y: r.top, w: r.width, h: r.height };
  }
  async function show(id: string) {
    setSelected(id);
    if (id === "group") { await hideEmbeds(); return; }
    const r = rect();
    if (!r) { setStatus("Pane nahi mila — dobara click karo."); return; }
    setStatus("Login screen khul rahi hai…");
    try {
      await embedAccount(id, r);
      setStatus("Screen khul gayi — yahin login karo.");
    } catch (e) {
      setStatus(`Side screen nahi khuli (${String(e)}). Alag window khol raha hoon…`);
      try { await openAccount(id); setStatus("Alag window khul gayi — wahan login karo."); }
      catch (e2) { setStatus(`Window bhi nahi khuli: ${String(e2)}. “Browser mein kholo” dabao.`); }
    }
  }
  useEffect(() => {
    const el = paneRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => { const r = rect(); if (r && selected !== "group") setPaneRect(r); });
    ro.observe(el);
    const onWin = () => { const r = rect(); if (r && selected !== "group") setPaneRect(r); };
    window.addEventListener("resize", onWin);
    return () => { ro.disconnect(); window.removeEventListener("resize", onWin); };
  }, [selected]);

  async function addPreset(p: { service: string; url: string }) {
    try {
      setStatus(`${p.service} account add ho raha hai…`);
      const id = await addAccount(p.service, p.service, p.url);
      setMenu(false);
      await refresh();
      setStatus(`${p.service} add ho gaya — login screen khul rahi hai…`);
      setTimeout(() => show(id), 80);
    } catch (e) {
      setStatus(`Account add nahi hua: ${String(e)}`);
    }
  }
  async function addCustom() {
    if (!customUrl.trim()) { setStatus("Pehle site ka URL likho."); return; }
    try {
      const url = customUrl.trim().startsWith("http") ? customUrl.trim() : `https://${customUrl.trim()}`;
      const id = await addAccount(customName.trim() || "Custom site", "Custom site", url);
      setCustomName(""); setCustomUrl(""); setShowCustom(false); setMenu(false);
      await refresh();
      setTimeout(() => show(id), 80);
    } catch (e) {
      setStatus(`Custom site add nahi hui: ${String(e)}`);
    }
  }

  const sel = accounts.find((a) => a.id === selected);
  const filtered = accounts.filter((a) => (a.name + a.service).toLowerCase().includes(query.toLowerCase()));
  const dot = (s?: string) => (s === "open" ? "#22C55E" : s === "saved" ? "#F59E0B" : "#94A3B8");

  return (
    <div className="canvas" style={{ padding: 0, overflow: "hidden" }}>
      <div style={{ display: "flex", minHeight: 560 }}>
        {/* Contacts rail */}
        <div style={{ width: 272, borderRight: "1px solid var(--border)", padding: 12, display: "flex", flexDirection: "column", gap: 8 }}>
          <div style={{ display: "flex", gap: 8 }}>
            <input value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Search chats or agents…"
              style={{ flex: 1, border: "1px solid var(--border)", borderRadius: 10, padding: "8px 10px", background: "var(--card)", color: "var(--text)" }} />
            <button className="btn grad" onClick={() => setMenu((m) => !m)} title="Add">+</button>
          </div>
          {menu && (
            <div className="card" style={{ padding: 10 }}>
              <button className="btn grad" style={{ width: "100%", marginBottom: 8 }} onClick={() => { setMenu(false); show("group"); }}>Start a multi-AI chat</button>
              {SERVICE_PRESETS.filter((p) => p.service !== "Custom site").map((p) => (
                <button key={p.service} className="btn" style={{ width: "100%", marginBottom: 6, textAlign: "left" }} onClick={() => addPreset(p)}>Add {p.service} account</button>
              ))}
              <button className="btn" style={{ width: "100%", textAlign: "left" }} onClick={() => setShowCustom((s) => !s)}>+ Add a custom AI site</button>
              {showCustom && (
                <div style={{ marginTop: 8, display: "flex", flexDirection: "column", gap: 6 }}>
                  <input value={customName} onChange={(e) => setCustomName(e.target.value)} placeholder="Site name (e.g. ChatGPT)" style={{ border: "1px solid var(--border)", borderRadius: 8, padding: "7px 9px", background: "var(--card)", color: "var(--text)" }} />
                  <input value={customUrl} onChange={(e) => setCustomUrl(e.target.value)} placeholder="Entry URL (e.g. https://chatgpt.com/)" style={{ border: "1px solid var(--border)", borderRadius: 8, padding: "7px 9px", background: "var(--card)", color: "var(--text)" }} />
                  <button className="btn grad" onClick={addCustom}>Add custom site</button>
                </div>
              )}
              <div className="muted" style={{ marginTop: 8, fontSize: 12 }}>API keys: neeche Providers section mein lagao.</div>
            </div>
          )}
          <button onClick={() => show("group")} style={{ textAlign: "left", border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: selected === "group" ? "linear-gradient(135deg,var(--ind),var(--vio))" : "var(--card)", color: selected === "group" ? "#fff" : "var(--text)", cursor: "pointer" }}>
            <b>Group Chat</b> <span style={{ fontSize: 12, opacity: .85 }}>· sab AI aik saath</span>
          </button>
          <div style={{ overflowY: "auto", display: "flex", flexDirection: "column", gap: 6 }}>
            {filtered.map((a) => (
              <button key={a.id} onClick={() => show(a.id)} style={{ display: "flex", gap: 10, alignItems: "center", textAlign: "left", border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: selected === a.id ? "linear-gradient(135deg,var(--ind),var(--vio))" : "var(--card)", color: selected === a.id ? "#fff" : "var(--text)", cursor: "pointer" }}>
                <span style={{ position: "relative", width: 36, height: 36, borderRadius: "50%", background: "linear-gradient(135deg,#818CF8,#EC4899)", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", fontWeight: 800, flexShrink: 0 }}>
                  {a.service.slice(0, 1)}
                  <span style={{ position: "absolute", right: -1, bottom: -1, width: 10, height: 10, borderRadius: "50%", background: dot(health[a.id]), border: "2px solid var(--card)" }} />
                </span>
                <span style={{ minWidth: 0 }}>
                  <span style={{ display: "block", fontWeight: 700, fontSize: 13.5, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{a.name}</span>
                  <span style={{ display: "block", fontSize: 11.5, opacity: .8 }}>{a.service} · Web{a.group ? ` · ${a.group}` : ""}</span>
                </span>
              </button>
            ))}
            {filtered.length === 0 && <div className="muted" style={{ fontSize: 12.5 }}>Koi account nahi. Upar + dabao aur pehla account add karo — login screen yahin side par khulegi.</div>}
          </div>
        </div>
        {/* Embedded pane */}
        <div style={{ flex: 1, display: "flex", flexDirection: "column", minWidth: 0 }}>
          <div className="row" style={{ padding: "10px 14px", borderBottom: "1px solid var(--border)" }}>
            <span className="name">{selected === "group" ? "Group Chat — sab AI" : sel ? `${sel.name} · ${sel.service}` : "Account chuno"}</span>
            <span className="spacer" />
            {sel && <>
              <button className="btn" onClick={() => openAccount(sel.id)}>Alag window</button>
              <button className="btn" onClick={() => openExternal(sel.id)}>Browser mein kholo</button>
              <button className="btn" onClick={async () => { await closeEmbed(sel.id); await deleteAccount(sel.id); setSelected("group"); refresh(); }}>Remove</button>
            </>}
          </div>
          {status && <div style={{ padding: "8px 14px", fontSize: 12.5, borderBottom: "1px solid var(--border)", background: "rgba(99,102,241,.08)" }}>{status}</div>}
          <div ref={paneRef} style={{ flex: 1, position: "relative", minHeight: 480, background: "var(--card)" }}>
            {selected === "group" ? (
              <div style={{ padding: 14 }}><GroupChatPanel /></div>
            ) : (
              <div className="muted" style={{ padding: 18, fontSize: 13.5 }}>
                {sel ? "Login screen yahan khul rahi hai… agar safed rahe to upar “Browser mein kholo” dabao, phir wapas yahan aa kar dobara account par click karo." : "Left side se account chuno — us ki login screen yahin khulegi, alag window nahi."}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
