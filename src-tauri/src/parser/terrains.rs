use std::path::Path;

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    parser::{jomini_parser, process_path},
};

const TABLE: &str = "_terrains";

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding TERRAINS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("terrain_types");

    let mut records: Vec<String> = Vec::new();

    process_path(&process_file, &mut records, &gp_buf)?;

    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, &record).await?;
    }
    ins_tx.commit().await?;

    println!("Terrains insertados con éxito!");
    Ok(())
}

fn process_file(records: &mut Vec<String>, filepath: &Path) -> Result<(), AppError> {
    let nodes = jomini_parser(&filepath);
    for node in nodes {
        let key = node.key;
        if !key.starts_with("@") {
            records.push(key);
        }
    }
    Ok(())
}

async fn insert_data(tx: &mut SqliteConnection, key: &String) -> Result<(), AppError> {
    // You can't bind a table name only values!! (protects against injection)
    // Bypass with AssertSqlSafe (unsecure, but effective)
    let sql = format!("INSERT INTO {TABLE}(name) VALUES (?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(key)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(tx).await?;
    Ok(())
}
