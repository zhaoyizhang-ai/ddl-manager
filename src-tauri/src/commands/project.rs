use serde::{Deserialize, Serialize};
use rusqlite::{Connection, params};
use tauri::State;
use crate::db::Database;

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn normalize_project_name(raw_name: &str) -> String {
    let mut name = raw_name
        .replace('\u{00A0}', " ")
        .replace('　', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    let masks = [
        r"^[\*wW]+\s*[:：]\s*",
        r"^[\*]+\s*[:：]\s*",
        r"^[\dA-Za-z][\dA-Za-z\-\*_·•\s]*[:：]\s*",
        r"^\[[^\]]*(?:学年|学期|春|夏|秋|冬|Spring|Summer|Autumn|Fall|Winter)[^\]]*\]\s*",
        r"^【[^】]*(?:学年|学期|春|夏|秋|冬|Spring|Summer|Autumn|Fall|Winter)[^】]*】\s*",
    ];
    for pattern in masks {
        if let Ok(re) = regex::Regex::new(pattern) {
            name = re.replace(&name, "").to_string();
        }
    }

    let suffixes = [
        r"\s*[\(（][^)]*(?:学年|学期)[^)]*[\)）]\s*$",
        r"\s*[\(（]\s*学年第学期\s*[\)）]\s*$",
    ];
    for pattern in suffixes {
        if let Ok(re) = regex::Regex::new(pattern) {
            name = re.replace(&name, "").to_string();
        }
    }

    name.trim_matches(|c: char| c.is_whitespace() || matches!(c, ':' | '：' | '-' | '—' | '–' | '·' | '•'))
        .trim()
        .to_string()
}

pub fn migrate_project_names(conn: &mut Connection) -> Result<i64, String> {
    let projects: Vec<(i64, String)> = {
        let mut stmt = conn
            .prepare("SELECT id, name FROM projects ORDER BY id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(|e| e.to_string())?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(|e| e.to_string())?);
        }
        items
    };

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut canonical_ids = std::collections::HashMap::<String, i64>::new();
    let mut changed = 0_i64;

    for (project_id, raw_name) in projects {
        let normalized = normalize_project_name(&raw_name);
        let cleaned = if normalized.is_empty() {
            raw_name.trim().to_string()
        } else {
            normalized
        };

        if cleaned.is_empty() {
            continue;
        }

        if let Some(&target_id) = canonical_ids.get(&cleaned) {
            if target_id != project_id {
                tx.execute(
                    "UPDATE ddl_items SET project_id = ?1, updated_at = CURRENT_TIMESTAMP WHERE project_id = ?2",
                    params![target_id, project_id],
                ).map_err(|e| e.to_string())?;
                tx.execute("DELETE FROM projects WHERE id = ?1", params![project_id])
                    .map_err(|e| e.to_string())?;
                changed += 1;
            }
            continue;
        }

        if cleaned != raw_name.trim() {
            tx.execute(
                "UPDATE projects SET name = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
                params![cleaned, project_id],
            ).map_err(|e| e.to_string())?;
            changed += 1;
        }

        canonical_ids.insert(cleaned, project_id);
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(changed)
}

#[tauri::command]
pub fn get_projects(db: State<'_, Database>) -> Result<Vec<Project>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT id, name, color, created_at, updated_at FROM projects ORDER BY name ASC")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

#[tauri::command]
pub fn create_project(
    db: State<'_, Database>,
    name: String,
    color: Option<String>,
) -> Result<Project, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let c = color.unwrap_or_else(|| "#3B82F6".to_string());

    conn.execute(
        "INSERT INTO projects (name, color) VALUES (?1, ?2)",
        rusqlite::params![name, c],
    ).map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    let item = conn
        .query_row(
            "SELECT id, name, color, created_at, updated_at FROM projects WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    color: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(item)
}

#[tauri::command]
pub fn update_project(
    db: State<'_, Database>,
    id: i64,
    name: Option<String>,
    color: Option<String>,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    if let Some(n) = name {
        conn.execute("UPDATE projects SET name = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![n, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(c) = color {
        conn.execute("UPDATE projects SET color = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![c, id])
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub fn delete_project(db: State<'_, Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM projects WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn cleanup_empty_projects(db: State<'_, Database>) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    cleanup_empty_projects_with_conn(&conn)
}

pub fn cleanup_empty_projects_with_conn(conn: &Connection) -> Result<i64, String> {
    let deleted = conn.execute(
        "DELETE FROM projects
         WHERE NOT EXISTS (
            SELECT 1 FROM ddl_items WHERE ddl_items.project_id = projects.id
         )",
        [],
    ).map_err(|e| e.to_string())?;
    Ok(deleted as i64)
}
