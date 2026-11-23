CREATE TABLE _script_values (
    tipo TEXT, --meramente informativo
    "name" TEXT NOT NULL PRIMARY KEY,
    "value" REAL NOT NULL
) STRICT;

CREATE TABLE _localization (
    lang TEXT NOT NULL,
    "key" TEXT NOT NULL PRIMARY KEY,
    "value" TEXT NOT NULL
) STRICT;

--Indexes to fasten the queries
--Try EXPLAIN QUERY PLAN before any query to see how fast it goes
CREATE INDEX IF NOT EXISTS idx_script_values_name ON _script_values (name);
CREATE INDEX IF NOT EXISTS idx_localization_lower_key ON _localization (lower(key));