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
}

export const buildingService = { get, getGroup };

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
