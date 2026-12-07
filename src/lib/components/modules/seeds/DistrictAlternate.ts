import { getDB } from "$lib/utils/db-connection";
import type { Building } from "./Building";

export interface District {
  tipo: string,
  key: string,
  translated_key: string,
  // Filled after
  primary_building: Building|null,
  other_names: string,
  buildings: Building[]
}

export const districtService = { get };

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
    primary_building: null,
    other_names: "",
    buildings: []
  }));
}