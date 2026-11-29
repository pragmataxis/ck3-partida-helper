import type { Building, BuildingCost, BuildingModifier, BuildingModifierGroup, BuildingParametrizedModifiers } from "$lib/components/modules/seeds/Building";

export const buildingTables = { getBuildingCost: getBuildingCosts, getConstructionTime, getGeneralModifiers, getModifiers };

function getBuildingCosts(costs: BuildingCost[]): string {
    let costsText = "";

    costs?.forEach(c => {
        switch (c.tipo) {
            case "cost_gold":
                costsText += `\n*{{icon|gold}} ${parseInt(c.value)}`;
                break;
            case "cost_prestige":
                costsText += `\n*{{icon|prestige}} ${parseInt(c.value)}`;
                break;
            case "cost_piety":
                costsText += `\n*{{icon|piety}} ${parseInt(c.value)}`;
                break;
            default:
            // Do nothing
        }
    });

    return costsText;
}

function getGeneralModifiers(building: Building): string {
    let modifiers = "";
    modifiers += building.levy ? `\n*{{icon|levies}} ${setGood(parseInt(building.levy))} Levies` : "";
    modifiers += building.max_garrison ? `\n*{{icon|garrison}} ${setGood(parseInt(building.max_garrison))} Garrison` : "";
    modifiers += building.garrison_reinforcement_factor ? `\n*{{icon|garrison}} ${setGood(round(parseFloat(building.garrison_reinforcement_factor)) + '%')} Garrison reinforcement rate` : "";
    return modifiers;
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

// Symbols in the order they should be checked
const SYMBOLS: Record<string, string> = {
    // Militar
    "command": "advantage",
    "advantage": "advantage",
    "garrison": "garrison",
    "damage": "damage",
    "toughness": "toughness",
    "pursuit": "pursuit",
    "screen": "screen",
    "supply": "supply",
    "raid": "raid",
    "siege": "siege progress",
    "levy": "levies",
    "levies": "levies",
    "maa": "levies",
    "men_at_arms": "levies",
    "knight": "knight",
    "accolade": "knight",
    "control": "control",
    "fort": "fort level",
    "attrition": "attrition",
    "movement_speed": "moving army",
    "naval_movement": "moving army",
    // Goods
    "carpentry": "wood",
    "wood": "wood",
    "base_metal": "base metals",
    "precious_metal": "precious metals",
    "copper": "copper",
    "silver": "silver",
    "iron": "iron",
    "metal": "metal",
    "farmed_good": "farmed goods",
    "book": "books",
    "paper": "books",
    "fabric": "fabric",
    "clothes": "clothes",
    "textil": "textiles",
    "lacquerware": "lacquerware",
    "salt": "salt",
    "leather": "leather",
    "dyes": "dyes",
    "incense": "incense",
    "alcohol": "alcohol",
    "wine": "wine",
    "cotton": "cotton",
    "silk": "silk",
    "ceramic": "ceramics",
    "wool": "wool",
    "stone": "stone",
    "spice": "spices",
    "tea": "tea",
    "sugar": "sugar",
    "glass": "glass",
    "alum": "alum",
    "furs": "furs",
    "amber": "amber",
    "ivory": "ivory",
    "jade": "jade",
    "fruit": "fruit",
    "honey": "honey",
    "medicament": "medicaments",
    "cereal": "cereal",
    "grain": "grain",
    "meat": "meat",
    "beer": "beer",
    "gems": "gems",
    "flax": "flax",
    "fish": "fish",
    "oil": "oil",
    "hemp": "hemp",
    "millet": "millet",
    "cheese": "cheese",
    "horses": "horses",
    "horse": "horse",
    "luxury_items": "luxury items",
    // Health
    "health": "health",
    "stress_loss": "stress oss",
    "stress_gain": "stress gain",
    "plague": "plague",
    "epidemic": "plague",
    // Opinion
    "popular_opinion": "popular opinion",
    "opinion": "opinion",
    "short_reign": "opinion",
    // Others
    "artifact": "artifact",
    "building": "settlement size",
    "settlement": "settlement size",
    "size": "settlement size",
    "build_speed": "time",
    // resources
    "fertility": "fertility",
    "dread": "dread",
    "tyranny": "tyranny",
    "governor": "governor efficiency",
    "prowess": "prowess",
    "legend": "legend",
    "grandeur": "grandeur",
    "competitiveness": "trade competitiveness",
    "trade_route": "trade route",
    "prosperity": "prosperity",
    "prestige": "prestige",
    "piety": "piety",
    "renown": "renown",
    "legitimacy": "legitimacy",
    "herd": "herd",
    "barter_good": "barter goods",
    "influence": "influence",
    "merit": "merit",
    "price": "gold",
    "income": "gold",
    "tax": "gold",
    "gold": "gold",
    "cost": "gold",
    "maintenance": "gold",
    // Rice only (to be after "price")
    "rice": "rice",
    "trade_goods": "trade goods",
    "trade_category_all": "trade goods",
    // Travel
    "travel_danger": "Travel Danger",
    "travel_safety": "Travel Safety",
    "travel_speed": "Travel Speed",
    // Lifestyle
    "diplomacy_lifestyle": "diplomacy lifestyle",
    "martial_lifestyle": "martial lifestyle",
    "stewardship_lifestyle": "stewardship lifestyle",
    "intrigue_lifestyle": "intrigue lifestyle",
    "learning_lifestyle": "learning lifestyle",
    "diplomacy": "diplomacy",
    "diplomatic": "diplomacy",
    "martial": "martial",
    "stewardship": "stewardship",
    "intrigue": "intrigue",
    "learning": "learning",
    "lifestyle": "focus invalid",
    // others
    "culture": "culture",
    "cultural": "culture",
    "scheme": "scheme",
}

function getModifiers(allModifiers: BuildingModifierGroup[], group: string): string {
    let list = "";
    let modGroup = allModifiers?.find(gm => gm.group === group);
    list = getNonParaModifiers(list, modGroup);
    modGroup?.paraModifiers.forEach(pm => {
        list = getParaModifiers(list, pm);
    });
    return list;
}

function getNonParaModifiers(list: string, group: BuildingModifierGroup | undefined): string {
    let modifiers = group?.nonparaModifiers;
    modifiers?.forEach(m => {
        list = parseModifier(list, m);
    });
    return list;
}

function getParaModifiers(list: string, pm: BuildingParametrizedModifiers): string {
    list += `\nParameter: ${pm.parameter}`;
    pm.modifiers?.forEach(m => {
        list = parseModifier(list, m);
    });
    return list;
}

function parseModifier(list: string, m: BuildingModifier): string {
    let key = '';
    let tValue = '';
    // Hardcoded keys (véase Building.ts)
    switch (m.key) {
        case 'character_capital_county_monthly_prosperity_growth_add':
            key = '{{icon|prosperity}} Capital County Monthly Prosperity Growth';
            break;
        case 'character_capital_county_monthly_control_change_add':
            key = '{{icon|control}} Capital County Monthly Control';
            break;
        case 'negate_health_penalty_add':
            key = '{{icon|health}} Negate Health Penalty';
            break;
        case 'negate_learning_penalty_add':
            key = '{{icon|learning}} Negated Learning Penalty';
            break;
        case 'build_gold_cost':
            key = '{{icon|gold}} Construction Cost'
            break;
        case 'build_prestige_cost':
            key = '{{icon|prestige}} Construction Cost'
            break;
        case 'build_speed':
            key = '{{icon|time}} Construction Time'
            break;
        case 'different_faith_popular_opinion_mult':
            key = '{{icon|popular opinion}} Different Faith Popular Opinion';
            break;
        case 'epidemic_travel_danger':
            key = '{{icon|gold}} Plague Danger'
            break;
        case 'advantage_against_coreligionists':
            key = '{{icon|advantage}} Advantage against co-religionists'
            break;
        // Other keys
        default:
            let s = Object.keys(SYMBOLS).find(k => m.key.toLowerCase().includes(k));
            key = `{{icon|${s ? SYMBOLS[s] : ''}}} ${m.keyText?.trim() ?? m.key}`;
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
    list += `\n*${setGood(tValue ?? m.value)} ${key}`;
    return list;
}

function setGood(data: any) {
    return `{{green|${data}}}`;
}

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}