import type { BuildingCost, BuildingLevel } from "$lib/components/modules/seeds/Building";
import { ICONS, REGIMENT_ICONS } from "$lib/constants/ICONS";
import type { Modifier, ParameterModifiers } from "../modules/seeds/BuildingModifiers";

export const buildingUtils = {
    getBuildingCost,
    getConstructionTime,
    getGeneralModifiers,
    parseParameter,
    formatModifierKey,
    formatModifierValue,
    formatModifierSymbolPath,
    getIconPath,
    getBuildingIconPath
};

function getBuildingCost(cost: BuildingCost): string {
    return `${parseInt(cost.value)} ${cost.tipo.replace("cost_", "")}`;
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

function getGeneralModifiers(level: BuildingLevel): Modifier[] {
    let modifiers: Modifier[] = [];
    if (level.levy) {
        modifiers.push({
            key: "levy",
            key_text: "Levies",
            value: `${parseInt(level.levy)}`
        })
    }
    if (level.max_garrison) {
        modifiers.push({
            key: "max_garrison",
            key_text: "Garrison",
            value: `${parseInt(level.max_garrison)}`
        })
    }
    if (level.garrison_reinforcement_factor) {
        modifiers.push({
            key: "garrison_reinforcement_factor",
            key_text: "Garrison reinforcement rate",
            value: `${round(parseFloat(level.garrison_reinforcement_factor) * 100) + '%'}`
        })
    }
    return modifiers;
}

function parseParameter(pm: ParameterModifiers): string {
    let result: string[] = [];
    if (pm.parameter_key) {
        let negation = "";
        if (pm.parameter_key === "not_parameter") {
            negation += "NOT ";
        }
        result.push(negation + (pm.parameter_text ?? pm.parameter_value));
    }
    if (pm.terrain) {
        result.push("Terrain: " + pm.terrain);
    }
    if (pm.is_coastal) {
        result.push("Is coastal");
    }
    if (pm.is_riverside) {
        result.push("Is riverside");
    }
    return result.join(", and ");
}

function formatModifierKey(m: Modifier): string {
    let key = '';

    // Harcoded keys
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
        case 'monthly_legitimacy_add':
            key = 'Monthly Legitimacy';
            break;
        case 'district_build_gold_cost':
            key = 'District Construction Cost'
            break;
        case 'holding_build_gold_cost':
            key = 'Holding Construction Cost'
            break;
        // Exists but it requires further data
        case 'inverted_prosperity_per_province_size_level':
            key = 'Prosperity per Settlement Size Level below [threshold]'
            break;
        case 'monthly_control_change_per_province_size_level_under_max':
            key = 'Monthly Control per Settlement Size Level below [threshold]'
            break;
        // Other keys
        default:
            key = `${m.key_text?.trim() ?? m.key}`
    }

    return key;
}

function formatModifierValue(m: Modifier): string {
    let tValue = '';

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
    return tValue ?? m.value;
}

function formatModifierSymbolPath(m: Modifier): string[] {
    let icon_entry = Object.entries(ICONS).find(s => m.key.toLowerCase().includes(s[0]));
    let main_icon = icon_entry?.[1];
    if (m.key.includes("stationed")) {
        let maa_icon_entry = Object.entries(REGIMENT_ICONS).find(s => m.key.toLowerCase().includes(s[0]));
        if (maa_icon_entry?.[1]) {
            return [maa_icon_entry?.[1], main_icon ?? ""];
        }
    }
    return main_icon ? [main_icon] : [];
}

function getIconPath(key: string) {
    let icon_entry = Object.entries(ICONS).find(s => key.toLowerCase().includes(s[0]));
    return icon_entry?.[1] ?? "";
}

function getBuildingIconPath(icon_path: string): string {
    return `building_types/${icon_path}`;
}

// Helper functions

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}