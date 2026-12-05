CREATE TABLE _innovation_parameters (
    innovation TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (innovation, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_innovation_parameters ON _innovation_parameters (innovation, parameter);