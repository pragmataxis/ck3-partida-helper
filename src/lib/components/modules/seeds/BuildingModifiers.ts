import { getDB } from "$lib/components/utils/db-connection"
import type { Building } from "./Building"
import getAllModifiersSql from "./sql/getModifiers.sql?raw";
import getParametersText from "./sql/getParametersText.sql?raw";

// group: character | county | duchy capital | market | province
export interface ModifierGroup {
    group: string,
    subgroups: ModifierSubgroup[]
}

// subgroup: culture, rite, etc
export interface ModifierSubgroup {
    subgroup: string,
    parameterModifiers: ParameterModifiers[]
}

export interface ParameterModifiers {
    parameter_key: string | undefined | null, // null, parameter, not_parameter, dynasty perk
    parameter_value: string | undefined | null,
    parameter_text: string,
    terrain: string | undefined | null,
    is_coastal: boolean | undefined | null,
    is_riverside: boolean | undefined | null,
    trade_need_modifiers: TradeNeedModifiers[]

}

export interface TradeNeedModifiers {
    trade_good: string | undefined | null, // null, trade_good_cattle (específico), trade_good_luxury_items (categoría)
    trade_good_text: string,
    requirement_modifiers: TradeNeedRequirementsModifiers[]
}

export interface TradeNeedRequirementsModifiers {
    trade_good_requirements_string: string | undefined | null,
    trade_good_requirements: TradeGoodRequirement[],
    modifiers: Modifier[]
}

export interface TradeGoodRequirement {
    parameter_tipo: string | undefined | null, // parameter, not_parameter, dynasty perk
    parameter_value: string | undefined | null,
    parameter_text: string,
}

export interface Modifier {
    key: string,
    key_text: string,
    value: string
}

export const buildingModifierService = { fillParametersLocalization, fillBuildingsModifiers };

/**
 * Los parámetros se muestran como "grupo: parameter_text or parameter_text and grupo: parameter_text or parameter_text"
 */
let cacheParameterLocalization: Map<string, string> = new Map();
async function fillParametersLocalization() {
    if (cacheParameterLocalization.size > 0) {
        return;
    }
    const db = await getDB();
    let result = await db.select<{
        grupo: string,
        parameter_key: string,
        parameter_text: string
    }[]>(getParametersText);

    let rawPL: { key: string, groups: { group: string, texts: string[] }[] }[] = []
    result.forEach(r => {
        let pKey = rawPL.find(rpl => rpl.key === r.parameter_key);
        if (!pKey) {
            pKey = { key: r.parameter_key, groups: [] }
            rawPL.push(pKey);
        }

        let pGroup = pKey.groups.find(pk => pk.group === r.grupo);
        if (!pGroup) {
            pGroup = { group: r.grupo, texts: [] }
            pKey.groups.push(pGroup);
        }

        pGroup.texts.push(r.parameter_text ?? r.parameter_key)
    });
    rawPL.forEach(rpl => {
        cacheParameterLocalization.set(rpl.key, rpl.groups.map(g => g.group + ": " + g.texts.join(" or ")).join(", and "));
    })
}

