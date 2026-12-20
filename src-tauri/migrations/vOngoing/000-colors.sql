CREATE TABLE _named_colors (
    grupo TEXT, --nombre del archivo
    "name" TEXT NOT NULL PRIMARY KEY,
    color TEXT NOT NULL --hex
) STRICT;

CREATE INDEX idx_named_colors ON _named_colors("name");