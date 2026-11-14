import { getDB } from "$lib/db/connection";
import type { Terrain } from "./Terrain";

export async function doSearch(): Promise<Terrain[]> {
  const db = await getDB();
  return db.select<Terrain[]>("SELECT id, name FROM terrains");
}

export async function doInsert(dto: Terrain): Promise<number | undefined> {
  const db = await getDB();
  const result = await db.execute("INSERT INTO terrains (name) VALUES ($1)", [
    dto.name.trim(),
  ]);
  return result.lastInsertId;
}

export async function doUpdate(dto: Terrain): Promise<void> {
  const db = await getDB();
  await db.execute("UPDATE terrains SET name = $1 WHERE id = $2", [
    dto.name.trim(),
    dto.id,
  ]);
}

export async function doDelete(dto: Terrain): Promise<void> {
  const db = await getDB();
  console.log(dto)
  await db.execute("DELETE FROM terrains WHERE id = $1", [dto.id]);
}