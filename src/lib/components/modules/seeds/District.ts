import { getDB } from "$lib/utils/db-connection";
import type { Building } from "./Building";

export interface DistrictTipo {
  tipo: string,
  districts: District[]
}

export interface District {
  name: string;
  translated_name: string,
  primary_building: string,
  buildings: string[]
}

export const districtService = { get, getTipos, fillBuildings, getBuildingDistricts };

// Sabemos a ciencia cierta que cada distrito tiene uno, y sólo uno (ni zero ni más) edificios principales (comprobado mediante sql)
async function get(): Promise<DistrictTipo[]> {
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
      primary_building: r.primary_building,
      buildings: []
    });
  });

  return districtTipos;
}

async function getTipos(): Promise<string[]> {
  const db = await getDB();
  let result = await db.select<{ tipo: string }[]>(`select distinct tipo from _districts order by tipo`);
  return result.map(r => r.tipo);
}

async function fillBuildings(districtTipos: DistrictTipo[]) {
  const db = await getDB();
  districtTipos.forEach(dt => {
    dt.districts.forEach(async d => {
      let result = await db.select<{ building: string; }[]>(`
select db.building from 
	--para que db.building sea b.building y no b.fullname del primer nivel
	(select db.district, b.building, db.is_primary
	from _district_buildings db
	inner join _buildings b on db.building = b.fullname)
as db where db.district = $1
and db.is_primary is false
`, [d.name]);
      d.buildings = result.map(r => r.building);
    })
  });
}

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
  return result.map(r => ({grupo: r.district, name: r.building, levels: []}));
}