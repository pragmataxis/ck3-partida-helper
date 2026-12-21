# Changelog

## [v1.0.0] - 2026-12-21

### Features

- Complete design rework of all the program.
    - Added a bundled font and background.
    - Cleaned test menus and buttons.
    - Added actual style to tables, and re-distributed Building Planner to make it easier to compare selected vs selectable buildings.
- Changed settings seeding selector to be smaller.
- Added color parser to HEX values y seeding of named colors.
- Added cultures seeding and list generator. 
- Made traditions seeding better and added list generator.
- Added loader of DDS icons into PNG, cache and front components.
    - Added icons to Buildings modifiers, both in list and planner modules.
        - Stationed MAA modifiers have two icons.
    - Added icons to Buildings list.

### Fixes

- Fixed parse of colors.
- Other minor fixes.

## [v0.2.0] - 2026-12-12

### Features

- First migrations directory name changed to the version they belong to (v0.1.0) to avoid overwritting them.
- Refactored "seeder.rs" to "parser.rs"
- Created generic directory files processor and refactored every seeder (except script_values) to use it instead.
- Refactored modifiers loading process and display in both list of Buildings and District-Buildings Planner.
    - Added dynasty perks seeding.

### Fixes

- republic_great_plaza_district_buildings not showing Civic Taxes value correctly. 
- District-Buildings Planner not filtering districts correctly on selecting a Holding.
- Translated localization (only Spanish fully tested) - still experimental.

## [v0.1.1] - 2026-12-09

### Fixed
- Trade good need modifiers with parameters not showing correctly.

## [v0.1.0] - 2026-12-09

First release.

### Added
- Game files reader, parser and database seeder.
- Tables generators.
    - Buildings tables generator, grouped by file they're in, showing the modifiers of each of their levels.
    - District tables and Building-Districts tables generators, showing which buildings can be constructed in a district (District -> Buildings) and which districts a building can be constructed in (Building -> Districts), respectively.
- **District-Buildings planner**, to plan what districts and buildings add to holdings. 

[v1.0.0]: https://github.com/pragmataxis/ck3-partida-helper/compare/v0.2.0...v1.0.0
[v0.2.0]: https://github.com/pragmataxis/ck3-partida-helper/compare/v0.1.1...v0.2.0
[v0.1.1]: https://github.com/pragmataxis/ck3-partida-helper/compare/v0.1.0...v0.1.1
[v0.1.0]: https://github.com/pragmataxis/ck3-partida-helper/releases/tag/v0.1.0