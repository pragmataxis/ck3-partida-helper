--https://sqlite.org/datatype3.html

CREATE TABLE _districts (
    "name" TEXT NOT NULL PRIMARY KEY,
    tipo TEXT,
    can_be_replaced INTEGER --boolean
) STRICT;

CREATE TABLE _district_buildings(
    district TEXT NOT NULL,
    building TEXT NOT NULL,
    is_primary INTEGER DEFAULT false,
    PRIMARY KEY (district, building),
    FOREIGN KEY (district) REFERENCES _districts("name")
) STRICT;

CREATE INDEX idx_district_buildings ON _district_buildings(district, building);

CREATE TABLE _district_names (
    base_name TEXT NOT NULL,
    "name" TEXT NOT NULL,
    PRIMARY KEY (base_name, name),
    FOREIGN KEY (base_name) REFERENCES _districts("name")
) STRICT;
