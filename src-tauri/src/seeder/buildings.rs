use std::path::{Path, PathBuf};

use regex::Regex;
use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    seeder::{
        get_block_value, get_child_value_string, get_scalar_value, jomini_parser, JominiNode,
    },
};

const T_BUILDINGS: &str = "_buildings";
const T_COLS_BUILDINGS: [&str; 9] = [
    "grupo",
    "fullname", // primary key
    "building", // simple name, without the level
    "level",    // integer
    "construction_time",
    "district_level_requirement",
    "levy",
    "max_garrison",
    "garrison_reinforcement_factor",
];

const T_BUILDING_NAMES: &str = "_building_names";
const T_COLS_BUILDING_NAMES: [&str; 2] = ["base_name", "name"];

const T_BUILDING_COSTS: &str = "_building_costs";
const T_COLS_BUILDING_COSTS: [&str; 3] = ["building", "tipo", "value"];

const T_BUILDING_MODIFIERS: &str = "_building_modifiers";
const T_COLS_BUILDING_MODIFIERS: [&str; 6] = [
    "building",
    "tipo", // vg. character_culture_modifier
    "parameter_key",
    "parameter_value",
    "modifier_key",
    "modifier_value",
];

#[derive(Debug)] // para debuggear con :?
struct Building {
    grupo: String,
    fullname: String,
    building: String, // name of the building, without the level
    level: i32,
    other_names: Vec<String>,
    // General
    constrution_time: String, // int or named value
    costs: Vec<Cost>,         // just in case any has more than one cost
    district_level_requirement: String,
    // Effects
    levy: String,                          // int or named value
    max_garrison: String,                  // int or named value,
    garrison_reinforcement_factor: String, // float or named value
    modifiers: Vec<ModifierGroup>,
    // Limits
    can_construct: String, //todo
}

#[derive(Debug)]
struct Cost {
    tipo: String, // gold, prestige, piety, etc
    value: String,
}

#[derive(Debug)]
struct ModifierGroup {
    tipo: String,
    parameter: Option<Parameter>,
    modifiers: Vec<Modifier>,
}

#[derive(Debug)]
struct Parameter {
    key: String, // parameter, not_parameter or others
    value: String,
}

#[derive(Debug)]
struct Modifier {
    key: String,
    value: String,
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding BUILDINGS...");

    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("buildings");

    let mut records: Vec<Building> = Vec::new(); // Vector porque importa el orden

    for dir_entry in gp_buf.read_dir()? {
        if let Ok(dir_entry) = dir_entry {
            if dir_entry
                .path()
                .file_name()
                .unwrap()
                .eq("99_background_graphics_buildings.txt")
            {
                continue;
            } else if dir_entry.path().is_file() {
                process_file(&mut records, dir_entry.path()).await?;
            } else {
                for file in dir_entry.path().read_dir()? {
                    if let Ok(file) = file {
                        process_file(&mut records, file.path()).await?;
                    }
                }
            }
        }
    }

    // Insertar cada building
    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, &record).await?;
    }
    ins_tx.commit().await?;

    println!("Buildings insertados con éxito!");
    Ok(())
}

async fn process_file(records: &mut Vec<Building>, filepath: PathBuf) -> Result<(), AppError> {
    if filepath
        .extension()
        .expect("Error al tomar la extensión del archivo")
        .eq("txt")
    {
        // Parse
        let file_buildings = jomini_parser(filepath.clone());

        // Process
        let grupo = filepath
            .file_prefix()
            .expect("Error al quitar la extensión de archivo")
            .to_str()
            .unwrap();
        for building_node in file_buildings {
            if building_node.key.starts_with("@") {
                continue;
            }
            process_building(records, grupo, building_node)?
        }
    }
    Ok(())
}

