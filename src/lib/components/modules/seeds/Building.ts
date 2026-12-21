import { getDB } from "$lib/components/utils/db-connection";
import type { ModifierGroup } from "./BuildingModifiers";

export interface Building {
  grupo: string, // filename
  name: string,
  icon_path: string,
  levels: BuildingLevel[],
  // front only
  showLevel: number
}

export interface BuildingLevel {
  level: number,
  fullname: string,
  translated_name: string,
  construction_time: string,
  levy: string,
  max_garrison: string,
  garrison_reinforcement_factor: string,
  // Filled after
  other_names: string,
  costs: BuildingCost[],
  modifier_groups: ModifierGroup[]
}

export interface BuildingCost {
  tipo: string,
  value: string
}

export const buildingService = { get, getGroup, fillNames: fillOtherNames, fillBuildingsCosts };

async function getGroup(): Promise<Building[]> {
  const db = await getDB();
  return db.select<Building[]>(`select distinct b.grupo from _buildings b order by b.grupo`);
}

// No devuelve el grupo como "district" porque devolvería buildings duplicados!!
let cacheBuildings: Building[] = [];
async function get(): Promise<Building[]> {
  if (cacheBuildings.length > 0) {
    return cacheBuildings;
  }
  const db = await getDB();
  let rawBuildings = await db.select<{
    grupo: string,
    fullname: string,
    translated_name: string,
    building: string,
    level: number,
	  icon_path: string,
    construction_time: string,
    levy: string,
    max_garrison: string,
    garrison_reinforcement_factor: string
  }[]>(
    `
SELECT
      b.grupo,
      b.fullname,
      CASE
        WHEN lname.value LIKE '%$%' THEN ''
        ELSE lname.value
      END AS "translated_name",
	  b.building,
	  b.level,
	  b.icon_path,
	  CASE
        WHEN svct.value IS NULL THEN b.construction_time
        ELSE svct.value
      END AS "construction_time",
	  CASE
        WHEN svlevy.value IS NULL THEN b.levy
        ELSE svlevy.value
      END AS "levy",
	  CASE
        WHEN svMaxGar.value IS NULL THEN b.max_garrison
        ELSE svMaxGar.value
      END AS "max_garrison",
	  CASE
        WHEN svGarRF.value IS NULL THEN b.garrison_reinforcement_factor
        ELSE svGarRF.value
      END AS "garrison_reinforcement_factor"
FROM _buildings b 
LEFT JOIN _localization lname ON b.fullname = lname.key
LEFT JOIN _script_values svct ON b.construction_time = svct.name
LEFT JOIN _script_values svlevy ON b.levy = svlevy.name
LEFT JOIN _script_values svMaxGar ON b.max_garrison = svMaxGar.name
LEFT JOIN _script_values svGarRF ON b.garrison_reinforcement_factor = svGarRF.name
    `);

  let buildings: Building[] = [];
  rawBuildings.forEach(async rb => {
    let level: BuildingLevel = {
      level: rb.level,
      fullname: rb.fullname,
      translated_name: rb.translated_name,
      other_names: "",
      construction_time: rb.construction_time,
      levy: rb.levy,
      max_garrison: rb.max_garrison,
      garrison_reinforcement_factor: rb.garrison_reinforcement_factor,
      costs: [],
      modifier_groups: []
    };

    let building = buildings.find(b => b.name === rb.building);
    if (building) {
      building.levels.push(level);
    }
    else {
      buildings.push({
        grupo: rb.grupo,
        name: rb.building,
        icon_path: rb.icon_path,
        levels: [level],
        showLevel: 0
      });
    }
  });

  cacheBuildings = buildings;
  return cacheBuildings;
}

let cacheCosts: Map<string, BuildingCost[]> = new Map();
async function getCosts(fullname: string): Promise<BuildingCost[]> {
  if (cacheCosts.get(fullname)) {
    return cacheCosts.get(fullname) ?? [];
  }
  const db = await getDB();
  let costs = await db.select<BuildingCost[]>(
    `
select
	bc.tipo,
	  CASE
		WHEN sv.value IS NULL THEN bc.value
		ELSE sv.value
	  END AS "value"
from _building_costs bc 
left join _script_values sv on sv.name = bc.value
where bc.building = $1
    `, [fullname]);
  cacheCosts.set(fullname, costs);
  return cacheCosts.get(fullname) ?? [];
}

async function fillOtherNames(buildings: Building[]) {
  buildings.forEach(b => {
    b.levels.forEach(async bl => {
      bl.other_names = await getOtherNames(bl.fullname);
    });
  });
}

/**
 * Gets *all* names (including base_name)
 * @param base_name 
 * @returns 
 */
let cacheOtherNames: Map<string, string> = new Map();
async function getOtherNames(base_name: string): Promise<string> {
  if (cacheOtherNames.get(base_name)) {
    return cacheOtherNames.get(base_name) ?? "";
  }
  const db = await getDB();
  let names = await db.select<{ value: string }[]>(
    `
select l.value from _building_names bn 
left join _localization l on bn.name = l.key
where bn.base_name = $1
    `, [base_name]);

  cacheOtherNames.set(base_name, names.map(n => n.value).join(", "));
  return cacheOtherNames.get(base_name) ?? "";
}

async function fillBuildingsCosts(buildings: Building[]) {
  buildings.forEach(b => {
    b.levels.forEach(async bl => {
      bl.costs = await getCosts(bl.fullname);
    });
  });
}