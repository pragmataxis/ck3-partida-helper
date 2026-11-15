import { load } from "@tauri-apps/plugin-store";

export async function getGamePath(): Promise<string> {
    const store = await load("store.json", { autoSave: false });
    let gamePathStore = await store.get<{ value: string }>("game-path");
    return gamePathStore ? gamePathStore.value : "";
}