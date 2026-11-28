use std::{path::{Path, PathBuf}};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{commands::AppError, seeder::{JominiNode, get_block_value, get_scalar_value, jomini_parser}};

const T_DISTRICTS: &str = "_districts";
const T_COLS_DISTRICTS: [&str; 3] = ["name", "tipo", "can_be_replaced"];

const T_DISTRICT_BUILDINGS: &str = "_district_buildings";
const T_COLS_DISTRICT_BUILDINGS: [&str; 3] = ["district", "building", "is_primary"];

#[derive(Debug)] // para debuggear con :?
struct District {
    name: String,
    other_names: Vec<String>, // todo, better than hashset bcs its small
    tipo: String,
    can_be_replaced: bool,
    buildings: Vec<DistrictBuilding>, // 1st level of all buildable buildings (not including primary)
    can_construct: String,            // todo potential, failtures only and normal
}

#[derive(Debug)]
struct DistrictBuilding {
    name: String,
    is_primary: bool,
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError>{
    println!("Seeding DISTRICTS...");

    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf: PathBuf = gp.join("game").join("common").join("districts");

    let mut records: Vec<District> = Vec::new();

    for file in gp_buf.read_dir()? {
        if let Ok(file) = file {
            process_file(&mut records, file.path()).await?;
        }
    }

    let mut ins_tx = pool.begin().await?;
    // Insertar cada district
    for record in records {
        insert_data(&mut ins_tx, &record).await?;
    }
    ins_tx.commit().await?;

    println!("Districts insertados con éxito!");
    Ok(())
}

async fn process_file(records: &mut Vec<District>, filepath: PathBuf) -> Result<(), AppError> {
    if filepath.extension().expect("Error al tomar la extensión del archivo").eq("txt") {
        // Parse
        let file_districts = jomini_parser(filepath);

        // Process
        for district_node in file_districts {
            process_district(records, district_node)?
        }
    }
    Ok(())
}

fn process_district(records: &mut Vec<District>, district_node: JominiNode) -> Result<(), AppError> {
    let nodes = get_block_value(&district_node);

    let mut tipo = String::from("regular");
    let mut can_be_replaced = true;
    let mut buildings: Vec<DistrictBuilding> = Vec::new();

    // todo lo mismo pero con culture_modifier
    for node in &nodes {
        match node.key.as_str(){
            "type" => tipo = get_scalar_value(node),
            "can_be_replaced" => can_be_replaced = get_scalar_value(node) == ("yes"),
            "primary_building" => buildings.push(DistrictBuilding {
                name: get_scalar_value(node),
                is_primary: true,
            }),
            "buildings" => process_buildings(&mut buildings, &node),
            _ => ()
        }
    }

    records.push(District {
        name: district_node.key,
        other_names: vec![],
        tipo: tipo,
        can_be_replaced: can_be_replaced,
        buildings: buildings,
        can_construct: String::new(), // todo
    });

    Ok(())
}

fn process_buildings(buildings: &mut Vec<DistrictBuilding>, buildings_node: &JominiNode) {
    // List of buildings after the parser is just a list of keys without operator nor value
    for building in get_block_value(buildings_node) {
        buildings.push(DistrictBuilding {
            name: building.key,
            is_primary: false,
        });
    }
}

// todo
async fn insert_data(tx: &mut SqliteConnection, record: &District) -> Result<(), AppError> {
    let t_districts_cols = T_COLS_DISTRICTS.join(", ");
    let t_district_buildings_cols = T_COLS_DISTRICT_BUILDINGS.join(", ");

    let sql = format!("INSERT INTO {T_DISTRICTS}({t_districts_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.name)
        .bind(&record.tipo)
        .bind(record.can_be_replaced)
        .execute(&mut *tx)
        .await?;

    for building in &record.buildings {
        let sql = format!(
            "INSERT INTO {T_DISTRICT_BUILDINGS}({t_district_buildings_cols}) VALUES (?, ?, ?)"
        );
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.name)
            .bind(&building.name)
            .bind(building.is_primary)
            .execute(&mut *tx)
            .await?;
    }

    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {T_DISTRICT_BUILDINGS}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *tx)
        .await?;

    let sql = format!("DELETE FROM {T_DISTRICTS}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *tx)
        .await?;

    Ok(())
}