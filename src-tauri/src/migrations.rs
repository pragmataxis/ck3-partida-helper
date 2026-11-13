use tauri_plugin_sql::{Migration, MigrationKind};

pub fn get_migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            description: "create_initial_tables",
            sql: include_str!("../migrations/migration-0.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 2,
            description: "create_building_tables",
            sql: include_str!("../migrations/001-buildings.sql"),
            kind: MigrationKind::Up,
        },
    ]
}