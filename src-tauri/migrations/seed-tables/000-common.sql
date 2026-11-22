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