import { getDB } from "$lib/components/utils/db-connection";

export interface Tradition {
  category: string,
  key: string,
  translated_key: string,
  layers: string[],
  parameters: string[]
}

export const traditionService = { get, fillTraditionParameters };

let cacheTradition: Tradition[] = []
async function get(): Promise<Tradition[]> {
  if (cacheTradition.length > 0) {
    return cacheTradition;
  }
  const db = await getDB();
  let result = await db.select<{
    category: string,
    key: string,
    translated_key?: string,
    layer_0?: string,
    layer_1?: string,
    layer_2?: string,
    layer_3?: string,
    layer_4?: string,
  }[]>(`
select
	t.category,
	t."key",
	l.value as "translated_key",
	t.layer_0,
	t.layer_1,
	t.layer_2,
	t.layer_3,
	t.layer_4
from _traditions t
left join _localization l on l.key = t.key || '_name'
order by t.category, t."key"
  `);

  let traditions = result.map(t => {
    return {
      category: t.category,
      key: t.key,
      translated_key: t.translated_key ?? t.key,
      layers: [t.layer_0 ?? "", t.layer_1 ?? "", t.layer_2 ?? "", t.layer_3 ?? "", t.layer_4 ?? ""],
      parameters: []
    }
  });

  cacheTradition = traditions;
  return cacheTradition;
}

function fillTraditionParameters(traditions: Tradition[]){
  traditions.forEach(async t => {
    t.parameters = await getTraditionParameters(t.key);
  });
}

let cacheTraditionParameters: Map<string, string[]> = new Map();
async function getTraditionParameters(tradition_key: string): Promise<string[]> {
  if (cacheTraditionParameters.get(tradition_key)) {
    return cacheTraditionParameters.get(tradition_key) ?? [];
  }
  const db = await getDB();
  let result = await db.select<{parameter: string}[]>(`
select tp.parameter from _tradition_parameters tp
where tp.tradition = $1
  `, [tradition_key]);

  cacheTraditionParameters.set(tradition_key, result.map(tp => tp.parameter));
  return cacheTraditionParameters.get(tradition_key) ?? [];
}