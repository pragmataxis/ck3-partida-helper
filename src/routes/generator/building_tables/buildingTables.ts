import type { Building, BuildingCost, BuildingModifierGroups } from "$lib/components/modules/seeds/Building";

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

function getModifiers(groupedModifiers: BuildingModifierGroups[], group: string): string {
    let modifiers = groupedModifiers?.find(gm => gm.group === group)?.modifiers;
    let listed = "";
    modifiers?.forEach(m => {
        let key = m.key;
        let nValue: number;
        let tValue = '';
        // Si key empieza por símbolo (@)
        if (m.keyText?.startsWith("@")) {
            let symbol = m.keyText.substring(0, m.keyText.indexOf('!') + 1);
            let keyRest = m.keyText.substring(m.keyText.indexOf('!') + 2); // +2 para quitar el espacio

            switch (true) {
                case symbol.includes("clan"):
                    key = "{{icon|clan}} " + keyRest
                    break;
                case symbol.includes("republic"):
                    key = "{{icon|republic}} " + keyRest
                    break;
                // Commander
                case symbol.includes("command"):
                    key = "{{icon|advantage}} " + keyRest
                    break;
                // Trade goods
                case symbol.includes("wood"):
                case symbol.includes("carpentry"):
                    key = "{{icon|wood}} " + keyRest
                    break;
                case symbol.includes("stone"):
                    key = "{{icon|stone}} " + keyRest
                    break;
                case symbol.includes("cereal"):
                case symbol.includes("grain"):
                    key = "{{icon|grain}} " + keyRest
                    break;
                case symbol.includes("book"):
                    key = "{{icon|books}} " + keyRest
                    break;
                case symbol.includes("copper"):
                    key = "{{icon|copper}} " + keyRest
                    break;
                case symbol.includes("iron"):
                case symbol.includes("metal"):
                    key = "{{icon|iron}} " + keyRest
                    break;
                case symbol.includes("gold"):
                    key = "{{icon|gold}} " + keyRest
                    break;
                case symbol.includes("silver"):
                case symbol.includes("precious_metal"):
                    key = "{{icon|silver}} " + keyRest
                    break;
                case symbol.includes("jewelry"):
                case symbol.includes("luxury"):
                    key = "{{icon|jewelry}} " + keyRest
                    break;
                case symbol.includes("comfort"):
                    key = "{{icon|comforts}} " + keyRest
                    break;
                case symbol.includes("farmed_good"):
                    key = "{{icon|farmed goods}} " + keyRest
                    break;
                case symbol.includes("fabric"):
                case symbol.includes("clothes"):
                    key = "{{icon|fabric}} " + keyRest
                    break;
                case symbol.includes("textil"):
                    key = "{{icon|textiles}} " + keyRest
                    break;
                case symbol.includes("beasts_of_burden"):
                    key = "{{icon|livestock}} " + keyRest
                    break;
                case symbol.includes("cattle"):
                    key = "{{icon|cattle}} " + keyRest
                    break;
                case symbol.includes("lacquerware"):
                    key = "{{icon|lacquerware}} " + keyRest
                    break;
                case symbol.includes("salt"):
                    key = "{{icon|salt}} " + keyRest
                    break;
                case symbol.includes("leather"):
                    key = "{{icon|leather}} " + keyRest
                    break;
                case symbol.includes("dyes"):
                    key = "{{icon|dyes}} " + keyRest
                    break;
                case symbol.includes("incense"):
                    key = "{{icon|incense}} " + keyRest
                    break;
                case symbol.includes("alcohol"):
                    key = "{{icon|alcohol}} " + keyRest
                    break;
                case symbol.includes("wine"):
                    key = "{{icon|wine}} " + keyRest
                    break;
                case symbol.includes("cotton"):
                    key = "{{icon|cotton}} " + keyRest
                    break;
                case symbol.includes("silk"):
                    key = "{{icon|silk}} " + keyRest
                    break;
                case symbol.includes("ceramic"):
                    key = "{{icon|ceramics}} " + keyRest
                    break;
                case symbol.includes("wool"):
                    key = "{{icon|wool}} " + keyRest
                    break;
                case symbol.includes("spice"):
                    key = "{{icon|spices}} " + keyRest
                    break;
                case symbol.includes("tea"):
                    key = "{{icon|tea}} " + keyRest
                    break;
                case symbol.includes("sugar"):
                    key = "{{icon|sugar}} " + keyRest
                    break;
                case symbol.includes("glass"):
                    key = "{{icon|glass}} " + keyRest
                    break;
                case symbol.includes("alum"):
                    key = "{{icon|alum}} " + keyRest
                    break;
                case symbol.includes("furs"):
                    key = "{{icon|furs}} " + keyRest
                    break;
                case symbol.includes("amber"):
                    key = "{{icon|amber}} " + keyRest
                    break;
                case symbol.includes("ivory"):
                    key = "{{icon|ivory}} " + keyRest
                    break;
                case symbol.includes("jade"):
                    key = "{{icon|jade}} " + keyRest
                    break;
                case symbol.includes("fruit"):
                    key = "{{icon|fruit}} " + keyRest
                    break;
                case symbol.includes("honey"):
                    key = "{{icon|honey}} " + keyRest
                    break;
                case symbol.includes("medicament"):
                    key = "{{icon|medicaments}} " + keyRest
                    break;
                case symbol.includes("rice"):
                    key = "{{icon|rice}} " + keyRest
                    break;
                case symbol.includes("meat"):
                    key = "{{icon|meat}} " + keyRest
                    break;
                case symbol.includes("beer"):
                    key = "{{icon|beer}} " + keyRest
                    break;
                case symbol.includes("gems"):
                    key = "{{icon|gems}} " + keyRest
                    break;
                case symbol.includes("flax"):
                    key = "{{icon|flax}} " + keyRest
                    break;
                case symbol.includes("fish"):
                    key = "{{icon|fish}} " + keyRest
                    break;
                case symbol.includes("oil"):
                    key = "{{icon|oil}} " + keyRest
                    break;
                case symbol.includes("hemp"):
                    key = "{{icon|hemp}} " + keyRest
                    break;
                case symbol.includes("millet"):
                    key = "{{icon|millet}} " + keyRest
                    break;
                case symbol.includes("cheese"):
                    key = "{{icon|cheese}} " + keyRest
                    break;
                // Other
                case symbol.includes("horse"):
                    key = "{{icon|horse}} " + keyRest
                    break;
                /*
            default:
                key = keyRest
                */
            }
        }
        else if (m.keyText?.match(/^[-a-zōA-Z0-9 ()']+$/)) {
            key = m.keyText
            // common symbols
            switch (true) {
                case m.key.includes("health"):
                    key = "{{icon|health}} " + key;
                    break;
                case m.key.includes("stress_loss"):
                    key = "{{icon|Stress Loss}} " + key;
                    break;
                case m.key.includes("stress_gain"):
                    key = "{{icon|Stress Gain}} " + key;
                    break;
                case m.key.includes("plague"):
                    key = "{{icon|plague}} " + key;
                    break;
                case m.key.includes("popular_opinion"):
                    key = "{{icon|popular opinion}} " + key;
                    break;
                case m.key.includes("opinion"):
                    key = "{{icon|opinion}} " + key;
                    break;
                case m.key.includes("artifact"):
                    key = "{{icon|artifact}} " + key;
                    break;
                case m.key.includes("building"):
                case m.key.includes("settlement"):
                    key = "{{icon|Settlement Size}} " + key;
                    break;
                case m.key.includes("dread"):
                    key = "{{icon|dread}} " + key;
                    break;
                case m.key.includes("grandeur"):
                    key = "{{icon|grandeur}} " + key;
                    break;
                case m.key.includes("competitiveness"):
                    key = "{{icon|trade competitiveness}} " + key;
                    break;
                //money
                case m.key.includes("price"):
                case m.key.includes("income"):
                case m.key.includes("tax"):
                case m.key.includes("gold"):
                    key = "{{icon|gold}} " + key;
                    break;
                case m.key.includes("prosperity"):
                    key = "{{icon|prosperity}} " + key;
                    break;
                //resources
                case m.key.includes("prestige"):
                    key = "{{icon|prestige}} " + key;
                    break;
                case m.key.includes("piety"):
                    key = "{{icon|piety}} " + key;
                    break;
                case m.key.includes("renown"):
                    key = "{{icon|renown}} " + key;
                    break;
                case m.key.includes("legitimacy"):
                    key = "{{icon|legitimacy}} " + key;
                    break;
                case m.key.includes("herd"):
                    key = "{{icon|herd}} " + key;
                    break;
                case m.key.includes("influence"):
                    key = "{{icon|influence}} " + key;
                    break;
                case m.key.includes("merit"):
                    key = "{{icon|merit}} " + key;
                    break;
                // travel
                case m.key.includes("travel_danger"):
                    key = "{{icon|Travel Danger}} " + key;
                    break;
                case m.key.includes("travel_safety"):
                    key = "{{icon|Travel Safety}} " + key;
                    break;
                case m.key.includes("travel_speed"):
                    key = "{{icon|Travel Speed}} " + key;
                    break;
                // militar
                case m.key.includes("prowess"):
                    key = "{{icon|prowess}} " + key;
                    break;
                case m.key.includes("garrison"):
                    key = "{{icon|garrison}} " + key;
                    break;
                case m.key.includes("damage"):
                    key = "{{icon|damage}} " + key;
                    break;
                case m.key.includes("toughness"):
                    key = "{{icon|toughness}} " + key;
                    break;
                case m.key.includes("supply"):
                    key = "{{icon|supply}} " + key;
                    break;
                case m.key.includes("raid"):
                    key = "{{icon|raid}} " + key;
                    break;
                case m.key.includes("siege"):
                    key = "{{icon|siege progress}} " + key;
                    break;
                case m.key.includes("levy"):
                case m.key.includes("levies"):
                case m.key.includes("maa"):
                    key = "{{icon|levies}} " + key;
                    break;
                case m.key.includes("knight"):
                case m.key.includes("accolade"):
                    key = "{{icon|knight}} " + key;
                    break;
                case m.key.includes("control"):
                    key = "{{icon|control}} " + key;
                    break;
                case m.key.includes("fort"):
                    key = "{{icon|fort level}} " + key;
                    break;
                // schemes
                case m.key.includes("scheme"):
                    key = "{{icon|scheme}} " + key;
                    break;
                // lifestyles
                case m.key.includes("diplomacy_lifestyle"):
                    key = "{{icon|diplomacy lifestyle}} " + key;
                    break;
                case m.key.includes("martial_lifestyle"):
                    key = "{{icon|martial lifestyle}} " + key;
                    break;
                case m.key.includes("stewardship_lifestyle"):
                    key = "{{icon|stewardship lifestyle}} " + key;
                    break;
                case m.key.includes("intrigue_lifestyle"):
                    key = "{{icon|intrigue lifestyle}} " + key;
                    break;
                case m.key.includes("learning_lifestyle"):
                    key = "{{icon|learning lifestyle}} " + key;
                    break;
                case m.key.includes("diplomacy"):
                    key = "{{icon|diplomacy}} " + key;
                    break;
                case m.key.includes("martial"):
                    key = "{{icon|martial}} " + key;
                    break;
                case m.key.includes("stewardship"):
                    key = "{{icon|stewardship}} " + key;
                    break;
                case m.key.includes("intrigue"):
                    key = "{{icon|intrigue}} " + key;
                    break;
                case m.key.includes("learning"):
                    key = "{{icon|learning}} " + key;
                    break;
            }
        }
        else {
            // common symbols
            switch (true) {
                case m.key.includes("health"):
                    key = "{{icon|health}} " + key;
                    break;
                case m.key.includes("stress_loss"):
                    key = "{{icon|Stress Loss}} " + key;
                    break;
                case m.key.includes("stress_gain"):
                    key = "{{icon|Stress Gain}} " + key;
                    break;
                case m.key.includes("plague"):
                    key = "{{icon|plague}} " + key;
                    break;
                case m.key.includes("popular_opinion"):
                    key = "{{icon|popular opinion}} " + key;
                    break;
                case m.key.includes("opinion"):
                    key = "{{icon|opinion}} " + key;
                    break;
                case m.key.includes("artifact"):
                    key = "{{icon|artifact}} " + key;
                    break;
                case m.key.includes("building"):
                case m.key.includes("settlement"):
                    key = "{{icon|Settlement Size}} " + key;
                    break;
                case m.key.includes("dread"):
                    key = "{{icon|dread}} " + key;
                    break;
                case m.key.includes("grandeur"):
                    key = "{{icon|grandeur}} " + key;
                    break;
                case m.key.includes("competitiveness"):
                    key = "{{icon|trade competitiveness}} " + key;
                    break;
                //money
                case m.key.includes("price"):
                case m.key.includes("income"):
                case m.key.includes("tax"):
                case m.key.includes("gold"):
                case m.key.includes("cost"):
                    key = "{{icon|gold}} " + key;
                    break;
                case m.key.includes("prosperity"):
                    key = "{{icon|prosperity}} " + key;
                    break;
                //resources
                case m.key.includes("prestige"):
                    key = "{{icon|prestige}} " + key;
                    break;
                case m.key.includes("piety"):
                    key = "{{icon|piety}} " + key;
                    break;
                case m.key.includes("renown"):
                    key = "{{icon|renown}} " + key;
                    break;
                case m.key.includes("legitimacy"):
                    key = "{{icon|legitimacy}} " + key;
                    break;
                case m.key.includes("herd"):
                    key = "{{icon|herd}} " + key;
                    break;
                case m.key.includes("influence"):
                    key = "{{icon|influence}} " + key;
                    break;
                case m.key.includes("merit"):
                    key = "{{icon|merit}} " + key;
                    break;
                // travel
                case m.key.includes("travel_danger"):
                    key = "{{icon|Travel Danger}} " + key;
                    break;
                case m.key.includes("travel_safety"):
                    key = "{{icon|Travel Safety}} " + key;
                    break;
                case m.key.includes("travel_speed"):
                    key = "{{icon|Travel Speed}} " + key;
                    break;
                // militar
                case m.key.includes("prowess"):
                    key = "{{icon|prowess}} " + key;
                    break;
                case m.key.includes("garrison"):
                    key = "{{icon|garrison}} " + key;
                    break;
                case m.key.includes("damage"):
                    key = "{{icon|damage}} " + key;
                    break;
                case m.key.includes("toughness"):
                    key = "{{icon|toughness}} " + key;
                    break;
                case m.key.includes("pursuit"):
                    key = "{{icon|pursuit}} " + key;
                    break;
                case m.key.includes("screen"):
                    key = "{{icon|screen}} " + key;
                    break;
                case m.key.includes("supply"):
                    key = "{{icon|supply}} " + key;
                    break;
                case m.key.includes("raid"):
                    key = "{{icon|raid}} " + key;
                    break;
                case m.key.includes("siege"):
                    key = "{{icon|siege progress}} " + key;
                    break;
                case m.key.includes("levy"):
                case m.key.includes("levies"):
                case m.key.includes("maa"):
                    key = "{{icon|levies}} " + key;
                    break;
                case m.key.includes("knight"):
                case m.key.includes("accolade"):
                    key = "{{icon|knight}} " + key;
                    break;
                case m.key.includes("control"):
                    key = "{{icon|control}} " + key;
                    break;
                case m.key.includes("fort"):
                    key = "{{icon|fort level}} " + key;
                    break;
                // schemes
                case m.key.includes("scheme"):
                    key = "{{icon|scheme}} " + key;
                    break;
                // lifestyles
                case m.key.includes("diplomacy_lifestyle"):
                    key = "{{icon|diplomacy lifestyle}} " + key;
                    break;
                case m.key.includes("martial_lifestyle"):
                    key = "{{icon|martial lifestyle}} " + key;
                    break;
                case m.key.includes("stewardship_lifestyle"):
                    key = "{{icon|stewardship lifestyle}} " + key;
                    break;
                case m.key.includes("intrigue_lifestyle"):
                    key = "{{icon|intrigue lifestyle}} " + key;
                    break;
                case m.key.includes("learning_lifestyle"):
                    key = "{{icon|learning lifestyle}} " + key;
                    break;
                case m.key.includes("diplomacy"):
                    key = "{{icon|diplomacy}} " + key;
                    break;
                case m.key.includes("martial"):
                    key = "{{icon|martial}} " + key;
                    break;
                case m.key.includes("stewardship"):
                    key = "{{icon|stewardship}} " + key;
                    break;
                case m.key.includes("intrigue"):
                    key = "{{icon|intrigue}} " + key;
                    break;
                case m.key.includes("learning"):
                    key = "{{icon|learning}} " + key;
                    break;
            }
        }
        nValue = parseFloat(m.value);
        if (nValue > 0) {
            tValue += '+'
        }
        if (m.key.endsWith("_mult") || m.key.endsWith("_rate") || m.key.endsWith("_growth") || m.key.endsWith("_factor")
            || m.key.endsWith("_time") || m.key.includes("monthly_control_change")) {
            nValue = round(nValue) * 100;
            tValue += `${nValue}%`;
        }
        else {
            tValue += nValue;
        }
        // añadido el set good, no porque realmente sea set good, sino porque se joden las tablas cuando son números negativos
        listed += `\n*${setGood(tValue ?? m.value)} ${key}`;
    });
    return listed;
}

function setGood(data: any) {
    return `{{green|${data}}}`;
}

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}