CREATE TABLE _buildings (
    grupo TEXT, -- para poder agruparlos
    fullname TEXT NOT NULL PRIMARY KEY,
    building TEXT NOT NULL,
    "level" INTEGER,
    construction_time TEXT,
    district_level_requirement TEXT,
    -- Effects
    levy TEXT,
    max_garrison TEXT,
    garrison_reinforcement_factor TEXT
) STRICT;

CREATE INDEX IF NOT EXISTS idx_buildings_fullname ON _buildings (fullname);

CREATE TABLE _building_names (
    base_name TEXT NOT NULL,
    "name" TEXT NOT NULL,
    PRIMARY KEY (base_name, name),
    FOREIGN KEY (base_name) REFERENCES _buildings("fullname")
) STRICT;

CREATE TABLE _building_costs (
    building TEXT NOT NULL,
    tipo TEXT NOT NULL,
    "value" TEXT NOT NULL,
    FOREIGN KEY (building) REFERENCES _buildings("fullname"),
    PRIMARY KEY (building, tipo)
) STRICT;

CREATE TABLE _building_modifiers (
    id INTEGER PRIMARY KEY,
    building TEXT NOT NULL,
    tipo TEXT NOT NULL,
    
    parameter_key TEXT, --puede ser "parameter", "dynastic perk" o "trade_good"
    parameter_value TEXT,
    terrain_value TEXT, --parámetros de terreno; por lo general estarán vacíos
    is_coastal_value INTEGER, --bool
    is_riverside_value INTEGER, --bool
    trade_good TEXT, -- trade good necesario para que aplique este modifier,
    trade_good_requirements TEXT, --requirements para que el need esté activo
    
    modifier_key TEXT NOT NULL,
    modifier_value TEXT NOT NULL,
    FOREIGN KEY (building) REFERENCES _buildings("fullname"),
    UNIQUE (building, tipo,
        parameter_key, parameter_value,
        terrain_value, is_coastal_value, is_riverside_value,
        modifier_key)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_building_modifiers_filters ON _building_modifiers 
    (building, parameter_key, terrain_value, is_coastal_value, is_riverside_value);