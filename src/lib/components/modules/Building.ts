import { getDB } from "$lib/utils/db-connection";
import { createRepository } from "./common/service";
import type { Terrain } from "./seeds/Terrain";

export interface Building extends Model {
  name: string;
  group: string;
  n_levels?: number;
  terrains: Terrain[] // list of terrains it can be settled
}

export interface BuildingData {
  terrains: Terrain[]
}

export const buildingService = createRepository<Building>({
  table: "buildings", columns: ["name", "group", "n_levels"]
});

/*
const service = createRepository<Building>({ table: "buildings", columns: ["name"] });
export const buildingService = { ...service, getTerrains };
*/