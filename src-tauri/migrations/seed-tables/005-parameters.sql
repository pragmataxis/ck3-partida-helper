CREATE TABLE _tenet_parameters (
    tenet TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (tenet, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_tenet_parameters ON _tenet_parameters (tenet, parameter);

CREATE TABLE _doctrine_parameters (
    grupo TEXT NOT NULL,
    doctrine TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (doctrine, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_doctrine_parameters ON _doctrine_parameters (doctrine, parameter);

CREATE TABLE _tradition_parameters (
    category TEXT NOT NULL,
    tradition TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (tradition, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_tradition_parameters ON _tradition_parameters (tradition, parameter);

CREATE TABLE _pillar_parameters (
    tipo TEXT NOT NULL, -- ethos, heritage, martial custom
    pillar TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (pillar, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_pillar_parameters ON _pillar_parameters (pillar, parameter);

CREATE TABLE _innovation_parameters (
    innovation TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (innovation, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_innovation_parameters ON _innovation_parameters (innovation, parameter);

CREATE TABLE _government_flags (
    government TEXT NOT NULL,
    flag TEXT NOT NULL,
    PRIMARY KEY (government, flag)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_government_flags ON _government_flags (government, flag);