CREATE TABLE _pillar_parameters (
    tipo TEXT NOT NULL, -- ethos, heritage, martial custom
    pillar TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (pillar, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_pillar_parameters ON _pillar_parameters (tipo, pillar, parameter);