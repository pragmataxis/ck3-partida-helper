<script lang="ts">
    import {
        terrainService,
        type Terrain,
    } from "$lib/components/modules/seeds/Terrain";
    import { onMount } from "svelte";

    let terrains = $state<Terrain[]>([]);
    let error = $state("");

    onMount(async () => {
        try {
            terrains = await terrainService.get();
        } catch (e) {
            error = String(e);
        }
    });
</script>

<h1>Terrains</h1>
{#if error}
    <p style="color: red">{error}</p>
{/if}
<table>
    <thead>
        <tr>
            <th class="idColumn">Id</th>
            <th>Name</th>
        </tr>
    </thead>
    <tbody>
        {#each terrains as terrain (terrain.id)}
            <tr>
                <td class="idColumn">{terrain.id}</td>
                <td>{terrain.name}</td>
            </tr>
        {/each}
    </tbody>
</table>
