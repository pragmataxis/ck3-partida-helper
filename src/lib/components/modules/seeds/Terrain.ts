import { getDB } from "$lib/components/utils/db-connection";

// Interface en vez de class porque las intefaces sólo definen la forma del objeto y son más ligeras 
export interface Terrain extends Model {
  name: string;
}

export const terrainService = { get };

async function get(): Promise<Terrain[]> {
  const db = await getDB();
  return db.select<Terrain[]>(`SELECT id, name FROM _terrains`);
}
