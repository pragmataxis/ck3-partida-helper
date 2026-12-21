<script lang="ts">
    import {
        buildingService,
        type Building,
        type BuildingLevel,
    } from "$lib/components/modules/seeds/Building";
    import { onMount } from "svelte";
    import { buildingUtils } from "$lib/components/utils/BuildingUtils";
    import {
        buildingModifierService,
        type ModifierGroup,
        type ModifierSubgroup,
        type ParameterModifiers,
        type TradeNeedModifiers,
        type TradeNeedRequirementsModifiers,
    } from "$lib/components/modules/seeds/BuildingModifiers";
    import IconImg from "$lib/components/IconImg.svelte";

    let groups = $state<Building[]>([]);
    let buildings = $state<Building[]>([]);
    let error = $state("");

    let loading = $state(false);
    let selectedGroup = $state<Building>({
        grupo: "00_border_forts_district_buildings",
        name: "",
        icon_path: "",
        levels: [],
        showLevel: 0,
    });
    let group = $derived<Building[]>(
        getBuildingsByGroup(selectedGroup?.grupo ?? ""),
    );

    function getBuildingsByGroup(group: string): Building[] {
        return buildings.filter((b) => b.grupo === group);
    }

    let costsHidden = $state(false);
    let constructionTimeHidden = $state(false);
    let requirementsHidden = $state(true);

    function cleanInfo() {
        error = "";
    }

    onMount(async () => {
        try {
            loading = true;
            groups = await buildingService.getGroup();
            await buildingModifierService.fillParametersLocalization();
            buildings = await buildingService.get();
            await buildingService.fillNames(buildings);
            await buildingService.fillBuildingsCosts(buildings);
            await buildingModifierService.fillBuildingsModifiers(buildings);
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<div class="page">
    {#if error.length > 0}
        <div class="notif error">
            <button onclick={cleanInfo}>{error}</button>
        </div>
    {/if}
    <div class="page_header">
        <h1>Building tables</h1>
    </div>
    <hr />
    <div class="page_content">
        {#if loading}
            <div>Loading...</div>
        {:else}
            <div class="filters">
                <div>Values when building is enabled.</div>
                <label for="selection">
                    Select a group to load its buildings (total: {groups.length})
                </label>
                <select id="selection" bind:value={selectedGroup}>
                    <option value={{ grupo: "all" }}>All</option>
                    {#each groups as option}
                        <option value={option}>{option.grupo}</option>
                    {/each}
                </select>
                <button
                    style="display: none;"
                    onclick={() =>
                        console.log(buildings.find((b) => b.name == "castle"))}
                >
                    funny button (debug)
                </button>
            </div>
            <div class="tables">
                {#if selectedGroup}
                    {#if selectedGroup.grupo == "all"}
                        {#each groups as g}
                            <div class="grupo">
                                <h2>{g.grupo.replaceAll("_", " ")}</h2>
                                <div class="grupo_tables">
                                    {#each getBuildingsByGroup(g.grupo) as building}
                                        {@render buildTable(building)}
                                    {/each}
                                </div>
                            </div>
                        {/each}
                    {:else}
                        <div class="grupo">
                            <h2>{selectedGroup.grupo.replaceAll("_", " ")}</h2>
                            <div class="grupo_tables">
                                {#each group as building}
                                    {@render buildTable(building)}
                                {/each}
                            </div>
                        </div>
                    {/if}
                {/if}
            </div>
        {/if}
    </div>
</div>
<br />

{#snippet buildTable(building: Building)}
    <table>
        <caption>
            <div class="caption">
                {building.name.replaceAll("_", " ")}
                {#if building.icon_path.length > 0}
                    <IconImg
                        path={buildingUtils.getBuildingIconPath(
                            building.icon_path,
                        )}
                        alt={building.icon_path}
                        class="inline_icon"
                    />
                {/if}
            </div>
        </caption>
        <thead>
            <tr>
                <th rowspan="2">Level</th>
                <th rowspan="2">
                    <div class="hiddeable">
                        <button onclick={() => (costsHidden = !costsHidden)}>
                            <span>{costsHidden ? "G" : "Costs"}</span>
                            {costsHidden ? "►" : "▼"}
                        </button>
                    </div>
                </th>
                <th rowspan="2">
                    <div class="hiddeable">
                        <button
                            onclick={() =>
                                (constructionTimeHidden =
                                    !constructionTimeHidden)}
                        >
                            <span>
                                {constructionTimeHidden
                                    ? "T"
                                    : "Construction time"}
                            </span>
                            {constructionTimeHidden ? "►" : "▼"}
                        </button>
                    </div>
                </th>
                <th colspan="6">Modifiers</th>
                <th rowspan="2">
                    <div class="hiddeable">
                        <button
                            onclick={() =>
                                (requirementsHidden = !requirementsHidden)}
                        >
                            <span>
                                {requirementsHidden ? "R" : "Requirements"}
                            </span>
                            {requirementsHidden ? "►" : "▼"}
                        </button>
                    </div>
                </th>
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
            {#if !costsHidden}
                <div class="td">
                    {#each level.costs as cost}
                        <div>
                            {buildingUtils.getBuildingCost(cost)}
                        </div>
                    {/each}
                </div>
            {/if}
        </td>
        <td>
            {#if !constructionTimeHidden}
                <div class="td display_inline">
                    {buildingUtils.getConstructionTime(level.construction_time)}
                    <IconImg path="icon_time.dds" class="inline_icon" />
                </div>
            {/if}
        </td>
        <td>
            <div class="td">
                {#each buildingUtils.getGeneralModifiers(level) as modifier}
                    {@const symbol =
                        buildingUtils.formatModifierSymbolPath(modifier)}
                    <div class="modifier">
                        {buildingUtils.formatModifierValue(modifier)}
                        {#if symbol.length > 0}<IconImg
                                path={symbol}
                                class="inline_icon"
                            />{/if}
                        {buildingUtils.formatModifierKey(modifier)}
                    </div>
                {/each}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildGroupModifiers(
                    level.modifier_groups.find(
                        (mg) => mg.group === "character",
                    ),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildGroupModifiers(
                    level.modifier_groups.find((mg) => mg.group === "province"),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildGroupModifiers(
                    level.modifier_groups.find((mg) => mg.group === "county"),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildGroupModifiers(
                    level.modifier_groups.find(
                        (mg) => mg.group === "duchy capital",
                    ),
                )}
            </div>
        </td>
        <td>
            <div class="td">
                {@render buildGroupModifiers(
                    level.modifier_groups.find((mg) => mg.group === "market"),
                )}
            </div>
        </td>
        <td></td>
    </tr>
{/snippet}

{#snippet buildGroupModifiers(group?: ModifierGroup)}
    {@const emptySubgroup = group?.subgroups.find((sg) => sg.subgroup === "")}
    <!-- Empty subgroup -->
    {#if emptySubgroup != null}
        <div class="subgroup">
            {@render buildSubgroupModifiers(emptySubgroup)}
        </div>
    {/if}
    {#each group?.subgroups.filter((sg) => sg.subgroup !== "") as subgroup}
        <hr />
        <div class="subgroup">
            <h2>{subgroup.subgroup}</h2>
            <div>
                {@render buildSubgroupModifiers(subgroup)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildSubgroupModifiers(subgroup?: ModifierSubgroup)}
    {@const emptyParaModifiers = subgroup?.parameterModifiers.find(
        (pm) => !pm.parameter_key,
    )}
    <!-- Empty paraModifier -->
    {#if emptyParaModifiers != null}
        <div class="paraModifiers">
            {@render buildParaModifiers(emptyParaModifiers)}
        </div>
    {/if}
    {#each subgroup?.parameterModifiers.filter((pm) => pm.parameter_key) as paraModifiers}
        <div class="paraModifiers">
            <h3>{buildingUtils.parseParameter(paraModifiers)}</h3>
            <div>
                {@render buildParaModifiers(paraModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildParaModifiers(paraModifiers?: ParameterModifiers)}
    {@const emptyTradeNeedModifiers = paraModifiers?.trade_need_modifiers.find(
        (tnm) => !tnm.trade_good,
    )}
    <!-- Empty tradeNeedModifiers -->
    {#if emptyTradeNeedModifiers != null}
        <div class="tradeNeedModifiers">
            {@render buildTradeNeedModifiers(emptyTradeNeedModifiers)}
        </div>
    {/if}
    {#each paraModifiers?.trade_need_modifiers.filter((tnm) => tnm.trade_good) as tradeNeedModifiers}
        <div class="tradeNeedModifiers">
            <h4>
                Trade good need met:
                {tradeNeedModifiers.trade_good_text}
                <IconImg
                    path={buildingUtils.getIconPath(
                        tradeNeedModifiers.trade_good ?? "",
                    )}
                    class="inline_icon"
                />
            </h4>
            <div>
                {@render buildTradeNeedModifiers(tradeNeedModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildTradeNeedModifiers(tnModifiers?: TradeNeedModifiers)}
    {@const emptyReqModifiers = tnModifiers?.requirement_modifiers.find(
        (rm) => !rm.trade_good_requirements_string,
    )}
    <!-- Empty requirementModifiers -->
    {#if emptyReqModifiers != null}
        <div class="reqModifiers">
            {@render buildModifier(emptyReqModifiers)}
        </div>
    {/if}
    {#each tnModifiers?.requirement_modifiers.filter((rm) => rm.trade_good_requirements_string) as reqModifiers}
        <div class="reqModifiers">
            <h5>
                Requirement(s): {reqModifiers.trade_good_requirements
                    .map((tgr) => tgr.parameter_text)
                    .join(", and ")}
            </h5>
            <div>
                {@render buildModifier(reqModifiers)}
            </div>
        </div>
    {/each}
{/snippet}

{#snippet buildModifier(reqModifiers?: TradeNeedRequirementsModifiers)}
    {#each reqModifiers?.modifiers as modifier}
        {@const symbol = buildingUtils.formatModifierSymbolPath(modifier)}
        <div class="modifier">
            {buildingUtils.formatModifierValue(modifier)}
            {#if symbol.length > 0}<IconImg
                    path={symbol}
                    class="inline_icon"
                />{/if}
            {buildingUtils.formatModifierKey(modifier)}
        </div>
    {/each}
{/snippet}

<style>
    .page_content {
        display: flex;
        flex-direction: column;
        gap: 20px;

        select {
            padding: 5px 10px;
        }

        .tables {
            display: flex;
            flex-direction: column;
            gap: 30px;

            .grupo_tables {
                display: flex;
                flex-direction: column;
                gap: 15px;
            }
        }
    }

    .caption{
        display: flex;
        align-items: center;
        justify-content: center;
    }
</style>
