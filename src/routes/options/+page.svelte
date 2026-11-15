<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { isAbsolute } from "@tauri-apps/api/path";
    import { exists, BaseDirectory } from "@tauri-apps/plugin-fs";
    import { load, Store } from "@tauri-apps/plugin-store";
    import { onMount } from "svelte";

    let info = $state("");
    let store: Store;
    let gamePath = $state<string>("");

    async function saveGamePath() {
        gamePath = gamePath ?? "";
        try {
            if ((await isAbsolute(gamePath)) && 
                (await invoke("check_game_path", { gamePath }))) {
                await store.set("game-path", { value: gamePath });
                await store.save();
                info="Guardado con éxito"
            } else {
                throw "Path incorrecto: " + gamePath;
            }
            //await resolve("C:\\Users\\me\\docs\\file.txt");
        } catch (e) {
            info = String(e);
        }
    }

    function cleanErrorBox(event: Event) {
        info = "";
    }

    onMount(async () => {
        store = await load("store.json", { autoSave: false });
        let gamePathStore = await store.get<{ value: string }>("game-path");
        gamePath = gamePathStore ? gamePathStore.value : "";
    });
</script>

<h1>Options</h1>
{#if info}
    <p class="error"><button onclick={cleanErrorBox}>{info}</button></p>
{/if}
<form onsubmit={saveGamePath}>
    <label for="game-path">Game Path</label>
    <input id="game-path" type="text" bind:value={gamePath} />
    <button type="submit">Save</button>
</form>

<style>
    input{
        width: 100%;
    }
</style>