<script lang="ts">
    import {
        traditionService,
        type Tradition,
    } from "$lib/components/modules/seeds/Tradition";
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
        <h1>District tables</h1>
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
                        <th rowspan="2">Category</th>
                        <th rowspan="2">Tradition</th>
                        <th colspan="5">Layers</th>
                    </tr>
                    <tr>
                        <th>0</th>
                        <th>1</th>
                        <th>2</th>
                        <th>3</th>
                        <th>4</th>
                    </tr>
                </thead>
                <tbody>
                    {#each traditionsList as tradition}
                        <tr>
                            <td>{tradition.category}</td>
                            <td>{tradition.translated_key}</td>
                            <td>{tradition.layers[0]}</td>
                            <td>{tradition.layers[1]}</td>
                            <td>{tradition.layers[2]}</td>
                            <td>{tradition.layers[3]}</td>
                            <td>{tradition.layers[4]}</td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        {/if}
    </div>
</div>