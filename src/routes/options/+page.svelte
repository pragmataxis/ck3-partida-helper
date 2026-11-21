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
            // todo make sure game_path always ends without /
            // casi que todo esto estaría mejor en el back
            if (
                (await isAbsolute(gamePath)) &&
                (await invoke("check_game_path", { gamePath }))
            ) {
                await store.set("game-path", gamePath.trim() );
                await store.save();
                info = "Guardado con éxito";
            } else {
                throw "Path incorrecto: " + gamePath;
            }
        } catch (e) {
            info = String(e);
        }
    }

    async function doSeeding() {
        try {
            await invoke("do_seeding");
            info = "Seeded con éxito"
        } catch (e) {
            info = String(e);
        }
    }

    function cleanErrorBox(event: Event) {
        info = "";
    }

    onMount(async () => {
        store = await load("store.json", { autoSave: false });
        let gamePathStore = await store.get<string>("game-path");
        gamePath = gamePathStore ?? "";
    });
</script>

<h1>Options</h1>
{#if info}
    <p class="error"><button onclick={cleanErrorBox}>{info}</button></p>
{/if}
<form onsubmit={saveGamePath}>
    <h2><label for="game-path">Game Path</label></h2>
    <input id="game-path" type="text" bind:value={gamePath} />
    <button type="submit">Save</button>
</form>
<h2>Seeding</h2>
<button onclick={doSeeding}>Seed again!</button>

<style>
    input {
        font-family: monospace;
        width: 100%;
    }
</style>
