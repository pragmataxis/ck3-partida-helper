<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { isAbsolute } from "@tauri-apps/api/path";
    import { load, Store } from "@tauri-apps/plugin-store";
    import { onMount } from "svelte";

    let info = $state("");
    let error = $state("");

    let store: Store;
    let gamePath = $state<string>("");
    let language = $state<string>("");

    let seedings = $state({
        localization: false,
        script_values: false,
        terrains: false,
        tenet_parameters: false,
        doctrine_parameters: false,
        tradition_parameters: false,
        pillar_parameters: false,
        innovation_parameters: false,
        government_flags: false,
        dynasty_perks: false,
        holdings: false,
        districts: false,
        buildings: false,
    });
    const seeds = Object.keys(seedings) as (keyof typeof seedings)[];

    async function saveGamePath() {
        gamePath = gamePath ?? "";
        try {
            // casi que todo esto estaría mejor en el back
            if (
                (await isAbsolute(gamePath)) &&
                (await invoke("check_game_path", { gamePath }))
            ) {
                await store.set("game-path", gamePath.trim());
                await store.save();
                info = "Guardado con éxito";
            } else {
                throw "Path incorrecto: " + gamePath;
            }
        } catch (e) {
            error = String(e);
        }
    }

    async function saveLanguage() {
        language = language ?? "english";
        try {
            await store.set("language", language.trim());
            await store.save();
            info =
                "Guardado con éxito. Seeding of localization required after updating language.";
        } catch (e) {
            error = String(e);
        }
    }

    // in several times bcs the info tag sometimes gets stuck
    async function seedAll() {
        // first all but buildings
        seedings = {
            localization: true,
            script_values: true,
            terrains: true,
            tenet_parameters: true,
            doctrine_parameters: true,
            tradition_parameters: true,
            pillar_parameters: true,
            innovation_parameters: true,
            government_flags: true,
            dynasty_perks: true,
            buildings: true,
            holdings: true,
            districts: true,
        };
        doSeeding();
    }

    async function doSeeding() {
        try {
            info = "Seeding...";
            await invoke("do_seeding", {
                seedings: seedings,
            });
        } catch (e) {
            error = String(e);
        } finally {
            if (!error) {
                info = "Seeded con éxito";
            } else {
                info = "";
            }
        }
    }

    function cleanInfo(event: Event) {
        info = "";
        error = "";
    }

    onMount(async () => {
        store = await load("store.json", { autoSave: false });
        let gamePathStore = await store.get<string>("game-path");
        gamePath = gamePathStore ?? "";
        let languageStore = await store.get<string>("language");
        language = languageStore ?? "english";
    });
</script>

<h1>Settings</h1>
{#if info}
    <p class="info"><button onclick={cleanInfo}>{info}</button></p>
{/if}
{#if error}
    <p class="error"><button onclick={cleanInfo}>{error}</button></p>
{/if}
<form onsubmit={saveGamePath}>
    <h2><label for="game-path">Game Path</label></h2>
    <div>Like: "C:\Program Files\Steam\steamapps\common\Crusader Kings III" or "/home/alex/.local/share/Steam/steamapps/common/Crusader Kings III/"</div>
    <input id="game-path" type="text" bind:value={gamePath} />
    <button type="submit">Save</button>
</form>
<form onsubmit={saveLanguage}>
    <h2><label for="language">Language (experimental)</label></h2>
    <input id="language" type="text" bind:value={language} />
    <button type="submit">Save</button>
</form>

<h2>Seeding</h2>
<form onsubmit={doSeeding}>
    {#each seeds as s}
        <div>
            <input type="checkbox" name={s} id={s} bind:checked={seedings[s]} />
            <label for={s}>{s}</label>
        </div>
    {/each}

    <button type="submit">Seed selected!</button>
</form>
<button onclick={seedAll}>Seed all!</button>

<style>
    input[type="text"] {
        font-family: monospace;
        width: 100%;
        max-width: 500px;
    }
</style>
