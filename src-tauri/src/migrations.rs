use tauri_plugin_sql::{Migration, MigrationKind};

pub fn get_migrations() -> Vec<Migration> {
    vec![
        // v0.1.0
        Migration {
            version: 1,
            description: "create_basic_tables",
            sql: include_str!("../migrations/000-base.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 2,
            description: "create_seed_common_tables",
            sql: include_str!("../migrations/v0.1.0/000-common.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 3,
            description: "create_seed_terrains_tables",
            sql: include_str!("../migrations/v0.1.0/001-terrains.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 4,
            description: "create_seed_buildings_tables",
            sql: include_str!("../migrations/v0.1.0/002-buildings.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 5,
            description: "create_seed_districts_tables",
            sql: include_str!("../migrations/v0.1.0/003-districts.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 6,
            description: "create_seed_holdings_tables",
            sql: include_str!("../migrations/v0.1.0/004-holdings.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 7,
            description: "create_seed_parameters_tables",
            sql: include_str!("../migrations/v0.1.0/005-parameters.sql"),
            kind: MigrationKind::Up,
        },
        // v0.2.0
        Migration {
            version: 8,
            description: "create_seed_dynasty_perks_tables",
            sql: include_str!("../migrations/v0.2.0/001-dynasty_perks.sql"),
            kind: MigrationKind::Up,
        },
        // Ongoing
        Migration {
            version: 9,
            description: "create_seed_colors_tables",
            sql: include_str!("../migrations/vOngoing/000-colors.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 10,
            description: "create_seed_cultures_tables",
            sql: include_str!("../migrations/vOngoing/001-cultures.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 11,
            description: "create_seed_traditions_tables",
            sql: include_str!("../migrations/vOngoing/002-traditions.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 12,
            description: "modify_seed_tables_for_icons",
            sql: include_str!("../migrations/vOngoing/003-icons.sql"),
            kind: MigrationKind::Up,
        },
    ]
}