fn process_building(
    records: &mut Vec<Building>,
    grupo: &str,
    building_node: JominiNode,
) -> Result<(), AppError> {
    let nodes = get_block_value(&building_node);

    let mut building: String = building_node.key.clone();
    let mut level = 0;

    // Takes the actual name of the building and its level
    if Regex::new(r"_\d+$")?.is_match(&building_node.key) {
        building = building
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .strip_suffix("_")
            .unwrap_or(&building_node.key)
            .to_string();
        level = building_node.key[building.len()+1..].parse::<i32>().unwrap_or(0);
    }

    let mut other_names = Vec::new();
    let mut costs = Vec::new();
    let mut modifiers: Vec<ModifierGroup> = Vec::new();

    for node in &nodes {
        match true {
            _ if node.key.eq("triggered_name") => {
                other_names.push(
                    get_child_value_string(&get_block_value(node), "reference")
                        .strip_prefix('"')
                        .unwrap()
                        .strip_suffix('"')
                        .unwrap()
                        .to_string(),
                );
            }
            _ if node.key.contains("cost_") => {
                costs.push(Cost {
                    tipo: node.key.clone(),
                    value: get_scalar_value(node),
                });
            }
            _ if node.key.eq("cost") => {
                for cost in get_block_value(node) {
                    costs.push(Cost {
                        tipo: node.key.clone() + "_" + &cost.key,
                        value: get_scalar_value(&cost),
                    });
                }
            }
            _ if node.key.contains("modifier") => {
                process_modifier_group(&mut modifiers, node);
            }
            _ => {}
        }
    }

    records.push(Building {
        grupo: grupo.to_string(),
        fullname: building_node.key,
        building: building,
        level: level,
        other_names: other_names,
        constrution_time: get_child_value_string(&nodes, "construction_time"),
        costs: costs,
        district_level_requirement: get_child_value_string(&nodes, "district_level_requirement"),
        levy: get_child_value_string(&nodes, "levy"),
        max_garrison: get_child_value_string(&nodes, "max_garrison"),
        garrison_reinforcement_factor: get_child_value_string(
            &nodes,
            "garrison_reinforcement_factor",
        ),
        modifiers: modifiers,
        can_construct: String::new(), // todo
    });
    Ok(())
}

fn process_modifier_group(
    modifier_group: &mut Vec<ModifierGroup>,
    modifier_group_node: &JominiNode,
) {
    // todo other parameters: province_size, holding - hasta ahora no han dado problemas
    let normal_parameters = [
        "parameter",
        "not_parameter",
        "trade_good",
        "county_holder_dynasty_perk",
    ];
    // is_riverside no parece existir como este tipo de parámetro (sí como can_construct) pero nos mantendremos alerta
    let terrain_parameters = ["terrain", "is_coastal", "is_riverside"];

    let mut modifiers = Vec::new();
    let mut parameter: Option<Parameter> = Option::None;

    // Si tiene algún modifier de terreno, crea el parámetro para después por filtrarlo en el match
    let mg_nodes = &get_block_value(modifier_group_node);
    if mg_nodes
        .iter()
        .any(|n| terrain_parameters.contains(&n.key.as_str()))
    {
        parameter = Some(Parameter {
            key: "special".to_string(),
            value: String::new(),
        });
    }
    for node in mg_nodes {
        if parameter.is_some()
            && (terrain_parameters.contains(&node.key.as_str())
                || normal_parameters.contains(&node.key.as_str()))
        {
            // Cuando hay parameter de tipo terrain se guardan juntos con la key "special"
            // Ejemplo:
            // -not_parameter=loquesea-terrain=desert-is_coastal=false
            if let Some(p) = &mut parameter {
                p.value
                    .push_str(format!("-{}={}", node.key, get_scalar_value(node)).as_str());
            }
        } else if normal_parameters.contains(&node.key.as_str()) {
            if parameter.is_some() {
                panic!(
                    "Este grupo de modificadores tiene más de un parametro! {}",
                    &modifier_group_node.key
                );
            }
            parameter = Some(Parameter {
                key: node.key.clone(),
                value: get_scalar_value(node),
            })
        } else {
            modifiers.push(Modifier {
                key: node.key.clone(),
                value: get_scalar_value(node),
            });
        }
    }

    modifier_group.push(ModifierGroup {
        tipo: modifier_group_node.key.clone(),
        parameter: parameter,
        modifiers: modifiers,
    });
}

