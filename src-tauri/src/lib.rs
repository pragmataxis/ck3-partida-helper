use percent_encoding::percent_decode_str;
use tauri::{Emitter, async_runtime::spawn_blocking, http::{self, header}};

use crate::commands::{IconsCache, load_icon};

// Modules
mod commands;
mod menu;
mod migrations;
mod parser;
mod utils;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build())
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
        .manage(IconsCache::default())
        // this creates smth like <scheme_name>://localhost/<path> or http://<scheme_name>.localhost/<path>
        .register_asynchronous_uri_scheme_protocol("dds", |ctx, request, responder| {
            let app = ctx.app_handle().clone();

            // to re-decode convertFileSrc percentage enconding from the front
            let rel = percent_decode_str(request.uri().path().trim_start_matches('/'))
                .decode_utf8_lossy() // �
                .to_string();

            spawn_blocking(move || {
                let response = match load_icon(&app, &rel) {
                    Ok(png) => http::Response::builder()
                        .header(header::CONTENT_TYPE, "image/png")
                        .header(header::CACHE_CONTROL, "max-age=3600")
                        .body(png),
                    Err(app_error) => http::Response::builder()
                        .status(400)
                        .header(header::CONTENT_TYPE, "text/plain")
                        .body(app_error.to_string().into_bytes()),
                }.unwrap();
                responder.respond(response);
            });

        })
        .invoke_handler(tauri::generate_handler![
            commands::check_game_path,
            commands::do_seeding
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
