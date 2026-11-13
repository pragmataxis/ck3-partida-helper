import { getDB } from "$lib/db/connection";
import type { Terrain } from "./Terrain";

// q de query al inicio porque "delete" es una palabra reservada

export async function qSearchTest(): Promise<Terrain[]> {
  const db = await getDB();
  return db.select<Terrain[]>("SELECT * FROM test");
}

export async function qSearch(): Promise<Terrain[]> {
  const db = await getDB();
  return db.select<Terrain[]>("SELECT id, name FROM terrains ORDER BY name");
}

export async function qFind(id: number): Promise<Terrain | null> {
  const db = await getDB();
  const rows = await db.select<Terrain[]>(
    "SELECT id, name FROM terrains WHERE id = $1",
    [id],
  );
  return rows[0] ?? null;
}

export async function qInsert(name: string): Promise<number | undefined> {
  const db = await getDB();
  const result = await db.execute("INSERT INTO terrains (name) VALUES ($1)", [
    name.trim(),
  ]);
  return result.lastInsertId;
}

export async function qUpdate(id: number, name: string): Promise<void> {
  const db = await getDB();
  await db.execute("UPDATE terrains SET name = $1 WHERE id = $2", [
    name.trim(),
    id,
  ]);
}

export async function qDelete(id: number): Promise<void> {
  const db = await getDB();
  await db.execute("DELETE FROM terrains WHERE id = $1", [id]);
}