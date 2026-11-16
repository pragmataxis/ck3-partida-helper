use std::path::Path;

use tauri::{AppHandle};
use tauri_plugin_store::StoreExt;

use crate::seeder::{buildings as BuildingSeeder, terrains as TerrainSeeder};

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

/**
 * "Seeds", fills the seed tables in the database with game file info.
 */
#[tauri::command]
pub fn do_seeding(app: AppHandle) -> bool {
    let Ok(store) = app.store("store.json") else {
        return false;
    };
    let game_path: String = store
        .get("game-path")
        .and_then(|v| v.as_str().map(String::from))
        .expect("Failed to get game-path from store");

    TerrainSeeder::seed(&app, &game_path);
    BuildingSeeder::seed(&app, &game_path);

    return true;
}
