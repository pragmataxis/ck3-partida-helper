import { getDB } from "$lib/components/utils/db-connection";

export interface Tradition {
  category: string,
  key: string,
  translated_key: string,
  layers: string[]
}

export const traditionService = { get };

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

  let traditions: Tradition[] = result.map(t => {
    return {
      category: t.category,
      key: t.key,
      translated_key: t.translated_key ?? t.key,
      layers: [t.layer_0 ?? "", t.layer_1 ?? "", t.layer_2 ?? "", t.layer_3 ?? "", t.layer_4 ?? ""]
    }
  });

  cacheTradition = traditions;
  return cacheTradition;
}