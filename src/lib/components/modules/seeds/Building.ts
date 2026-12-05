import { getDB } from "$lib/utils/db-connection";

export interface Building {
  grupo: string;
  name: string,
  levels: BuildingLevel[]
}

export interface BuildingLevel {
  level: number,
  fullname: string;
  translated_name: string,
  construction_time: string,
  levy: string,
  max_garrison: string,
  garrison_reinforcement_factor: string
  // table costs
  costs: BuildingCost[]
  // table modifiers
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
  parameter: string | undefined | null,
  parameterText: string | undefined | null,
  terrain: string | undefined | null,
  is_coastal: boolean | undefined | null,
  is_riverside: boolean | undefined | null,
  modifiers: Modifier[]
}

export interface Modifier {
  key: string,
  keyText: string,
  value: string
}

export const buildingService = { get, getGroup, fillBuildingsData };

async function getGroup(): Promise<Building[]> {
  const db = await getDB();
  return db.select<Building[]>(`select distinct b.grupo from _buildings b order by b.grupo`);
}

async function get(): Promise<Building[]> {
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
  return buildings;
}

async function getCosts(fullname: string) {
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
where bc.building = '${fullname}'
    `);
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
async function getModifiers(fullname: string): Promise<ModifierGroup[]> {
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
    is_riverside_value: boolean | undefined | null
  }[]>(
    `
select
	bm.tipo,
	bm.modifier_key,
	(select
		l.value
	from _localization l
	where lower(l.key) = lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_monthly_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
        or lower(l.key) = lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_monthly_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
	) as modifier_text,
	bm.parameter_key,
	bm.parameter_value,
	CASE
		WHEN bm.parameter_key = 'county_holder_dynasty_perk' THEN 'Has dynasty perk: ' ||
			(select l.value from _localization l 
				where l.key = bm.parameter_value
					or l.key = bm.parameter_value || '_name') || ' (' || bm.parameter_value || ')'
		WHEN bm.parameter_value like 'government_%' THEN (select l.value from _localization l where l.key = bm.parameter_value)
	ELSE
		(select
			concat('Has tenet(s): ',string_agg(l.value, ', '))
		from _tenet_parameters tp
		left join _localization l
			on lower(tp.tenet) = l.key
			or lower(tp.tenet) || '_name' = l.key
		where tp.parameter = bm.parameter_value
		group by tp.parameter
		UNION ALL
		select
			'Has doctrine(s): ' || string_agg(lgrupo.value||' - '|| lval.value, ', ')
		from _doctrine_parameters dp
		left join _localization lval
			on lower(dp.doctrine) = lval.key
			or lower(dp.doctrine) || '_name' = lval.key
		left join _localization lgrupo
			on lower(dp.grupo) = lgrupo.key
			or lower(dp.grupo) || '_name' = lgrupo.key
		where dp.parameter = bm.parameter_value
		group by dp.parameter
	  UNION ALL
		select
			concat('Has tradition(s): ',string_agg(l.value, ', '))
		from _tradition_parameters tp
		left join _localization l
			on lower(tp.tradition) = l.key
			or lower(tp.tradition) || '_name' = l.key
		where tp.parameter = bm.parameter_value
		group by tp.parameter
	  UNION ALL
		select
			'Has pillar(s): ' || string_agg(ltipo.value||' - '|| lval.value, ', ')
		from _pillar_parameters pp
		left join _localization lval
			on lower(pp.pillar) = lval.key
			or lower(pp.pillar) || '_name' = lval.key
		left join _localization ltipo
			on lower(pp.tipo) = ltipo.key
			or lower(pp.tipo) || '_name' = ltipo.key
			or 'game_concept_' || lower(pp.tipo) = ltipo.key
		where pp.parameter = bm.parameter_value
		group by pp.parameter
    UNION ALL
		select
			concat('Has innovation(s): ',string_agg(l.value, ', '))
		from _innovation_parameters ip
		left join _localization l
			on lower(ip.innovation) = l.key
			or lower(ip.innovation) || '_name' = l.key
		where ip.parameter = bm.parameter_value
		group by ip.parameter)
	END AS parameter_text,
	bm.terrain_value,
	bm.is_coastal_value,
	bm.is_riverside_value,
	COALESCE(sv.value, bm.modifier_value) as modifier_value
from 
-- Inner query for trimmed_value to exist
(select 
	*,
	CASE
		WHEN substr(inner_bm.modifier_key, -11) = '_chance_add'
			THEN concat(substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 11), '_add')
		WHEN substr(inner_bm.modifier_key, -4) = '_add'
			THEN substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 4)
		WHEN inner_bm.modifier_key like '%fort_level%'
			THEN REPLACE(inner_bm.modifier_key, 'fort_level', 'holding_fort_level')
		WHEN inner_bm.modifier_key like '%cultural_head_fascination%'
			THEN REPLACE(inner_bm.modifier_key, 'cultural_head_fascination', 'cultural_fascination_innovation')    
		ELSE inner_bm.modifier_key
		END AS trimmed_value
	from _building_modifiers inner_bm
	where inner_bm.building = '${fullname}'
) bm
left join _script_values sv on bm.modifier_value = sv.name
order by bm.tipo, bm.modifier_key, "modifier_value";
    `);
  let modifierGroups: ModifierGroup[] = [];

  // por cada modificador encontrado
  allModifiers.forEach(m => {
    let tipo = m.tipo?.replace("duchy_capital_county", "duchy capital").split("_");
    // si es de un grupo nuevo, lo crea
    if (!modifierGroups.find(mg => mg.group === tipo[0])) {
      modifierGroups.push({ group: tipo[0], nonparaModifiers: [], paraModifiers: [] });
    }
    let modGroup = modifierGroups.find(mod => mod.group === tipo[0]);

    // si tiene parámetro 
    if (m.parameter_key) {
      // comprueba que su tipo (rite, culture, etc) exista, y si no, lo crea
      if (!modGroup?.paraModifiers.find(p => p.type == tipo[1])) {
        modGroup?.paraModifiers.push({
          type: tipo[1],
          modifierGroups: []
        });
      }
      let modGroupPara = modGroup?.paraModifiers.find(p => p.type == tipo[1]);

      // comprueba que su combinación de parámetro + terrain + is_coastal + is_riverside exista, y si no, lo crea
      if (!modGroupPara?.modifierGroups.find(mg => mg.parameter == m.parameter_value
        && mg.terrain == m.terrain_value
        && mg.is_coastal == m.is_coastal_value
        && mg.is_riverside == m.is_riverside_value)) {

        modGroupPara?.modifierGroups.push({
          parameter: m.parameter_value,
          parameterText: m.parameter_text,
          terrain: m.terrain_value,
          is_coastal: m.is_coastal_value,
          is_riverside: m.is_riverside_value,
          modifiers: []
        });
      }
      let modGroupParaGroup = modGroupPara?.modifierGroups.find(mg => mg.parameter == m.parameter_value
        && mg.terrain == m.terrain_value
        && mg.is_coastal == m.is_coastal_value
        && mg.is_riverside == m.is_riverside_value);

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
  return modifierGroups;
}