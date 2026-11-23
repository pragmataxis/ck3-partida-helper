<script lang="ts">
    import {
        buildingService,
        type Building,
    } from "$lib/components/modules/seeds/Building";
    import { onMount } from "svelte";
    import { buildingTables } from "./buildingTables";

    let groups = $state<Building[]>([]);
    let buildings = $state<Building[]>([]);
    let error = $state("");

    let loading = $state(false);
    let selectedGroup = $state<Building>();
    let group = $derived<Building[]>(
        getBuildingsByGroup(selectedGroup?.tipo ?? ""),
    );

    // svelte-ignore non_reactive_update
    let newBuilding = true;
    function setNewBuilding(bool: boolean) {
        newBuilding = bool;
    }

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
    <select bind:value={selectedGroup}>
        <option value={{ tipo: "all" }}>All</option>
        {#each groups as option}
            <option value={option}>{option.tipo}</option>
        {/each}
    </select>
    <hr />
    {#if selectedGroup}
        <div class="code">
            {#if selectedGroup.tipo == "all"}
                {#each groups as g}
                    == {g.tipo} ==
                    {#each getBuildingsByGroup(g.tipo) as building}
                        {@render buildTable(building)}
                    {/each}
                {/each}
            {:else}
                == {selectedGroup.tipo} ==
                {#each group as building}
                    {@render buildTable(building)}
                {/each}
            {/if}
            <br />
        </div>
    {/if}

    <button onclick={() => console.log(buildings.at(0))}
        >púlsame por favor</button
    >
{/if}

{#snippet buildTable(building: Building)}
    {#if newBuilding}
        <div>
            === {building.translated_name} ===
        </div>
        <!-- Level | Cost | Construction time |                 Modifiers                                           | Requirements -->
        <!-- Level | Cost | Construction time | General | Character | County | Duchy capital | Market | Province  | Requirements -->
        <!-- Errores conocidos: 
                     las listas de edificios que tienen 10 o más niveles se joden porque vienen ordenadas como 1 - 10 - 2 - 3 - etc 
                     -->
        <pre>{"{"}| class="mildtable plainlist"
! rowspan="2" |Level
! rowspan="2" |Cost
! rowspan="2" |Construction time
! colspan="7" |Modifiers
!Requirements
|-
!General
!Character
!County holder
!County
!Duchy capital
!Market
!Province
!todo
</pre>
    {/if}
    <!-- Si no tiene next building: es el último de una lista, o es único -->
    {setNewBuilding(!building.next_building)}

    <div>
        <pre>|-
|{building.translated_name ?? building.name}
|{buildingTables.getBuildingCost(building.costs)}
|{buildingTables.getConstructionTime(building.construction_time)}
|{buildingTables.getGeneralModifiers(building)}
|{buildingTables.getModifiers(building.modifier_groups, "character_modifier")}
|{buildingTables.getModifiers(
                building.modifier_groups,
                "county_holder_character_modifier",
            )}
|{buildingTables.getModifiers(building.modifier_groups, "county_modifier")}
|{buildingTables.getModifiers(
                building.modifier_groups,
                "duchy_capital_county_modifier",
            )}
|{buildingTables.getModifiers(building.modifier_groups, "market_modifier")}
|{buildingTables.getModifiers(building.modifier_groups, "province_modifier")}
|todo</pre>
        {#if !building.next_building}
            <pre>|{"}"}</pre>
        {/if}
    </div>
{/snippet}

<style>
    pre {
        margin: 0;
        padding: 0;
    }
    .code {
        font-family: monospace;
    }
</style>
