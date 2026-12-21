CREATE TABLE _traditions (
    category TEXT NOT NULL,
    "key" TEXT NOT NULL PRIMARY KEY,
    layer_0 TEXT, --background
    layer_1 TEXT, --pattern
    layer_2 TEXT, --support
    layer_3 TEXT, --stroke
    layer_4 TEXT --items
) STRICT;

CREATE INDEX idx_traditions ON _traditions("key", "category");

-- tradition parameters ya existe (005-parameters.sql)
-- https://www.techonthenet.com/sqlite/foreign_keys/foreign_keys.php 
-- You can not add a foreign key to a table using ALTER TABLE because
-- SQLite does not support ADD CONSTRAINT in the ALTER TABLE statement 
-- (tampoco es el fin del mundo)
ALTER TABLE _tradition_parameters DROP COLUMN category;

-- traditions list y dlc_traditions
CREATE TABLE _culture_traditions (
    culture_key TEXT NOT NULL,
    tradition_key TEXT NOT NULL,
    required_dlc TEXT,
    fallback TEXT,
    PRIMARY KEY (culture_key, tradition_key),
    FOREIGN KEY (culture_key) REFERENCES _cultures("key"),
    FOREIGN KEY (tradition_key) REFERENCES _traditions("key")
) STRICT;

CREATE INDEX idx_culture_traditions ON _culture_traditions(culture_key, tradition_key);