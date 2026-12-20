//! SQLite persistence with a versioned migration framework.
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

pub struct Store {
    conn: Mutex<Connection>,
}

const MIGRATIONS: &[&str] = &[
    // v1
    r#"
    CREATE TABLE IF NOT EXISTS providers(
      id TEXT PRIMARY KEY, kind TEXT NOT NULL, name TEXT NOT NULL,
      base_url TEXT NOT NULL, model TEXT NOT NULL, has_key INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE IF NOT EXISTS agents(
      id TEXT PRIMARY KEY, name TEXT NOT NULL, role TEXT NOT NULL, instructions TEXT NOT NULL,
      provider_id TEXT NOT NULL, model TEXT NOT NULL, hue INTEGER NOT NULL DEFAULT 252);
    CREATE TABLE IF NOT EXISTS messages(
      id TEXT PRIMARY KEY, agent_id TEXT NOT NULL, role TEXT NOT NULL, content TEXT NOT NULL,
      cost_usd REAL NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS notes(
      id TEXT PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL, tags TEXT NOT NULL DEFAULT '[]',
      pinned INTEGER NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS usage(
      id TEXT PRIMARY KEY, provider_id TEXT NOT NULL, model TEXT NOT NULL,
      prompt_tokens INTEGER NOT NULL, completion_tokens INTEGER NOT NULL,
      cost_usd REAL NOT NULL, created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS audit(
      id TEXT PRIMARY KEY, action TEXT NOT NULL, detail TEXT NOT NULL, created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
    "#,
    // v2 — work engine: runs, steps, skills, reality-mirror changes
    r#"
    CREATE TABLE IF NOT EXISTS runs(
      id TEXT PRIMARY KEY, goal TEXT NOT NULL, mode TEXT NOT NULL, status TEXT NOT NULL,
      result TEXT NOT NULL DEFAULT '', cost_usd REAL NOT NULL DEFAULT 0,
      parent_run_id TEXT, fork_step INTEGER, created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS run_steps(
      id TEXT PRIMARY KEY, run_id TEXT NOT NULL, idx INTEGER NOT NULL, agent TEXT NOT NULL,
      title TEXT NOT NULL, output TEXT NOT NULL, cost_usd REAL NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS skills(
      id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL, prompt_chain TEXT NOT NULL,
      created_at INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS mirror_changes(
      id TEXT PRIMARY KEY, path TEXT NOT NULL, content TEXT NOT NULL, risk TEXT NOT NULL,
      applied INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
    "#,
    // v3 — Night Shift scheduled tasks
    r#"
    CREATE TABLE IF NOT EXISTS scheduled_tasks(
      id TEXT PRIMARY KEY, goal TEXT NOT NULL, mode TEXT NOT NULL, run_at TEXT NOT NULL,
      budget_usd REAL NOT NULL DEFAULT 1.0, last_run_day TEXT NOT NULL DEFAULT '', created_at INTEGER NOT NULL);
    "#,
    // v4 — Link Warranty snapshots
    r#"
    CREATE TABLE IF NOT EXISTS link_snapshots(
      id TEXT PRIMARY KEY, page_url TEXT NOT NULL, target_url TEXT NOT NULL, status INTEGER NOT NULL,
      link_found INTEGER NOT NULL, dofollow INTEGER NOT NULL, rels TEXT NOT NULL, html_hash TEXT NOT NULL,
      created_at INTEGER NOT NULL);
    "#,
    // v5 — AMDEX core: multi-account sessions (Diehao foundation)
    r#"
    CREATE TABLE IF NOT EXISTS accounts(
      id TEXT PRIMARY KEY, name TEXT NOT NULL, service TEXT NOT NULL, url TEXT NOT NULL,
      created_at INTEGER NOT NULL);
    "#,
    // v6 — account groups
    r#"
    CREATE TABLE IF NOT EXISTS account_groups(
      account_id TEXT PRIMARY KEY, group_name TEXT NOT NULL);
    "#,
    // v7 — FlowForge pipelines
    r#"
    CREATE TABLE IF NOT EXISTS flows(
      id TEXT PRIMARY KEY, name TEXT NOT NULL, steps_json TEXT NOT NULL, created_at INTEGER NOT NULL);
    "#,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub updated_at: String,
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl Store {
    pub fn open(path: &std::path::Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let store = Self { conn: Mutex::new(conn) };
        store.migrate()?;
        store.seed()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        for (i, sql) in MIGRATIONS.iter().enumerate() {
            if (i as i64) >= version {
                conn.execute_batch(sql).map_err(|e| e.to_string())?;
                conn.execute_batch(&format!("PRAGMA user_version = {}", i + 1))
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    fn seed(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM providers", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        if count > 0 {
            return Ok(());
        }
        let providers = [
            ("p-openai", "openai", "OpenAI", "https://api.openai.com/v1", "gpt-5"),
            ("p-gemini", "gemini", "Gemini", "https://generativelanguage.googleapis.com/v1beta", "gemini-2.5-pro"),
            ("p-anthropic", "anthropic", "Claude", "https://api.anthropic.com/v1", "claude-sonnet-4-5"),
            ("p-openrouter", "openrouter", "OpenRouter", "https://openrouter.ai/api/v1", "auto"),
            ("p-ollama", "ollama", "Ollama Local", "http://127.0.0.1:11434", "llama3.1"),
        ];
        for (id, kind, name, url, model) in providers {
            conn.execute(
                "INSERT INTO providers(id,kind,name,base_url,model,has_key) VALUES(?1,?2,?3,?4,?5,0)",
                params![id, kind, name, url, model],
            )
            .map_err(|e| e.to_string())?;
        }
        let agents = [
            ("a-commander", "Commander", "Task delegation & synthesis", "Break the user's goal into subtasks, dispatch them to specialist agents, and synthesize a final answer. Ask for approval before any sensitive action.", "p-openai", "gpt-5", 252),
            ("a-researcher", "Researcher", "Web research & sources", "Gather verified information with citations. Prefer primary sources.", "p-gemini", "gemini-2.5-pro", 330),
            ("a-writer", "Writer", "Drafting & polish", "Write clear, premium copy matched to the requested tone.", "p-anthropic", "claude-sonnet-4-5", 282),
            ("a-reviewer", "Reviewer", "Quality & fact check", "Verify claims, flag risks and inconsistencies, suggest fixes.", "p-openai", "gpt-5-mini", 200),
        ];
        for (id, name, role, ins, pid, model, hue) in agents {
            conn.execute(
                "INSERT INTO agents(id,name,role,instructions,provider_id,model,hue) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![id, name, role, ins, pid, model, hue],
            )
            .map_err(|e| e.to_string())?;
        }
        conn.execute("INSERT INTO settings(key,value) VALUES('month_budget_usd','20')", []).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn audit(&self, action: &str, detail: &str) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute(
                "INSERT INTO audit(id,action,detail,created_at) VALUES(?1,?2,?3,?4)",
                params![uuid::Uuid::new_v4().to_string(), action, detail, now_secs()],
            );
        }
    }

    pub fn record_usage(&self, provider_id: &str, model: &str, prompt: u64, completion: u64, cost: f64) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute(
                "INSERT INTO usage(id,provider_id,model,prompt_tokens,completion_tokens,cost_usd,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![uuid::Uuid::new_v4().to_string(), provider_id, model, prompt as i64, completion as i64, cost, now_secs()],
            );
        }
    }

    pub fn month_cost_usd(&self) -> f64 {
        let Ok(conn) = self.conn.lock() else { return 0.0 };
        let since = now_secs() - 30 * 24 * 3600;
        conn.query_row("SELECT COALESCE(SUM(cost_usd),0) FROM usage WHERE created_at >= ?1", params![since], |r| r.get(0))
            .unwrap_or(0.0)
    }

    pub fn get_setting(&self, key: &str) -> Option<String> {
        let conn = self.conn.lock().ok()?;
        conn.query_row("SELECT value FROM settings WHERE key=?1", params![key], |r| r.get::<_, String>(0)).ok()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2", params![key, value]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn month_budget_usd(&self) -> f64 {
        let Ok(conn) = self.conn.lock() else { return 20.0 };
        conn.query_row("SELECT value FROM settings WHERE key='month_budget_usd'", [], |r| r.get::<_, String>(0))
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20.0)
    }

    pub fn create_run(&self, goal: &str, mode: &str, parent: Option<&str>, fork_step: Option<i64>) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO runs(id,goal,mode,status,parent_run_id,fork_step,created_at) VALUES(?1,?2,?3,'running',?4,?5,?6)",
            params![id, goal, mode, parent, fork_step, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn add_step(&self, run_id: &str, idx: i64, agent: &str, title: &str, output: &str, cost: f64) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO run_steps(id,run_id,idx,agent,title,output,cost_usd,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![uuid::Uuid::new_v4().to_string(), run_id, idx, agent, title, output, cost, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        conn.execute("UPDATE runs SET cost_usd = cost_usd + ?2 WHERE id = ?1", params![run_id, cost]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn finish_run(&self, run_id: &str, status: &str, result: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute("UPDATE runs SET status=?2, result=?3 WHERE id=?1", params![run_id, status, result]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn run_cost(&self, run_id: &str) -> f64 {
        let Ok(conn) = self.conn.lock() else { return 0.0 };
        conn.query_row("SELECT cost_usd FROM runs WHERE id=?1", params![run_id], |r| r.get(0)).unwrap_or(0.0)
    }

    pub fn get_run(&self, run_id: &str) -> Result<serde_json::Value, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let (goal, mode, status, result, cost): (String, String, String, String, f64) = conn
            .query_row("SELECT goal,mode,status,result,cost_usd FROM runs WHERE id=?1", params![run_id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT idx,agent,title,output,cost_usd FROM run_steps WHERE run_id=?1 ORDER BY idx")
            .map_err(|e| e.to_string())?;
        let steps = stmt
            .query_map(params![run_id], |r| {
                Ok(serde_json::json!({"idx": r.get::<_, i64>(0)?, "agent": r.get::<_, String>(1)?, "title": r.get::<_, String>(2)?, "output": r.get::<_, String>(3)?, "costUsd": r.get::<_, f64>(4)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut step_list = Vec::new();
        for s in steps {
            step_list.push(s.map_err(|e| e.to_string())?);
        }
        Ok(serde_json::json!({"id": run_id, "goal": goal, "mode": mode, "status": status, "result": result, "costUsd": cost, "steps": step_list}))
    }

    pub fn copy_steps_upto(&self, from_run: &str, to_run: &str, upto_idx: i64) -> Result<i64, String> {
        let steps = self.get_run(from_run)?;
        let mut next = 0i64;
        if let Some(arr) = steps["steps"].as_array() {
            for s in arr {
                let idx = s["idx"].as_i64().unwrap_or(0);
                if idx <= upto_idx {
                    self.add_step(to_run, idx, s["agent"].as_str().unwrap_or(""), s["title"].as_str().unwrap_or(""), s["output"].as_str().unwrap_or(""), 0.0)?;
                    next = idx + 1;
                }
            }
        }
        Ok(next)
    }

    pub fn search_notes(&self, query: &str) -> Result<Vec<Note>, String> {
        let all = self.list_notes()?;
        let q = query.to_lowercase();
        let terms: Vec<&str> = q.split_whitespace().filter(|t| t.len() > 2).collect();
        let mut scored: Vec<(usize, Note)> = all
            .into_iter()
            .map(|n| {
                let hay = format!("{} {}", n.title.to_lowercase(), n.body.to_lowercase());
                let score = terms.iter().filter(|t| hay.contains(**t)).count();
                (score, n)
            })
            .filter(|(s, _)| *s > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        Ok(scored.into_iter().take(5).map(|(_, n)| n).collect())
    }

    pub fn create_skill(&self, name: &str, description: &str, prompt_chain: &str) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO skills(id,name,description,prompt_chain,created_at) VALUES(?1,?2,?3,?4,?5)",
            params![id, name, description, prompt_chain, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_skills(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn.prepare("SELECT id,name,description,prompt_chain FROM skills ORDER BY created_at DESC").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, String>(2)?, "promptChain": r.get::<_, String>(3)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_skill(&self, id: &str) -> Result<serde_json::Value, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.query_row("SELECT id,name,description,prompt_chain FROM skills WHERE id=?1", params![id], |r| {
            Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, String>(2)?, "promptChain": r.get::<_, String>(3)?}))
        })
        .map_err(|e| e.to_string())
    }

    pub fn mirror_add(&self, path: &str, content: &str, risk: &str) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO mirror_changes(id,path,content,risk,applied,created_at) VALUES(?1,?2,?3,?4,0,?5)",
            params![id, path, content, risk, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn mirror_list(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn
            .prepare("SELECT id,path,content,risk,applied FROM mirror_changes ORDER BY created_at DESC LIMIT 50")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "path": r.get::<_, String>(1)?, "content": r.get::<_, String>(2)?, "risk": r.get::<_, String>(3)?, "applied": r.get::<_, i64>(4)? != 0}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn mirror_mark_applied(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute("UPDATE mirror_changes SET applied=1 WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn schedule_task(&self, goal: &str, mode: &str, run_at: &str, budget: f64) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO scheduled_tasks(id,goal,mode,run_at,budget_usd,created_at) VALUES(?1,?2,?3,?4,?5,?6)",
            params![id, goal, mode, run_at, budget, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_schedules(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn.prepare("SELECT id,goal,mode,run_at,budget_usd,last_run_day FROM scheduled_tasks ORDER BY created_at DESC").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "goal": r.get::<_, String>(1)?, "mode": r.get::<_, String>(2)?, "runAt": r.get::<_, String>(3)?, "budgetUsd": r.get::<_, f64>(4)?, "lastRunDay": r.get::<_, String>(5)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn due_schedules(&self, hhmm: &str, today: &str) -> Vec<serde_json::Value> {
        let Ok(all) = self.list_schedules() else { return Vec::new() };
        all.into_iter()
            .filter(|s| s["runAt"].as_str() == Some(hhmm) && s["lastRunDay"].as_str() != Some(today))
            .collect()
    }

    pub fn mark_schedule_run(&self, id: &str, today: &str) {
        if let Ok(conn) = self.conn.lock() {
            let _ = conn.execute("UPDATE scheduled_tasks SET last_run_day=?2 WHERE id=?1", params![id, today]);
        }
    }

    pub fn recent_runs(&self, limit: i64) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn
            .prepare("SELECT id,goal,mode,status,cost_usd,created_at FROM runs ORDER BY created_at DESC LIMIT ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![limit], |r| {
                Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "goal": r.get::<_, String>(1)?, "mode": r.get::<_, String>(2)?, "status": r.get::<_, String>(3)?, "costUsd": r.get::<_, f64>(4)?, "createdAt": r.get::<_, i64>(5)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn save_snapshot(&self, page: &str, target: &str, status: i64, found: bool, dofollow: bool, rels: &str, hash: &str) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO link_snapshots(id,page_url,target_url,status,link_found,dofollow,rels,html_hash,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![id, page, target, status, found as i64, dofollow as i64, rels, hash, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_snapshots(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn
            .prepare("SELECT page_url,target_url,status,link_found,dofollow,rels,created_at FROM link_snapshots ORDER BY created_at DESC LIMIT 50")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({"pageUrl": r.get::<_, String>(0)?, "targetUrl": r.get::<_, String>(1)?, "status": r.get::<_, i64>(2)?, "linkFound": r.get::<_, i64>(3)? != 0, "dofollow": r.get::<_, i64>(4)? != 0, "rels": r.get::<_, String>(5)?, "createdAt": r.get::<_, i64>(6)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn add_account(&self, name: &str, service: &str, url: &str) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO accounts(id,name,service,url,created_at) VALUES(?1,?2,?3,?4,?5)",
            params![id, name, service, url, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_accounts(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn.prepare("SELECT a.id,a.name,a.service,a.url,COALESCE(g.group_name,'') FROM accounts a LEFT JOIN account_groups g ON g.account_id=a.id ORDER BY a.created_at").map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "service": r.get::<_, String>(2)?, "url": r.get::<_, String>(3)?, "group": r.get::<_, String>(4)?}))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }

    pub fn get_account(&self, id: &str) -> Result<serde_json::Value, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.query_row("SELECT id,name,service,url FROM accounts WHERE id=?1", params![id], |r| {
            Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "service": r.get::<_, String>(2)?, "url": r.get::<_, String>(3)?}))
        })
        .map_err(|e| e.to_string())
    }

    pub fn delete_account(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute("DELETE FROM accounts WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_account_group(&self, account_id: &str, group_name: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO account_groups(account_id,group_name) VALUES(?1,?2) ON CONFLICT(account_id) DO UPDATE SET group_name=?2",
            params![account_id, group_name],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn account_group(&self, account_id: &str) -> String {
        let Ok(conn) = self.conn.lock() else { return String::new() };
        conn.query_row("SELECT group_name FROM account_groups WHERE account_id=?1", params![account_id], |r| r.get(0)).unwrap_or_default()
    }

    pub fn provider_month_cost(&self, provider_id: &str) -> f64 {
        let Ok(conn) = self.conn.lock() else { return 0.0 };
        let month_start = now_secs() - 30 * 24 * 3600;
        conn.query_row(
            "SELECT COALESCE(SUM(cost_usd),0) FROM usage WHERE provider_id=?1 AND created_at>=?2",
            params![provider_id, month_start],
            |r| r.get(0),
        )
        .unwrap_or(0.0)
    }

    pub fn create_flow(&self, name: &str, steps_json: &str) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute("INSERT INTO flows(id,name,steps_json,created_at) VALUES(?1,?2,?3,?4)", params![id, name, steps_json, now_secs()]).map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn list_flows(&self) -> Result<Vec<serde_json::Value>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn.prepare("SELECT id,name,steps_json FROM flows ORDER BY created_at").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |r| Ok(serde_json::json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "steps": serde_json::from_str::<serde_json::Value>(&r.get::<_, String>(2)?).unwrap_or(serde_json::json!([]))}))).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for r in rows { out.push(r.map_err(|e| e.to_string())?); }
        Ok(out)
    }

    pub fn usage_board(&self) -> Vec<serde_json::Value> {
        let Ok(conn) = self.conn.lock() else { return Vec::new() };
        let day_start = now_secs() - 24 * 3600;
        let mut stmt = match conn.prepare("SELECT provider_id, COUNT(*), COALESCE(SUM(cost_usd),0) FROM usage WHERE created_at>=?1 GROUP BY provider_id") { Ok(s) => s, Err(_) => return Vec::new() };
        let rows = stmt.query_map(params![day_start], |r| Ok(serde_json::json!({"providerId": r.get::<_, String>(0)?, "callsToday": r.get::<_, i64>(1)?, "costTodayUsd": r.get::<_, f64>(2)?})));
        match rows { Ok(rs) => rs.filter_map(|r| r.ok()).collect(), Err(_) => Vec::new() }
    }

    pub fn save_note(&self, title: &str, body: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        conn.execute(
            "INSERT INTO notes(id,title,body,tags,pinned,updated_at) VALUES(?1,?2,?3,'',0,?4)",
            params![uuid::Uuid::new_v4().to_string(), title, body, now_secs()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn usage_stats(&self) -> serde_json::Value {
        let Ok(conn) = self.conn.lock() else { return serde_json::json!({"todayCostUsd":0.0,"tokensToday":0,"byDay":[0,0,0,0,0,0,0],"tasksDone":0}) };
        let now = now_secs();
        let day_start = now - 24 * 3600;
        let today_cost: f64 = conn.query_row("SELECT COALESCE(SUM(cost_usd),0) FROM usage WHERE created_at>=?1", params![day_start], |r| r.get(0)).unwrap_or(0.0);
        let tokens_today: i64 = conn.query_row("SELECT COALESCE(SUM(prompt_tokens+completion_tokens),0) FROM usage WHERE created_at>=?1", params![day_start], |r| r.get(0)).unwrap_or(0);
        let mut by_day: Vec<f64> = Vec::new();
        for d in (0..7).rev() {
            let from = now - (d + 1) * 24 * 3600;
            let to = now - d * 24 * 3600;
            let c: f64 = conn.query_row("SELECT COALESCE(SUM(cost_usd),0) FROM usage WHERE created_at>=?1 AND created_at<?2", params![from, to], |r| r.get(0)).unwrap_or(0.0);
            by_day.push(c);
        }
        let tasks_done: i64 = conn.query_row("SELECT COUNT(*) FROM runs WHERE status='completed'", [], |r| r.get(0)).unwrap_or(0);
        serde_json::json!({"todayCostUsd": today_cost, "tokensToday": tokens_today, "byDay": by_day, "tasksDone": tasks_done})
    }

    pub fn list_notes(&self) -> Result<Vec<Note>, String> {
        let conn = self.conn.lock().map_err(|_| "store locked")?;
        let mut stmt = conn
            .prepare("SELECT id,title,body,tags,pinned,updated_at FROM notes ORDER BY pinned DESC, updated_at DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Note {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    body: r.get(2)?,
                    tags: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(),
                    pinned: r.get::<_, i64>(4)? != 0,
                    updated_at: r.get::<_, i64>(5)?.to_string(),
                })
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_and_seed_are_idempotent() {
        let dir = std::env::temp_dir().join(format!("amdex-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let store = Store::open(&path).unwrap();
        store.record_usage("p-openai", "gpt-5", 100, 50, 0.01);
        assert!(store.month_cost_usd() > 0.0);
        drop(store);
        let store2 = Store::open(&path).unwrap();
        assert_eq!(store2.month_budget_usd(), 20.0);
        std::fs::remove_dir_all(&dir).ok();
    }
}
