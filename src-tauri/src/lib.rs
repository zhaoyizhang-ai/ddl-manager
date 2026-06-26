mod commands;
mod db;

use db::Database;
use tauri::Manager;
use crate::commands::project::{cleanup_empty_projects_with_conn, migrate_project_names};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("获取数据目录失败");
            let database = Database::new(&app_data_dir).expect("数据库初始化失败");
            if let Ok(mut conn) = database.conn.lock() {
                let _ = migrate_project_names(&mut conn);
                let _ = conn.execute(
                    "DELETE FROM projects
                     WHERE NOT EXISTS (
                       SELECT 1 FROM ddl_items WHERE ddl_items.project_id = projects.id
                     )
                     AND (
                       name LIKE '%学年第%'
                       OR name LIKE '%学期%'
                       OR name LIKE '****:%'
                       OR name LIKE '%****%'
                     )",
                    [],
                );
                let _ = cleanup_empty_projects_with_conn(&conn);
            }
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ddl::get_ddl_list,
            commands::ddl::create_ddl,
            commands::ddl::update_ddl,
            commands::ddl::delete_ddl,
            commands::project::get_projects,
            commands::project::create_project,
            commands::project::update_project,
            commands::project::delete_project,
            commands::project::cleanup_empty_projects,
            commands::import::import_from_pku,
            commands::import::clear_all_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
