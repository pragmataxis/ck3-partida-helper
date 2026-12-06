CREATE TABLE _government_flags (
    government TEXT NOT NULL,
    flag TEXT NOT NULL,
    PRIMARY KEY (government, flag)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_government_flags ON _government_flags (government, flag);