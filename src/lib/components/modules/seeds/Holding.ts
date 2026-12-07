import { getDB } from "$lib/utils/db-connection";
import type { District } from "./District";

export interface Holding {
  name: string,
  translated_name: string,
  primary_district: District | null,
  districts: District[]
}

export const holdingService = { get };

// Sabemos a ciencia cierta que cada distrito tiene uno, y sólo uno (ni zero ni más) edificios principales (comprobado mediante sql)
async function get(): Promise<Holding[]> {
  const db = await getDB();
  let result = await db.select<{ holding: string, translated_name: string, district: string, is_primary: string }[]>(`
select hd.holding, l.value as 'translated_name', hd.district, hd.is_primary
from _holding_districts hd
left join _localization l on hd.holding = l.key
  `);
  let holdings: Holding[] = [];

  result.forEach(r => {
    if (!holdings.find(h => h.name === r.holding)) {
      holdings.push({
        name: r.holding,
        translated_name: r.translated_name ?? r.holding,
        primary_district: null,
        districts: []
      })
    }
    let holding = holdings.find(h => h.name === r.holding);

    if (r.is_primary && holding) {
      holding.primary_district = {
        name: r.district,
        translated_name: "",
        other_names: "",
        primary_building: "",
        buildings: []
      }
    }
    else {
      holding?.districts.push({
        name: r.district,
        translated_name: "",
        other_names: "",
        primary_building: "",
        buildings: []
      });
    }
  });
  return holdings;
}