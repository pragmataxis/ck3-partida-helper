use std::{
    collections::{HashSet},
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    parser::{get_block_value, get_child_value_block, get_child_value_string, jomini_parser},
};

// required to add to a hashset
#[derive(Debug, Eq, PartialEq, Hash)]
struct TraditionParameters {
    category: String,
    tradition: String,
    parameters: Vec<String>,
}

// used as building modifiers parameters
const TABLE: &str = "_tradition_parameters";
const T_COLS: [&str; 3] = ["category", "tradition", "parameter"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding TRADITION PARAMETERS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("culture")
        .join("traditions");

    let mut records: HashSet<TraditionParameters> = HashSet::new();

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

    println!("Tradition parameters insertados con éxito!");
    Ok(())
}

async fn process_file(
    records: &mut HashSet<TraditionParameters>,
    filepath: PathBuf,
) -> Result<(), AppError> {
    let nodes = jomini_parser(filepath);
    for node in nodes {
        let mut parameters = Vec::new();
        let block = &get_block_value(&node);
        for p in get_child_value_block(block, "parameters").unwrap_or_default() {
            parameters.push(p.key); // lista de keys. ojo! llevan = yes, estoy asumiendo que no hay ninguna = no
        }
        records.insert(TraditionParameters {
            category: get_child_value_string(block, "category").unwrap(),
            tradition: node.key,
            parameters: parameters,
        });
    }
    Ok(())
}

async fn insert_data(
    tx: &mut SqliteConnection,
    record: TraditionParameters,
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");
    let interrogation_cols = T_COLS.map(|_| "?").join(", ");

    for parameter in record.parameters {
        let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES ({interrogation_cols})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.category)
            .bind(&record.tradition)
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
