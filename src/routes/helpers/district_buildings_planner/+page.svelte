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

    // todo levels: ¿el primero o el último?

    let store: Store;
    let info = $state("");
    let infoStatus = $state("");

    // Hiddeable columns
    let costsHidden = $state(true);
    let constructionTimeHidden = $state(true);

    // Full lists
    let holdingsList = $state<Holding[]>([]);
    let districtsList = $state<HoldingDistrict[]>([]);
    let buildingsList = $state<Building[]>([]);

    // Selected
    let selected = $state<Holding[]>([]); // selected holdings
    let activeHolding = $state<Holding>();
    let activeDistrict = $state<HoldingDistrict>();

    // Holdings
    let selectedInputHolding = $state<Holding>();
    let nameInputHolding = $state("");
    function addHolding() {
        if (selectedInputHolding && nameInputHolding) {
            if (
                selected.find((h) => {
                    return (
                        h.key === selectedInputHolding?.key &&
                        h.name === nameInputHolding
                    );
                })
            ) {
                info = `${selectedInputHolding.translated_key}: ${nameInputHolding} already exists`;
                infoStatus = "error";
            } else {
                // todo simplificar
                selected.push({
                    key: selectedInputHolding.key,
                    primary_district: {
                        tipo: selectedInputHolding.primary_district?.tipo ?? "",
                        key: selectedInputHolding.primary_district?.key ?? "",
                        translated_key:
                            selectedInputHolding.primary_district
                                ?.translated_key ?? "",
                        buildings: [],
                        other_names:
                            selectedInputHolding.primary_district
                                ?.other_names ?? "",
                        primary_building: {
                            grupo:
                                selectedInputHolding.primary_district
                                    ?.primary_building?.grupo ?? "",
                            name:
                                selectedInputHolding.primary_district
                                    ?.primary_building?.name ?? "",
                            // no se copian como deep porque no se modifican, sólo se leen
                            levels:
                                selectedInputHolding.primary_district
                                    ?.primary_building?.levels ?? [],
                        },
                    },
                    districts: [],
                    translated_key: selectedInputHolding.translated_key,
                    name: nameInputHolding,
                });
            }
        } else {
            info = "Select a holding and enter a name";
            infoStatus = "error";
        }
    }
    function removeHolding(i: number) {
        selected.splice(i, 1);
        activeHolding = undefined;
        activeDistrict = undefined;
    }
    function loadHolding(h: Holding) {
        activeHolding = h;
        activeDistrict = h.primary_district ?? undefined;
    }

    // Districts
    let selectedInputDistrict = $state<HoldingDistrict>();
    function addDistrict() {
        if (selectedInputDistrict) {
            if (
                activeHolding?.districts.find(
                    (hd) => hd.key === selectedInputDistrict?.key,
                )
            ) {
                info = `${selectedInputDistrict.translated_key} already added`;
                infoStatus = "error";
            } else {
                activeHolding?.districts.push({
                    tipo: selectedInputDistrict.tipo,
                    key: selectedInputDistrict.key,
                    translated_key: selectedInputDistrict.translated_key,
                    buildings: [],
                    other_names: selectedInputDistrict.other_names,
                    primary_building: {
                        grupo:
                            selectedInputDistrict.primary_building?.grupo ?? "",
                        name:
                            selectedInputDistrict.primary_building?.name ?? "",
                        // no se copian como deep porque no se modifican, sólo se leen
                        levels:
                            selectedInputDistrict.primary_building?.levels ??
                            [],
                    },
                });
            }
        } else {
            info = "Select a district";
            infoStatus = "error";
        }
    }
    function removeDistrict(i: number) {
        activeHolding?.districts.splice(i, 1);
        activeDistrict = undefined;
    }
    // No es una copia, referencia al mismo objeto!
    function loadDistrict(d?: HoldingDistrict) {
        activeDistrict = d;
    }

    // Buildings
    function addBuilding(selectedInputBuilding: Building) {
        if (selectedInputBuilding) {
            if (
                activeDistrict?.buildings.find(
                    (db) => db.name === selectedInputBuilding?.name,
                )
            ) {
                info = `${selectedInputBuilding.name} already added`;
                infoStatus = "error";
            } else {
                let building = { ...selectedInputBuilding };
                activeDistrict?.buildings.push(building);
            }
        } else {
            info = "Select a building";
            infoStatus = "error";
        }
    }
    function removeBuilding(i: number) {
        activeDistrict?.buildings.splice(i, 1);
    }

    // Sólo aparecen distritos tipo "regular"
    function getGroupedRegularDistrictsList(): {
        group: string;
        districts: HoldingDistrict[];
    }[] {
        let groupedDistricts: {
            group: string;
            districts: HoldingDistrict[];
        }[] = [];
        // Sólo los distritos permitidos por el holding - el primary no cuenta porque ya lo tiene insertado
        holdingsList
            .find((h) => h.key === activeHolding?.key)
            ?.districts // Sólo distritos que no se hayan seleccionado ya.
            .filter((d) =>
                activeHolding?.districts.find((ahd) => ahd.key === d.key),
            )
            .forEach((d) => {
                let groupedDistrict = groupedDistricts.find(
                    (gd) => gd.group === d.tipo,
                );
                if (!groupedDistrict) {
                    groupedDistrict = { group: d.tipo, districts: [] };
                    groupedDistricts.push(groupedDistrict);
                }
                groupedDistrict.districts.push(d);
            });
        return groupedDistricts;
    }

    /**
     * All buildings of that district except for the primary one
     */
    function getSelectableBuildings(): Building[] {
        return (
            districtsList
                .find((d) => d.key === activeDistrict?.key)
                ?.buildings.filter(
                    // buildings que no sean el primario ni uno de los que ya están añadidos
                    (b) =>
                        b.name != activeDistrict?.primary_building?.name &&
                        !activeDistrict?.buildings.find(
                            (adb) => adb.name === b.name,
                        ),
                ) ?? []
        );
    }

    // Filtra los distritos regulares, los de holding y los que ya están usados
    function getNonRegularDistricts(): {
        group: string;
        districts: HoldingDistrict[];
    }[] {
        let nonRegularDistricts: {
            group: string;
            districts: HoldingDistrict[];
        }[] = [];
        districtsList
            .filter(
                (d) =>
                    d.tipo !== "regular" &&
                    d.tipo !== "holding" &&
                    !activeHolding?.districts.find((ahd) => ahd.key === d.key),
            )
            .forEach((d) => {
                let nrg = nonRegularDistricts.find(
                    (nrg) => nrg.group === d.tipo,
                );
                if (nrg) {
                    nrg.districts.push(d);
                } else {
                    nonRegularDistricts.push({ group: d.tipo, districts: [d] });
                }
            });
        return nonRegularDistricts;
    }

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

            holdingsList = await holdingService.get();
            districtsList = await districtService.get();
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
    <div class="page_header">
        <h1>District-Buildings Planner</h1>
    </div>
    <hr />
    <div class="page_content">
        <div class="db_side">
            <div class="db_holdings">
                <h2>
                    Holdings
                    <button onclick={saveHoldings}>Save</button>
                </h2>
                <div class="selection_list">
                    {#each selected as holding, i}
                        <div class="selection_element">
                            <div>
                                {holding.name}
                                <span class="span_name">
                                    ({holding.translated_key})
                                </span>
                            </div>
                            <div class="sd_actions">
                                <button onclick={() => loadHolding(holding)}>
                                    Load
                                </button>
                                <button onclick={() => removeHolding(i)}>
                                    X
                                </button>
                            </div>
                        </div>
                    {/each}
                </div>
                <div class="db_add">
                    <select
                        name="selectedHolding"
                        id="selectedHolding"
                        bind:value={selectedInputHolding}
                    >
                        {#each holdingsList as h}
                            <option value={h}>
                                {h.translated_key}
                            </option>
                        {/each}
                    </select>
                    <input
                        type="text"
                        bind:value={nameInputHolding}
                        placeholder="Holding name"
                    />
                    <button onclick={addHolding}>Add</button>
                </div>
            </div>
            <div class="db_districts">
                <h2>Districts</h2>
                <div class="selection_list">
                    <div class="selection_element">
                        {#if activeHolding?.primary_district}
                            <div>
                                {activeHolding?.primary_district
                                    ?.translated_key}
                            </div>
                            <div class="sd_actions">
                                <button
                                    onclick={() =>
                                        loadDistrict(
                                            activeHolding?.primary_district ??
                                                undefined,
                                        )}
                                >
                                    Load
                                </button>
                                <button disabled>X</button>
                            </div>
                        {:else}
                            <div>Load a holding</div>
                        {/if}
                    </div>
                    <hr />
                    {#each activeHolding?.districts as district, i}
                        <div class="selection_element">
                            <div>{district.translated_key}</div>
                            <div class="sd_actions">
                                <button onclick={() => loadDistrict(district)}>
                                    Load
                                </button>
                                <button onclick={() => removeDistrict(i)}>
                                    X
                                </button>
                            </div>
                        </div>
                    {/each}
                </div>
                <div class="db_add">
                    <select
                        name="selectedDistrict"
                        id="selectedDistrict"
                        bind:value={selectedInputDistrict}
                    >
                        {#each getGroupedRegularDistrictsList() as dt}
                            <optgroup label={dt.group}>
                                {#each dt.districts as d}
                                    <option value={d}>
                                        {d.translated_key}
                                    </option>
                                {/each}
                            </optgroup>
                        {/each}
                        {#each getNonRegularDistricts() as dt}
                            <optgroup label={dt.group}>
                                {#each dt.districts as d}
                                    <option value={d}>
                                        {d.translated_key}
                                    </option>
                                {/each}
                            </optgroup>
                        {/each}
                    </select>
                    <button onclick={addDistrict}>Add</button>
                </div>
            </div>
            <div class="db_buildings">
                <h2>Buildings</h2>
                <div class="selection_list">
                    <div class="selection_element">
                        {#if activeDistrict?.primary_building}
                            <div>
                                {activeDistrict?.primary_building.levels
                                    .map((l) => l.translated_name)
                                    .join(" → ")}
                            </div>
                        {:else}
                            <div>Load a district</div>
                        {/if}
                    </div>
                    <hr />
                    {#each activeDistrict?.buildings as building, i}
                        <div class="selection_element">
                            <div>
                                {building.levels
                                    .map((l) => l.translated_name)
                                    .join(" → ")}
                            </div>
                        </div>
                    {/each}
                </div>
                <div class="db_add">
                    <select name="selectedBuilding" id="selectedBuilding">
                        <option value="" selected></option>
                        {#each getSelectableBuildings() as b}
                            <option value={b}>
                                {b.levels[0].translated_name}
                            </option>
                        {/each}
                    </select>
                    <!-- Og era de prueba -->
                </div>
            </div>
        </div>
        <div class="db_main">
            <div>
                {#if activeHolding}
                    <h2>
                        {activeHolding.name}<span class="span_name">
                            ({activeHolding.translated_key})
                        </span>
                    </h2>
                    {#if activeDistrict}
                        <h3>{activeDistrict.translated_key}</h3>
                    {:else}
                        <h3>Load a district</h3>
                    {/if}
                {:else}
                    <h2>Load a holding</h2>
                {/if}
            </div>
            <div class="db_total">
                <!-- todo -->
            </div>
            <div class="db_selected">
                {@render table("Selected", selectedBuildings)}
            </div>
            <hr />
            <div class="db_options">
                {@render table("Options", selectableBuildings)}
            </div>
        </div>
    </div>
</div>

{#snippet selectedBuildings()}
    {#if activeDistrict?.primary_building}
        <!-- primary building -->
        {@render row(activeDistrict?.primary_building, -1, true)}
        <!-- rest of buildings -->
        {#each activeDistrict?.buildings as building, i}
            {@render row(building, i, false)}
        {/each}
    {:else}
        <tr>
            <td colspan="10">Selecciona un distrito</td>
        </tr>
    {/if}
{/snippet}

{#snippet selectableBuildings()}
    {#if activeDistrict}
        {#each getSelectableBuildings() as building}
            {@render row(building, -1, false)}
        {/each}
    {:else}
        <tr>
            <td colspan="10">Selecciona un distrito</td>
        </tr>
    {/if}
{/snippet}

{#snippet table(caption: string, body: Snippet)}
    <table>
        <caption>{caption}</caption>
        <thead>
            <tr>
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

<!-- Level | Cost | Construction time |                 Modifiers                                           | Actions -->
<!-- Level | Cost | Construction time | General | Character | Province | County | Duchy capital | Market    | Actions -->
<!-- index sólo para eliminar buildings  -->
{#snippet row(building: Building, index = -1, is_primary = false)}
    {@const level = building.levels[building?.levels.length - 1]}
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
                    {#each level.costs as cost}<div>
                            {buildingUtils.getBuildingCost(cost)}
                        </div>{/each}
                </div>
            {/if}
        </td>
        <td>
            {#if !constructionTimeHidden}
                <div class="td">
                    {buildingUtils.getConstructionTime(level.construction_time)}
                </div>
            {/if}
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
        <td>
            {#if !is_primary}
                {#if index >= 0}
                    <button onclick={() => removeBuilding(index)}>X</button>
                {:else}
                    <button onclick={() => addBuilding(building)}>Add</button>
                {/if}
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
            <h4>Trade good need met: {tradeNeedModifiers.trade_good_text}</h4>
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
        <div class="modifier">
            {buildingUtils.parseModifier(modifier)}
        </div>
    {/each}
{/snippet}

<style>
    .db_selected {
        --table-border: var(--color-green-30);
        --table-head-first: var(--color-green);
        --table-head-second: var(--color-green-light);
        --table-even-child: var(--color-green-light-25);
    }
</style>
