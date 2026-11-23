import type { Building, BuildingCost, BuildingModifierGroups } from "$lib/components/modules/seeds/Building";

export const buildingTables = { getBuildingCost: getBuildingCosts, getConstructionTime, getGeneralModifiers, getModifiers };

function getBuildingCosts(costs: BuildingCost[]): string {
    let costsText = "";

    costs?.forEach(c => {
        switch (c.tipo) {
            case "cost_gold":
                costsText += `{{icon|gold}} ${parseInt(c.value)}\n`;
                break;
            case "cost_prestige":
                costsText += `{{icon|prestige}} ${parseInt(c.value)}\n`;
                break;
            case "cost_piety":
                costsText += `{{icon|piety}} ${parseInt(c.value)}\n`;
                break;
            default:
                // Do nothing
        }
    });

    return costsText.trim();
}

function getGeneralModifiers(building: Building): string {
    let modifiers = "";
    modifiers += building.levy ? `{{icon|levies}} ${setGood(parseInt(building.levy))} Levies\n` : "";
    modifiers += building.max_garrison ? `{{icon|garrison}} ${setGood(parseInt(building.max_garrison))} Garrison\n` : "";
    modifiers += building.garrison_reinforcement_factor ? `{{icon|garrison}} ${setGood(Math.trunc(parseFloat(building.garrison_reinforcement_factor) * 100))}% Garrison reinforcement rate\n` : "";
    return modifiers.trim();
}

function getConstructionTime(construction_time: string): string {
    let days = parseFloat(construction_time);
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
    let list = "";
    modifiers?.forEach(m => {
        // oh dios mío de verdad se puede hacer. busca el modifier_key
        // de cualquier modifier en los archivos del juego
        // ESTÁN en localization/modifiers
    });
    return list ?? `(${group})`;
}

function setGood(data: any) {
    return `{{green|${data}}}`;
}