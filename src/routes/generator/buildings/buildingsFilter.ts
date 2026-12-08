import type { Building, BuildingCost, BuildingLevel, Modifier, ModifierGroup, ParametrizedModifiers, ParametrizedModifiersType } from "$lib/components/modules/seeds/Building";

export const filter = {
    getBuildingCost: getBuildingCost,
    getConstructionTime: getConstructionTime,
    getGeneralModifiers: getGeneralModifiers,
    parseParameter: parseParameter,
    parseModifier: parseModifier
};

function getBuildingCost(cost: BuildingCost): string {
    return `${parseInt(cost.value)} ${cost.tipo.replace("cost_","")}`;
}

function getConstructionTime(construction_time: string): string {
    if (!construction_time) return '';
    let days = parseInt(construction_time);
    if (days >= 365) {
        let years = days / 365;
        days = days % 365;
        if (years > 1) {
            return `${years} years` + (days ? `, ${days} days` : "");
        } else {
            return `${years} year` + (days ? `, ${days} days` : "");
        }
    } else if (days >= 30) {
        let months = days / 30;
        days = days % 30;
        return `${months} months` + (days ? `, ${days} days` : "");
    } else {
        return `${days} days`;
    }
}

function getGeneralModifiers(level: BuildingLevel): string[] {
    let modifiers: string[] = [];
    level.levy ? modifiers.push(`${parseInt(level.levy)} Levies`) : null;
    level.max_garrison ? modifiers.push(`${parseInt(level.max_garrison)} Garrison`) : null;
    level.garrison_reinforcement_factor ? modifiers.push(`${round(parseFloat(level.garrison_reinforcement_factor) * 100) + '%'} Garrison reinforcement rate`) : null;
    return modifiers;
}

function parseParameter(pm: ParametrizedModifiers): string{
    let result: string[] = [];
    if (pm.trade_good){
        result.push(`If fulfilled trade good: ${pm.trade_good_text??pm.trade_good}`)
    }
    if (pm.parameter_value){
        result.push(pm.parameterText ?? pm.parameter_value);
    }
    if (pm.terrain){
        result.push("Terrain: "+pm.terrain);
    }
    if (pm.is_coastal){
        result.push("Is coastal");
    }
    if (pm.is_riverside){
        result.push("Is riverside");
    }
    return result.join(" and ");
}

function parseModifier(m: Modifier): string {
    let key = '';
    let tValue = '';

    // Hardcoded keys (véase Building.ts)
    switch (m.key) {
        case 'character_capital_county_monthly_prosperity_growth_add':
            key = 'Capital County Monthly Prosperity Growth';
            break;
        case 'character_capital_county_monthly_control_change_add':
            key = 'Capital County Monthly Control';
            break;
        case 'negate_health_penalty_add':
            key = 'Negate Health Penalty';
            break;
        case 'negate_learning_penalty_add':
            key = 'Negated Learning Penalty';
            break;
        case 'build_gold_cost':
            key = 'Construction Cost'
            break;
        case 'build_prestige_cost':
            key = 'Construction Cost'
            break;
        case 'build_speed':
            key = 'Construction Time'
            break;
        case 'different_faith_popular_opinion_mult':
            key = 'Different Faith Popular Opinion';
            break;
        case 'epidemic_travel_danger':
            key = 'Plague Danger'
            break;
        case 'advantage_against_coreligionists':
            key = 'Advantage against co-religionists'
            break;
        // Exists but it requires further data (Prosperity per Settlement Size Level below #TOOLTIP:STATIC_MODIFIER,province_size_level_[GetDefine( 'NProvince', 'MAX_PROVINCE_SIZE_LEVEL' )] #V #L [GetDefine( 'NProvince', 'MAX_PROVINCE_SIZE_LEVEL' )]#!#!#!)
        case 'inverted_prosperity_per_province_size_level':
            key = 'Prosperity per Settlement Size Level below [threshold]'
            break;
        // Other keys
        default:
            key = `${m.keyText?.trim() ?? m.key}`
    }

    let nValue = round(parseFloat(m.value));
    if (nValue > 0) {
        tValue += '+'
    }
    if (m.key.endsWith("_mult") || m.key.endsWith("_rate") || m.key.endsWith("_growth") || m.key.endsWith("_factor")
        || m.key.endsWith("_time") || m.key.includes("monthly_control_change")) {
        nValue = round(nValue * 100);
        tValue += `${nValue}%`;
    }
    else {
        tValue += nValue;
    }
    return `${tValue ?? m.value} ${key}`;
}

// Helper functions

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}