// Hay duplciados propios los archivos fuente (asumo que por error, listo los encontrados en la última vez que se ejecutó sin manejo de errores):
// DUPLICADO: holding_buildings > 00_nomad_buildings > nomadic_camp_01 > province_culture_modifier > stationed_skirmishers_damage_mult = nomadic_cultural_maa_bonus_high_value
// DUPLICADO: resource_district_buildings > cattle_district_buildings > cattle_resource_building_3 > provice_modifier > trade_good_cattle_production_add (tiene diferente value arriba y abajo, aunque creo que en definitiva apuntan a lo mismo)
// DUPLICADO: special_buildings > 00_special_buildings > church_of_the_theotokos > cost_gold
// DUPLICADO: special_buildings > 00_special_buildings > parthenon > cost_gold
// DUPLICADO: tgp_great_project_buildings > mandala_capital_04 > character_modifier > diplomatic_range_mult (tiene dos valores distintos, dejo el primero)
async fn insert_data(tx: &mut SqliteConnection, record: &Building) -> Result<(), AppError> {
    let t_buildings_cols = T_COLS_BUILDINGS.join(", ");
    let t_building_names_cols = T_COLS_BUILDING_NAMES.join(", ");
    let t_building_costs_cols = T_COLS_BUILDING_COSTS.join(", ");
    let t_building_modifiers_cols = T_COLS_BUILDING_MODIFIERS.join(", ");

    let sql =
        format!("INSERT INTO {T_BUILDINGS}({t_buildings_cols}) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.grupo)
        .bind(&record.fullname)
        .bind(&record.building)
        .bind(&record.level)
        .bind(&record.constrution_time)
        .bind(&record.district_level_requirement)
        .bind(&record.levy)
        .bind(&record.max_garrison)
        .bind(&record.garrison_reinforcement_factor)
        .execute(&mut *tx)
        .await?;

    for name in &record.other_names {
        let sql = format!("INSERT INTO {T_BUILDING_NAMES}({t_building_names_cols}) VALUES (?, ?)");
        if let Err(_e) = sqlx::query(AssertSqlSafe(sql))
            .bind(&record.fullname)
            .bind(name)
            .execute(&mut *tx)
            .await
        {
            // Do nothing (para no enguarrar el log) - todo lo suyo sería guardar los triggered_name por la razón con las que se triggean
            //eprintln!("Failed to insert '{}': {}", name, e);
        }
    }

    for cost in &record.costs {
        let sql =
            format!("INSERT INTO {T_BUILDING_COSTS}({t_building_costs_cols}) VALUES (?, ?, ?)");
        if let Err(e) = sqlx::query(AssertSqlSafe(sql))
            .bind(&record.fullname)
            .bind(&cost.tipo)
            .bind(&cost.value)
            .execute(&mut *tx)
            .await
        {
            eprintln!("Failed to insert '{:?}': {}", cost, e);
        }
    }

    for modifier_group in &record.modifiers {
        let mut parameter_key = String::new();
        let mut parameter_value = String::new();
        if let Some(parameter) = modifier_group.parameter.as_ref() {
            parameter_key = parameter.key.clone();
            parameter_value = parameter.value.clone();
        }

        for modifier in &modifier_group.modifiers {
            let sql =
                format!("INSERT INTO {T_BUILDING_MODIFIERS}({t_building_modifiers_cols}) VALUES (?, ?, ?, ?, ?, ?)");
            if let Err(e) = sqlx::query(AssertSqlSafe(sql))
                .bind(&record.fullname)
                .bind(&modifier_group.tipo)
                .bind(&parameter_key)
                .bind(&parameter_value)
                .bind(&modifier.key)
                .bind(&modifier.value)
                .execute(&mut *tx)
                .await
            {
                eprintln!("Failed to insert '{}': {}", &modifier.key, e);
            }
        }
    }

    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {T_BUILDING_NAMES}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {T_BUILDING_COSTS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {T_BUILDING_MODIFIERS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {T_BUILDINGS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    Ok(())
}
