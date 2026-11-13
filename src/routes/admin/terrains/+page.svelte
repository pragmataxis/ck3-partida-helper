<script lang="ts">
    import type { Terrain } from "$lib/components/terrain/Terrain";
    import { qSearchTest } from "$lib/components/terrain/TerrainService";
    import { onMount } from "svelte";

    let terrains = $state<Terrain[]>([]);
    let error = $state("");

    async function refresh() {
        terrains = await qSearchTest();
    }

    onMount(async () => {
        try {
            await refresh();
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
            <th>Id</th>
            <th>Name</th>
        </tr>
    </thead>
    <tbody>
        {#each terrains as terrain}
            <tr>
                <td>{terrain.id}</td>
                <td>{terrain.name}</td>
            </tr>
        {/each}
    </tbody>
</table>

<style>
    table {
        border-collapse: collapse;
    }
    th, td {
        border: 1px solid black;
    }
</style>
