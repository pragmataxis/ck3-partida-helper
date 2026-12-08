import { getDB } from "$lib/components/utils/db-connection";

export interface RepositoryConfig<T extends Model> {
  table: string;
  columns: string[];
}

export function createRepository<T extends Model>(config: RepositoryConfig<T>) {
  const columns = config.columns.map(c => `"${c}"`); // todas las columnas entre "" para evitar problemas con nombres reservados como "group"

  /**
   * 
   * @param dto 
   * @returns los valores del objeto dto en un array
   */
  const valuesOf = (dto: T) => {
    let values = { ...dto };
    delete values.id;
    return config.columns.map((c) => dto[c as keyof T]);
  }

  const validateTypes = (dto: T) => {
    
  }

  return {
    async doSearch(): Promise<T[]> {
      const db = await getDB();
      return db.select<T[]>(`SELECT id, ${columns} FROM ${config.table}`);
    },

    async doInsert(dto: T): Promise<void> {
      const db = await getDB();
      const placeholders = config.columns.map((_, i) => `$${i + 1}`).join(", ");

      await db.execute(
        `INSERT INTO ${config.table} (${columns.join(", ")}) VALUES (${placeholders})`,
        valuesOf(dto),
      );
    },

    async doUpdate(dto: T): Promise<void> {
      const db = await getDB();
      const sets = config.columns.map((c, i) => `"${c}" = $${i + 1}`).join(", ");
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