<script lang="ts">
    import { onMount, type Snippet } from "svelte";
    import {
        holdingService,
        type Holding,
    } from "$lib/components/modules/seeds/Holding";
    import {
        districtService,
        type HoldingDistrict,
    } from "$lib/components/modules/seeds/HoldingDistricts";
    import {
        buildingService,
        type Building,
    } from "$lib/components/modules/seeds/Building";
    import { buildingUtils } from "../../../lib/components/utils/BuildingUtils";
    import { load, Store } from "@tauri-apps/plugin-store";
    import {
        buildingModifierService,
        type ModifierGroup,
        type ModifierSubgroup,
        type ParameterModifiers,
        type TradeNeedModifiers,
        type TradeNeedRequirementsModifiers,
    } from "$lib/components/modules/seeds/BuildingModifiers";
    import { terrainService } from "$lib/components/modules/seeds/Terrain";
    import IconImg from "$lib/components/IconImg.svelte";

    // todo levels: ¿el primero o el último?

    let store: Store;
    let info = $state("");
    let infoStatus = $state("");

    // Hiddeable columns
    let costsHidden = $state(true);
    let constructionTimeHidden = $state(true);

    // Full lists
    let terrains = $state<string[]>([]);
    let holdingsList = $state<Holding[]>([]);
    let districtTiposList = $state<string[]>();
    let districtsList = $state<HoldingDistrict[]>([]);
    let buildingsList = $state<Building[]>([]);

    // Selected
    let selected = $state<Holding[]>([]); // selected holdings
    let activeHolding = $state<Holding>();

    // Holdings
    let inputHolding = $state<Holding>();
    let nameInputHolding = $state("");
    let inputTerrain = $state("");
    let inputCoastal = $state(false);
    function addHolding() {
        if (
            inputHolding &&
            nameInputHolding &&
            inputTerrain &&
            inputCoastal != null
        ) {
            if (
                selected.find(
                    (h) =>
                        h.key === inputHolding?.key &&
                        h.name === nameInputHolding,
                )
            ) {
                info = `${inputHolding.translated_key}: ${nameInputHolding} already exists`;
                infoStatus = "error";
            } else if (inputHolding?.primary_district) {
                // todo simplificar
                selected.push({
                    ...inputHolding,
                    primary_district: {
                        ...inputHolding.primary_district,
                        buildings: [],
                        // primary building levels no se copian como deep porque no se modifican, sólo se leen
                    },
                    districts: [],
                    name: nameInputHolding,
                    terrain: inputTerrain,
                    is_coastal: inputCoastal,
                });
            }
        } else {
            info = "Select a holding and enter its name and terrain";
            infoStatus = "error";
        }
    }
    function removeHolding(i: number) {
        selected.splice(i, 1);
        activeHolding = undefined;
    }
    function loadHolding(h: Holding) {
        //console.log(h);
        activeHolding = h;
    }

    // Buildings
    function addBuilding(
        selectedDistrict: HoldingDistrict,
        is_primary_district: boolean,
        selectedBuilding: Building,
        is_primary_building: boolean,
    ) {
        if (selectedDistrict && selectedBuilding) {
            if (activeBuildingsKeys.has(selectedBuilding.name)) {
                info = `${selectedBuilding.name} already added`;
                infoStatus = "error";
            } else {
                let building = { ...selectedBuilding };

                if (is_primary_district) {
                    activeHolding?.primary_district?.buildings.push(building);
                } else if (is_primary_building) {
                    activeHolding?.districts.push({
                        ...selectedDistrict,
                        primary_building: building,
                        buildings: [],
                    });
                } else {
                    activeHolding?.districts
                        .find((d) => d.key === selectedDistrict.key)
                        ?.buildings.push(building);
                }
            }
        } else {
            info = "Select a building";
            infoStatus = "error";
        }
    }
    function removeBuilding(
        district: HoldingDistrict,
        is_primary_district: boolean,
        districtIndex: number,
        building: Building,
        is_primary_building: boolean,
        buildingIndex: number,
    ) {
        if (is_primary_district && is_primary_building) {
            info = "Primary building from primary district can't be deleted.";
            infoStatus = "error";
        } else if (is_primary_building) {
            activeHolding?.districts.splice(districtIndex, 1);
        } else {
            district.buildings.splice(buildingIndex, 1);
        }
    }

    // Incluye primary district
    let activeDistricts = $derived<HoldingDistrict[]>(getActiveDistricts());
    let activeDistrictsKeys = $derived<Set<string>>(
        new Set(activeDistricts.map((d) => d.key)),
    );
    function getActiveDistricts(): HoldingDistrict[] {
        let activeDistricts: HoldingDistrict[] = [];
        if (activeHolding?.primary_district) {
            activeDistricts = [
                activeHolding?.primary_district,
                ...(activeHolding?.districts ?? []),
            ];
        }
        return activeDistricts;
    }
    // Incluye primary buildings
    let activeBuildingsKeys = $derived(
        new Set(
            activeDistricts
                .map((d) => d.primary_building)
                .concat(activeDistricts.flatMap((d) => d.buildings))
                .map((b) => b?.name),
        ),
    );

    async function saveHoldings() {
        try {
            await store.set("holdings", selected);
            await store.save();
            info = "Guardado con éxito.";
            infoStatus = "success";
        } catch (e) {
            info = String(e);
            infoStatus = "error";
        }
    }

    function cleanInfo() {
        info = "";
        infoStatus = "";
    }
    onMount(async () => {
        try {
            info = "Loading...";
            infoStatus = "";

            store = await load("store.json", { autoSave: false });
            selected = (await store.get<Holding[]>("holdings")) ?? [];

            terrains = await terrainService.get();

            holdingsList = await holdingService.get();
            districtsList = await districtService.get();
            districtTiposList = [
                ...new Map(districtsList.map((d) => [d.tipo, d.tipo])).values(),
            ];
            await districtService.fillOtherNames(districtsList);
            await buildingModifierService.fillParametersLocalization();
            buildingsList = await buildingService.get();
            await buildingService.fillNames(buildingsList);
            await buildingService.fillBuildingsCosts(buildingsList);
            await buildingModifierService.fillBuildingsModifiers(buildingsList);

            // Fill buildings per districts - sólo el último nivel de cada building
            districtsList.forEach((d) => {
                d.primary_building =
                    buildingsList.find(
                        (b) => b.name === d.primary_building?.name,
                    ) ?? d.primary_building;
                d.buildings = d.buildings.map(
                    (db) =>
                        buildingsList.find((b) => {
                            return db.name === b.name;
                        }) ?? db,
                );
            });

            // Fill districts per holding
            holdingsList.forEach((h) => {
                h.primary_district =
                    districtsList.find(
                        (d) => d.key === h.primary_district?.key,
                    ) ?? h.primary_district;

                h.districts = h.districts.map(
                    (hd) => districtsList.find((d) => d.key === hd.key) ?? hd,
                );
            });

            info = "Finished loading!";
            infoStatus = "success";
        } catch (e) {
            info = String(e);
            infoStatus = "error";
        } finally {
            if (selected.length > 0) {
                loadHolding(selected[0]);
            }
        }
    });
