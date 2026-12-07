import { getDB } from "$lib/utils/db-connection";
import type { Building } from "./Building";

export interface District {
  tipo: string,
  key: string,
  translated_key: string,
  // Filled after
  primary_building?: Building,
  other_names: string,
  buildings: Building[]
}

export const districtService = { get, fillOtherNames };

// Sabemos a ciencia cierta que cada distrito tiene uno, y sólo un (ni zero ni más) edificio principal (comprobado mediante sql)
async function get(): Promise<District[]> {
  const db = await getDB();
  let result = await db.select<{ tipo: string, name: string, translated_name: string }[]>(`
select d.tipo, d.name, l.value as 'translated_name'
from _districts d
left join _localization l on l.key = d.name
  `);
  return result.map(r => ({
    tipo: r.tipo,
    key: r.name,
    translated_key: r.translated_name ?? r.name,
    other_names: "",
    buildings: []
  }));
}

async function fillOtherNames(districts: District[]) {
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