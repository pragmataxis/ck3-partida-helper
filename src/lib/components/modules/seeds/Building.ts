import { getDB } from "$lib/utils/db-connection";

export interface Building {
  tipo: string;
  name: string;
  translated_name: string,
  next_building: string,
  construction_time: string,
  levy: string,
  max_garrison: string,
  garrison_reinforcement_factor: string
  // table costs
  costs: BuildingCost[]
}

export interface BuildingCost {
  tipo: string,
  value: string
}

export const buildingService = { get, getGroup, fillBuildingsCosts };

async function getGroup(): Promise<Building[]> {
  const db = await getDB();
  return db.select<Building[]>(`select distinct b.tipo from _buildings b order by b.tipo`);
}

async function get(): Promise<Building[]> {
  const db = await getDB();
  return db.select<Building[]>(
    `
SELECT
      b.tipo,
      b.name,
      CASE
        WHEN lname.value LIKE '%$%' THEN ''
        ELSE lname.value
      END AS "translated_name",
      b.next_building,
	  CASE
        WHEN svct.value IS NULL THEN b.construction_time
        ELSE svct.value
      END AS "construction_time",
      b.levy,
      b.max_garrison,
      b.garrison_reinforcement_factor
FROM _buildings b 
LEFT JOIN _localization lname ON b.name = lname.key
LEFT JOIN _script_values svct ON b.construction_time = svct.name
order by b.name
    `);
}

async function fillBuildingsCosts(buildings: Building[]) {
  buildings.forEach(async b => {
    b.costs = await getCosts(b);
  });
}

async function getCosts(building: Building) {
  const db = await getDB();
  return db.select<BuildingCost[]>(
    `
select
	bc.tipo,
	  CASE
		WHEN sv.value IS NULL THEN bc.value
		ELSE sv.value
	  END AS "value"
from _building_costs bc 
left join _script_values sv on sv.name = bc.value
where bc.building = '${building.name}'
    `);
}