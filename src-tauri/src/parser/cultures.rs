use std::{collections::HashSet, path::Path};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{
    commands::AppError,
    parser::{
        get_block_value, get_child_value_string, jomini_parser, process_path, JominiNode, JominiValue,
    },
    utils::color_utils::{color_to_hex, ColorType},
};

const T_CULTURES: &str = "_cultures";
const T_COLS_CULTURES: [&str; 11] = [
    "key",
    "color",
    "creation_date",
    "name",
    "collective_noun", // sólo lo usa la cultura creada por decisión cossaks, que no pasamos aquí
    "prefix",
    "ethos",
    "heritage",
    "language",
    "martial_custom",
    "head_determination",
];

const T_CULTURE_PARENTS: &str = "_culture_parents";
const T_COLS_CULTURE_PARENTS: [&str; 2] = ["culture_key", "parent_key"];

const T_CULTURE_TRADITIONS: &str = "_culture_traditions";
const T_COLS_CULTURE_TRADITIONS: [&str; 4] = [
    "culture_key",
    "tradition_key",
    "required_dlc",
    "fallback", // another tradition key
];

#[derive(Debug, Eq, PartialEq, Hash)]
struct Culture {
    key: String,
    color: String, // hex with #
    creation_date: Option<String>,

    name: String,            // default <key>
    collective_noun: String, // default <key>_collective_noun
    prefix: String,          // default <key>_prefix

    // pillars
    ethos: String,
    heritage: String,
    language: String,
    martial_custom: String,
    head_determination: String,

    // Vectores
    parents: Vec<String>,
    traditions: Vec<CultureTradition>,
}

#[derive(Debug, Eq, PartialEq, Hash)]
struct CultureTradition {
    key: String,
    required_dlc: Option<String>,
    fallback: Option<String>, // Optional even for dlc_tradition (a tradition might not have a fallback)
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding CULTURES...");

    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp
        .join("game")
        .join("common")
        .join("culture")
        .join("cultures");

    let mut records: HashSet<Culture> = HashSet::new();

    process_path(&process_file, &mut records, &gp_buf)?;

    // Insertar cada culture
    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, &record).await?;
    }
    ins_tx.commit().await?;

    println!("Cultures insertados con éxito!");
    Ok(())
}

fn process_file(records: &mut HashSet<Culture>, filepath: &Path) -> Result<(), AppError> {
    // Parse
    let file_cultures = jomini_parser(filepath);

    for culture in file_cultures {
        process_culture(records, culture)?;
    }

    Ok(())
}

