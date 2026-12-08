use std::{
    collections::HashMap,
    fs::{self, DirEntry},
    io::Error,
    path::{Path, PathBuf},
};

use sqlx::{AssertSqlSafe, Pool, Sqlite, SqliteConnection};

use crate::commands::AppError;

const TABLE: &str = "_localization";
const T_COLS: [&str; 3] = ["lang", "key", "value"];

pub async fn seed(language: &str, pool: &Pool<Sqlite>, game_path: &str) -> Result<(), AppError> {
    println!("Seeding LOCALIZATION...");

    let mut del_tx = pool.begin().await?;
    delete_data(&mut del_tx).await?;
    del_tx.commit().await?;

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("localization").join(language);

    let mut localizations: HashMap<String, String> = HashMap::new();

    for dir in gp_buf.read_dir()? {
        process_dir(&mut localizations, dir)?;
    }

    // Processes localizations that have keys inside - transforms them into its calculated values.
    // Tries it ten times (it does it SUPER fast), unless it completes before
    for r in 0..10 {
        let pending: HashMap<String, String> = localizations
            .iter()
            .filter(|l| l.1.contains("[") || l.1.contains("$") || l.1.contains("@"))
            .map(|l| (l.0.clone(), l.1.clone()))
            .collect();

        if pending.is_empty() {
            println!("All localizations processed!");
            break;
        }

        println!("Processing localizations, round {}", r);

        for loc in &pending {
            if let Some(processed_value) = process_loc(&localizations, loc) {
                localizations.insert(loc.0.clone(), processed_value);
            }
        }
    }

    println!("Insertando localizations (puede tardar un rato)...");
    let mut ins_tx = pool.begin().await?;
    for record in localizations {
        insert_data(language, &mut ins_tx, record).await?;
    }
    ins_tx.commit().await?;

    println!("Localizations insertados con éxito!");
    Ok(())
}

fn process_dir(
    localizations: &mut HashMap<String, String>,
    dir: Result<DirEntry, Error>,
) -> Result<(), AppError> {
    if let Ok(dir) = dir {
        if dir.path().is_file() {
            process_file(localizations, dir.path())?;
        } else {
            for dir_entry in dir.path().read_dir()? {
                process_dir(localizations, dir_entry)?;
            }
        }
    }
    Ok(())
}

fn process_file(
    raw_localizations: &mut HashMap<String, String>,
    filepath: PathBuf,
) -> Result<(), AppError> {
    let file = &fs::read_to_string(filepath)?;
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

        // rest trim the number if has one
        let mut rest = rest.trim_start_matches(|c: char| c.is_ascii_digit()).trim();
        // if header (l_english:) rest will be empty, so jumps over it
        if rest.is_empty() {
            continue;
        }

        // Values might have pending comments like "Citadel of Thăng Long" # 昇龍
        // And so finds it by locating the first and next "
        // todo can also be styling? look "#bold"
        rest = rest.strip_prefix('"').unwrap();
        let end = rest.rfind('"').unwrap();
        let value = &rest[..end];

        // cuidado! insert reescribe si hay varios
        if let Some(duplicated) =
            raw_localizations.insert(key.trim().to_string(), value.to_string())
        {
            return Err(AppError::Other(format!("{} already exists", duplicated)));
        }
    }
    Ok(())
}

/**
 * Procesa los keys de una localización: si la puede modificar, la devuelve;
 * si no, devuelve None.
 * Se asume que todas las localizaciones que entran tienen $
 */
fn process_loc(
    localizations: &HashMap<String, String>,
    og_loc: (&String, &String),
) -> Option<String> {
    let mut value = og_loc.1.clone();

    // Remove unnecesary values
    value = remove_icon(&value, "[GetVassalStance( '", "' ).GetTextIcon]");
    value = remove_icon(&value, "[", "_i]");
    value = remove_icon(&value, "@", "!");
    value = remove_icon(&value, "[GetLocalPlayer", "PietyTextIcon]");

    value = replace_dollar_refs(localizations, &value);
    value = replace_get_brackets(localizations, &value, "[GetScheme('", "').GetTypeName]");
    value = replace_get_brackets(localizations, &value, "[GetVassalStance( '", "' ).GetName]");
    value = replace_get_brackets(localizations, &value, "[GetTradeGoodType('", "').GetName]");
    //trade_category_farmed_goods
    value = replace_get_brackets(
        localizations,
        &value,
        "[GetTradeGoodCategory('",
        "').GetNameWithIcon]",
    );
    value = replace_get_brackets(
        localizations,
        &value,
        "[GetTradeGoodCategory('",
        "').GetName]",
    );
    value = replace_get_brackets(
        localizations,
        &value,
        "[GetTrait('",
        "').GetName(GetNullCharacter)]",
    );
    value = replace_get_brackets(
        localizations,
        &value,
        "[GetTrait('",
        "').GetName( GetNullCharacter )]",
    );
    value = replace_get_brackets(
        localizations,
        &value,
        "[GetTrait('",
        "').GetName( GetNullCharacter )]",
    );
    // administrative_government
    value = replace_get_brackets(localizations, &value, "[GetGovernment( '", "' ).GetName]");
    value = replace_get_brackets(localizations, &value, "[GetBuildingType('", "').GetName]");
    value = replace_get_brackets(localizations, &value, "[GetDistrictType('", "').GetName]");

    // todo concept de otros idiomas como [Concept( 'stationed', 'acantonados' )|lE]
    value = replace_concepts(localizations, &value);

    if value.eq(og_loc.1) {
        None
    } else {
        Some(value)
    }
}

