use std::{
    collections::{HashSet},
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    seeder::{get_block_value, get_child_value_block, get_child_value_string, jomini_parser},
};

// required to add to a hashset
#[derive(Debug, Eq, PartialEq, Hash)]
struct PillarParameters {
    tipo: String,
    pillar: String,
    parameters: Vec<String>,
}

// used as building modifiers parameters
const TABLE: &str = "_pillar_parameters";
const T_COLS: [&str; 3] = ["tipo", "pillar", "parameter"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding PILLAR PARAMETERS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("culture")
        .join("pillars");

    let mut records: HashSet<PillarParameters> = HashSet::new();

    for file in gp_buf.read_dir()? {
        if let Ok(file) = file {
            if file.path().extension().unwrap().eq("txt") {
                process_file(&mut records, file.path()).await?;
            }
        }
    }

    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, record).await?;
    }
    ins_tx.commit().await?;

    println!("Pillar parameters insertados con éxito!");
    Ok(())
}

async fn process_file(
    records: &mut HashSet<PillarParameters>,
    filepath: PathBuf,
) -> Result<(), AppError> {
    let nodes = jomini_parser(filepath);
    for node in nodes {
        let mut parameters = Vec::new();
        let block = &get_block_value(&node);
        for p in get_child_value_block(block, "parameters").unwrap_or_default() {
            parameters.push(p.key); // lista de keys
        }
        records.insert(PillarParameters {
            tipo: get_child_value_string(block, "type").unwrap(),
            pillar: node.key,
            parameters: parameters,
        });
    }
    Ok(())
}

async fn insert_data(
    tx: &mut SqliteConnection,
    record: PillarParameters,
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");
    let interrogation_cols = T_COLS.map(|_| "?").join(", ");

    for parameter in record.parameters {
        let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES ({interrogation_cols})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.tipo)
            .bind(&record.pillar)
            .bind(parameter)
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
