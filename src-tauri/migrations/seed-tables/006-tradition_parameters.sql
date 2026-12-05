CREATE TABLE _tradition_parameters (
    category TEXT NOT NULL,
    tradition TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (tradition, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_tradition_parameters ON _tradition_parameters (tradition, parameter);