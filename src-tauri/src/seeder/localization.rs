use std::{
    fs,
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite};

const TABLE: &str = "_localization";
const T_COLS: [&str; 3] = ["lang", "key", "value"];

#[derive(Debug, Clone)]
struct Localization {
    key: String,
    value: String,
}

pub async fn seed(pool: &Pool<Sqlite>, game_path: &str) {
    println!("Seeding LOCALIZATION...");

    // Clean existing data to re-seed
    delete_data(pool).await;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("localization").join("english");

    let mut localizations: Vec<Localization> = Vec::new();

    let files = [
        // Core
        "core_l_english.yml",
        "game_concepts_l_english.yml",
        //"map_items_l_english.yml",
        // Localizaciones de buildings, districts y holdings
        "buildings_l_english.yml",
        "holdings_l_english.yml",
        "regular_buildings_l_english.yml",
        "resource_buildings_l_english.yml",
        "duchy_office_buildings_l_english.yml",
        "duchy_special_districts_l_english.yml",
        "great_district_buildings_l_english.yml",
        "holding_district_buildings_l_english.yml",
        "trade_post_buildings_l_english.yml",
    ];
    for filename in files {
        process_file(&mut localizations, gp_buf.join(filename));
    }

    // Localizaciones de DLCs
    for dlc_dir in gp_buf
        .join("dlc")
        .read_dir()
        .expect("Error reading localization dlc directory")
    {
        if let Ok(dir_entry) = dlc_dir {
            for dir_entry_dlc in dir_entry
                .path()
                .read_dir()
                .expect("Error reading dir_entry")
            {
                if let Ok(dir_entry_dlc) = dir_entry_dlc {
                    if dir_entry_dlc.path().is_file() {
                        process_file(&mut localizations, dir_entry_dlc.path());
                    } else {
                        for file in dir_entry_dlc
                            .path()
                            .read_dir()
                            .expect("Error reading localization dlc inside directory")
                        {
                            if let Ok(file) = file {
                                process_file(&mut localizations, file.path());
                            }
                        }
                    }
                }
            }
        }
    }

    // Localizaciones de modifiers
    for dlc_dir in gp_buf
        .join("modifiers")
        .read_dir()
        .expect("Error reading localization modifiers directory")
    {
        if let Ok(dir_entry) = dlc_dir {
            process_file(&mut localizations, dir_entry.path());
        }
    }

    // Processes localizations that have keys inside - transforms them into its calculated values.
    // Tries it thrice (it does it fast if requires more), unless it completes before
    for r in 0..3 {
        let pending: Vec<usize> = localizations
            .iter()
            .enumerate()
            .filter(|(_, l)| l.value.contains('$') || l.value.to_lowercase().contains("|e]"))
            .map(|(i, _)| i)
            .collect();
        if pending.is_empty() {
            println!("All localizations processed!");
            break;
        }

        println!("Processing pending localizations, round {}", r);

        for i in pending {
            if let Some(processed) = process_loc(&localizations, &localizations[i]) {
                localizations[i].value = processed.value;
            }
        }
    }

    println!("Insertando localizations (puede tardar un rato)...");
    for loc in localizations {
        insert_data(pool, loc).await;
    }

    println!("Localizations insertados con éxito!")
}

fn process_file(raw_localizations: &mut Vec<Localization>, filepath: PathBuf) {
    let file = &fs::read_to_string(filepath).expect("Error al leer el archivo");
    let content = file.trim_start_matches('\u{feff}'); // por si es utf-8 con bom
    for line in content.lines() {
        let line = line.trim();
        // skip empty and comment lines
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // key = key
        // rest = 0 value
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };

        // No nos interesan los valores de las descripciones, de momento
        if key.to_lowercase().contains("_desc") || key.to_lowercase().contains(".desc") {
            continue;
        }

        // rest trim the number
        let mut rest = rest.trim_start_matches(|c: char| c.is_ascii_digit()).trim();
        // if header (l_english:) rest will be empty, so jumps over it
        if rest.is_empty() {
            continue;
        }

        // Values might have pending comments like "Citadel of Thăng Long" # 昇龍
        // And so finds it by locating the first and next "
        rest = rest.strip_prefix('"').unwrap();
        let end = rest.rfind('"').unwrap();
        let value = &rest[..end];

        raw_localizations.push(Localization {
            key: key.trim().to_string(),
            value: value.to_string(),
        });
    }
}

