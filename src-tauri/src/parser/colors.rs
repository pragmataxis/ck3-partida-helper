use std::path::Path;

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    parser::{get_child_value_block, get_color_value, jomini_parser, process_path},
};

const TABLE: &str = "_named_colors";
const T_COLS: [&str; 3] = ["grupo", "name", "color"];

struct NamedColor {
    grupo: String,
    name: String,
    color: String, // hex
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding NAMED COLORS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("named_colors");

    let mut records: Vec<NamedColor> = Vec::new();

    process_path(&process_file, &mut records, &gp_buf)?;

    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, record).await?;
    }
    ins_tx.commit().await?;

    println!("Colors insertados con éxito!");
    Ok(())
}

fn process_file(records: &mut Vec<NamedColor>, filepath: &Path) -> Result<(), AppError> {
    let nodes = jomini_parser(&filepath);
    let color_nodes = get_child_value_block(&nodes, "colors").unwrap();
    for node in color_nodes {
        records.push(NamedColor {
            grupo: filepath
                .file_prefix()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap(),
            name: node.key,
            color: get_color_value(&node.value)?,
        });
    }
    Ok(())
}

async fn insert_data(tx: &mut SqliteConnection, record: NamedColor) -> Result<(), AppError> {
    let t_cols_joined = T_COLS.join(", ");
    let sql = format!("INSERT INTO {TABLE}({t_cols_joined}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(record.grupo)
        .bind(record.name)
        .bind(record.color)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(tx).await?;
    Ok(())
}
