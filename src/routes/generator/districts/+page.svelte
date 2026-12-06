<script lang="ts">
    import {
        districtService,
        type District,
        type DistrictTipo,
    } from "$lib/components/modules/seeds/District";
    import { onMount } from "svelte";

    let loading = $state(false);
    let error = $state("");

    let tipos = $state<string[]>([]);
    let districtTipos = $state<DistrictTipo[]>();

    let selectedDistrictTipo = $state("");
    let selectedDistricts = $derived<DistrictTipo | undefined>(
        districtTipos?.find((d) => d.tipo == selectedDistrictTipo),
    );

    onMount(async () => {
        try {
            loading = true;
            tipos = await districtService.getTipos();
            districtTipos = await districtService.get();
            await districtService.fillOtherNames(districtTipos);
            await districtService.fillBuildings(districtTipos);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<h1>District tables</h1>
{#if error}
    <p style="color: red">{error}</p>
{/if}

{#if loading}
    <div>Loading...</div>
{:else}
    <h2>District buildings</h2>
    <div>
        Select a tipo to load its districts (total: {districtTipos?.length})
    </div>
    <select bind:value={selectedDistrictTipo}>
        <option value={""}>All</option>
        {#each districtTipos as option}
            <option value={option.tipo}>{option.tipo}</option>
        {/each}
    </select>

    {#if selectedDistrictTipo}
        {@render districtTable(selectedDistricts)}
    {:else}
        {#each districtTipos as districtTipo}
            {@render districtTable(districtTipo)}
        {/each}
    {/if}
{/if}

{#snippet districtTable(districtTipo?: DistrictTipo)}
    <table>
        <caption>{districtTipo?.tipo}</caption>
        <thead>
            <tr>
                <th>District</th>
                <th>Primary building</th>
                <th>Buildings</th>
            </tr>
        </thead>
        <tbody>
            {#each districtTipo?.districts as district}
                <tr>
                    <td>
                        {district.translated_name ??
                            district.name}{#if district.other_names}<span
                                class="other_names"
                            >
                                ({district.other_names})
                            </span>{/if}
                    </td>
                    <td>{district.primary_building}</td>
                    <td>
                        {#each district.buildings as building}
                            <div>{building}</div>
                        {/each}
                    </td>
                </tr>
            {/each}
        </tbody>
    </table>
{/snippet}
