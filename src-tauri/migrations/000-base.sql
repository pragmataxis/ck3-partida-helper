-- Seedings
-- datetime should be in UTC
CREATE TABLE seedings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    "datetime" TEXT NOT NULL,
    game_version TEXT NOT NULL,
    UNIQUE("datetime")
) STRICT;