async function fillBuildingsModifiers(buildings: Building[]) {
    buildings.forEach(b => {
        b.levels.forEach(async bl => {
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
        modifier_text: string,
        modifier_value: string,
        parameter_key: string | undefined | null,
        parameter_value: string | undefined | null,
        terrain_value: string | undefined | null,
        is_coastal_value: boolean | undefined | null,
        is_riverside_value: boolean | undefined | null,
        trade_good: string | undefined | null,
        trade_good_text: string | undefined | null,
        trade_good_requirements: string | undefined | null,
    }[]>(getAllModifiersSql, [fullname]);

    let modifierGroups: ModifierGroup[] = [];
    // por cada modificador encontrado
    allModifiers.forEach(m => {
        let [group, ...restTipo] = m.tipo?.replace("duchy_capital_county", "duchy capital").replace("_modifier", "").split("_");
        let subgroup = restTipo.join(" ");

        // si es de un grupo nuevo, lo crea - puede estar vacío, es correcto
        let modGroup = modifierGroups.find(mg => mg.group === group);
        if (!modGroup) {
            modGroup = { group, subgroups: [] };
            modifierGroups.push(modGroup);
        }

        // si es de un subgrupo nuevo, lo crea
        // un subgrupo puede estar vacío cuando es no parametrizado, como "character_modifier". esto es correcto
        let modSubgroup = modGroup.subgroups?.find(msg => msg.subgroup === subgroup);
        if (!modSubgroup) {
            modSubgroup = { subgroup, parameterModifiers: [] };
            modGroup.subgroups.push(modSubgroup);
        }

        // comprueba que su combinación de parámetro + terrain + is_coastal + is_riverside exista, y si no, lo crea - pueden estar todos vacíos
        let paraModifier = modSubgroup?.parameterModifiers.find(pm =>
            pm.parameter_key == m.parameter_key
            && pm.parameter_value == m.parameter_value
            && pm.terrain == m.terrain_value
            && pm.is_coastal == m.is_coastal_value
            && pm.is_riverside == m.is_riverside_value
        );
        if (!paraModifier) {
            paraModifier = {
                parameter_key: m.parameter_key,
                parameter_value: m.parameter_value,
                parameter_text: m.parameter_value ? cacheParameterLocalization.get(m.parameter_value) ?? m.parameter_value : "",
                terrain: m.terrain_value?.replace("_", " "),
                is_coastal: m.is_coastal_value,
                is_riverside: m.is_riverside_value,
                trade_need_modifiers: []
            };
            modSubgroup?.parameterModifiers.push(paraModifier);
        }

        // comprueba que su trade_good_need exista, y si no, lo crea - puede estar vacío
        let tradeNeedModifier = paraModifier.trade_need_modifiers.find(tnm => tnm.trade_good === m.trade_good);
        if (!tradeNeedModifier) {
            tradeNeedModifier = {
                trade_good: m.trade_good,
                trade_good_text: m.trade_good_text ?? m.trade_good ?? "",
                requirement_modifiers: []
            };
            paraModifier.trade_need_modifiers.push(tradeNeedModifier);
        }

        // comprueba que su requirement para el trade good need exista, y si no, lo crea - puede estar vacío
        let requirementModifier = tradeNeedModifier.requirement_modifiers.find(tnr => tnr.trade_good_requirements_string === m.trade_good_requirements);
        if (!requirementModifier) {
            requirementModifier = {
                trade_good_requirements_string: m.trade_good_requirements,
                trade_good_requirements: getTradeGoodRequirements(m.trade_good_requirements),
                modifiers: []
            }
            tradeNeedModifier.requirement_modifiers.push(requirementModifier);
        }

        requirementModifier.modifiers.push({
            key: m.modifier_key,
            key_text: m.modifier_text ?? m.modifier_key,
            value: m.modifier_value
        });
    });
    cacheModifiers.set(fullname, modifierGroups);
    return cacheModifiers.get(fullname) ?? [];
}

function getTradeGoodRequirements(trade_good_requirements?: string | null): TradeGoodRequirement[] {
    let requirements: TradeGoodRequirement[] = [];
    trade_good_requirements?.split(", ").forEach(tgr => {
        let [tipo, parameter] = tgr.split(": ");

        let pre_para_text = "";
        if (tipo.startsWith("not_")) {
            pre_para_text = "NOT "
        }
        let parameter_text = cacheParameterLocalization.get(parameter);
        if (tipo == "province_size") { // si no aparece como un número sin ningún identificador
            parameter_text = "province size " + parameter
        }

        requirements.push({
            parameter_tipo: tipo,
            parameter_value: parameter,
            parameter_text: parameter_text ? pre_para_text + parameter_text : parameter
        })
    })
    return requirements;
}