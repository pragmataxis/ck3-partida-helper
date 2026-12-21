use std::{fs::File, io::Cursor, path::{Component, Path, PathBuf}};

use image::ImageFormat;
use image_dds::{ddsfile::Dds, image_from_dds};
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

use crate::commands::AppError;

pub fn get_icons_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    let Ok(store) = app.store("store.json") else {
        return Err(AppError::Other("Error al recuperar el store".to_string()));
    };
    let Some(game_store) = store
        .get("game-path")
        .and_then(|v| v.as_str().map(String::from))
    else {
        return Err(AppError::Other(
            "Failed to get game-path from store".to_string(),
        ));
    };
    let icons_path = Path::new(&game_store)
        .join("game")
        .join("gfx")
        .join("interface")
        .join("icons");
    Ok(icons_path)
}

/**
 * Checks path looks only inside the directory
 * (to avoid things like dds://localhost/../../../external_folder/file.dds)
 */
pub fn check_rel_path(rel_path: &str) -> Result<PathBuf, AppError> {
    let p = Path::new(rel_path);
    let is_dds = p
        .extension()
        .and_then(|ex| ex.to_str())
        .is_some_and(|ex| ex.eq_ignore_ascii_case("dds"));

    // checks if any of the componentes of the path are "Normal" (file or folder names)
    if !is_dds || p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(AppError::Other(format!("invalid path: {rel_path}")));
    }
    Ok(p.to_path_buf())
}

pub fn dds_to_png(path: &Path) -> Result<Vec<u8>, AppError> {
    // BufReader instead of bare File::open because "BufReader wraps the file with an in-memory buffer 
    // (8 KiB by default), so the parser's many small reads don't each turn into a separate system call"
    let mut file = File::open(path)?;
    let dds = Dds::read(&mut file)?;
    let img = image_from_dds(&dds, 0)?;
    let mut png = Vec::new();
    img.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;
    Ok(png)
}