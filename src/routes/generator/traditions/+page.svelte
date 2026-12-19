<script lang="ts">
    import {
        traditionService,
        type Tradition,
    } from "$lib/components/modules/seeds/Tradition";
    import TraditionIconImg from "$lib/components/utils/TraditionIconImg.svelte";
    import { onMount } from "svelte";

    let loading = $state(false);
    let error = $state("");

    let traditionsList = $state<Tradition[]>([]);

    function cleanInfo() {
        error = "";
    }

    onMount(async () => {
        try {
            loading = true;
            traditionsList = await traditionService.get();
            traditionService.fillTraditionParameters(traditionsList);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<div class="page">
    {#if error.length > 0}
        <div class="notif error">
            <button onclick={cleanInfo}>{error}</button>
        </div>
    {/if}
    <div class="page_header">
        <h1>Traditions table</h1>
    </div>
    <hr />
    <div class="page_content">
        {#if loading}
            <div>Loading...</div>
        {:else}
            <table>
                <caption>
                    Cultures <span>(total: {traditionsList.length})</span>
                </caption>
                <thead>
                    <tr>
                        <th>Category</th>
                        <th>Tradition</th>
                        <th>Parameters</th>
                        <th>Icon (layers)</th>
                    </tr>
                </thead>
                <tbody>
                    {#each traditionsList as tradition}
                        <tr>
                            <td>{tradition.category}</td>
                            <td>{tradition.translated_key}</td>
                            <td>
                                <ul>
                                    {#each tradition.parameters as parameter}
                                        <li>
                                            {parameter.replaceAll("_", " ")}
                                        </li>
                                    {/each}
                                </ul>
                            </td>
                            <td class="icon">
                                <TraditionIconImg
                                    layer_0="culture_tradition/0-background/{tradition
                                        .layers[0]}/{tradition.layers[0]}1.dds"
                                    layer_1="culture_tradition/1-pattern/{tradition
                                        .layers[1]}/{tradition.layers[1] ===
                                    'mediterranean'
                                        ? 'medi'
                                        : tradition.layers[1]}1.dds"
                                    layer_4="culture_tradition/4-items/{tradition
                                        .layers[4]}"
                                />
                            </td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        {/if}
    </div>
</div>

<style>
    ul {
        padding: 15%;
    }

    .icon{
        text-align: center;
    }
</style>