</script>

<div class="page">
    {#if info.length > 0}
        <div class="notif {infoStatus}">
            <button onclick={cleanInfo}>{info}</button>
        </div>
    {/if}
    <div class="page_head">
        <div class="page_header">
            <h1>District-Buildings Planner (NEW)</h1>
        </div>
        <hr class="big_hr" />
        <div class="planner_holdings">
            <div class="holdings_title">
                <h2>Holdings</h2>
                <button class="save_holdings" onclick={saveHoldings}>
                    Save
                </button>
            </div>
            <div class="add_holding">
                <input
                    type="text"
                    bind:value={nameInputHolding}
                    placeholder="Holding name"
                />
                <select
                    name="selectedHolding"
                    id="selectedHolding"
                    bind:value={inputHolding}
                >
                    {#each holdingsList as h}
                        <option value={h}>
                            {h.translated_key}
                        </option>
                    {/each}
                </select>
                <select
                    name="inputTerrain"
                    id="inputTerrain"
                    bind:value={inputTerrain}
                >
                    {#each terrains as t}
                        <option value={t}>
                            {t.replace("_", " ")}
                        </option>
                    {/each}
                </select>
                <div class="input">
                    <label for="inputCoastal">Is coastal?</label>
                    <input
                        id="inputCoastal"
                        type="checkbox"
                        bind:checked={inputCoastal}
                    />
                </div>
                <button onclick={addHolding}>Add</button>
            </div>
            <div class="holdings_list">
                {#each selected as holding, i}
                    <div class="holding_element">
                        <div class="holding_name">
                            {holding.name}
                        </div>
                        <div class="holding_data">
                            ({holding.translated_key} - {holding.terrain?.replace(
                                "_",
                                " ",
                            )}{#if holding.is_coastal}, coastal{/if})
                        </div>
                        <div class="holding_actions">
                            <button
                                class="load_holding"
                                onclick={() => loadHolding(holding)}
                            >
                                Load
                            </button>
                            <button onclick={() => removeHolding(i)}>
                                X
                            </button>
                        </div>
                    </div>
                {/each}
            </div>
        </div>
        <div class="active_holding_header">
            {#if activeHolding}
                <h2>
                    {activeHolding.name}
                </h2>
                <span class="span_name">
                    ({activeHolding.translated_key} - {activeHolding.terrain}{#if activeHolding.is_coastal},
                        is coastal{/if})
                </span>
            {:else}
                <h2>Load a holding</h2>
            {/if}
        </div>
    </div>
    <div class="page_content">
        <div class="table_selected">
            {@render table("Selected", selectedBuildings)}
        </div>
        <hr class="blue_hr" />
        <div class="table_selectable">
            {@render table("holding", selectableHoldingBuildings)}
            {@render table("regular", selectableRegularBuildings)}
            {#each districtTiposList?.filter((dt) => dt !== "holding" && dt != "regular") as tipo}
                {#snippet sb()}
                    {@render selectableBuildings(tipo)}
                {/snippet}
                {@render table(tipo, sb)}
            {/each}
        </div>
    </div>
</div>

{#snippet selectedBuildings()}
    {@const primary_district = activeHolding?.primary_district}
    {#if activeHolding && primary_district && primary_district.primary_building}
        {#if primary_district.show}
            <!-- Primary district -->
            {@render row(
                primary_district,
                true,
                -1,
                primary_district.primary_building,
                true,
                -1,
                true,
            )}
            {#each primary_district?.buildings as building, i}
                {@render row(
                    primary_district,
                    true,
                    i,
                    building,
                    false,
                    i,
                    true,
                )}
            {/each}
        {:else}
            {@render districtRow(primary_district)}
        {/if}

        <!-- Other districts -->
        {#each activeHolding.districts as district, d_i}
            {#if district.show}
                {#if district.primary_building}
                    {@render row(
                        district,
                        false,
                        d_i,
                        district.primary_building,
                        true,
                        -1,
                        true,
                    )}
                {/if}
                {#each district.buildings as building, b_i}
                    {@render row(
                        district,
                        false,
                        d_i,
                        building,
                        false,
                        b_i,
                        true,
                    )}
                {/each}
            {:else}
                {@render districtRow(district)}
            {/if}
        {/each}
    {:else}
        <tr>
            <td colspan="11">Selecciona un holding</td>
        </tr>
    {/if}
{/snippet}

{#snippet selectableHoldingBuildings()}
    {@const primary_district = districtsList.find(
        (d) => d.key === activeHolding?.primary_district?.key,
    )}

    {#if activeHolding && primary_district && primary_district.primary_building}
        <!-- Primary district -->
        {#if primary_district.show}
            {#each primary_district?.buildings.filter((b) => !activeBuildingsKeys.has(b.name)) as building, i}
                {@render row(primary_district, true, -1, building, false, i)}
            {/each}
        {:else}
            {@render districtRow(primary_district)}
        {/if}
    {:else}
        <tr>
            <td colspan="11">Selecciona un holding</td>
        </tr>
    {/if}
{/snippet}

{#snippet selectableRegularBuildings()}
    {#if activeHolding}
        <!-- Regular districts -->
        {#each holdingsList
            .find((h) => h.key === activeHolding?.key)
            ?.districts.filter((d) => d.tipo === "regular") as district, d_i}
            {#if district.show}
                <!-- Si distrito ya está, significa que no hay que cargar su primary building -->
                {#if activeDistrictsKeys.has(district.key)}
                    {#each district.buildings.filter((db) => !activeBuildingsKeys.has(db.name)) as building, b_i}
                        {@render row(
                            district,
                            false,
                            d_i,
                            building,
                            false,
                            b_i,
                        )}
                    {/each}
                {:else if district.primary_building}
                    <!-- Si distrito no está, significa que hay que cargar su primary building y todos sus buildings -->
                    {@render row(
                        district,
                        false,
                        d_i,
                        district.primary_building,
                        true,
                        -1,
                    )}
                    {#each district.buildings as building, b_i}
                        {@render row(
                            district,
                            false,
                            d_i,
                            building,
                            false,
                            b_i,
                        )}
                    {/each}
                {/if}
            {:else}
                {@render districtRow(district)}
            {/if}
        {/each}
    {:else}
        <tr>
            <td colspan="11">Selecciona un holding</td>
        </tr>
    {/if}
{/snippet}

{#snippet selectableBuildings(tipo: string)}
    {#if activeHolding}
        <!-- Other districts -->
        {#each districtsList.filter((d) => d.tipo === tipo) as district, d_i}
            {#if district.show}
                <!-- Si distrito ya está, significa que no hay que cargar su primary building -->
                {#if activeDistrictsKeys.has(district.key)}
                    {#each district.buildings.filter((db) => !activeBuildingsKeys.has(db.name)) as building, b_i}
                        {@render row(
                            district,
                            false,
                            d_i,
                            building,
                            false,
                            b_i,
                        )}
                    {/each}
                {:else if district.primary_building}
                    <!-- Si distrito no está, significa que hay que cargar su primary building y todos sus buildings -->
                    {@render row(
                        district,
                        false,
                        d_i,
                        district.primary_building,
                        true,
                        -1,
                    )}
                    {#each district.buildings as building, b_i}
                        {@render row(
                            district,
                            false,
                            d_i,
                            building,
                            false,
                            b_i,
                        )}
                    {/each}
                {/if}
            {:else}
                {@render districtRow(district)}
            {/if}
        {/each}
    {:else}
        <tr>
            <td colspan="11">Selecciona un holding</td>
        </tr>
    {/if}
{/snippet}

{#snippet table(caption: string, body: Snippet)}
    <table>
        <caption>{caption.replace("_", " ")}</caption>
        <thead>
            <tr>
                <th rowspan="2" title="District">District</th>
                <th rowspan="2">Building (last level)</th>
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
                <th rowspan="2">Actions</th>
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
            {@render body()}
        </tbody>
    </table>
{/snippet}

{#snippet districtRow(district: HoldingDistrict)}
    <tr>
        <td class="district_row" colspan="11">
            <button
                onclick={() => {
                    district.show = !district.show;
                }}
            >
                {district.tipo} - {district.translated_key}
            </button>
        </td>
    </tr>
{/snippet}

<!-- Level | Cost | Construction time |                 Modifiers                                           | Actions -->
<!-- Level | Cost | Construction time | General | Character | Province | County | Duchy capital | Market    | Actions -->
{#snippet row(
    district: HoldingDistrict,
    is_primary_district: boolean,
    district_index: number, // district index in holdings; -1 = primary
    building: Building,
    is_primary_building: boolean,
    building_index: number, // building index in district; -1 = primary
    isSelectedBuildings = false,
)}
    {@const level = building.levels[building.showLevel]}
    <tr>
        {#if isSelectedBuildings && is_primary_building}
            <td rowspan={district.buildings.length + 1}>
                <div class="table_district">
                    <button
                        onclick={() => {
                            district.show = !district.show;
                        }}
                    >
                        {district.translated_key}
                    </button>
                </div>
            </td>
        {:else if !isSelectedBuildings && is_primary_building}
            <td
                rowspan={district.buildings.filter(
                    (db) => !activeBuildingsKeys.has(db.name),
                ).length + 1}
            >
                <div class="table_district">
                    <button
                        onclick={() => {
                            district.show = !district.show;
                        }}
                    >
                        {district.translated_key}
                    </button>
                </div>
            </td>
        {:else if !isSelectedBuildings && activeDistrictsKeys.has(district.key) && building_index === 0}
            <td
                rowspan={district.buildings.filter(
                    (db) => !activeBuildingsKeys.has(db.name),
                ).length}
            >
                <div class="table_district">
                    <button
                        onclick={() => {
                            district.show = !district.show;
                        }}
                    >
                        {district.translated_key}
                    </button>
                </div>
            </td>
        {/if}
        <td>
            <div class="td building_name">
                {#if building.icon_path.length > 0}
                    <div class="building_icon">
                        <IconImg
                            path={buildingUtils.getBuildingIconPath(
                                building.icon_path,
                            )}
                            alt={building.icon_path}
                            class="half"
                        />
                    </div>
                {/if}
                <span>
                    {level.translated_name ?? level.fullname}
                </span>
                {#if level.other_names}<span class="other_names">
                        ({level.other_names})
                    </span>{/if}
                <div class="building_level_buttons">
                    <button
                        onclick={() =>
                            building.showLevel - 1 >= 0
                                ? building.showLevel--
                                : ""}
                    >
                        ◄
                    </button>
                    <button
                        onclick={() =>
                            building.showLevel + 1 < building.levels.length
                                ? building.showLevel++
                                : ""}
                    >
                        ►
                    </button>
                </div>
            </div>
        </td>
        <td>
            {#if !costsHidden}
                <div class="td">
                    {#each level.costs as cost}<div>
                            {buildingUtils.getBuildingCost(cost)}
                        </div>{/each}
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
        <td class="table_actions">
            {#if activeBuildingsKeys.has(building.name)}
                <button
                    disabled={is_primary_district && is_primary_building}
                    onclick={() =>
                        removeBuilding(
                            district,
                            is_primary_district,
                            district_index,
                            building,
                            is_primary_building,
                            building_index,
                        )}
                >
                    {#if is_primary_building}
                        X (district)
                    {:else}
                        X
                    {/if}
                </button>
            {:else}
                <button
                    disabled={!is_primary_building &&
                        !activeDistrictsKeys.has(district.key)}
                    onclick={() =>
                        addBuilding(
                            district,
                            is_primary_district,
                            building,
                            is_primary_building,
                        )}
                >
                    Add
                </button>
            {/if}
        </td>
    </tr>
{/snippet}

<!-- Duplicado exacto de building page -->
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
    .page {
        height: 100%;
        .notif {
            --notif-border: var(--border-blue);
            --notif-background: var(--color-dark-blue);
        }
    }
    .page_head {
        .planner_holdings {
            display: grid;
            grid-template-columns: min-content min-content auto;
            gap: 30px;
            align-items: center;

            button {
                width: 100%;
                border: var(--border-red);
                background-color: var(--color-red);
                color: var(--color-text-light);
            }

            .holdings_title {
                display: flex;
                flex-direction: column;
                gap: 10px;

                .save_holdings {
                    border: var(--border-purple);
                    background-color: var(--color-purple);
                    color: var(--color-text-light);
                }
                .save_holdings:active {
                    border: var(--border-purple_reversed);
                }
            }

            .add_holding {
                display: flex;
                flex-direction: column;
                justify-content: center;

                > * {
                    font-family: var(--font);
                }

                input {
                    padding: 5px;
                    border: var(--border-green-light);
                    background-color: var(--color-green-light);
                    color: var(--color-text-light);
                    text-align: center;
                    font-size: large;
                }
                div.input {
                    padding: 5px;
                    align-self: center;
                }

                select {
                    border: var(--border-blue);
                    background-color: var(--color-dark-blue);
                    color: var(--color-text-light);
                }
                select:active {
                    border: var(--border-blue_reversed);
                }
            }

            .holdings_list {
                display: flex;
                flex-direction: row;
                align-items: center;
                justify-content: space-evenly;

                .holding_element {
                    text-align: center;
                    font-size: large;

                    .holding_name {
                        font-weight: bold;
                    }
                    .holding_data {
                        font-size: small;
                    }
                    .holding_actions {
                        display: flex;

                        .load_holding {
                            border: var(--border-green-light);
                            background-color: var(--color-green-light);
                            color: var(--color-text-light);
                        }
                        .load_holding:active {
                            border: var(--border-green-light_reversed);
                        }
                    }
                }
            }
            button:active {
                border: var(--border-red_reversed);
            }
        }

        .active_holding_header {
            text-align: center;
        }
    }

    .page_content {
        display: grid;
        height: 100%;
        grid-template-rows: 49.5% 1% 49.5%;
        gap: 5px;
        .table_selected {
            --table-border: var(--color-green-30);
            --table-head-first: var(--color-green);
            --table-head-second: var(--color-green-light);
            --table-even-child: var(--color-green-light-25);
            --table-hr: var(--border-green-thin);
            --table-actions-color: var(--color-green-30);

            overflow-y: auto;
        }

        .table_selectable {
            overflow-y: auto;

            display: flex;
            flex-direction: column;
            gap: 10px;
        }

        .building_name {
            text-align: center;
            gap: 5px;

            .building_level_buttons {
                button {
                    font-size: large;
                    background: transparent;
                    border: none;
                }
            }

            .other_names {
                font-size: small;
                font-style: italic;
            }
        }
    }

    .table_district {
        height: 100%;
        width: 100%;

        button {
            height: 100%;
            width: 100%;
            background: none;
            border: none;
        }
    }
    .district_row {
        padding: 0;
        button {
            padding: 10px;
            height: 100%;
            width: 100%;
            background: none;
            border: none;
        }
    }
</style>
