import { getDB } from "$lib/components/utils/db-connection";

// Interface en vez de class porque las intefaces sólo definen la forma del objeto y son más ligeras 
export interface Terrain extends Model {
  name: string;
}

export const terrainService = { get };

async function get(): Promise<string[]> {
  const db = await getDB();
  return (await db.select<{name: string}[]>(`SELECT name FROM _terrains order by name`)).map(t => t.name);
}
