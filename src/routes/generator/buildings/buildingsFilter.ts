import type { Building, BuildingCost, BuildingModifier, BuildingModifierGroup, BuildingParametrizedModifiers } from "$lib/components/modules/seeds/Building";

export const filter = { 
    getBuildingCost: getBuildingCost, 
    getConstructionTime: getConstructionTime, 
    getGeneralModifiers: getGeneralModifiers,
    getModifiers: getModifiers
};

function getBuildingCost(cost: BuildingCost): string {
    return `${parseInt(cost.value)} ${cost.tipo}`;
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

function getGeneralModifiers(building: Building): string[] {
    let modifiers: string[] = [];
    building.levy ? modifiers.push(`${parseInt(building.levy)} Levies`) : null;
    building.max_garrison ? modifiers.push(`${parseInt(building.max_garrison)} Garrison`) : null;
    building.garrison_reinforcement_factor ? modifiers.push(`${round(parseFloat(building.garrison_reinforcement_factor)*100) + '%'} Garrison reinforcement rate`) : null;
    return modifiers;
}

function getModifiers(allModifiers: BuildingModifierGroup[], group: string): string[] {
    let list: string[] = [];
    let modGroup = allModifiers?.find(gm => gm.group === group);
    getNonParaModifiers(list, modGroup);
    /* todo
    modGroup?.paraModifiers.forEach(pm => {
        getParaModifiers(list, pm);
    });
    */
    return list;
}

function getNonParaModifiers(list: string[], group: BuildingModifierGroup | undefined) {
    let modifiers = group?.nonparaModifiers;
    modifiers?.forEach(m => {
        parseModifier(list, m);
    });
    return list;
}

function getParaModifiers(list: string, pm: BuildingParametrizedModifiers): string {
    list += `\nParameter: ${pm.parameter}`;
    pm.modifiers?.forEach(m => {
        // todo list = parseModifier(list, m);
    });
    return list;
}

function parseModifier(list: string[], m: BuildingModifier) {
    let key = `${m.keyText?.trim() ?? m.key}`;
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
    list.push(`${tValue ?? m.value} ${key}`);
}


// Helper functions

function round(value: number): number {
    return Math.round(value * 10000) / 10000;
}