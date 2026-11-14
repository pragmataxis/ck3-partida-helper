import { getDB } from "$lib/utils/db-connection";

export interface RepositoryConfig<T extends Model> {
  table: string;
  columns: string[];
}

export function createRepository<T extends Model>(config: RepositoryConfig<T>) {
  
  const valuesOf = (dto: T) => {
    let values = {...dto};
    delete values.id;
    return config.columns.map((c) => dto[c as keyof T]);
  }
  
  return {
    async doSearch(): Promise<T[]> {
      const db = await getDB();
      return db.select<T[]>(`SELECT id, ${config.columns} FROM ${config.table}`);
    },

    async doInsert(dto: T): Promise<void> {
      const db = await getDB();
      const placeholders = config.columns.map((_, i) => `$${i + 1}`).join(", ");
      const result = await db.execute(
        `INSERT INTO ${config.table} (${config.columns.join(", ")}) VALUES (${placeholders})`,
        valuesOf(dto),
      );
    },

    async doUpdate(dto: T): Promise<void> {
      const db = await getDB();
      const sets = config.columns.map((c, i) => `${c} = $${i + 1}`).join(", ");
      await db.execute(
        `UPDATE ${config.table} SET ${sets} WHERE id = $${config.columns.length + 1}`,
        [...valuesOf(dto), dto.id],
      );
    },

    async doDelete(dto: T): Promise<void> {
      const db = await getDB();
      await db.execute(`DELETE FROM ${config.table} WHERE id = $1`, [dto.id]);
    },
  };
}