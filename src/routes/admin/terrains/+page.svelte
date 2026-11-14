<script lang="ts">
    import type { Terrain } from "$lib/components/terrain/Terrain";
    import {
        doSearch,
        doInsert,
        doUpdate,
        doDelete,
    } from "$lib/components/terrain/TerrainService";
    import { onMount } from "svelte";

    let terrains = $state<Terrain[]>([]);
    let error = $state("");

    let newRow = $state<boolean>(false);
    let editingId = $state<number | null>(null);
    let draft = $state<Terrain | null>(null);

    function startNew() {
        newRow = true;
        draft = {id: null, name: ""}
    }

    async function create() {
        if (!draft) return;
        await doInsert(draft);
        await refresh()
        cancel();
    }

    function startEdit(row: Terrain) {
        editingId = row.id;
        draft = { ...row }; // edit a copy so Cancel can discard changes
    }

    async function edit() {
        if (!draft) return;
        await doUpdate(draft);
        await refresh()
        cancel();
    }

    async function remove(row: Terrain) {
        if (!row.id) return
        await doDelete(row);
        await refresh();
    }

    function cancel() {
        newRow = false;
        editingId = null;
        draft = null;
    }

    async function refresh() {
        terrains = await doSearch();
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
            <th>Actions</th>
        </tr>
    </thead>
    <tbody>
        {#each terrains as terrain (terrain.id)}
            <tr>
                {#if editingId === terrain.id && draft}
                    <td>{draft.id}</td>
                    <td><input bind:value={draft.name} /></td>
                    <td>
                        <button onclick={edit}>Save</button>
                        <button onclick={cancel}>Cancel</button>
                    </td>
                {:else}
                    <td>{terrain.id}</td>
                    <td>{terrain.name}</td>
                    <td>
                        <button onclick={() => startEdit(terrain)}>Edit</button>
                        <button onclick={() => remove(terrain)}>Delete</button>
                    </td>
                {/if}
            </tr>
        {/each}
        <tr>
            {#if newRow && draft}
                <td></td>
                <td><input bind:value={draft.name} /></td>
                <td>
                    <button onclick={create}>Save</button>
                    <button onclick={cancel}>Cancel</button>
                </td>
            {:else}
                <td>
                    <button onclick={startNew}>New</button>
                </td>
                <td></td>
                <td></td>
            {/if}
        </tr>
    </tbody>
</table>

<style>
    table {
        border-collapse: collapse;
        width: 100%;
    }
    th,
    td {
        border: 1px solid black;
    }
</style>
