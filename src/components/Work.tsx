import { useEffect, useState } from "react";
import {
  askKnowledge, createSkill, exportRun, hookMatrix, injectSchema, listSchedules, listSkills,
  addAccount, deleteAccount, groupChat, intentMirror, listAccounts, listTemplates, marginCalc, mirrorApply, mirrorList, mirrorPropose, nightBriefing, openAccount, prospectAutopsy, runSkill, runTask, scheduleTask, shipGate, threadDna, verifyPlacement,
  type Account, type GroupAnswer, type MarginResult, type MirrorChange, type ProofResult, type RunResult, type Schedule, type ShipCheck, type Skill, type Template, type BriefingRun,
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
  const [name, setName] = useState("");
  const [preset, setPreset] = useState(0);
  const [customUrl, setCustomUrl] = useState("");
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "9px 11px", background: "var(--card)", color: "var(--text)" } as const;
  async function refresh() { setAccounts(await listAccounts()); }
  useEffect(() => { refresh(); }, []);
  async function add() {
    const p = SERVICE_PRESETS[preset];
    const url = p.service === "Custom site" ? customUrl.trim() : p.url;
    if (!url) return;
    await addAccount(name.trim() || p.service, p.service, url);
    setName(""); setCustomUrl("");
    refresh();
  }
  return (
    <div className="canvas">
      <div className="section-title">Mere Accounts — sab aik jagah login</div>
      <div className="muted">Har account ki apni alag jagah (isolated profile) hai. Claude, ChatGPT, Gemini — sab aik saath login rahenge. Logout karke switch karne ki zaroorat nahi. Ek hi service ke kai accounts bhi add kar sakte hain.</div>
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
      <div className="grid" style={{ marginTop: 12 }}>
        {accounts.map((a) => (
          <div key={a.id} className="card tilt">
            <div className="row"><span className="name">{a.name}</span><span className="tag">{a.service.toUpperCase()}</span></div>
            <div className="muted" style={{ marginTop: 4 }}>{a.url}</div>
            <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
              <button className="btn grad" onClick={() => openAccount(a.id)}>Open — login / chat</button>
              <button className="btn" onClick={async () => { await deleteAccount(a.id); refresh(); }}>Remove</button>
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
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<{ answers: GroupAnswer[]; synthesis: string } | null>(null);
  const inputStyle = { border: "1px solid var(--border)", borderRadius: 12, padding: "10px 12px", background: "var(--card)", color: "var(--text)" } as const;
  async function send() {
    if (!message.trim() || busy) return;
    setBusy(true);
    setResult(await groupChat(message.trim(), []));
    setBusy(false);
  }
  return (
    <div className="canvas">
      <div className="section-title">Group Chat — sab AI aik saath</div>
      <div className="muted">Ek sawal bhejo, tamam connected AI aik saath jawab denge — side by side. Phir Commander sab ka best mila kar ek final jawab dega.</div>
      <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
        <input value={message} onChange={(e) => setMessage(e.target.value)} onKeyDown={(e) => e.key === "Enter" && send()} placeholder="Group ko sawal bhejo…" style={{ flex: 1, ...inputStyle }} />
        <button className="btn grad" onClick={send} disabled={busy}>{busy ? "Sab jawab de rahe hain…" : "Send to all"}</button>
      </div>
      {result && (
        <>
          <div className="grid" style={{ marginTop: 12 }}>
            {result.answers.map((a, i) => (
              <div key={i} className="card">
                <div className="row"><span className="name">{a.provider}</span><span className="spacer" /><span className="muted">${a.costUsd.toFixed(3)}</span></div>
                <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{a.text}</div>
              </div>
            ))}
          </div>
          <div className="card" style={{ marginTop: 10, borderColor: "var(--vio)" }}>
            <div className="name">Commander — sab ka best mila kar</div>
            <div style={{ marginTop: 6, whiteSpace: "pre-wrap", fontSize: 13.5, lineHeight: 1.55 }}>{result.synthesis}</div>
          </div>
        </>
      )}
    </div>
  );
}
