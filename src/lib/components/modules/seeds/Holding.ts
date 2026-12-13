import { getDB } from "$lib/components/utils/db-connection";
import type { HoldingDistrict } from "./HoldingDistricts";

export interface Holding {
  key: string,
  primary_district?: HoldingDistrict,
  districts: HoldingDistrict[],
  // front-side only
  translated_key: string,
  name: string,
  terrain?: string
  is_coastal?: boolean
}

export const holdingService = { get };

/**
 * Sabemos a ciencia cierta que cada holding tiene un, y sólo un (ni zero ni más) distrito principal
 * @returns Holdings with their districts names (also primary_district)
 */
let cacheHoldings: Holding[] = [];
async function get(): Promise<Holding[]> {
  if (cacheHoldings.length > 0){
    return cacheHoldings;
  }
  const db = await getDB();
  let result = await db.select<{ holding: string, translated_name: string, district: string, is_primary: string }[]>(`
select hd.holding, l.value as 'translated_name', hd.district, hd.is_primary
from _holding_districts hd
left join _localization l on hd.holding = l.key
  `);
  let holdings: Holding[] = [];

  result.forEach(r => {
    if (!holdings.find(h => h.key === r.holding)) {
      holdings.push({
        key: r.holding,
        translated_key: r.translated_name ?? r.holding,
        districts: [],
        name: ""
      })
    }
    let holding = holdings.find(h => h.key === r.holding);

    if (r.is_primary && holding) {
      holding.primary_district = {
        tipo: "",
        key: r.district,
        translated_key: "Loading...",
        other_names: "",
        buildings: []
      }
    }
    else {
      holding?.districts.push({
        tipo: "",
        key: r.district,
        translated_key: "Loading...",
        other_names: "",
        buildings: []
      });
    }
  });
  cacheHoldings = holdings;
  return cacheHoldings;
}