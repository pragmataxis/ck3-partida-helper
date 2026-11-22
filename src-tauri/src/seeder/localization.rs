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

    let files = [
        "buildings_l_english.yml",
        "holdings_l_english.yml",
        "regular_buildings_l_english.yml",
        "resource_buildings_l_english.yml",
        "duchy_office_buildings_l_english.yml",
        "duchy_special_districts_l_english.yml",
        "great_district_buildings_l_english.yml",
        "holding_district_buildings_l_english.yml",
        "trade_post_buildings_l_english.yml"
    ];

    let mut raw_localizations: Vec<Localization> = Vec::new();

    for filename in files {
        process_file(&mut raw_localizations, gp_buf.join(filename));
    }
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
                        process_file(&mut raw_localizations, dir_entry_dlc.path());
                    } else {
                        for file in dir_entry_dlc
                            .path()
                            .read_dir()
                            .expect("Error reading localization dlc inside directory")
                        {
                            if let Ok(file) = file {
                                process_file(&mut raw_localizations, file.path());
                            }
                        }
                    }
                }
            }
        }
    }

    // todo - algunos quedan con placeholders porque claro, a la primera no están todos. hacerlo dos veces sería poco efectivo
    // como son pocos lo voy a dejar así y meterlos a mano, pero lo suyo sería cambiarlo
    for loc in process_localizations(raw_localizations) {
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

fn process_localizations(raw: Vec<Localization>) -> Vec<Localization> {
    let mut localizations = Vec::new();
    for raw_loc in &raw {
        // Si encuentra un $ en el value
        if let Some(start) = raw_loc.value.find('$') {
            // guarda lo anterior al $
            let beggining = &raw_loc.value[..start];

            let rest = &raw_loc.value[start + 1..];
            if let Some(end) = rest.find('$') {
                let key = &rest[..end];
                // Si encuentra el key, modifica el value original y lo inserta
                if let Some(found) = raw.iter().find(|l| l.key.eq(key)) {
                    localizations.push(Localization {
                        key: raw_loc.key.clone(),
                        value: beggining.to_string() + &found.value + &rest[end + 1..],
                    });
                }
                // Si no, inserta el value original sin más
                else {
                    localizations.push(raw_loc.clone());
                }
            } else {
                panic!("Este loc tiene un value con $ sin final! {:?}", raw_loc);
            }
        } else {
            localizations.push(raw_loc.clone());
        }
    }
    localizations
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
