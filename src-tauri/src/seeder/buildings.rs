use std::path::{Path, PathBuf};

use sqlx::sqlite::SqlitePoolOptions;
use tauri::{AppHandle, Manager};

use crate::seeder::jomini_parser;

pub fn seed(app: AppHandle, game_path: String) {
    println!("Game path: {:?}", game_path); // DEBUG

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("buildings");

    let files = ["00_standard_economy_buildings.txt"];

    for filename in files {
        read_file(gp_buf.join(filename));
    }

    // tauri::async_runtime::block_on - runs a future to completion, o sea, evita que esta fn sea async
    tauri::async_runtime::block_on(test_db(app));
}

async fn test_db(app: AppHandle) {
    // No sirve sqlite:partidahelper.db porque toma la ruta src-tauri/
    let app_data_dir = app.path().app_data_dir().unwrap();
    let db_path = app_data_dir.join("partidahelper.db");
    println!("App path: {:?}", db_path); // DEBUG

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_path.to_str().unwrap())
        .await
        .expect("Error al conectar con la DB");

    sqlx::query("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&pool)
        .await
        .expect("Error al probar la DB");
}

fn read_file(filepath: PathBuf) {
    let nodes = jomini_parser(filepath);
}
