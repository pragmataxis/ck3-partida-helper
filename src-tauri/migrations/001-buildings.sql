CREATE TABLE buildings (
    name TEXT NOT NULL,
    "group" TEXT NOT NULL,
    n_levels INTEGER,
    UNIQUE(name)
);

CREATE TABLE terrains(
    name TEXT NOT NULL,
    UNIQUE(name)
);

CREATE TABLE effects (
    name TEXT NOT NULL,
    type TEXT, --holding, county, holder
    amount TEXT, --can be a number positive or negative, a percentage
    UNIQUE(name, type, amount)
);

--Terrains the building can be built in.
CREATE TABLE building_terrains (
    building_id INTEGER NOT NULL,
    terrain_id INTEGER NOT NULL,
    PRIMARY KEY (building_id, terrain_id),
    FOREIGN KEY (building_id) REFERENCES buildings(rowid),
    FOREIGN KEY (terrain_id) REFERENCES terrains(rowid)
);

--Efects of the building at maximum level
CREATE TABLE building_effects (
    building_id INTEGER NOT NULL,
    effect_id INTEGER NOT NULL,
    PRIMARY KEY (building_id, effect_id),
    FOREIGN KEY (building_id) REFERENCES buildings(rowid),
    FOREIGN KEY (effect_id) REFERENCES effects(rowid)
);