use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Pool, Sqlite, sqlite::SqlitePoolOptions};
use tauri::{AppHandle, Manager};

use crate::seeder::jomini_parser;

const TABLE: &str = "_terrains";

pub async fn seed(app: &AppHandle, game_path: &String) {
    // No sirve sqlite:partidahelper.db porque toma la ruta src-tauri/
    let app_data_dir = app.path().app_data_dir().unwrap();
    let db_path = app_data_dir.join("partidahelper.db");
    println!("App path: {:?}", db_path); // DEBUG

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_path.to_str().unwrap())
        .await
        .expect("Error al conectar con la DB");

    // Clean existing data to re-seed
    delete_data(&pool).await;
    
    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("terrain_types");

    let files = ["00_terrains.txt"];

    for filename in files {
        // tauri::async_runtime::block_on - runs a future to completion, o sea, evita que esta fn sea async pero no es necesario
        process_file(&pool, gp_buf.join(filename)).await;
    }
}

async fn process_file(pool: &Pool<Sqlite>, filepath: PathBuf) {
    let nodes = jomini_parser(filepath);

    for node in nodes {
        let key = node.key;
        if !key.starts_with("@")  {
            println!("{:?}", key);
            insert_data(pool, &key).await;
        }
    }

    /*
    let terrain = nodes.iter().find(|n| n.key == "plains");
    // Option<&JominiNode>

    if let Some(node) = building {
        println!("{:?}", node.value);
    } */
}

async fn insert_data(pool: &Pool<Sqlite>, key: &String) {
    // You can't bind a table name only values!! (protects against injection)
    // Bypass with AssertSqlSafe (unsecure, but effective)
    let sql= format!("INSERT INTO {TABLE}(name) VALUES (?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(key)
        .execute(pool)
        .await
        .expect("Error al insertar terreno");
}

async fn delete_data(pool: &Pool<Sqlite>) {
    let sql= format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("Error al eliminar terrenos");
}

/*
 * 
 async fn insert_data(pool: &Pool<Sqlite>, key: &String) {
    sqlx::query("INSERT INTO _terrains(name) VALUES (?)")
        .bind(key)
        .execute(pool)
        .await
        .expect("Error al insertar terreno");
}
 */