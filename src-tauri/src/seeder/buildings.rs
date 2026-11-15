use std::{path::{Path, PathBuf}};

use crate::seeder::jomini_parser;

pub fn seed(game_path: String){
    println!("Game path: {:?}", game_path); // DEBUG

    let gp = Path::new(&game_path);
    let gp_buf = gp.join("game").join("common").join("buildings");

    let files = [
        "00_standard_economy_buildings.txt"
    ];

    for filename in files {
        read_file(gp_buf.join(filename));
    }
}

fn read_file(filepath: PathBuf){
    let nodes = jomini_parser(filepath);
}