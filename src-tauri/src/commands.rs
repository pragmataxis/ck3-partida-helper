use std::path::Path;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
pub fn check_game_path(game_path: &str) -> bool {
    let mut m_game_path = String::from(game_path);
    if Path::new(&game_path).exists() {
        m_game_path = if m_game_path.ends_with("/") { m_game_path } else { m_game_path+"/" };
        m_game_path+="clausewitz_branch.txt";
        return Path::new(&m_game_path).exists();
    }
    return false;
}
