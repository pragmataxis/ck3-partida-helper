use tauri_plugin_sql::{Migration, MigrationKind};

pub fn get_migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            description: "create_basic_tables",
            sql: include_str!("../migrations/000-base.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 2,
            description: "create_terrains_building_tables",
            sql: include_str!("../migrations/001-terrains-buildings.sql"),
            kind: MigrationKind::Up,
        },
    ]
}