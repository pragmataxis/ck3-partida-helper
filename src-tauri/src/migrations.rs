use tauri_plugin_sql::{Migration, MigrationKind};

pub fn get_migrations() -> Vec<Migration> {
    vec![
        // Basic tables
        Migration {
            version: 1,
            description: "create_basic_tables",
            sql: include_str!("../migrations/000-base.sql"),
            kind: MigrationKind::Up,
        },
        // Seed tables
        Migration {
            version: 2,
            description: "create_seed_common_tables",
            sql: include_str!("../migrations/seed-tables/000-common.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 3,
            description: "create_seed_terrains_tables",
            sql: include_str!("../migrations/seed-tables/001-terrains.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 4,
            description: "create_seed_buildings_tables",
            sql: include_str!("../migrations/seed-tables/002-buildings.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 5,
            description: "create_seed_districts_tables",
            sql: include_str!("../migrations/seed-tables/003-districts.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 6,
            description: "create_seed_tenet_parameters_tables",
            sql: include_str!("../migrations/seed-tables/004-tenet_parameters.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 7,
            description: "create_seed_doctrine_parameters_tables",
            sql: include_str!("../migrations/seed-tables/005-doctrine_parameters.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 8,
            description: "create_seed_tradition_parameters_tables",
            sql: include_str!("../migrations/seed-tables/006-tradition_parameters.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 9,
            description: "create_seed_pillar_parameters_tables",
            sql: include_str!("../migrations/seed-tables/007-pillar_parameters.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 10,
            description: "create_seed_innovation_parameters_tables",
            sql: include_str!("../migrations/seed-tables/008-innovation_parameters.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 11,
            description: "create_seed_government_flags_tables",
            sql: include_str!("../migrations/seed-tables/009-government_flags.sql"),
            kind: MigrationKind::Up,
        },
        // User tables
    ]
}