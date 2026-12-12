use std::path::{Path};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::{commands::AppError, parser::{JominiNode, get_scalar_value, jomini_parser}};

const T_SCRIPT_VALUES: &str = "_script_values";
const T_COLS_SCRIPT_VALUES: [&str; 3] = ["tipo", "name", "value"];

// todo quitar expect y unwrap

#[derive(Debug)] // para debuggear con :?
struct ScriptValue {
    tipo: String,
    name: String,
    value: f64,
}

#[derive(Debug, Clone)]
struct ScriptValueFailed {
    discarded_reason: String, // Reason it is discarded; if empty on trying again, tries again
    tipo: String,
    name: String,
    value: String,
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding SCRIPT VALUES...");

    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf_base = gp.join("game").join("common");

    let mut records: Vec<ScriptValue> = Vec::new();
    let mut failed_values: Vec<ScriptValueFailed> = Vec::new();

    // script values directory
    let gp_buf = gp_buf_base.join("script_values");
    for dir_entry in gp_buf.read_dir()?
    {
        if let Ok(dir_entry) = dir_entry {
            if dir_entry.path().is_file() {
                failed_values.append(&mut process_file(&mut records, &dir_entry.path())?);
            } else {
                for file in dir_entry
                    .path()
                    .read_dir()?
                {
                    if let Ok(file) = file {
                        failed_values.append(&mut process_file(&mut records, &file.path())?);
                    }
                }
            }
        }
    }

    // File specific values
    let file = gp_buf_base.join("buildings").join("great_district_buildings").join("republic_great_plaza_district_buildings.txt");
    failed_values.append(&mut process_file(&mut records, &file)?);

    // Failed values conocidos:
    // low_camp_temperament_value y high_camp_temperament_value tienen un valor raro
    for failed_value in failed_values {
        println!("Intentado pero NO encontrado: {}", &failed_value.name);
    }

    // Insertar cada script_value
    let mut ins_tx = pool.begin().await?;
    for record in records {
        insert_data(&mut ins_tx, &record).await?;
    }
    ins_tx.commit().await?;

    println!("Script values insertados con éxito");
    Ok(())
}

fn process_file(records: &mut Vec<ScriptValue>, filepath: &Path) -> Result<Vec<ScriptValueFailed>, AppError> {
    if filepath
        .extension()
        .expect("Error al tomar la extensión del archivo")
        .eq("txt")
    {
        let try_later = &mut Vec::new();

        // Parse
        let file_script_values = jomini_parser(&filepath);

        // Process
        let tipo = filepath
            .file_prefix()
            .expect("Error al quitar la extensión de archivo")
            .to_str()
            .unwrap();
        for script_value_node in file_script_values {
            // Both @ and not @ keys must be saved, but only those whose value is not a block
            if !get_scalar_value(&script_value_node).is_empty() {
                process_script_value(records, try_later, tipo, script_value_node);
            }
        }

        // Tras leer el archivo completo, intenta insertarlos de nuevo, en caso de que ahora sí existan los sustitutos de sus valores
        // Si lo consigue, los añade a records
        // Si no, los añade a failed_values
        let mut failed_values = Vec::new();
        for again in try_later {
            let value_again = calculate_value(records, again.value.clone());
            if value_again.is_some() {
                records.push(ScriptValue {
                    tipo: again.tipo.clone(),
                    name: again.name.clone(),
                    value: value_again.unwrap(),
                });
            } else {
                failed_values.push(again.clone());
            }
        }
        return Ok(failed_values);
    } else {
        Ok(Vec::new())
    }
}

/**
 * Procesa los valores que va encontrando.
 * Si el procesado va bien los mete en records
 * y si van mal, los guarda en try_later.
 */
