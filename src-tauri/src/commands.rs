use std::path::Path;

use serde::{Deserialize, Serialize, Serializer};
use sqlx::sqlite::SqlitePoolOptions;
use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;

use crate::parser::{
    buildings as BuildingSeeder, districts as DistrictSeeder,
    doctrine_parameters as DoctrineParameterSeeder, government_flags as GovernmentFlagsSeeder,
    holdings as HoldingSeeder, innovation_parameters as InnovationParameterSeeder,
    localization as LocalizationSeeder, pillar_parameters as PillarParameterSeeder,
    script_values as ScriptValueSeeder, tenet_parameters as TenetParameterSeeder,
    terrains as TerrainSeeder, tradition_parameters as TraditionParameterSeeder,
    dynasty_perks as DynastyPerksSeeder
};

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
    terrains: bool,
    tenet_parameters: bool,
    doctrine_parameters: bool,
    tradition_parameters: bool,
    pillar_parameters: bool,
    innovation_parameters: bool,
    government_flags: bool,
    dynasty_perks: bool,
    holdings: bool,
    districts: bool,
    buildings: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)] // devuelve tal cual el mensaje de error
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Regex(#[from] regex::Error),
    #[error(transparent)]
    SQLx(#[from] sqlx::Error),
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
        .and_then(|v| v.as_str().map(String::from)) else {
        return Err(AppError::Other("Failed to get game-path from store".to_string()));
        };
    let language: String = store
        .get("language")
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or(String::from("english"));

    // No sirve sqlite:partidahelper.db porque toma la ruta src-tauri/
    let app_config_dir = app.path().app_config_dir().unwrap();
    let db_path = app_config_dir.join("partidahelper.db");
    println!("App path: {:?}", db_path); // DEBUG

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_path.to_str().unwrap())
        .await?;

    if seedings.localization {
        LocalizationSeeder::seed(&language, &pool, &game_path).await?;
    }
    if seedings.script_values {
        ScriptValueSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.terrains {
        TerrainSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.tenet_parameters {
        TenetParameterSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.doctrine_parameters {
        DoctrineParameterSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.tradition_parameters {
        TraditionParameterSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.pillar_parameters {
        PillarParameterSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.innovation_parameters {
        InnovationParameterSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.government_flags {
        GovernmentFlagsSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.dynasty_perks {
        DynastyPerksSeeder::seed(&pool, &game_path).await?;
    }

    if seedings.holdings {
        HoldingSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.districts {
        DistrictSeeder::seed(&pool, &game_path).await?;
    }
    if seedings.buildings {
        BuildingSeeder::seed(&pool, &game_path).await?;
    }

    println!("Seeding finalizado con éxito");

    Ok(())
}
