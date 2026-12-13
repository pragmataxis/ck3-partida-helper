import { getDB } from "$lib/components/utils/db-connection";
import type { Building } from "./Building";

export interface HoldingDistrict {
    tipo: string,
    key: string,
    translated_key: string,
    primary_building?: Building,
    buildings: Building[]
    // Filled after
    other_names: string,
    // front only
    show?: boolean
}

export const districtService = { get, fillOtherNames };

/**
 * Sabemos a ciencia cierta que cada distrito tiene uno, y sólo un (ni zero ni más) edificio principal (comprobado mediante sql)
 * @returns Holdings with their buildings names (also primary_building)
 */
let cacheHoldingDistricts: HoldingDistrict[] = [];
async function get(): Promise<HoldingDistrict[]> {
    if (cacheHoldingDistricts.length > 0) {
        return cacheHoldingDistricts;
    }
    const db = await getDB();
    let result = await db.select<{ tipo: string, district: string, translated_name: string, building: string, is_primary: boolean }[]>(`
select d.tipo, db.district, l.value as 'translated_name', b.building, db.is_primary, '', * 
from _district_buildings db
inner join _buildings b on db.building = b.fullname --para que el b.building sea el nombre del building y no su primer nivel
inner join _districts d on d.name = db.district
left join _localization l on l.key = db.district
order by tipo != 'regular', tipo != 'resource'
  `);
    let districts: HoldingDistrict[] = [];
    result.forEach(r => {
        let holdingDistrict = districts.find(d => d.key === r.district);
        if (!holdingDistrict) {
            holdingDistrict = {
                tipo: r.tipo,
                key: r.district,
                translated_key: r.translated_name,
                buildings: [],
                other_names: "",
                show: false
            }
            districts.push(holdingDistrict);
        }
        if (r.is_primary) {
            holdingDistrict.primary_building = {
                grupo: "",
                name: r.building,
                levels: []
            }
        }
        else {
            holdingDistrict?.buildings.push({
                grupo: "",
                name: r.building,
                levels: []
            })
        }
    });
    cacheHoldingDistricts = districts;
    return cacheHoldingDistricts;
}

async function fillOtherNames(districts: HoldingDistrict[]) {
    districts.forEach(async d => {
        d.other_names = await getOtherNames(d.key);
    });
}

let cacheOtherNames: Map<string, string> = new Map();
async function getOtherNames(base_name: string): Promise<string> {
    if (cacheOtherNames.get(base_name)) {
        return cacheOtherNames.get(base_name) ?? "";
    }
    const db = await getDB();
    let names = await db.select<{ value: string }[]>(
        `
select l.value
from _district_names dn
left join _localization l on dn.name = l.key
where dn.base_name = $1
    `, [base_name]);

    cacheOtherNames.set(base_name, names.map(n => n.value).join(", "));
    return cacheOtherNames.get(base_name) ?? "";
}