<script lang="ts">
    import {
        terrainService,
        type Terrain,
    } from "$lib/components/modules/seeds/Terrain";
    import { onMount } from "svelte";

    let terrains = $state<Terrain[]>([]);
    let error = $state("");

    let newRow = $state<boolean>(false);
    let editingId = $state<number | null>(null);
    let draft = $state<Terrain | null>(null);

    function startNew() {
        newRow = true;
        draft = { id: null, name: "" };
    }

    async function create() {
        if (!draft) return;
        try {
            //await terrainService.doInsert(draft);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
            cancel();
        }
    }

    function startEdit(row: Terrain) {
        if (!row || !row.id) return;
        editingId = row.id;
        draft = { ...row }; // edit a copy so Cancel can discard changes
    }

    async function edit() {
        if (!draft) return;
        try {
            //await terrainService.doUpdate(draft);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
            cancel();
        }
    }

    async function remove(row: Terrain) {
        if (!row.id) return;
        try {
            //await terrainService.doDelete(row);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
        }
    }

    function cancel() {
        newRow = false;
        editingId = null;
        draft = null;
    }

    async function refresh() {
        //terrains = await terrainService.doSearch();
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
            <th class="idColumn">Id</th>
            <th>Name</th>
            <th class="actionsColumn">Actions</th>
        </tr>
    </thead>
    <tbody>
        {#each terrains as terrain (terrain.id)}
            <tr>
                {#if editingId === terrain.id && draft}
                    <td class="idColumn">{draft.id}</td>
                    <td><input type="text" id="name" bind:value={draft.name} /></td>
                    <td class="actionsColumn">
                        <button class="green" onclick={edit}>Save</button>
                        <button class="red" onclick={cancel}>Cancel</button>
                    </td>
                {:else}
                    <td class="idColumn">{terrain.id}</td>
                    <td>{terrain.name}</td>
                    <td class="actionsColumn">
                        <button onclick={() => startEdit(terrain)}>Edit</button>
                        <button class="red" onclick={() => remove(terrain)}>Delete</button>
                    </td>
                {/if}
            </tr>
        {/each}
        <tr>
            {#if newRow && draft}
                <td class="idColumn"></td>
                <td><input type="text" id="name" bind:value={draft.name} /></td>
                <td class="actionsColumn">
                    <button class="green" onclick={create}>Save</button>
                    <button class="red" onclick={cancel}>Cancel</button>
                </td>
            {:else}
                <td class="idColumn"></td>
                <td></td>
                <td class="actionsColumn">
                    <button onclick={startNew}>New</button>
                </td>
            {/if}
        </tr>
    </tbody>
</table>
