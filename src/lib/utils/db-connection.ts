import Database from "@tauri-apps/plugin-sql";

// Must match the name used in add_migrations(...) in lib.rs
const DB_URL = "sqlite:partidahelper.db";

let dbPromise: Promise<Database> | null = null;

export function getDB(): Promise<Database> {
  if (!dbPromise) {
    dbPromise = Database.load(DB_URL).catch((error) => {
      // Don't cache a failed load, so the next call can retry
      dbPromise = null;
      throw error;
    });
  }
  return dbPromise;
}