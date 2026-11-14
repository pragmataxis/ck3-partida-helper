CREATE TABLE buildings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    "group" TEXT NOT NULL,
    n_levels INTEGER,
    UNIQUE(name)
) STRICT;

CREATE TABLE terrains(
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    UNIQUE(name)
) STRICT;

--Terrains the building can be built in.
CREATE TABLE building_terrains (
    building_id INTEGER NOT NULL,
    terrain_id INTEGER NOT NULL,
    PRIMARY KEY (building_id, terrain_id),
    FOREIGN KEY (building_id) REFERENCES buildings(id),
    FOREIGN KEY (terrain_id) REFERENCES terrains(id)
) STRICT;
