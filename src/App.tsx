import { useEffect, useState } from "react";
import { getDashboard, getSetting, listNotes, saveNote, saveProviderKey, setSetting } from "./lib/api";
import { AccountsHome, DiehaoPanel, GroupChatPanel } from "./components/Work";
import type { DashboardState, Note } from "./lib/types";

const NAV = ["Accounts", "Group Chat", "Notebook", "Providers", "Tools & Backup", "Settings"];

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

function Notebook() {
  const [notes, setNotes] = useState<Note[]>([]);
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  async function refresh() { setNotes(await listNotes()); }
  useEffect(() => { refresh(); }, []);
  return (
    <>
      <div className="canvas">
        <div className="section-title">Naya note</div>
        <input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="Note ka title"
          style={{ width: "100%", border: "1px solid var(--border)", borderRadius: 10, padding: "9px 11px", background: "var(--card)", color: "var(--text)", marginBottom: 8 }} />
        <textarea value={body} onChange={(e) => setBody(e.target.value)} placeholder="Note likho…" rows={4}
          style={{ width: "100%", border: "1px solid var(--border)", borderRadius: 10, padding: "9px 11px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" style={{ marginTop: 8 }} onClick={async () => { if (!title.trim() && !body.trim()) return; await saveNote(title.trim() || "Untitled", body); setTitle(""); setBody(""); refresh(); }}>Note save karo</button>
      </div>
      {notes.length === 0 && <div className="muted">Abhi koi note nahi.</div>}
      {notes.map((n) => (
        <div key={n.id} className="card" style={{ marginBottom: 10 }}>
          <div className="row"><span className="name">{n.title}</span>{n.pinned && <span className="tag">PINNED</span>}<span className="spacer" /><span className="muted">{n.updatedAt}</span></div>
          <div className="muted" style={{ marginTop: 6, whiteSpace: "pre-wrap" }}>{n.body}</div>
        </div>
      ))}
    </>
  );
}

function SettingsView({ dark, setDark }: { dark: boolean; setDark: (d: boolean) => void }) {
  const [tray, setTray] = useState(false);
  const [budget, setBudget] = useState("20");
  const [msg, setMsg] = useState("");
  useEffect(() => {
    getSetting("tray_minimize").then((v) => setTray(v === "1"));
    getSetting("month_budget_usd").then((v) => { if (v) setBudget(v); });
  }, []);
  return (
    <div className="canvas">
      <div className="section-title">Settings</div>
      <div className="row" style={{ marginTop: 10 }}>
        <span style={{ fontSize: 13.5 }}>Theme</span><span className="spacer" />
        <button className="btn" onClick={() => setDark(!dark)}>{dark ? "Light karo" : "Dark karo"}</button>
      </div>
      <div className="row" style={{ marginTop: 14 }}>
        <span style={{ fontSize: 13.5 }}>Window band karne par system tray mein chhupao</span><span className="spacer" />
        <input type="checkbox" checked={tray} onChange={async (e) => { setTray(e.target.checked); await setSetting("tray_minimize", e.target.checked ? "1" : "0"); }} />
      </div>
      <div className="row" style={{ marginTop: 14 }}>
        <span style={{ fontSize: 13.5 }}>Monthly budget (USD) — is se zyada kharcha ruk jayega</span><span className="spacer" />
        <input value={budget} onChange={(e) => setBudget(e.target.value)} style={{ width: 90, border: "1px solid var(--border)", borderRadius: 8, padding: "7px 9px", background: "var(--card)", color: "var(--text)" }} />
        <button className="btn grad" onClick={async () => { await setSetting("month_budget_usd", budget); setMsg("Save ho gaya ✓"); }}>Save</button>
      </div>
      {msg && <div className="muted" style={{ marginTop: 8 }}>{msg}</div>}
      <div className="muted" style={{ marginTop: 14, fontSize: 12.5 }}>AMDEX — sab AI accounts aik jagah. Har account ki login screen app ke andar khulti hai, har account ki apni alag jagah (isolated profile) hai.</div>
    </div>
  );
}

export default function App() {
  const [view, setView] = useState("Accounts");
  const [dark, setDark] = useState(false);
  const [data, setData] = useState<DashboardState | null>(null);

  const reload = () => { getDashboard().then(setData); };
  useEffect(() => { reload(); }, []);
  useEffect(() => { document.documentElement.dataset.theme = dark ? "dark" : "light"; }, [dark]);

  return (
    <div className="shell">
      <aside className="side">
        <div className="brand"><span className="logo">A</span> AMDEX</div>
        {NAV.map((n) => (
          <button key={n} className={`nav ${view === n ? "active" : ""}`} onClick={() => setView(n)}>{n}</button>
        ))}
        <div className="side-foot">
          <button className="btn" onClick={() => setDark(!dark)}>{dark ? "Light" : "Dark"}</button>
        </div>
      </aside>

      <main className="main">
        {view === "Accounts" && (
          <>
            <h1>Accounts</h1>
            <div className="sub">Claude, ChatGPT, Gemini — sab aik jagah login. Account par click karo, login screen yahin side par khulegi.</div>
            <AccountsHome />
          </>
        )}
        {view === "Group Chat" && (
          <>
            <h1>Group Chat</h1>
            <div className="sub">Sab AI ko aik saath sawal bhejo. API key Providers mein lagao, phir yahan jawab aayenge.</div>
            <GroupChatPanel />
          </>
        )}
        {view === "Notebook" && (
          <>
            <h1>Notebook</h1>
            <div className="sub">Apne notes yahan rakho — Group Chat mein Context Pack bana kar sab AI ko de sakte ho.</div>
            <Notebook />
          </>
        )}
        {view === "Providers" && (
          <>
            <h1>Providers</h1>
            <div className="sub">Official APIs only. Keys Windows credential store mein save hoti hain — plain text mein kabhi nahi.</div>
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
            <div className="card">
              <div className="row"><span className="name">Is mahine ka kharcha</span><span className="spacer" /><span className="muted">${data?.usage.monthCostUsd.toFixed(2) ?? "0.00"} / ${data?.usage.monthBudgetUsd ?? 20}</span></div>
            </div>
          </>
        )}
        {view === "Tools & Backup" && (
          <>
            <h1>Tools & Backup</h1>
            <div className="sub">MCP servers, Computer Use (approval ke saath), aur password-protected backup.</div>
            <DiehaoPanel />
          </>
        )}
        {view === "Settings" && (
          <>
            <h1>Settings</h1>
            <SettingsView dark={dark} setDark={setDark} />
          </>
        )}
      </main>
    </div>
  );
}
