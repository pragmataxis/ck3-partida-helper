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
}

export const districtService = { get, fillOtherNames };

/**
 * Sabemos a ciencia cierta que cada distrito tiene uno, y sólo un (ni zero ni más) edificio principal (comprobado mediante sql)
 * @returns Holdings with their buildings names (also primary_building)
 */
async function get(): Promise<HoldingDistrict[]> {
  const db = await getDB();
  let result = await db.select<{ tipo: string, district: string, translated_name: string, building: string, is_primary: boolean }[]>(`
select d.tipo, db.district, l.value as 'translated_name', b.building, db.is_primary, '', * 
from _district_buildings db
inner join _buildings b on db.building = b.fullname --para que el b.building sea el nombre del building y no su primer nivel
inner join _districts d on d.name = db.district
left join _localization l on l.key = db.district
  `);
  let districts: HoldingDistrict[] = [];
  result.forEach(r => {
    if (!districts.find(d => d.key === r.district)) {
      districts.push({
        tipo: r.tipo,
        key: r.district,
        translated_key: r.translated_name,
        buildings: [],
        other_names: ""
      });
    }
    let district = districts.find(d => d.key === r.district);
    if (r.is_primary && district) {
      district.primary_building = {
        grupo: "",
        name: r.building,
        levels: []
      }
    }
    district?.buildings.push({
      grupo: "",
      name: r.building,
      levels: []
    })
  });
  return districts;
}

async function fillOtherNames(districts: HoldingDistrict[]) {
  const db = await getDB();
  districts.forEach(async d => {
    let names = await db.select<{ value: string }[]>(
      `
select l.value
from _district_names dn
left join _localization l on dn.name = l.key
where dn.base_name = $1
    `, [d.key]);
    d.other_names = names.map(n => n.value).join(", ");
  });
}