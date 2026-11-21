use std::path::{Path, PathBuf};

use sqlx::{AssertSqlSafe, Pool, Sqlite};

use crate::seeder::{get_scalar_value, jomini_parser, JominiNode};

const T_SCRIPT_VALUES: &str = "_script_values";
const T_COLS_SCRIPT_VALUES: [&str; 3] = ["tipo", "name", "value"];

#[derive(Debug)] // para debuggear con :?
struct ScriptValue {
    tipo: String,
    name: String,
    value: f64,
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) {
    delete_data(pool).await;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("script_values");

    let files = [
        "00_building_values.txt",
        "00_resource_building_values.txt",
        "district_values.txt",
        "regular_building_values.txt",
        "gdp_trade_post_building_values.txt",
        "00_tribal_resource_building_values.txt",
        //"03_dlc_fp2_script_values.txt"
    ];

    let mut records: Vec<ScriptValue> = Vec::new();

    for filename in files {
        let tipo = filename.strip_suffix(".txt").unwrap();
        process_file(&mut records, tipo, gp_buf.join(filename)).await;
    }

    // Insertar cada script_value
    for record in records {
        insert_data(pool, &record).await;
    }

    println!("Script values insertados con éxito");
}

async fn process_file(records: &mut Vec<ScriptValue>, tipo: &str, filepath: PathBuf) {
    // Parse
    let file_script_values = jomini_parser(filepath);

    // Process
    for script_value_node in file_script_values {
        // Both @ and not @ keys must be saved, but only those whose value is not a block
        if !get_scalar_value(&script_value_node).is_empty() {
            process_script_value(records, tipo, script_value_node);
        }
    }
}

fn process_script_value(records: &mut Vec<ScriptValue>, tipo: &str, script_value_node: JominiNode) {
    let mut value: f64 = 0.0;

    let name = script_value_node
            .key
            .strip_prefix("@")
            .unwrap_or(&script_value_node.key)
            .to_string();

    // Si está duplicado (puede pasar porque uno tenga @ y otro no, como low_maa_damage_tier_1 = @low_maa_damage_tier_1)
    // Sigue con el siguiente
    if records.iter().find(|r| {r.name.eq(&name)}).is_some() {
        return;
    }

    let scalar = get_scalar_value(&script_value_node);
    value = scalar
        .parse::<f64>()
        .unwrap_or_else(|_e| calculate_value(&records, scalar));


    records.push(ScriptValue {
        tipo: String::from(tipo),
        name: name,
        value: value,
    });
}

const OPERATORS: [char; 4] = ['+', '-', '*', '/'];

// values can be
// - simple values like "-0.2"
// - simple references like @low_maa_pursuit_tier_1
// - one reference with brackets like @[normal_advantage_base]
// - a simple operation like @[normal_levy_tier_1 + normal_levy_scale_addition_per_tier]
// - a complex operation like @[cheap_cost_tier_2 + 3*3*cheap_cost_scale_addition_per_tier*building_cost_scaling_modifier_cheap + 0]
//          ↑ im gonna act as if these are split with spaces to indicate the order of calculation
fn calculate_value(records: &Vec<ScriptValue>, raw_scalar: String) -> f64 {
    let scalar = if let Some(stripped) = raw_scalar.strip_prefix("@[") {
        stripped.strip_suffix(']').unwrap_or(stripped)
    } else if let Some(stripped) = raw_scalar.strip_prefix('@') {
        stripped
    } else {
        &raw_scalar
    };

    let tokens = scalar.split_whitespace();

    let mut total: f64 = 0.0;
    let mut next_operator = ' ';

    for token in tokens {
        if token.len() == 1 && token.contains(OPERATORS) {
            next_operator = token
                .parse()
                .expect("No se ha podido convertir el token a operador");
        } 
        // Cuidado! los valores float negativos también serían token.contains(OPERATORS)
        // hace falta comprobar que no sea un valor f64
        else if token.contains(OPERATORS) && token.parse::<f64>().is_err() {
            // por si cosas como 3*3*normal_cost_scale_addition_per_tier*building_cost_scaling_modifier_normal
            let mut calculated_token = 0.0;
            let mut next_calculated_operator = ' ';
            for operation_token in token.split_inclusive(OPERATORS) {
                if operation_token.contains(OPERATORS) {
                    if let Some((i, last)) = operation_token.char_indices().next_back() {
                        calculated_token = calculate(
                            next_calculated_operator,
                            calculated_token,
                            get_actual_value(records, &operation_token[..i]),
                        );
                        next_calculated_operator = last;
                    }
                }
                // El último token no tiene operator
                else {
                    calculated_token = calculate(
                        next_calculated_operator,
                        calculated_token,
                        get_actual_value(records, operation_token),
                    );
                }
            }
            total = calculate(next_operator, total, calculated_token);
            // No se guarda next_operator porque se guarda en la iteración siguiente (es un token standalone)
        } else {
            total = calculate(next_operator, total, get_actual_value(records, token));
            // No se guarda next_operator porque se guarda en la iteración siguiente (es un token standalone)
        }
    }

    total
}

fn get_actual_value(records: &Vec<ScriptValue>, potential_key: &str) -> f64 {
    if let Ok(value) = potential_key.parse::<f64>() {
        value
    } else {
        records
            .iter()
            .find(|r| r.name == potential_key)
            .expect(&format!("Error al buscar el valor de {}", &potential_key))
            .value
    }
}

fn calculate(operator: char, total: f64, value: f64) -> f64 {
    match operator {
        '+' => {
            return total + value;
        }
        '-' => {
            return total - value;
        }
        '*' => {
            return total * value;
        }
        '/' => {
            return total / value;
        }
        // En un principio sólo puede ir vacío la primera vez
        _ => {
            return value;
        }
    }
}

// todo
async fn insert_data(pool: &Pool<Sqlite>, record: &ScriptValue) {
    let t_script_values_cols = T_COLS_SCRIPT_VALUES.join(", ");

    let sql = format!("INSERT INTO {T_SCRIPT_VALUES}({t_script_values_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(&record.tipo)
        .bind(&record.name)
        .bind(&record.value)
        .execute(pool)
        .await
        .expect("Error al insertar script value");
}

async fn delete_data(pool: &Pool<Sqlite>) {
    let sql = format!("DELETE FROM {T_SCRIPT_VALUES}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("Error al eliminar script values");
}

// todo: tomar texto de localización
