CREATE TABLE _dynasty_legacy_perks (
    legacy_track TEXT NOT NULL,
    perk TEXT NOT NULL,
    PRIMARY KEY (legacy_track, perk)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_dynasty_legacy_perks ON _dynasty_legacy_perks (legacy_track, perk);