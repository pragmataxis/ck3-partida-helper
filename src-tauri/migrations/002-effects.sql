CREATE TABLE effects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    type TEXT, --holding, county, holder
    amount TEXT, --can be a number positive or negative, a percentage
    UNIQUE(name, type, amount)
) STRICT;

--Effects of the building at maximum level
CREATE TABLE building_effects (
    building_id INTEGER NOT NULL,
    effect_id INTEGER NOT NULL,
    PRIMARY KEY (building_id, effect_id),
    FOREIGN KEY (building_id) REFERENCES buildings(id),
    FOREIGN KEY (effect_id) REFERENCES effects(id)
) STRICT;