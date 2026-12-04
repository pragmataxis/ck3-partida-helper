<script lang="ts">
    import {
        buildingService,
        type Building,
    } from "$lib/components/modules/seeds/Building";
    import { onMount } from "svelte";
    import { filter } from "./buildingsFilter";

    let groups = $state<Building[]>([]);
    let buildings = $state<Building[]>([]);
    let error = $state("");

    let loading = $state(false);
    let selectedGroup = $state<Building>({
        tipo: "00_border_forts_district_buildings",
        name: "",
        translated_name: "",
        next_building: "",
        construction_time: "",
        levy: "",
        max_garrison: "",
        garrison_reinforcement_factor: "",
        costs: [],
        modifier_groups: [],
    });
    let group = $derived<Building[]>(
        getBuildingsByGroup(selectedGroup?.tipo ?? ""),
    );

    function getBuildingsByGroup(group: string): Building[] {
        return buildings.filter((b) => b.tipo === group);
    }

    onMount(async () => {
        try {
            loading = true;
            groups = await buildingService.getGroup();
            buildings = await buildingService.get();
            await buildingService.fillBuildingsData(buildings);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<h1>Building tables</h1>
{#if error}
    <p style="color: red">{error}</p>
{/if}

{#if loading}
    <div>Loading...</div>
{:else}
    <div>Select a group to load its buildings (total: {groups.length})</div>
    <button
        onclick={() =>
            console.log(buildings.find((b) => b.name == "burial_site_01"))}
    >
        púlsame por favor
    </button>
    <select bind:value={selectedGroup}>
        <option value={{ tipo: "all" }}>All</option>
        {#each groups as option}
            <option value={option}>{option.tipo}</option>
        {/each}
    </select>
    <hr />
    {#if selectedGroup}
        {#if selectedGroup.tipo == "all"}
            {#each groups as g}
                == {g.tipo} ==
                {#each getBuildingsByGroup(g.tipo) as building, i}
                    {@render buildTable(
                        getBuildingsByGroup(g.tipo)[i - 1],
                        building,
                    )}
                {/each}
            {/each}
        {:else}
            == {selectedGroup.tipo} ==
            {#each group as building, i}
                {@render buildTable(group[i - 1], building)}
            {/each}
        {/if}
    {/if}
{/if}

<!-- Debería ser buildRow más bien -->
<!-- Level | Cost | Construction time |                 Modifiers                                           | Requirements -->
<!-- Level | Cost | Construction time | General | Character | Province | County | Duchy capital | Market    | Requirements -->
{#snippet buildTable(lastBuilding: Building, building: Building)}
    <table>
        <caption>{building.translated_name ?? building.name}</caption>
        <thead>
            <tr>
                <th rowspan="2">Level</th>
                <th rowspan="2">Cost</th>
                <th rowspan="2">Construction time</th>
                <th colspan="6">Modifiers</th>
                <th rowspan="2">Requirements</th>
            </tr>
            <tr>
                <th>General</th>
                <th>Character</th>
                <th>Province</th>
                <th>County</th>
                <th>Duchy capital</th>
                <th>Market</th>
            </tr>
        </thead>
        <tbody>
            <tr>
                <td>{building.translated_name ?? building.name}</td>
                <td>
                    {#each building.costs as cost}<div>
                            {filter.getBuildingCost(cost)}
                        </div>{/each}
                </td>
                <td>
                    {filter.getConstructionTime(building.construction_time)}
                </td>
                <td>
                    {#each filter.getGeneralModifiers(building) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td>
                    {#each filter.getModifiers(
                        building.modifier_groups,
                        "character_modifier",
                    ) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td>
                    {#each filter.getModifiers(
                        building.modifier_groups,
                        "province_modifier",
                    ) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td>
                    {#each filter.getModifiers(
                        building.modifier_groups,
                        "county_modifier",
                    ) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td>
                    {#each filter.getModifiers(
                        building.modifier_groups,
                        "duchy_capital_county_modifier",
                    ) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td>
                    {#each filter.getModifiers(
                        building.modifier_groups,
                        "market_modifier",
                    ) as modifier}
                        <div>{modifier}</div>
                    {/each}
                </td>
                <td></td>
            </tr>
        </tbody>
    </table>
{/snippet}