/**
 * Procesa los keys ($key$ o [nombre|e/E]) de una localización: si la puede modificar, la devuelve;
 * si no, devuelve None.
 * Se asume que todas las localizaciones que entran tienen $
 */
fn process_loc(localizations: &Vec<Localization>, og_loc: &Localization) -> Option<Localization> {
    let mut value = og_loc.value.clone();

    value = replace_dollar_refs(&value, localizations);
    value = replace_concepts(&value, localizations);

    if value.eq(&og_loc.value) {
        None
    } else {
        Some(Localization {
            key: og_loc.key.clone(),
            value,
        })
    }
}

/**
 * Tries to modify all $keys$ with an actual value
 */
fn replace_dollar_refs(og_value: &str, localizations: &[Localization]) -> String {
    let mut new_value = String::new();
    let mut rest = og_value;

    while let Some(start) = rest.find('$') {
        new_value.push_str(&rest[..start]);
        let after = &rest[start + 1..];

        let Some(end) = after.find('$') else {
            new_value.push_str(&rest[start..]);
            return new_value;
        };

        let key = &after[..end];
        match localizations.iter().find(|l| l.key == key) {
            Some(found) => new_value.push_str(&found.value),
            None => {
                new_value.push('$');
                new_value.push_str(key);
                new_value.push('$');
            }
        }
        rest = &after[end + 1..];
    }

    new_value.push_str(rest);
    new_value
}

/**
 * Tries to modify all [concept|e]/[concept|E] with actual values
 */
fn replace_concepts(input: &str, localizations: &[Localization]) -> String {
    let mut new_value = String::new();
    let mut rest = input;

    while let Some(start) = rest.find('[') {
        new_value.push_str(&rest[..start]);
        let after = &rest[start + 1..];

        // Si no encuentra el ] de cierre, simplemente devuelve el value como está
        let Some(end) = after.find(']') else {
            new_value.push_str(&rest[start..]);
            return new_value;
        };

        let raw_key = &after[..end];
        let token = &rest[start..start + end + 2]; // everything inside [asdf|e]

        // Og remplazaba los lowercase como lowercase, pero de momento se va a hacer normal (queda bien)
        let replacement = if let Some(key) = raw_key.strip_suffix("|e") {
            //find_concept(key, localizations).map(|v| v.to_lowercase())
            find_concept(key, localizations).map(|v| v.to_string())
        } else if let Some(key) = raw_key.strip_suffix("|E") {
            find_concept(key, localizations).map(|v| v.to_string())
        } else {
            None // vg. [name]
        };

        new_value.push_str(replacement.as_deref().unwrap_or(token));
        rest = &after[end + 1..];
    }

    new_value.push_str(rest);
    new_value
}

fn find_concept<'a>(key: &str, localizations: &'a [Localization]) -> Option<&'a str> {
    let search = format!("game_concept_{}", key);
    localizations
        .iter()
        .find(|l| l.key == search)
        .map(|l| l.value.as_str())
}

async fn insert_data(pool: &Pool<Sqlite>, loc: Localization) {
    let t_loc_cols = T_COLS.join(", ");
    let sql = format!("INSERT INTO {TABLE}({t_loc_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind("english")
        .bind(loc.key)
        .bind(loc.value)
        .execute(pool)
        .await
        .expect("Error al insertar localización");
}

async fn delete_data(pool: &Pool<Sqlite>) {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .expect("Error al eliminar localizaciones");
}
