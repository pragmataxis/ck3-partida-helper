<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { isAbsolute } from "@tauri-apps/api/path";
    import { load, Store } from "@tauri-apps/plugin-store";
    import { onMount } from "svelte";

    let info = $state("");
    let infoStatus = $state("");

    let store: Store;
    let gamePath = $state<string>("");
    let language = $state<string>("");

    let seedings = $state({
        script_values: false,
        parameters: false, // terrains, tenet, doctrine, tradition, pillar, innovation, goverment flags and dynasty perks
        holdings_districts_buildings: false,
        cultures: false,
        localization: false,
    });
    const seeds = $derived(Object.keys(seedings) as (keyof typeof seedings)[]);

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
                infoStatus = "success";
            } else {
                throw "Path incorrecto: " + gamePath;
            }
        } catch (e) {
            info = String(e);
            infoStatus = "error";
        }
    }

    async function saveLanguage() {
        language = language ?? "english";
        try {
            await store.set("language", language.trim());
            await store.save();
            info =
                "Guardado con éxito. Seeding of localization required after updating language.";
            infoStatus = "success";
        } catch (e) {
            info = String(e);
            infoStatus = "error";
        }
    }

    // in several times bcs the info tag sometimes gets stuck
    async function seedAll() {
        // first all but buildings
        seedings = {
            script_values: true,
            parameters: true,
            holdings_districts_buildings: true,
            cultures: true,
            localization: true,
        };
        doSeeding();
    }

    async function doSeeding() {
        try {
            info = "Seeding...";
            infoStatus = "";
            await invoke("do_seeding", {
                seedings: seedings,
            });
            infoStatus = "success";
            info = "Seeded con éxito";
        } catch (e) {
            info = String(e);
            infoStatus = "error";
        }
    }

    function cleanInfo(event: Event) {
        info = "";
        infoStatus = "";
    }

    onMount(async () => {
        store = await load("store.json", { autoSave: false });
        let gamePathStore = await store.get<string>("game-path");
        gamePath = gamePathStore ?? "";
        let languageStore = await store.get<string>("language");
        language = languageStore ?? "english";
    });
</script>

<div class="page">
    {#if info.length > 0}
        <div class="notif {infoStatus}">
            <button onclick={cleanInfo}>{info}</button>
        </div>
    {/if}
    <div class="page_header">
        <h1>Settings</h1>
    </div>
    <hr />
    <div class="page_content">
        <form onsubmit={saveGamePath}>
            <h2><label for="game-path">Game Path</label></h2>
            <div>
                Like: <code>
                    "C:\Program Files\Steam\steamapps\common\Crusader Kings III"
                </code>
                or
                <code>
                    "/home/alex/.local/share/Steam/steamapps/common/Crusader
                    Kings III/"
                </code>
            </div>
            <div class="input">
                <input id="game-path" type="text" bind:value={gamePath} />
                <button type="submit">Save</button>
            </div>
        </form>
        <form onsubmit={saveLanguage}>
            <h2><label for="language">Language (experimental)</label></h2>
            <div class="input">
                <input id="language" type="text" bind:value={language} />
                <button type="submit">Save</button>
            </div>
        </form>

        <form onsubmit={doSeeding}>
            <h2>Seeding</h2>
            {#each seeds as s}
                <div>
                    <input
                        type="checkbox"
                        name={s}
                        id={s}
                        bind:checked={seedings[s]}
                    />
                    <label for={s}>{s}</label>
                </div>
            {/each}

            <button type="submit">Seed selected!</button>
            <button type="button" onclick={seedAll}>Seed all!</button>
            <!--type necesario o hace submit y lanza dos veces el seeding-->
        </form>
    </div>
</div>

<style>
    .input {
        display: flex;

        input {
            border-radius: 0;
            width: 50%;
            font-family: monospace;
            padding: 5px 10px;
        }
        button {
            border-radius: 0;
            padding: 1px 3px;
        }
    }

    .page_content {
        display: flex;
        flex-direction: column;
        gap: 20px;
    }
</style>
