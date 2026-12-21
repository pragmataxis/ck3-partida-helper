use std::{collections::HashMap, path::Path};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{commands::AppError, parser::{get_block_value, get_child_value_string, get_table_placeholders, jomini_parser, process_path}};

const TABLE: &str = "_dynasty_legacy_perks";
const T_COLS: [&str; 2] = ["legacy_track", "perk"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding DYNASTY PERKS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("dynasty_perks");

    let mut records: HashMap<String, Vec<String>> = HashMap::new();

    process_path(&process_file, &mut records, &gp_buf)?;

    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, record).await?;
    }
    ins_tx.commit().await?;

    println!("Doctrine parameters insertados con éxito!");
    Ok(())
}

fn process_file(
    records: &mut HashMap<String, Vec<String>>,
    filepath: &Path,
) -> Result<(), AppError> {
    let nodes = jomini_parser(&filepath);

    // por cada legacy perk
    for node in nodes {
        let Some(legacy_track) = get_child_value_string(&get_block_value(&node), "legacy") else {
            return Err(AppError::Other("Error al recuperar el legacy track".to_string()));
        };
        let perk = node.key;
        records.entry(legacy_track)
            .or_insert(Vec::new())
            .push(perk);
    }
    Ok(())
}


async fn insert_data(
    tx: &mut SqliteConnection,
    record: (String, Vec<String>),
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");
    let interrogation_cols = get_table_placeholders(T_COLS.len());

    for perk in record.1 {
        let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES ({interrogation_cols})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.0)
            .bind(&perk)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(tx).await?;
    Ok(())
}