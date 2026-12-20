import type { BuildingCost, BuildingLevel } from "$lib/components/modules/seeds/Building";
import type { Modifier, ParameterModifiers } from "../modules/seeds/BuildingModifiers";

export const buildingUtils = {
    getBuildingCost,
    getConstructionTime,
    getGeneralModifiers,
    parseParameter,
    formatModifierKey,
    formatModifierValue,
    formatModifierSymbolPath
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

const ICONS = {
    "legend": "legend_hud.dds",
    "building_slot": "flat_icons/building_slot.dds",
    "food_supply": "holding_food_supply.dds",
    "artifact": "message_feed/artifact.dds",
    "cultural_head_acceptance": "vassal_directives/improve_cultural_acceptance.dds",
    // Traits
    "governor": "traits/governor.dds",
    "poet": "traits/lifestyle_poet.dds",
    "hunter": "traits/hunter.dds",
    "confucian_education": "traits/confucian_education.dds",
    // Health
    "travel_danger": "travel_danger_types/_default_active.dds",
    "travel_safety": "travel/travel_safety_icon.dds",
    "travel_speed": "travel/travel_speed_icon.dds",
    "epidemic": "message_feed/plague.dds",
    "plague": "message_feed/plague.dds",
    "stress_gain": "stress/icon_stress_gain.dds",
    "stress_loss": "stress/icon_stress_loss.dds",
    // Schemes
    "hostile_scheme": "scheme_types/icon_scheme_hostile.dds",
    "personal_scheme": "scheme_types/icon_scheme_personal.dds",
    "learn_language": "scheme_types/icon_scheme_learn_language.dds",
    "secrecy": "schemes/icon_secrecy.dds",
    "study": "scheme_types/icon_study.dds",
    // Militar
    "fort_level": "icon_holding_castle.dds",
    "control": "control.dds",
    "raid": "message_feed/raid.dds",
    "levy": "icon_levies.dds",
    "levies": "icon_levies.dds",
    "garrison": "icon_garrison.dds",
    "advantage": "icon_battle_advantage.dds",
    "damage": "regimenttypes/unit_stat_damage.dds",
    "pursuit": "regimenttypes/unit_stat_pursuit.dds",
    "screen": "regimenttypes/unit_stat_screen.dds",
    "toughness": "regimenttypes/unit_stat_toughness.dds",
    "supply": "icon_supply.dds",
    "attrition": "attrition_2.dds",
    "siege": "regimenttypes/unit_stat_siege_progress.dds",
    "naval": "combat_effects/moving_army.dds",
    "knight": "icon_knight.dds",
    "accolade": "icon_knight.dds",
    "mercenary": "message_feed/mercenary.dds",
    // Trade
    "trade_capacity": "trade/icon_trade_capacity.dds",
    "trade_competitiveness": "trade/icon_trade_competitiveness.dds",
    "trade_route": "trade/icon_trade_route.dds",
    // Good categories
    "category_alcohol": "trade/trade_good_categories/trade_category_alcohol_small.dds",
    "category_agricultural": "trade/trade_good_categories/trade_category_agricultural_goods_small.dds",
    "category_base_metals": "trade/trade_good_categories/trade_category_base_metals_small.dds",
    "category_beasts_of_burden": "trade/trade_good_categories/trade_category_beasts_of_burden_small.dds",
    "category_books": "trade/trade_good_categories/trade_category_books_small.dds",
    "category_carpentry": "trade/trade_good_categories/trade_category_carpentry_supplies_small.dds",
    "category_cereals": "trade/trade_good_categories/trade_category_cereals_small.dds",
    "category_clothes": "trade/trade_good_categories/trade_category_clothes_small.dds",
    "category_comforts": "trade/trade_good_categories/trade_category_comforts_small.dds",
    "category_fabrics": "trade/trade_good_categories/trade_category_fabrics_small.dds",
    "category_farmed_goods": "trade/trade_good_categories/_default.dds",
    "category_incense": "trade/trade_good_categories/trade_category_incense_small.dds",
    "category_jewelry_materials": "trade/trade_good_categories/trade_category_jewelry_materials_small.dds",
    "category_luxury_consumption": "trade/trade_good_categories/trade_category_luxury_consumption_small.dds",
    "category_luxury_items": "trade/trade_good_categories/trade_category_luxury_items_small.dds",
    "category_meat": "trade/trade_good_categories/trade_category_meat_small.dds",
    "category_minerals": "trade/trade_good_categories/trade_category_minerals_small.dds",
    "category_precious_metals": "trade/trade_good_categories/trade_category_precious_metals_small.dds",
    "category_rural_goods": "trade/trade_good_categories/trade_category_rural_goods_small.dds",
    "category_seasonal": "trade/trade_good_categories/_default.dds",
    "category_stone": "trade/trade_good_categories/trade_category_stone_small.dds",
    "good_alum": "trade/trade_goods/trade_good_alum_small.dds",
    "good_amber": "trade/trade_goods/trade_good_amber_small.dds",
    "good_beer": "trade/trade_goods/trade_good_beer_small.dds",
    "good_books": "trade/trade_goods/trade_good_books_paper_small.dds",
    "good_cattle": "trade/trade_goods/trade_good_cattle_small.dds",
    "good_ceramics": "trade/trade_goods/trade_good_ceramics_small.dds",
    "good_cheese": "trade/trade_goods/trade_good_cheese_small.dds",
    "good_copper": "trade/trade_goods/trade_good_copper_small.dds",
    "good_cotton": "trade/trade_goods/trade_good_cotton_small.dds",
    "good_dyes": "trade/trade_goods/trade_good_dyes_small.dds",
    "good_fish": "trade/trade_goods/trade_good_fish_small.dds",
    "good_flax": "trade/trade_goods/trade_good_flax_small.dds",
    "good_fruit": "trade/trade_goods/trade_good_fruit_small.dds",
    "good_furs": "trade/trade_goods/trade_good_furs_small.dds",
    "good_gems": "trade/trade_goods/trade_good_gems_small.dds",
    "good_glass": "trade/trade_goods/trade_good_glass_small.dds",
    "good_grain": "trade/trade_goods/trade_good_grain_small.dds",
    "good_gold": "trade/trade_goods/trade_good_gold_small.dds",
    "good_hemp": "trade/trade_goods/trade_good_hemp_small.dds",
    "good_honey": "trade/trade_goods/trade_good_honey_small.dds",
    "good_horses": "trade/trade_goods/trade_good_horses_small.dds",
    "good_incense": "trade/trade_goods/trade_good_incense_small.dds",
    "good_iron": "trade/trade_goods/trade_good_iron_small.dds",
    "good_ivory": "trade/trade_goods/trade_good_ivory_small.dds",
    "good_jade": "trade/trade_goods/trade_good_jade_small.dds",
    "good_jewelry": "trade/trade_goods/trade_good_jewelry_small.dds",
    "good_lacquerware": "trade/trade_goods/trade_good_lacquerware_small.dds",
    "good_leather": "trade/trade_goods/trade_good_leather_small.dds",
    "good_meat": "trade/trade_goods/trade_good_meat_small.dds",
    "good_medicaments": "trade/trade_goods/trade_good_medicaments_small.dds",
    "good_millet": "trade/trade_goods/trade_good_millet_small.dds",
    "good_oil": "trade/trade_goods/trade_good_oil_small.dds",
    "good_rice": "trade/trade_goods/trade_good_rice_small.dds",
    "good_salt": "trade/trade_goods/trade_good_salt_small.dds",
    "good_silk": "trade/trade_goods/trade_good_silk_small.dds",
    "good_silver": "trade/trade_goods/trade_good_silver_small.dds",
    "good_spices": "trade/trade_goods/trade_good_spices_small.dds",
    "good_stone": "trade/trade_goods/trade_good_stone_small.dds",
    "good_sugar": "trade/trade_goods/trade_good_sugar_small.dds",
    "good_tea": "trade/trade_goods/trade_good_tea_small.dds",
    "good_textiles": "trade/trade_goods/trade_good_textiles_small.dds",
    "good_wine": "trade/trade_goods/trade_good_wine_small.dds",
    "good_wood": "trade/trade_goods/trade_good_wood_small.dds",
    "good_wool": "trade/trade_goods/trade_good_wool_small.dds",
    "trade_category_all": "trade/trade_good_categories/_default_small.dds",
    // Lifestyle
    "diplomacy_lifestyle": "lifestyles/diplomacy_lifestyle.dds",
    "martial_lifestyle": "lifestyles/martial_lifestyle.dds",
    "stewardship_lifestyle": "lifestyles/stewardship_lifestyle.dds",
    "intrigue_lifestyle": "lifestyles/intrigue_lifestyle.dds",
    "learning_lifestyle": "lifestyles/learning_lifestyle.dds",
    "wanderer_lifestyle": "lifestyles/wanderer_lifestyle.dds",
    "lifestyle": "focuses/_invalid.dds",
    // Skills
    "diplomacy": "message_feed/diplomacy_skill_temp.dds",
    "diplomatic": "message_feed/diplomacy_skill_temp.dds",
    "martial": "icon_skill_martial.dds",
    "stewardship": "icon_skill_stewardship.dds",
    "intrigue": "icon_skill_intrigue.dds",
    "learning": "icon_skill_learning.dds",
    // Resources
    "health": "modifiers/health_positive.dds",
    "prowess": "icon_prowess.dds",
    "prosperity": "prosperity.dds",
    "fertility": "icon_county_fertility.dds",
    "popular_opinion": "popular_opinion.dds",
    "province_size": "settlement_size.dds",
    "fascination": "icon_game_concept_innovation_fascination.dds",
    "prestige": "modifiers/icon_prestige_01.dds",
    "piety": "modifiers/icon_piety_christian_01.dds",
    "influence": "modifiers/icon_influence_01.dds",
    "merit": "modifiers/icon_merit_01.dds",
    "dynasty_prestige": "modifiers/icon_dynasty_prestige_01.dds", // renown
    "grandeur": "roco_tabs/roco_grandeur.dds",
    "legitimacy": "legitimacy_types/_default.dds",
    "radiance": "mandala_radiance.dds",
    "herd": "icon_herd.dds",
    "barter_goods": "icon_barter.dds",
    "dread": "icon_dread.dds",
    // Vassals
    "powerful_vassal": "powerful_vassal_icon.dds",
    "parochial": "vassal_stances/parochial.dds",
    "zealot": "vassal_stances/zealot.dds",
    "vassal": "icon_vassal.dds",
    // Gold - tax_types.dds?
    "income": "icon_gold.dds",
    "maintenance": "icon_gold.dds",
    "cost": "icon_gold.dds",
    "tax": "icon_gold.dds",
    "gold": "icon_gold.dds",
    // Otros
    "tyranny": "icon_opinion.dds",
    "short_reign": "icon_opinion.dds",
    "opinion": "icon_opinion.dds",
    "speed": "icon_time.dds",
    "domain": "icon_domain.dds",
    "maa": "flat_icons/men_at_arms.dds", // alt: icon_soldier.dds
    "men_at_arms": "flat_icons/men_at_arms.dds"
};
function formatModifierSymbolPath(m: Modifier): string {
    let icon_entry = Object.entries(ICONS).find(s => m.key.toLowerCase().includes(s[0]));
    return icon_entry?.[1] ?? "";
}

// Helper functions

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}