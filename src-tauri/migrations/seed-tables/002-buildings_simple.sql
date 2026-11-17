CREATE TABLE _buildings_simple (
    name TEXT NOT NULL PRIMARY KEY,
    construction_time TEXT,
    cost TEXT
) STRICT;

CREATE TABLE _buildings_simple_modifiers (
    building TEXT NOT NULL,
    tipo TEXT NOT NULL,
    name TEXT NOT NULL,
    terrain TEXT, --Terrain the modifier applies only to
    modifier TEXT NOT NULL,
    PRIMARY KEY (building, tipo, terrain, name),
    FOREIGN KEY(building) REFERENCES _buildings_simple(name)
) STRICT;