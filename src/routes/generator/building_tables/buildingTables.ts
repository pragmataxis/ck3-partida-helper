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
        if(m.keyText.startsWith("@")){
            let symbol = m.keyText.substring(0, m.keyText.indexOf('!')+1);
            let keyRest = m.keyText.substring(m.keyText.indexOf('!')+2); // +2 para quitar el espacio

            switch (true){
                case symbol.includes("wood"):
                case symbol.includes("carpentry"):
                    key = "{{icon|wood}} "+keyRest
                    break;
                case symbol.includes("stone"):
                    key = "{{icon|stone}} "+keyRest
                    break;
                case symbol.includes("metal"):
                    key = "{{icon|iron}} "+keyRest
                    break;
                case symbol.includes("cereal"):
                    key = "{{icon|cereal}} "+keyRest
                    break;
                case symbol.includes("command"):
                    key = "{{icon|advantage}} "+keyRest
                    break;
                    /*
                default:
                    key = keyRest
                    */
            }
        }
        else if (m.keyText?.match(/^[-a-zA-Z0-9 ]+$/)){
            key = m.keyText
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