fn process_culture(
    records: &mut HashSet<Culture>,
    culture_node: JominiNode,
) -> Result<(), AppError> {
    let nodes = get_block_value(&culture_node);

    let mut parents: Vec<String> = Vec::new();
    let mut traditions: Vec<CultureTradition> = Vec::new();
    let mut color: String = String::new();

    for node in &nodes {
        match true {
            _ if node.key.eq("color") => {
                // todo examples:
                // color = akan (text)
                // color = { 61 109 56 }
                // color = { 0.5 0.5 0.1 }
                // color = { hsv = { 0.6 0.5 0.7 } }    (as parsed)
                match &node.value {
                    JominiValue::Block(og_color_vec) => {
                        // rgb directly
                        if og_color_vec.iter().count() > 1 {
                            let r: f32 = og_color_vec.get(0).unwrap().key.parse()?;
                            let g: f32 = og_color_vec.get(1).unwrap().key.parse()?;
                            let b: f32 = og_color_vec.get(2).unwrap().key.parse()?;
                            color = color_to_hex(r, g, b, ColorType::RGB);
                        }
                        // hsv/rgb
                        else {
                            dbg!(&og_color_vec);
                            let og_color = og_color_vec.get(0).unwrap();
                            let og_color_values = get_block_value(og_color);
                            let a: f32 = og_color_values.get(0).unwrap().key.parse()?;
                            let b: f32 = og_color_values.get(1).unwrap().key.parse()?;
                            let c: f32 = og_color_values.get(2).unwrap().key.parse()?;
                            color = match og_color.key.as_str() {
                                "rgb" => color_to_hex(a, b, c, ColorType::RGB),
                                "hsv" => color_to_hex(a, b, c, ColorType::HSV),
                                _ => String::new(),
                            }
                        }
                    }
                    JominiValue::Scalar(og_color) => {
                        color = og_color.to_string();
                    }
                }
                dbg!(&color);
            }
            _ if node.key.eq("parents") => {
                for parent in get_block_value(node) {
                    parents.push(parent.key);
                }
            }
            _ if node.key.eq("traditions") => {
                for tradition in get_block_value(node) {
                    traditions.push(CultureTradition {
                        key: tradition.key,
                        required_dlc: None,
                        fallback: None,
                    });
                }
            }
            _ if node.key.eq("dlc_tradition") => {
                let node_children = get_block_value(node);
                traditions.push(CultureTradition {
                    key: get_child_value_string(&node_children, "trait").unwrap_or_default(),
                    required_dlc: Some(
                        get_child_value_string(&node_children, "requires_dlc_flag")
                            .unwrap_or("REQUIRED_DLC".to_string()),
                    ),
                    fallback: get_child_value_string(&node_children, "fallback"),
                });
            }
            _ => (),
        }
    }

    records.insert(Culture {
        key: culture_node.key.clone(),
        color,
        creation_date: get_child_value_string(&nodes, "created"),
        name: get_child_value_string(&nodes, "name").unwrap_or(culture_node.key.clone()),
        collective_noun: get_child_value_string(&nodes, "collective_noun")
            .unwrap_or(format!("{}_collective_noun", &culture_node.key)),
        prefix: get_child_value_string(&nodes, "prefix")
            .unwrap_or(format!("{}_prefix", &culture_node.key)),
        ethos: get_child_value_string(&nodes, "ethos").unwrap_or_default(),
        heritage: get_child_value_string(&nodes, "heritage").unwrap_or_default(),
        language: get_child_value_string(&nodes, "language").unwrap_or_default(),
        martial_custom: get_child_value_string(&nodes, "martial_custom").unwrap_or_default(),
        head_determination: get_child_value_string(&nodes, "head_determination")
            .unwrap_or_default(),
        parents,
        traditions,
    });
    Ok(())
}

async fn insert_data(tx: &mut SqliteConnection, record: &Culture) -> Result<(), AppError> {
    let t_cultures_cols = T_COLS_CULTURES.join(", ");
    let t_culture_parents_cols = T_COLS_CULTURE_PARENTS.join(", ");
    let t_culture_traditions_cols = T_COLS_CULTURE_TRADITIONS.join(", ");

    let tc_interrogation = T_COLS_CULTURES.map(|_| "?").join(", ");
    let tct_interrogation = T_COLS_CULTURE_TRADITIONS.map(|_| "?").join(", ");

    let sql = format!("INSERT INTO {T_CULTURES}({t_cultures_cols}) VALUES ({tc_interrogation})");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.key)
        .bind(&record.color)
        .bind(&record.creation_date)
        .bind(&record.name)
        .bind(&record.collective_noun)
        .bind(&record.prefix)
        .bind(&record.ethos)
        .bind(&record.heritage)
        .bind(&record.language)
        .bind(&record.martial_custom)
        .bind(&record.head_determination)
        .execute(&mut *tx)
        .await?;

    for parent in &record.parents {
        let sql =
            format!("INSERT INTO {T_CULTURE_PARENTS}({t_culture_parents_cols}) VALUES (?, ?)");
        if let Err(_e) = sqlx::query(AssertSqlSafe(sql))
            .bind(&record.key)
            .bind(parent)
            .execute(&mut *tx)
            .await
        {
            // Do nothing (para no enguarrar el log) - todo lo suyo sería guardar los triggered_name por la razón con las que se triggean
            //eprintln!("Failed to insert '{}': {}", name, e);
        }
    }

    for tradition in &record.traditions {
        let sql =
            format!("INSERT INTO {T_CULTURE_TRADITIONS}({t_culture_traditions_cols}) VALUES ({tct_interrogation})");
        sqlx::query(AssertSqlSafe(sql))
            .bind(&record.key)
            .bind(&tradition.key)
            .bind(&tradition.required_dlc)
            .bind(&tradition.fallback)
            .execute(&mut *tx)
            .await?;
    }

    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {T_CULTURE_PARENTS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {T_CULTURE_TRADITIONS}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;

    let sql = format!("DELETE FROM {T_CULTURES}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;
    Ok(())
}
