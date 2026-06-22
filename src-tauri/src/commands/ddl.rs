use serde::{Deserialize, Serialize};
use tauri::State;
use crate::db::Database;

#[derive(Debug, Serialize, Deserialize)]
pub struct DdlItem {
    pub id: i64,
    pub project_id: i64,
    pub title: String,
    pub description: Option<String>,
    pub ddl_time: String,
    pub priority: i32,
    pub status: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[tauri::command]
pub fn get_ddl_list(
    db: State<'_, Database>,
    project_id: Option<i64>,
    status: Option<i32>,
) -> Result<Vec<DdlItem>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let mut sql = String::from(
        "SELECT id, project_id, title, description, ddl_time, priority, status, created_at, updated_at FROM ddl_items WHERE 1=1"
    );
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];

    if let Some(pid) = project_id {
        sql.push_str(" AND project_id = ?");
        params.push(Box::new(pid));
    }
    if let Some(s) = status {
        sql.push_str(" AND status = ?");
        params.push(Box::new(s));
    }
    sql.push_str(" ORDER BY ddl_time ASC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |row| {
            Ok(DdlItem {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                description: row.get(3)?,
                ddl_time: row.get(4)?,
                priority: row.get(5)?,
                status: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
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
pub fn create_ddl(
    db: State<'_, Database>,
    project_id: i64,
    title: String,
    description: Option<String>,
    ddl_time: String,
    priority: i32,
) -> Result<DdlItem, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO ddl_items (project_id, title, description, ddl_time, priority) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![project_id, title, description, ddl_time, priority],
    ).map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    let item = conn
        .query_row(
            "SELECT id, project_id, title, description, ddl_time, priority, status, created_at, updated_at FROM ddl_items WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                Ok(DdlItem {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    description: row.get(3)?,
                    ddl_time: row.get(4)?,
                    priority: row.get(5)?,
                    status: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(item)
}

#[tauri::command]
pub fn update_ddl(
    db: State<'_, Database>,
    id: i64,
    title: Option<String>,
    description: Option<String>,
    ddl_time: Option<String>,
    priority: Option<i32>,
    status: Option<i32>,
) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    if let Some(t) = title {
        conn.execute("UPDATE ddl_items SET title = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![t, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(d) = description {
        conn.execute("UPDATE ddl_items SET description = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![d, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(dt) = ddl_time {
        conn.execute("UPDATE ddl_items SET ddl_time = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![dt, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(p) = priority {
        conn.execute("UPDATE ddl_items SET priority = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![p, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(s) = status {
        conn.execute("UPDATE ddl_items SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2", rusqlite::params![s, id])
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub fn delete_ddl(db: State<'_, Database>, id: i64) -> Result<(), String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM ddl_items WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}
