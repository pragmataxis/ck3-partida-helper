CREATE TABLE _buildings (
    tipo TEXT, -- para poder agruparlos
    "name" TEXT NOT NULL PRIMARY KEY,
    next_building TEXT, --todo foreign key
    construction_time TEXT,
    district_level_requirement TEXT,
    -- Effects
    levy TEXT,
    max_garrison TEXT,
    garrison_reinforcement_factor TEXT
) STRICT;

CREATE TABLE _building_names (
    base_name TEXT NOT NULL,
    "name" TEXT NOT NULL,
    PRIMARY KEY (base_name, name),
    FOREIGN KEY (base_name) REFERENCES _buildings("name")
) STRICT;

CREATE TABLE _building_costs (
    building TEXT NOT NULL,
    tipo TEXT NOT NULL,
    "value" TEXT NOT NULL,
    FOREIGN KEY (building) REFERENCES _buildings("name"),
    PRIMARY KEY (building, tipo)
) STRICT;

CREATE TABLE _building_modifiers (
    building TEXT NOT NULL,
    tipo TEXT NOT NULL,
    parameter_key TEXT,
    parameter_value TEXT,
    modifier_key TEXT NOT NULL,
    modifier_value TEXT NOT NULL,
    FOREIGN KEY (building) REFERENCES _buildings("name"),
    PRIMARY KEY (building, tipo, parameter_key, parameter_value, modifier_key)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_building_modifiers_filters ON _building_modifiers (building, parameter_key);