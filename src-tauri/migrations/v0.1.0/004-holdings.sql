CREATE TABLE _holding_districts (
    holding TEXT,
    district TEXT,
    is_primary INTEGER,
    PRIMARY KEY (holding, district)
) STRICT;

CREATE INDEX idx_holding_districts ON _holding_districts(holding, district);