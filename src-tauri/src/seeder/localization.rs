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

    // Processes localizations that have keys inside - transforms them into its calculated values.
    // Tries it ten times (does it super fast), unless it completes before
    for r in 0..10 {
        let pending: Vec<usize> = localizations
            .iter()
            .enumerate()
            .filter(|(_, l)| l.value.contains('$'))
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

    // todo - algunos quedan con placeholders porque claro, a la primera no están todos. hacerlo dos veces sería poco efectivo
    // como son pocos lo voy a dejar así y meterlos a mano, pero lo suyo sería cambiarlo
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
        if key.to_lowercase().contains("_desc") || key.to_lowercase().contains(".desc"){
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
 * Procesa una localización: si la puede modificar, la devuelve;
 * si no, devuelve None.
 * Se asume que todas las localizaciones que entran tienen $
 */
fn process_loc(localizations: &Vec<Localization>, loc: &Localization) -> Option<Localization> {
    if let Some(start) = loc.value.find('$') {
        // guarda lo anterior al $
        let beggining = &loc.value[..start];

        let rest = &loc.value[start + 1..];
        if let Some(end) = rest.find('$') {
            let key = &rest[..end];
            // Si encuentra el key, modifica el value original
            // Si no, no hace nada, lo deja como está
            if let Some(found) = localizations.iter().find(|l| l.key.eq(key)) {
                let value = beggining.to_string() + &found.value + &rest[end + 1..];
                return Some(Localization {
                    key: key.to_string(),
                    value: value,
                });
            }
        } else {
            panic!("Este loc tiene un value $ sin final! {:?}", loc);
        }
    } else {
        panic!("Este loc no tiene un value con $! {:?}", loc);
    }
    None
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
