use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    seeder::{get_block_value, get_child_value_block, get_scalar_value, jomini_parser},
};

// used as building modifiers parameters

const TABLE: &str = "_tenet_parameters";
const T_COLS: [&str; 2] = ["tenet", "parameter"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding TENET PARAMETERS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("religion")
        .join("tenet_types");

    let mut records: HashMap<String, Vec<String>> = HashMap::new();

    for file in gp_buf.read_dir()? {
        if let Ok(file) = file {
            if file.path().extension().unwrap().eq("txt") {
                process_file(&mut records, file.path()).await?;
            }
        }
    }

    dbg!("{:?}", &records);

    let mut ins_tx = pool.begin().await?;
    for record in records {
        for p in record.1 {
            dbg!("{}: {}", &record.0, &p);
            insert_data(&mut ins_tx, &record.0, &p).await?;
        }
    }
    ins_tx.commit().await?;

    println!("Tenet parameters insertados con éxito!");
    Ok(())
}

async fn process_file(
    records: &mut HashMap<String, Vec<String>>,
    filepath: PathBuf,
) -> Result<(), AppError> {
    let nodes = jomini_parser(filepath);
    for node in nodes {
        let mut parameters = Vec::new();
        for p in get_child_value_block(&get_block_value(&node), "parameters") {
            parameters.push(p.key); // lista de keys
        }
        records.insert(node.key, parameters);
    }
    Ok(())
}

async fn insert_data(
    tx: &mut SqliteConnection,
    tenet: &str,
    parameter: &str,
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");

    let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES (?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(tenet)
        .bind(parameter)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(tx).await?;
    Ok(())
}
