<script lang="ts">
    import {
        buildingService,
        type Building,
    } from "$lib/components/modules/Building";
    import { onMount } from "svelte";

    let buildings = $state<Building[]>([]);
    let error = $state("");

    let newRow = $state<boolean>(false);
    let editingId = $state<number | null>(null);
    let draft = $state<Building | null>(null);

    function startNew() {
        newRow = true;
        draft = {
            id: null,
            name: "",
            group: ""
        };
    }

    async function create() {
        if (!draft) return;
        try {
            await buildingService.doInsert(draft);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
            cancel();
        }
    }

    function startEdit(row: Building) {
        if (!row || !row.id) return;
        editingId = row.id;
        draft = { ...row }; // edit a copy so Cancel can discard changes
    }

    async function edit() {
        if (!draft) return;
        try {
            await buildingService.doUpdate(draft);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
            cancel();
        }
    }

    async function remove(row: Building) {
        if (!row.id) return;
        try {
            await buildingService.doDelete(row);
            await refresh();
        } catch (e) {
            error = String(e);
        } finally {
        }
    }

    function cleanErrorBox(event: Event){
        error = ""
    }

    function cancel() {
        newRow = false;
        editingId = null;
        draft = null;
    }

    async function refresh() {
        buildings = await buildingService.doSearch();
    }

    onMount(async () => {
        try {
            await refresh();
        } catch (e) {
            error = String(e);
        }
    });
</script>

<h1>Buildings</h1>
{#if error}
    <p class="error"><button onclick={cleanErrorBox}>{error}</button></p>
{/if}
<table>
    <thead>
        <tr>
            <th class="idColumn">Id</th>
            <th>Group</th>
            <th>Name</th>
            <th>Amount of levels</th>
            <th class="actionsColumn">Actions</th>
        </tr>
    </thead>
    <tbody>
        {#each buildings as building (building.id)}
            <tr>
                {#if editingId === building.id && draft}
                    <td class="idColumn">{draft.id}</td>
                    <td><input type="text" id="group" bind:value={draft.group} /></td>
                    <td><input type="text" id="name" bind:value={draft.name} /></td>
                    <td><input type="number" id="n_levels" bind:value={draft.n_levels} /></td>
                    <td class="actionsColumn">
                        <button class="green" onclick={edit}>Save</button>
                        <button class="red" onclick={cancel}>Cancel</button>
                    </td>
                {:else}
                    <td class="idColumn">{building.id}</td>
                    <td>{building.group}</td>
                    <td>{building.name}</td>
                    <td>{building.n_levels}</td>
                    <td class="actionsColumn">
                        <button onclick={() => startEdit(building)}>Edit</button
                        >
                        <button class="red" onclick={() => remove(building)}
                            >Delete</button
                        >
                    </td>
                {/if}
            </tr>
        {/each}
        <tr>
            {#if newRow && draft}
                <td class="idColumn"></td>
                <td><input type="text" id="group" bind:value={draft.group} /></td>
                <td><input type="text" id="name" bind:value={draft.name} /></td>
                <td><input type="number" id="n_levels" bind:value={draft.n_levels} /></td>
                <td class="actionsColumn">
                    <button class="green" onclick={create}>Save</button>
                    <button class="red" onclick={cancel}>Cancel</button>
                </td>
            {:else}
                <td class="idColumn"></td>
                <td></td>
                <td></td>
                <td></td>
                <td class="actionsColumn">
                    <button onclick={startNew}>New</button>
                </td>
            {/if}
        </tr>
    </tbody>
</table>
