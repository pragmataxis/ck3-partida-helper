use tauri::{
    Emitter
};

// Modules
mod menu;
mod migrations;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Menu
        .setup(|app| {
            let menu = menu::build_menu(app.handle())?;
            app.set_menu(menu.clone())?;
            Ok(())
        })
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id.starts_with('/') {
                let _ = app.emit("navigate", id);
            }
        })
        // SQL migrations
        .plugin(
            tauri_plugin_sql::Builder::new()
                .add_migrations("sqlite:partidahelper.db", migrations::get_migrations())
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
