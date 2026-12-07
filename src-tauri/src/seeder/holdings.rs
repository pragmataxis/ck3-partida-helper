use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    seeder::{get_block_value, get_child_value_block, get_child_value_string, jomini_parser},
};

struct HoldingDistrict {
    district: String,
    is_primary: bool,
}

const TABLE: &str = "_holding_districts";
const T_COLS: [&str; 3] = ["holding", "district", "is_primary"];

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding HOLDING DISTRICTS...");

    // Clean existing data to re-seed
    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("holdings");

    let mut records: HashMap<String, Vec<HoldingDistrict>> = HashMap::new();

    for file in gp_buf.read_dir()? {
        if let Ok(file) = file {
            if file.path().extension().unwrap().eq("txt") {
                process_file(&mut records, file.path()).await?;
            }
        }
    }

    let mut ins_tx = pool.begin().await?;
    for record in records {
        for hd in record.1 {
            insert_data(&mut ins_tx, &record.0, hd).await?;
        }
    }
    ins_tx.commit().await?;

    println!("Holding districts insertados con éxito!");
    Ok(())
}

async fn process_file(
    records: &mut HashMap<String, Vec<HoldingDistrict>>,
    filepath: PathBuf,
) -> Result<(), AppError> {
    let nodes = jomini_parser(filepath);

    // for holding in holdings
    for node in nodes {
        let node_value = get_block_value(&node);
        let mut districts = Vec::new();

        districts.push(HoldingDistrict {
            district: get_child_value_string(&node_value, "primary_district").unwrap(),
            is_primary: true,
        });

        for p in get_child_value_block(&node_value, "districts").unwrap_or_default() {
            districts.push(HoldingDistrict {
                district: p.key,
                is_primary: false,
            }); // lista de keys
        }
        records.insert(node.key, districts);
    }
    Ok(())
}

async fn insert_data(
    tx: &mut SqliteConnection,
    holding: &str,
    hd: HoldingDistrict,
) -> Result<(), AppError> {
    let t_cols = T_COLS.join(", ");

    let sql = format!("INSERT INTO {TABLE}({t_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(holding)
        .bind(hd.district)
        .bind(hd.is_primary)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(tx).await?;
    Ok(())
}
