use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{commands::AppError, seeder::jomini_parser};

const TABLE: &str = "_terrains";

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding TERRAINS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;
    
    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("terrain_types");

    let files = ["00_terrains.txt"];

    for filename in files {
        // tauri::async_runtime::block_on - runs a future to completion, o sea, evita que esta fn sea async pero no es necesario
        process_file(pool, gp_buf.join(filename)).await?;
    }

    println!("Terrains insertados con éxito!");
    Ok(())
}

async fn process_file(pool: &Pool<Sqlite>, filepath: PathBuf) -> Result<(), AppError> {
    let nodes = jomini_parser(filepath);

    
    let mut ins_tx = pool.begin().await?;
    for node in nodes {
        let key = node.key;
        if !key.starts_with("@")  {
            insert_data(&mut ins_tx, &key).await?;
        }
    }
    ins_tx.commit().await?;

    Ok(())
}

async fn insert_data(tx: &mut SqliteConnection, key: &String) -> Result<(), AppError> {
    // You can't bind a table name only values!! (protects against injection)
    // Bypass with AssertSqlSafe (unsecure, but effective)
    let sql= format!("INSERT INTO {TABLE}(name) VALUES (?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(key)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql= format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(tx)
        .await?;
    Ok(())
}