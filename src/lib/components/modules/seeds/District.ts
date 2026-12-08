import { getDB } from "$lib/components/utils/db-connection";
import type { Building } from "./Building";

export interface DistrictTipo {
  tipo: string,
  districts: District[]
}

export interface District {
  name: string;
  translated_name: string,
  other_names: string,
  primary_building: string,
  buildings: string[]
}

export const districtService = { get, getTipos, fillBuildings, fillOtherNames, getBuildingDistricts };

// Sabemos a ciencia cierta que cada distrito tiene uno, y sólo uno (ni zero ni más) edificios principales (comprobado mediante sql)
let cacheDistricts: DistrictTipo[] = []
async function get(): Promise<DistrictTipo[]> {
  if (cacheDistricts.length > 0) {
    return cacheDistricts;
  }
  const db = await getDB();
  let result = await db.select<{ name: string, translated_name: string, tipo: string, primary_building: string }[]>(`
select d.name, l.value as 'translated_name', d.tipo, db.building as 'primary_building' 
from _districts d
left join
	--para que db.building sea b.building y no b.fullname del primer nivel
	(select db.district, b.building, db.is_primary
	from _district_buildings db
	inner join _buildings b on db.building = b.fullname)
as db on d.name = db.district
left join _localization l on l.key = d.name
where db.is_primary is true
order by tipo, d.name
  `);

  let districtTipos: DistrictTipo[] = [];
  result.forEach(r => {
    // Si no existe el tipo, lo crea
    if (!districtTipos.find(dt => dt.tipo == r.tipo)) {
      districtTipos.push({ tipo: r.tipo, districts: [] });
    }
    let dt = districtTipos.find(dt => dt.tipo == r.tipo);

    dt?.districts.push({
      name: r.name,
      translated_name: r.translated_name,
      other_names: "",
      primary_building: r.primary_building,
      buildings: []
    });
  });

  cacheDistricts = districtTipos;
  return cacheDistricts;
}

async function getTipos(): Promise<string[]> {
  const db = await getDB();
  let result = await db.select<{ tipo: string }[]>(`select distinct tipo from _districts order by tipo`);
  return result.map(r => r.tipo);
}

async function fillBuildings(districtTipos: DistrictTipo[]) {
  districtTipos.forEach(dt => {
    dt.districts.forEach(async d => {
      let result = await getDistrictBuildings(d);
      d.buildings = result?.map(r => r.building) ?? [];
    })
  });
}

let cacheDistrictBuildings: Map<string, { building: string }[]> = new Map();
async function getDistrictBuildings(d: District) {
  if (cacheDistrictBuildings.get(d.name)) {
    return cacheDistrictBuildings.get(d.name)
  }
  const db = await getDB();
  let result = await db.select<{ building: string; }[]>(`
select db.building from 
	--para que db.building sea b.building y no b.fullname del primer nivel
	(select db.district, b.building, db.is_primary
	from _district_buildings db
	inner join _buildings b on db.building = b.fullname)
as db where db.district = $1
and db.is_primary is false
`, [d.name]);

  cacheDistrictBuildings.set(d.name, result);
  return cacheDistrictBuildings.get(d.name)
}

// sin caché porque sólo se usa en building_districts
async function getBuildingDistricts(): Promise<Building[]> {
  const db = await getDB();
  let result = await db.select<{ district: string, building: string; }[]>(`
select db.district, db.building from 
	--para que db.building sea b.building y no b.fullname del primer nivel
	(select db.district, b.building, db.is_primary
	from _district_buildings db
	inner join _buildings b on db.building = b.fullname) as db
order by db.district, db.building
`);
  return result.map(r => ({ grupo: r.district, name: r.building, levels: [] }));
}

async function fillOtherNames(districtTipos: DistrictTipo[]) {
  districtTipos.forEach(dt => {
    dt.districts.forEach(async d => {
      d.other_names = await getOtherNames(d.name);
    });
  });
}

let cacheOtherNames: Map<string, string> = new Map();
async function getOtherNames(base_name: string): Promise<string> {
  if (cacheOtherNames.get(base_name)){
    return cacheOtherNames.get(base_name) ?? "";
  }
  const db = await getDB();
  let names = await db.select<{ value: string }[]>(
    `
select l.value from _district_names dn 
left join _localization l on dn.name = l.key
where dn.base_name = $1
    `, [base_name]);

  cacheOtherNames.set(base_name, names.map(n => n.value).join(", "));
  return cacheOtherNames.get(base_name) ?? "";
}