mod commands;
mod db;

use db::Database;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("获取数据目录失败");
            let database = Database::new(&app_data_dir).expect("数据库初始化失败");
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
            commands::import::import_from_pku,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
