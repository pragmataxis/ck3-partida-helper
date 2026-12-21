use std::{collections::HashSet, path::Path};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError, parser::{
        get_block_value, get_child_value_block, get_child_value_string, get_table_placeholders, jomini_parser, process_path,
    },
};

// required to add to a hashset
#[derive(Debug, Eq, PartialEq, Hash)]
struct Tradition {
    key: String,
    category: String,
    layers: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ),
    parameters: Vec<String>,
}

const TABLE: &str = "_traditions";
const T_COLS: [&str; 7] = [
    "category", "key", "layer_0", "layer_1", "layer_2", "layer_3", "layer_4",
];

const TABLE_PARA: &str = "_tradition_parameters";
const T_PARA_COLS: [&str; 2] = ["tradition", "parameter"];

// sólo para delete_data; los datos se insertan en culture.rs
const T_CULTURE_TRADITIONS: &str = "_culture_traditions";

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding TRADITIONS...");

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

    let mut records: HashSet<Tradition> = HashSet::new();

    process_path(&process_file, &mut records, &gp_buf)?;

    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, record).await?;
    }
    ins_tx.commit().await?;

    println!("Traditions insertados con éxito!");
    Ok(())
}

fn process_file(records: &mut HashSet<Tradition>, filepath: &Path) -> Result<(), AppError> {
    let nodes = jomini_parser(&filepath);
    for node in nodes {
        let mut parameters = Vec::new();
        let block = &get_block_value(&node);
        let Some(layers) = get_child_value_block(block, "layers") else {
            return Err(AppError::Other(format!("{} no tiene layers", &node.key)));
        };
        let Some(category) = get_child_value_string(block, "category") else {
            return Err(AppError::Other(format!(
                "No existe category para tradition {}",
                &node.key
            )));
        };

        for p in get_child_value_block(block, "parameters").unwrap_or_default() {
            parameters.push(p.key); // lista de keys. ojo! llevan = yes, estoy asumiendo que no hay ninguna = no
        }
        records.insert(Tradition {
            key: node.key,
            category,
            layers: (
                get_child_value_string(&layers, "0"),
                get_child_value_string(&layers, "1"),
                get_child_value_string(&layers, "2"),
                get_child_value_string(&layers, "3"),
                get_child_value_string(&layers, "4"),
            ),
            parameters,
        });
    }
    Ok(())
}

async fn insert_data(tx: &mut SqliteConnection, record: Tradition) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");
    let interrogation_cols = get_table_placeholders(T_COLS.len());
    let t_para_cols = T_PARA_COLS.join(", ");
    let t_para_interrogation_cols = get_table_placeholders(T_PARA_COLS.len());

    let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES ({interrogation_cols})");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.category)
        .bind(&record.key)
        .bind(&record.layers.0)
        .bind(&record.layers.1)
        .bind(&record.layers.2)
        .bind(&record.layers.3)
        .bind(&record.layers.4)
        .execute(&mut *tx)
        .await?;

    for parameter in record.parameters {
        let sql =
            format!("INSERT INTO {TABLE_PARA}({t_para_cols}) VALUES ({t_para_interrogation_cols})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.key)
            .bind(parameter)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {T_CULTURE_TRADITIONS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {TABLE_PARA}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;
    Ok(())
}
