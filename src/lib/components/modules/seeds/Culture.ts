import { getDB } from "$lib/components/utils/db-connection";

export interface HeritageCultures {
  heritage: string,
  cultures: Culture[]
}

export interface Culture {
  key: string,
  color_hex: string, // hex
  creation_date?: string,
  name: string,
  ethos: string,
  language: string,
  martial_custom: string,
  head_determination: string
  // front only
  parents: string[],
  traditions: CultureTradition[]
}

export interface CultureTradition {
  tradition_key: string,
  required_dlc?: string,
  fallback_key?: string,
  // front only
  tradition_name: string,
  fallback_name?: string,
}

export const cultureService = { get, fillCultureParents, fillCultureTraditions };

let cacheCultures: HeritageCultures[] = []
async function get(): Promise<HeritageCultures[]> {
  if (cacheCultures.length > 0) {
    return cacheCultures;
  }
  const db = await getDB();
  let result = await db.select<{
    key: string,
    color_hex: string,
    creation_date?: string,
    name: string,
    ethos: string,
    heritage: string,
    language: string,
    martial_custom: string,
    head_determination: string
  }[]>(`
select
	c."key",
	coalesce(nc.color, c.color) as "color_hex",
	c.creation_date,
	coalesce(l_name.value, c.name) as "name",
	coalesce(l_ethos.value, c.ethos) as "ethos",
	coalesce(l_her.value, c.heritage) as "heritage",
	coalesce(l_lang.value, c.language) as "language",
	coalesce(l_mc.value, c.martial_custom) as "martial_custom",
	coalesce(l_hd.value, c.head_determination) as "head_determination"
from _cultures c
left join _localization l_name on l_name.key = c.name
left join _localization l_ethos on l_ethos.key = c.ethos || '_name'
left join _localization l_her on l_her.key = c.heritage || '_name'
left join _localization l_lang on l_lang.key = c.language || '_name'
left join _localization l_mc on l_mc.key = c.martial_custom || '_name'
left join _localization l_hd on l_hd.key = c.head_determination
left join _named_colors nc on nc.name = c.color
order by "heritage", "name"
  `);

  let heritageCultures: HeritageCultures[] = [];

  result.forEach(r => {
    let heritage = heritageCultures.find(hc => hc.heritage === r.heritage);
    if (!heritage) {
      heritage = { heritage: r.heritage, cultures: [] };
      heritageCultures.push(heritage);
    }
    heritage.cultures.push({
      key: r.key,
      color_hex: r.color_hex,
      creation_date: r.creation_date,
      name: r.name,
      ethos: r.ethos,
      language: r.language,
      martial_custom: r.martial_custom,
      head_determination: r.head_determination,
      parents: [],
      traditions: []
    });
  })

  cacheCultures = heritageCultures;
  return cacheCultures;
}

async function fillCultureParents(hc: HeritageCultures[]) {
  hc.forEach(h => {
    h.cultures.forEach(async c => {
      c.parents = await getCultureParents(c);
    })
  })
}

let cacheCultureParents: Map<string, string[]> = new Map();
async function getCultureParents(culture: Culture): Promise<string[]> {
  if (cacheCultureParents.get(culture.key)) {
    return cacheCultureParents.get(culture.key) ?? [];
  }
  const db = await getDB();
  let result = await db.select<{ name: string }[]>(`
select
	coalesce(l.value, cp.parent_key) as "name"
from _culture_parents cp
left join _localization l on l.key = cp.parent_key
where cp.culture_key = $1
  `, [culture.key]);

  cacheCultureParents.set(culture.key, result.map(r => r.name));
  return cacheCultureParents.get(culture.key) ?? [];
}

async function fillCultureTraditions(hc: HeritageCultures[]) {
  hc.forEach(h => {
    h.cultures.forEach(async c => {
      c.traditions = await getCultureTraditions(c);
    })
  })
}

let cacheCultureTraditions: Map<string, CultureTradition[]> = new Map();
async function getCultureTraditions(culture: Culture): Promise<CultureTradition[]> {
  if (cacheCultureTraditions.get(culture.key)) {
    return cacheCultureTraditions.get(culture.key) ?? [];
  }
  const db = await getDB();
  let result = await db.select<CultureTradition[]>(`
select
	ct.tradition_key,
	l_trad.value as "tradition_name",
	ct.required_dlc,
	ct.fallback as "fallback_key",
	l_fall.value as "fallback_name"
from _culture_traditions ct
left join _localization l_trad on l_trad.key = ct.tradition_key || '_name'
left join _localization l_fall on l_fall.key = ct.fallback || '_name'
where ct.culture_key = $1
  `, [culture.key]);
  cacheCultureTraditions.set(culture.key, result);
  return cacheCultureTraditions.get(culture.key) ?? [];
}