fn process_script_value(
    records: &mut Vec<ScriptValue>,
    try_later: &mut Vec<ScriptValueFailed>,
    tipo: &str,
    script_value_node: JominiNode,
) {
    let value: Option<f64>;
    let name = script_value_node
        .key
        .strip_prefix("@")
        .unwrap_or(&script_value_node.key)
        .to_string();

    // Si está duplicado (puede pasar porque uno tenga @ y otro no, como low_maa_damage_tier_1 = @low_maa_damage_tier_1)
    // Lo guarda como descartado y sigue con el siguiente
    if records.iter().find(|r| r.name.eq(&name)).is_some() {
        try_later.push(ScriptValueFailed {
            discarded_reason: String::from("duplicated"),
            tipo: tipo.to_string(),
            name: name,
            value: get_scalar_value(&script_value_node),
        });
        return;
    }

    let scalar = get_scalar_value(&script_value_node);
    value = scalar
        .parse::<f64>()
        .and_then(|p| Ok(Some(p)))
        .unwrap_or_else(|_e| calculate_value(records, scalar.clone()));

    if value.is_some() {
        records.push(ScriptValue {
            tipo: String::from(tipo),
            name: name,
            value: value.unwrap(),
        });
    } else {
        try_later.push(ScriptValueFailed {
            discarded_reason: String::new(), // not discarded yet, will try again
            tipo: tipo.to_string(),
            name: name,
            value: scalar,
        });
    }
}

const OPERATORS: [char; 4] = ['+', '-', '*', '/'];

// values can be
// - simple values like "-0.2"
// - simple references like @low_maa_pursuit_tier_1
// - one reference with brackets like @[normal_advantage_base]
// - a simple operation like @[normal_levy_tier_1 + normal_levy_scale_addition_per_tier]
// - a complex operation like @[cheap_cost_tier_2 + 3*3*cheap_cost_scale_addition_per_tier*building_cost_scaling_modifier_cheap + 0]
//          ↑ im gonna act as if these are split with spaces to indicate the order of calculation
fn calculate_value(records: &Vec<ScriptValue>, raw_scalar: String) -> Option<f64> {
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
                        let actual_value = get_actual_value(records, &operation_token[..i]);
                        if actual_value.is_none() {
                            return None;
                        };
                        calculated_token = calculate(
                            next_calculated_operator,
                            calculated_token,
                            actual_value.unwrap(),
                        );
                        next_calculated_operator = last;
                    }
                }
                // El último token no tiene operator
                else {
                    let actual_value = get_actual_value(records, operation_token);
                    if actual_value.is_none() {
                        return None;
                    };
                    calculated_token = calculate(
                        next_calculated_operator,
                        calculated_token,
                        actual_value.unwrap(),
                    );
                }
            }
            total = calculate(next_operator, total, calculated_token);
            // No se guarda next_operator porque se guarda en la iteración siguiente (es un token standalone)
        } else {
            let actual_value = get_actual_value(records, token);
            if actual_value.is_none() {
                return None;
            };
            total = calculate(next_operator, total, actual_value.unwrap());
            // No se guarda next_operator porque se guarda en la iteración siguiente (es un token standalone)
        }
    }

    Some(total)
}

fn get_actual_value(records: &Vec<ScriptValue>, potential_key: &str) -> Option<f64> {
    match true {
        _ if let Ok(value) = potential_key.parse::<f64>() => Some(value),
        _ if potential_key.eq("yes") => {
            Some(1.0) // true
        }
        _ => records
            .iter()
            .find(|r| r.name == potential_key)
            .map(|r| r.value),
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

/**
 * Si algún valor está repetido, lo ignora y sigue adelante.
 */
async fn insert_data(tx: &mut SqliteConnection, record: &ScriptValue) -> Result<(), AppError> {
    // No nos interesan los ai values, en un principio
    if !&record.name.starts_with("ai_") {
        let t_script_values_cols = T_COLS_SCRIPT_VALUES.join(", ");
        let sql = format!("INSERT INTO {T_SCRIPT_VALUES}({t_script_values_cols}) VALUES (?, ?, ?)");
        if let Err(_e) = sqlx::query(AssertSqlSafe(sql))
            .bind(&record.tipo)
            .bind(&record.name)
            .bind(&record.value)
            .execute(&mut *tx)
            .await
        {
            // Do nothing - que haya keys repetidas es lo esperable. 
            // eprintln!("Failed to insert '{}': {}", &record.name, e);
        }
    }
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {T_SCRIPT_VALUES}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *tx)
        .await?;
    Ok(())
}
