CREATE TABLE _tenet_parameters (
    tenet TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (tenet, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_tenet_parameters ON _tenet_parameters (tenet, parameter);