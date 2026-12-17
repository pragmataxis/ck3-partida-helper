CREATE TABLE _cultures (
    "key" TEXT NOT NULL PRIMARY KEY,
    color TEXT NOT NULL, --hex
    creation_date TEXT,
    
    "name" TEXT, --default to <key>
    "collective_noun" TEXT, --default to <key>_collective_noun,
    "prefix" TEXT, --default to <key>_prefix
    
    --pillars. dlc_fallback_pillar no se usa
    ethos TEXT NOT NULL,
    heritage TEXT NOT NULL,
    "language" TEXT NOT NULL,
    martial_custom TEXT NOT NULL,
    head_determination TEXT
) STRICT;

CREATE INDEX idx_cultures ON _cultures("key");

CREATE TABLE _culture_parents (
    culture_key TEXT NOT NULL,
    parent_key TEXT NOT NULL,
    PRIMARY KEY (culture_key, parent_key),
    FOREIGN KEY (culture_key) REFERENCES _cultures("key"),
    FOREIGN KEY (parent_key) REFERENCES _cultures("key")
) STRICT;

CREATE INDEX idx_culture_parents ON _culture_parents(culture_key, parent_key);


-- tradition parameters ya existe (005-parameters.sql)

-- traditions list y dlc_traditions
CREATE TABLE _culture_traditions (
    culture_key TEXT NOT NULL,
    tradition_key TEXT NOT NULL,
    required_dlc TEXT,
    fallback TEXT,
    PRIMARY KEY (culture_key, tradition_key),
    FOREIGN KEY (culture_key) REFERENCES _cultures("key")
) STRICT;

CREATE INDEX idx_culture_traditions ON _culture_traditions(culture_key, tradition_key);