/**
 * Tries to modify all $keys$ with an actual value
 */
fn replace_dollar_refs(localizations: &HashMap<String, String>, og_value: &str) -> String {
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
        match localizations.get(key) {
            Some(found) => new_value.push_str(&found),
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
fn replace_concepts(localizations: &HashMap<String, String>, input: &str) -> String {
    let mut new_value = String::new();
    let mut rest = input;

    while let Some(start) = rest.find('[') {
        new_value.push_str(&rest[..start]); // all antes de [ (no incluido)
        let after = &rest[start + 1..]; // all después de [ (no incluido)

        // Si no encuentra el ] de cierre, simplemente devuelve el value como está
        let Some(end) = after.find(']') else {
            new_value.push_str(&rest[start..]);
            return new_value;
        };

        let raw_key = &after[..end]; // all entre [ y ], no incluidos
        let token = &rest[start..start + end + 2]; // everything inside [asdf|e]

        // Og hacía los lowercase (|e) y los uppercase (|E) diferentes, pero siempre en mayúscula queda bien
        let replacement = if let Some(key) = raw_key.strip_suffix("|e") {
            localizations.get(&format!("game_concept_{}", key))
        } else if let Some(key) = raw_key.strip_suffix("|E") {
            localizations.get(&format!("game_concept_{}", key))
        } else {
            None
        };

        new_value.push_str(replacement.as_deref().unwrap_or(&token.to_string()));
        rest = &after[end + 1..];
    }

    new_value.push_str(rest);
    new_value
}

/**
 * Tries to modify all [function('key').function] with actual values
 */
fn replace_get_brackets(
    localizations: &HashMap<String, String>,
    input: &str,
    prefix: &str,
    suffix: &str,
) -> String {
    let mut new_value = String::new();
    let mut rest = input; // [GetVassalStance( 'zealot' ).GetTextIcon][GetVassalStance( 'zealot' ).GetName] Vassal Levy Contribution

    while let Some(start) = rest.find(prefix) {
        new_value.push_str(&rest[..start]); // ""
        let candidate = &rest[start..]; // [GetVassalStance( 'zealot' ).GetTextIcon][GetVassalStance( 'zealot' ).GetName] Vassal Levy Contribution

        // Si no encuentra ] de cierre, simplemente devuelve el value como está
        let Some(end) = candidate.find(']') else {
            new_value.push_str(candidate);
            return new_value;
        };

        let token = &candidate[..=end]; // [GetVassalStance( 'zealot' ).GetTextIcon] (estamos buscando .GetName)

        // first tries to get the replacement in simple key and then as game_concept just in case
        let replacement = token
            .strip_prefix(prefix)
            .and_then(|t| t.strip_suffix(suffix)) // e.g. trade_good_wood
            .and_then(|key| {
                localizations
                    .get(key)
                    .or_else(|| localizations.get(&format!("game_concept_{}", key)))
                    .or_else(|| localizations.get(&format!("trait_{}", key)))
            })
            .map(|l| l.as_str());

        new_value.push_str(replacement.unwrap_or(token));
        rest = &candidate[end + 1..];
    }

    new_value.push_str(rest);
    new_value
}

/**
 * Removes the [prefix( 'whatever' ).GetTextIcon]
 */
fn remove_icon(input: &str, prefix: &str, suffix: &str) -> String {
    let mut new_value = String::new();
    let mut rest = input; // [GetVassalStance( 'zealot' ).GetTextIcon][GetVassalStance( 'zealot' ).GetName] Vassal Levy Contribution

    while let Some(start) = rest.find(prefix) {
        new_value.push_str(&rest[..start]); // ""
        let candidate = &rest[start..]; // [GetVassalStance( 'zealot' ).GetTextIcon][GetVassalStance( 'zealot' ).GetName] Vassal Levy Contribution

        // Si no encuentra el símbolo de cierre, simplemente devuelve el value como está
        let Some(end) = candidate.find(suffix.chars().last().unwrap()) else {
            new_value.push_str(candidate);
            return new_value;
        };

        let token = &candidate[..=end]; // [GetVassalStance( 'zealot' ).GetTextIcon]

        // if token is not the one wanted to dissapear, pushes it
        if !token.ends_with(suffix) {
            new_value.push_str(token);
        }
        rest = &candidate[end + 1..]; // [GetVassalStance( 'zealot' ).GetName] Vassal Levy Contribution
    }

    new_value.push_str(rest);
    new_value
}

async fn insert_data(language: &str, tx: &mut SqliteConnection, loc: (String, String)) -> Result<(), AppError> {
    let t_loc_cols = T_COLS.join(", ");
    let sql = format!("INSERT INTO {TABLE}({t_loc_cols}) VALUES (?, ?, ?)");
    sqlx::query(AssertSqlSafe(sql))
        .bind(language)
        .bind(loc.0)
        .bind(loc.1)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

async fn delete_data(tx: &mut SqliteConnection) -> Result<(), AppError> {
    let sql = format!("DELETE FROM {TABLE}");
    sqlx::query(AssertSqlSafe(sql)).execute(&mut *tx).await?;
    Ok(())
}
