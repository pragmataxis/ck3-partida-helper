<script lang="ts">
    import {
        buildingService,
        type Building,
        type BuildingLevel,
        type ModifierGroup,
    } from "$lib/components/modules/seeds/Building";
    import { onMount } from "svelte";
    import { buildingUtils } from "$lib/components/utils/BuildingUtils";

    let groups = $state<Building[]>([]);
    let buildings = $state<Building[]>([]);
    let error = $state("");

    let loading = $state(false);
    let selectedGroup = $state<Building>({
        grupo: "00_border_forts_district_buildings",
        name: "",
        levels: [],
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
            await buildingService.fillNames(buildings);
            await buildingService.fillBuildingsData(buildings);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<h1>Building tables</h1>
<div>Valores cuando los edificios están activos</div>
<br />
{#if error}
    <p style="color: red">{error}</p>
{/if}

{#if loading}
    <div>Loading...</div>
{:else}
    <div>Select a group to load its buildings (total: {groups.length})</div>
    <button
        onclick={() =>
            console.log(
                buildings.find((b) => b.name == "monastic_grange"),
            )}
    >
        púlsame por favor
    </button>
    <select bind:value={selectedGroup}>
        <option value={{ grupo: "all" }}>All</option>
        {#each groups as option}
            <option value={option}>{option.grupo}</option>
        {/each}
    </select>
    <hr />
    {#if selectedGroup}
        {#if selectedGroup.grupo == "all"}
            {#each groups as g}
                <h2>{g.grupo}</h2>
                {#each getBuildingsByGroup(g.grupo) as building}
                    {@render buildTable(building)}
                {/each}
            {/each}
        {:else}
            <h2>{selectedGroup.grupo}</h2>
            {#each group as building}
                {@render buildTable(building)}
            {/each}
        {/if}
    {/if}
{/if}

{#snippet buildTable(building: Building)}
    <table>
        <caption>{building.name}</caption>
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
            {#each building.levels as level}
                {@render buildRow(level)}
            {/each}
        </tbody>
    </table>
{/snippet}

<!-- Level | Cost | Construction time |                 Modifiers                                           | Requirements -->
<!-- Level | Cost | Construction time | General | Character | Province | County | Duchy capital | Market    | Requirements -->
{#snippet buildRow(level: BuildingLevel)}
    <tr>
        <td>
            <div class="td">
                {level.translated_name ??
                    level.fullname}{#if level.other_names}<span
                        class="other_names"
                    >
                        ({level.other_names})
                    </span>{/if}
            </div>
        </td>
        <td>
            <div class="td">
                {#each level.costs as cost}<div>
                        {buildingUtils.getBuildingCost(cost)}
                    </div>{/each}
            </div>
        </td>
        <td>
            <div class="td">
                {buildingUtils.getConstructionTime(level.construction_time)}
            </div>
        </td>
        <td>
            <div class="td">
                {#each buildingUtils.getGeneralModifiers(level) as modifier}
                    <div>{modifier}</div>
                {/each}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildModifiers(
                    level.modifier_groups.find(
                        (mg) => mg.group === "character",
                    ),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildModifiers(
                    level.modifier_groups.find((mg) => mg.group === "province"),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildModifiers(
                    level.modifier_groups.find((mg) => mg.group === "county"),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildModifiers(
                    level.modifier_groups.find(
                        (mg) => mg.group === "duchy capital",
                    ),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildModifiers(
                    level.modifier_groups.find((mg) => mg.group === "market"),
                )}
            </div>
        </td>
        <td></td>
    </tr>
{/snippet}

{#snippet buildModifiers(group: ModifierGroup | undefined)}
    {#each group?.nonparaModifiers as modifier}
        <div>{buildingUtils.parseModifier(modifier)}</div>
    {/each}
    {#each group?.paraModifiers as paraModifiers}
        <hr />
        <h3>{paraModifiers.type}</h3>
        {#each paraModifiers?.modifierGroups as paraModifiersGroup}
            <div class="parametrized">
                <h4>
                    {buildingUtils.parseParameter(
                        paraModifiersGroup,
                    )}{#if paraModifiersGroup.trade_good_requirements}<span
                            class="trade_good_requirements"
                        >
                            ({paraModifiersGroup.trade_good_requirements})
                        </span>{/if}
                </h4>
                {#each paraModifiersGroup?.modifiers as modifier}
                    <div>{buildingUtils.parseModifier(modifier)}</div>
                {/each}
            </div>
        {/each}
    {/each}
{/snippet}
