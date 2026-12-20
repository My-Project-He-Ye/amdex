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

    pub fn month_budget_usd(&self) -> f64 {
        let Ok(conn) = self.conn.lock() else { return 20.0 };
        conn.query_row("SELECT value FROM settings WHERE key='month_budget_usd'", [], |r| r.get::<_, String>(0))
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20.0)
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
