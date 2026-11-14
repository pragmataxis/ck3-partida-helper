import { createRepository } from "../common/service";

// Interface en vez de class porque las intefaces sólo definen la forma del objeto y son más ligeras 
export interface Terrain extends Model {
  name: string;
}

export const terrainService = createRepository<Terrain>({
  table: "terrains",
  columns: ["name"]
});