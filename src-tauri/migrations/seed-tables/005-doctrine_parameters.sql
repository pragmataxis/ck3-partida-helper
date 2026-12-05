CREATE TABLE _doctrine_parameters (
    grupo TEXT NOT NULL,
    doctrine TEXT NOT NULL,
    parameter TEXT NOT NULL,
    PRIMARY KEY (doctrine, parameter)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_doctrine_parameters ON _doctrine_parameters (doctrine, parameter);