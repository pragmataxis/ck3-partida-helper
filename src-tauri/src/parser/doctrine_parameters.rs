use std::{
    collections::{HashSet},
    path::{Path},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError, parser::{get_block_value, get_child_value_block, get_child_value_string, get_table_placeholders, jomini_parser, process_path},
};

// required to add to a hashset
#[derive(Debug, Eq, PartialEq, Hash)]
struct DoctrineParameters {
    grupo: String,
    doctrine: String,
    parameters: Vec<String>,
}

// used as building modifiers parameters
const TABLE: &str = "_doctrine_parameters";
const T_COLS: [&str; 3] = ["grupo", "doctrine", "parameter"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding DOCTRINE PARAMETERS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("religion")
        .join("doctrine_types");

    let mut records: HashSet<DoctrineParameters> = HashSet::new();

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
    records: &mut HashSet<DoctrineParameters>,
    filepath: &Path,
) -> Result<(), AppError> {
    let nodes = jomini_parser(&filepath);
    for node in nodes {
        let mut parameters = Vec::new();
        let block = &get_block_value(&node);
        for p in get_child_value_block(block, "parameters").unwrap_or_default() {
            parameters.push(p.key); // lista de keys
        }
        records.insert(DoctrineParameters {
            grupo: get_child_value_string(block, "doctrine_group_type").unwrap(),
            doctrine: node.key,
            parameters: parameters,
        });
    }
    Ok(())
}

async fn insert_data(
    tx: &mut SqliteConnection,
    record: DoctrineParameters,
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");
    let interrogation_cols = get_table_placeholders(T_COLS.len());

    for parameter in record.parameters {
        let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES ({interrogation_cols})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.grupo)
            .bind(&record.doctrine)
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
