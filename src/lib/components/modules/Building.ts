import { createRepository } from "./common/service";

export interface Building extends Model {
  name: string;
  group: string;
  n_levels?: number;
}

export const buildingService = createRepository<Building>({
  table: "buildings",
  columns: ["name", "group", "n_levels"]
});