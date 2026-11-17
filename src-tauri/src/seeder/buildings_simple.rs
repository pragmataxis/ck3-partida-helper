use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Pool, Sqlite};

use crate::seeder::{get_block_value, get_scalar_value, jomini_parser, JominiNode};

const TABLE: &str = "_buildings_simple";
const TABLE_COLS: [&str; 3] = ["name", "construction_time", "cost"];
#[derive(Debug)] // para debuggear con :?
struct SimpleBuilding {
    name: String,
    construction_time: String, // 00_building_values
    cost: String,              // 00_building_values
    modifiers: Vec<SimpleBuildingModifiers>,
}

const TABLE_MODIFIERS: &str = "_buildings_simple_modifiers";
const TABLE_MODIFIERS_COLS: [&str; 5] = ["building", "tipo", "name", "terrain", "modifier"];
#[derive(Debug)]
struct SimpleBuildingModifiers {
    tipo: String, // type: province, county, character
    name: String,
    terrain: String,  // Terrain the modifier is limited to
    modifier: String, // 00_building_values
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &String) {
    delete_data(pool).await;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("buildings");

    let files = ["00_standard_economy_buildings.txt"];

    let mut records: Vec<SimpleBuilding> = Vec::new();

    for filename in files {
        // &mut porque parameters are immutable by default, even if the variable passed in was declared mut
        process_file(&mut records, gp_buf.join(filename)).await;
    }

    // Insertar cada building
    for record in records {
        insert_data(pool, record).await;
    }

    println!("Insertado con éxito!")
}

async fn process_file(records: &mut Vec<SimpleBuilding>, filepath: PathBuf) {
    let file_buildings = jomini_parser(filepath);

    for building_node in file_buildings {
        let nodes = get_block_value(&building_node);
        process_building(records, building_node, nodes)
    }
}

fn process_building(
    records: &mut Vec<SimpleBuilding>,
    building_node: JominiNode,
    nodes: Vec<JominiNode>,
) {
    let mut modifiers = Vec::new();

    // todo lo mismo pero con culture_modifier
    for node in &nodes {
        if node.key.contains("_terrain_modifier") {
            let tipo = node
                .key
                .strip_suffix("_terrain_modifier")
                .unwrap_or("")
                .to_string();
            let node_modifiers = get_block_value(&node);
            let terrain = get_child_value_string(&node_modifiers, "terrain");

            for node_modifier in node_modifiers {
                if node_modifier.key.ne("terrain")  {
                    modifiers.push(SimpleBuildingModifiers {
                        tipo: tipo.clone(),
                        name: node_modifier.key.clone(),
                        terrain: terrain.clone(),
                        modifier: get_scalar_value(&node_modifier),
                    });
                }
            }
        } else if node.key.contains("_modifier") {
            let tipo = node.key.strip_suffix("_modifier").unwrap_or("").to_string();
            let node_modifiers = get_block_value(&node);

            for node_modifier in node_modifiers {
                modifiers.push(SimpleBuildingModifiers {
                    tipo: tipo.clone(),
                    name: node_modifier.key.clone(),
                    terrain: String::new(),
                    modifier: get_scalar_value(&node_modifier),
                });
            }
        }
    }

    records.push(SimpleBuilding {
        name: building_node.key,
        construction_time: get_child_value_string(&nodes, "construction_time"),
        cost: get_child_value_string(&nodes, "cost_gold"),
        modifiers: modifiers,
    });
}

/**
 * Devuelve el Value del JominiNode con la key dada
 * sabiendo que este es de tipo Scalar(String)
 */
fn get_child_value_string(nodes: &Vec<JominiNode>, child_key: &str) -> String {
    get_scalar_value(nodes.iter().find(|c| c.key == child_key).unwrap())
}

// todo
async fn insert_data(pool: &Pool<Sqlite>, record: SimpleBuilding) {
    let table_cols = TABLE_COLS.join(", ");
    let table_modifiers_cols = TABLE_MODIFIERS_COLS.join(", ");

    let sql = format!("INSERT INTO {TABLE}({table_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.name)
        .bind(record.construction_time)
        .bind(record.cost)
        .execute(pool)
        .await
        .expect("Error al insertar terreno");

    for modifier in record.modifiers {
        let sql =
            format!("INSERT INTO {TABLE_MODIFIERS}({table_modifiers_cols}) VALUES (?, ?, ?, ?, ?)");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.name)
            .bind(modifier.tipo)
            .bind(modifier.name)
            .bind(modifier.terrain)
            .bind(modifier.modifier)
            .execute(pool)
            .await
            .expect("Error al insertar modifier de terreno");
    }
}

async fn delete_data(pool: &Pool<Sqlite>) {
    let sql = format!("DELETE FROM {TABLE_MODIFIERS}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("Error al eliminar buildings simple modifiers");

    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("Error al eliminar buildings simple");
}

// todo: tomar texto de localización
