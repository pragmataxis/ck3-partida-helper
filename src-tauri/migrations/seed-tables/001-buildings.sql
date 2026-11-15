CREATE TABLE _buildings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    n_levels INTEGER,
    level INTEGER, -- defines if this data is for the "min", "max" or "unique" level of the building
    cost_gold REAL,
    construction_time TEXT,
    dlc TEXT
) STRICT;

-- types: terrain, government type, innovation, type of holding (castle, city, church)
CREATE TABLE _building_requirements (
    building_id INTEGER NOT NULL,
    type TEXT,
    requirement TEXT
) STRICT;

-- types: province, character, county, character
CREATE TABLE _building_modifiers (
    building_id INTEGER NOT NULL,
    type TEXT,
    modifier TEXT,
    amount REAL
) STRICT;