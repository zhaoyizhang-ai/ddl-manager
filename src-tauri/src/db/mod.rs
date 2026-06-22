use rusqlite::{Connection, Result};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(app_data_dir: &PathBuf) -> Result<Self> {
        fs::create_dir_all(app_data_dir).expect("无法创建数据目录");

        let db_path = app_data_dir.join("ddl_manager.db");
        let conn = Connection::open(&db_path)?;

        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;

        let init_sql = include_str!("migrations/001_init.sql");
        conn.execute_batch(init_sql)?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}
