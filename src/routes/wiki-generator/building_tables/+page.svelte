<script lang="ts">
    // por subir:
    // castle
    // castle_district
    // nomad
    // special
    // special mines
    // temple
    // tribal
    // duchy office
    // ach
    // ccp3 special buildings
    // cp6 special buildings
    // cp8 special buildings
    // pam
    // republic great plaza
    // temple citadel
    // tgp great project
    // wanua resource districts
    // 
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
    let selectedGroup = $state<Building>({
        grupo: "00_border_forts_district_buildings",
        fullname: "",
        translated_name: "",
        next_building: "",
        construction_time: "",
        levy: "",
        max_garrison: "",
        garrison_reinforcement_factor: "",
        costs: [],
        modifier_groups: []
    });
    let group = $derived<Building[]>(
        getBuildingsByGroup(selectedGroup?.grupo ?? ""),
    );

    function getBuildingsByGroup(group: string): Building[] {
        return buildings.filter((b) => b.grupo === group);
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
    <button onclick={() => console.log(buildings.find(b=> b.fullname == 'burial_site_01'))}
        >púlsame por favor</button
    >
    <select bind:value={selectedGroup}>
        <option value={{ tipo: "all" }}>All</option>
        {#each groups as option}
            <option value={option}>{option.grupo}</option>
        {/each}
    </select>
    <hr />
    {#if selectedGroup}
        <div class="code">
            {#if selectedGroup.grupo == "all"}
                {#each groups as g}
                    == {g.grupo} ==
                    {#each getBuildingsByGroup(g.grupo) as building, i}
                        {@render buildTable(getBuildingsByGroup(g.grupo)[i-1], building)}
                    {/each}
                {/each}
            {:else}
                == {selectedGroup.grupo} ==
                {#each group as building, i}
                    {@render buildTable(group[i-1], building)}
                {/each}
            {/if}
            <br />
        </div>
    {/if}
{/if}

<!-- Level | Cost | Construction time |                 Modifiers                                           | Requirements -->
<!-- Level | Cost | Construction time | General | Character | County | Duchy capital | Market | Province  | Requirements -->
{#snippet buildTable(lastBuilding: Building, building: Building)}
    {#if !lastBuilding || !lastBuilding.next_building}
        <div>
            ==== {building.translated_name} ====
        </div>
        <pre>{"{"}| class="mildtable plainlist"
! rowspan="2" |Level
! rowspan="2" |Cost
! rowspan="2" |Construction time
! colspan="7" |Modifiers
|-
!General
!Character
!County holder
!County
!Duchy capital
!Market
!Province
</pre>
    {/if}

    <div>
        <pre>|-
|{building.translated_name ?? building.fullname}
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
            )}{buildingTables.getModifiers(
                building.modifier_groups,
                "duchy_capital_county_rite_modifier",
            )}
|{buildingTables.getModifiers(building.modifier_groups, "market_modifier")}
|{buildingTables.getModifiers(building.modifier_groups, "province_modifier")}
</pre>
        <!-- este if cuenta ya como "if NEXT is new table, close this one" -->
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
