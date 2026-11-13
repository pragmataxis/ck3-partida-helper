import { getDB } from "$lib/db/connection";

export class DatabaseQuery {
  private type: QueryType;
  private table: string;
  private columns: string[];
  private orderBy: string[];

  public constructor(type: QueryType, table: string, columns: string[], orderBy: string[]) {
    this.type = type;
    this.table = table;
    this.columns = columns ?? [];
    this.orderBy = orderBy;
  }
}

export enum QueryType {
  SELECT = "SELECT ? FROM ? ?", // SELECT columns FROM table (join on, where, group by, having, order by)
  INSERT = "INSERT INTO ? (?) VALUES (?)", // INSERT INTO table(columns) VALUES (values)
  UPDATE = "UPDATE ? SET ? ?", // UPDATE table SET column = value
  DELETE = "DELETE FROM ? ?" // DELETE FROM table (where)
}