import { getDB } from "$lib/components/utils/db-connection";
import getAllModifiersSql from "./sql/getModifiers.sql?raw";

export interface Building {
  grupo: string, // filename
  name: string,
  levels: BuildingLevel[]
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

// group: character | county | duchy capital | market | province
export interface ModifierGroup {
  group: string,
  nonparaModifiers: Modifier[]
  paraModifiers: ParametrizedModifiersType[]
}

export interface ParametrizedModifiersType {
  type: string, // culture, rite, etc
  modifierGroups: ParametrizedModifiers[]
}

export interface ParametrizedModifiers {
  parameter_key: string, // parameter, not_parameter, dynasty perk
  parameter_value: string | undefined | null,
  parameterText: string | undefined | null,
  terrain: string | undefined | null,
  is_coastal: boolean | undefined | null,
  is_riverside: boolean | undefined | null,
  trade_good: boolean | undefined | null,
  trade_good_text: boolean | undefined | null,
  trade_good_requirements: boolean | undefined | null,
  modifiers: Modifier[]
}

export interface Modifier {
  key: string,
  keyText: string,
  value: string
}

export const buildingService = { get, getGroup, fillNames: fillOtherNames, fillBuildingsData };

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
        levels: [level]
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

async function fillBuildingsData(buildings: Building[]) {
  buildings.forEach(b => {
    b.levels.forEach(async bl => {
      bl.costs = await getCosts(bl.fullname);
      bl.modifier_groups = await getModifiers(bl.fullname);
    });
  });
}

/**
 * Keys without known value (hardcoded in buildingFilter.ts):
 * - character_capital_county_monthly_prosperity_growth_add - unable to find it
 * - character_capital_county_monthly_control_change_add - unable to find it
 * - negate_health_penalty_add - unable to find it
 * - negate_learning_penalty_add (Negated Learning Penalty) - exists as "MOD_LEARNING_NEGATE_PENALTY"
 * - build_gold_cost (Construction Cost) - exists as specific for holdings, districts, etc, but not as a standalone key
 * - build_prestige_cost (Construction Cost) exists as specific for holdings, districts, etc, but not as a standalone key
 * - build_speed (Construction Time) - exists as specific for holdings, districts, etc, but not as a standalone key
 * - epidemic_travel_danger (Plague Danger) - exists as "mod_travel_danger_epidemic" (tardo menos en hardcodearlo lol)
 * - different_faith_popular_opinion_mult (Different Faith Popular Opinion) - exists as "MOD_POPULAR_OPINION_DIFFERENT_FAITH_MULT"
 * - advantage_against_coreligionists (Advantage against co-religionists) - exists as "MOD_CORELIGIONIST_ADVANTAGE_MOD"
 * @param building
 * @returns
 */
let cacheModifiers: Map<string, ModifierGroup[]> = new Map();
async function getModifiers(fullname: string): Promise<ModifierGroup[]> {
  if (cacheModifiers.get(fullname)) {
    return cacheModifiers.get(fullname) ?? [];
  }
  const db = await getDB();
  let allModifiers = await db.select<{
    tipo: string,
    modifier_key: string,
    modifier_value: string,
    modifier_text: string,
    parameter_key: string,
    parameter_value: string,
    parameter_text: string,
    terrain_value: string,
    is_coastal_value: boolean | undefined | null,
    is_riverside_value: boolean | undefined | null,
    trade_good: boolean | undefined | null,
    trade_good_text: boolean | undefined | null,
    trade_good_requirements: boolean | undefined | null,
  }[]>(getAllModifiersSql, [fullname]);
  let modifierGroups: ModifierGroup[] = [];

  // por cada modificador encontrado
  allModifiers.forEach(m => {
    let tipo = m.tipo?.replace("duchy_capital_county", "duchy capital").replace("potential_trade_good", "potential trade good").split("_");
    if (tipo[1] == 'modifier') { // o sea, cuando es genérico, típico de trade_good_need
      tipo[1] = '';
    }
    // si es de un grupo nuevo, lo crea
    if (!modifierGroups.find(mg => mg.group === tipo[0])) {
      modifierGroups.push({ group: tipo[0], nonparaModifiers: [], paraModifiers: [] });
    }
    let modGroup = modifierGroups.find(mod => mod.group === tipo[0]);

    // si tiene parámetro o trade good 
    if (m.parameter_key || m.trade_good) {
      // comprueba que su tipo (rite, culture, etc) exista, y si no, lo crea
      if (!modGroup?.paraModifiers.find(p => p.type == tipo[1])) {
        modGroup?.paraModifiers.push({
          type: tipo[1],
          modifierGroups: []
        });
      }
      let modGroupPara = modGroup?.paraModifiers.find(p => p.type == tipo[1]);

      // comprueba que su combinación de parámetro + terrain + is_coastal + is_riverside + trade_good exista, y si no, lo crea
      if (!modGroupPara?.modifierGroups.find(mg =>
        mg.parameter_key == m.parameter_key
        && mg.parameter_value == m.parameter_value
        && mg.terrain == m.terrain_value
        && mg.is_coastal == m.is_coastal_value
        && mg.is_riverside == m.is_riverside_value
        && mg.trade_good == m.trade_good
        && mg.trade_good_requirements == m.trade_good_requirements)) {

        modGroupPara?.modifierGroups.push({
          parameter_key: m.parameter_key,
          parameter_value: m.parameter_value,
          parameterText: m.parameter_text,
          terrain: m.terrain_value,
          is_coastal: m.is_coastal_value,
          is_riverside: m.is_riverside_value,
          trade_good: m.trade_good,
          trade_good_text: m.trade_good_text,
          trade_good_requirements: m.trade_good_requirements,
          modifiers: []
        });
      }
      let modGroupParaGroup = modGroupPara?.modifierGroups.find(mg =>
        mg.parameter_key == m.parameter_key
        && mg.parameter_value == m.parameter_value
        && mg.terrain == m.terrain_value
        && mg.is_coastal == m.is_coastal_value
        && mg.is_riverside == m.is_riverside_value
        && mg.trade_good == m.trade_good
        && mg.trade_good_requirements == m.trade_good_requirements);

      modGroupParaGroup?.modifiers.push({
        key: m.modifier_key,
        keyText: m.modifier_text,
        value: m.modifier_value
      });
    }
    // si no tiene parámetro, lo añade sin más al grupo de no-para(metrized)
    else {
      modGroup?.nonparaModifiers.push({
        key: m.modifier_key,
        keyText: m.modifier_text,
        value: m.modifier_value
      });
    }
  });
  cacheModifiers.set(fullname, modifierGroups);
  return cacheModifiers.get(fullname) ?? [];
}