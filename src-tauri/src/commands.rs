use std::{collections::HashMap, num::ParseFloatError, path::Path, sync::RwLock};

use image_dds::error::CreateImageError;
use serde::{Deserialize, Serialize, Serializer};
use sqlx::sqlite::SqlitePoolOptions;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_store::StoreExt;

use crate::{parser::{
    buildings as BuildingSeeder, colors as ColorSeeder, cultures as CultureSeeder,
    districts as DistrictSeeder, doctrine_parameters as DoctrineParameterSeeder,
    dynasty_perks as DynastyPerksSeeder, government_flags as GovernmentFlagsSeeder,
    holdings as HoldingSeeder, innovation_parameters as InnovationParameterSeeder,
    localization as LocalizationSeeder, pillar_parameters as PillarParameterSeeder,
    script_values as ScriptValueSeeder, tenet_parameters as TenetParameterSeeder,
    terrains as TerrainSeeder, traditions as TraditionsSeeder,
}, utils::icon_utils::{check_rel_path, dds_to_png, get_icons_path}};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
// ? operator is shorthand for “if this is an Err, return early with that error

/**
 * Checks if the given path exists, and if it does, checks if it is specifically the game path.
 */
#[tauri::command]
pub fn check_game_path(game_path: &str) -> bool {
    let mut mut_game_path = String::from(game_path);
    if Path::new(&game_path).exists() {
        mut_game_path = if mut_game_path.ends_with("/") {
            mut_game_path
        } else {
            mut_game_path + "/"
        };
        mut_game_path += "clausewitz_branch.txt";
        return Path::new(&mut_game_path).exists();
    }
    return false;
}

#[derive(Deserialize)]
pub struct Seedings {
    localization: bool,
    script_values: bool,
    parameters: bool,
    holdings_districts_buildings: bool,
    cultures: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)] // devuelve tal cual el mensaje de error
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Regex(#[from] regex::Error),
    #[error(transparent)]
    SQLx(#[from] sqlx::Error),
    #[error(transparent)]
    ParseFloatError(#[from] ParseFloatError),
    #[error(transparent)]
    ReadImageError(#[from] image_dds::ddsfile::Error),
    #[error(transparent)]
    CreateImageError(#[from] CreateImageError),
    #[error(transparent)]
    ImageError(#[from] image_dds::image::ImageError),
    #[error("{0}")]
    Other(String),
}

// Explicit implementation instead of derive(Serialize)
// to handle io error
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

/**
 * "Seeds", fills the seed tables in the database with game file info.
 */
#[tauri::command]
pub async fn do_seeding(app: AppHandle, seedings: Seedings) -> Result<(), AppError> {
    let Ok(store) = app.store("store.json") else {
        return Err(AppError::Other("Error al recuperar el store".to_string()));
    };
    let Some(game_path) = store
        .get("game-path")
        .and_then(|v| v.as_str().map(String::from))
    else {
        return Err(AppError::Other(
            "Failed to get game-path from store".to_string(),
        ));
    };
    let language: String = store
        .get("language")
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or(String::from("english"));

    // No sirve sqlite:partidahelper.db porque toma la ruta src-tauri/
    let app_config_dir = app.path().app_config_dir().unwrap();
    let db_path = app_config_dir.join("partidahelper.db");
    println!("App path: {:?}", db_path); // DEBUG

    // Limpieza de caché de iconos
    clear_dds_cache(&app);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_path.to_str().unwrap())
        .await?;

    if seedings.script_values {
        ColorSeeder::seed(&pool, &game_path).await?;
        ScriptValueSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.parameters {
        TerrainSeeder::seed(&pool, &game_path).await?;
        TenetParameterSeeder::seed(&pool, &game_path).await?;
        DoctrineParameterSeeder::seed(&pool, &game_path).await?;
        PillarParameterSeeder::seed(&pool, &game_path).await?;
        InnovationParameterSeeder::seed(&pool, &game_path).await?;
        GovernmentFlagsSeeder::seed(&pool, &game_path).await?;
        DynastyPerksSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.holdings_districts_buildings {
        HoldingSeeder::seed(&pool, &game_path).await?;
        DistrictSeeder::seed(&pool, &game_path).await?;
        BuildingSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.cultures {
        TraditionsSeeder::seed(&pool, &game_path).await?;
        CultureSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.localization {
        LocalizationSeeder::seed(&language, &pool, &game_path).await?;
    }

    println!("Seeding finalizado con éxito");

    Ok(())
}

// RwLock - read-write lock allows for any number of read acceses 
// but only one write thread and no read ones.
// vs Mutex: locks both read and write to one time each
#[derive(Default)]
pub struct IconsCache(RwLock<HashMap<String, Vec<u8>>>);

pub fn load_icon(app: &AppHandle, path: &str) -> Result<Vec<u8>, AppError>{
    let rel_path = check_rel_path(path)?;
    
    // Any non-UTF-8 sequences are replaced with U+FFFD REPLACEMENT CHARACTER (�)
    // To normalize entries
    let key = rel_path.to_string_lossy().replace("\\", "/");

    let cache = app.state::<IconsCache>();
    if let Some(cached) = cache.0.read().unwrap().get(&key) {
        return Ok(cached.clone());
    }

    let icon = get_icons_path(app)?.join(&rel_path);
    if !icon.is_file(){
        return Err(AppError::Other(format!("Icon not found: {}", &key)));
    }

    let png = dds_to_png(&icon)?;
    cache.0.write().unwrap().insert(key, png.clone());
    Ok(png)
}

fn clear_dds_cache(app: &AppHandle) {
    let cache = app.state::<IconsCache>();
    cache.0.write().unwrap().clear();
}