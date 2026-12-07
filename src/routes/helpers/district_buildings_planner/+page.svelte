<script lang="ts">
    import { onMount } from "svelte";
    import "./style.css";
    import "$lib/styles/table.css";

    import {
        holdingService,
        type Holding,
    } from "$lib/components/modules/seeds/Holding";
    import {
        districtService,
        type District,
    } from "$lib/components/modules/seeds/HoldingDistricts";
    import {
        buildingService,
        type Building,
    } from "$lib/components/modules/seeds/Building";

    let info = $state("");
    let loading = $state(false);

    // Full lists
    let holdingsList = $state<Holding[]>([]);
    let districtsList = $state<District[]>([]);
    let buildingsList = $state<Building[]>([]);

    // Selected
    let selected = $state<Holding[]>([]); // selected holdings
    let activeHolding = $state<Holding>();
    let activeDistrict = $state<District>();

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
            } else {
                let input = { ...selectedInputHolding };
                input.districts = [];
                input.name = nameInputHolding;
                nameInputHolding = "";
                selected.push(input);
            }
        } else {
            info = "Select a holding and enter a name";
        }
    }
    function removeHolding(i: number) {
        selected.splice(i, 1);
    }
    function loadHolding(h: Holding) {
        console.log(holdingsList);
        console.log(h);
        activeHolding = h;
    }

    // Districts
    let selectedInputDistrict = $state<District>();

    function addDistrict() {
        if (selectedInputDistrict) {
            if (
                activeHolding?.districts.find(
                    (hd) => hd.key === selectedInputDistrict?.key,
                )
            ) {
                info = `${selectedInputDistrict.translated_key} already added`;
            } else {
                let district = { ...selectedInputDistrict };
                district.buildings = [];
                activeHolding?.districts.push(district);
            }
        }
    }
    function removeDistrict(i: number) {
        activeHolding?.districts.splice(i, 1);
    }

    function loadDistrict(d?: District) {
        activeDistrict = d;
    }

    // Sólo aparecen distritos tipo "regular"
    function getGroupedDistrictsList(): {
        group: string;
        districts: District[];
    }[] {
        let groupedDistricts: { group: string; districts: District[] }[] = [];
        // Sólo los distritos permitidos por el holding - el primary no cuenta porque ya lo tiene insertado
        holdingsList
            .find((h) => h.key === activeHolding?.key)
            ?.districts.forEach((d) => {
                if (!groupedDistricts.find((gd) => gd.group === d.tipo)) {
                    groupedDistricts.push({ group: d.tipo, districts: [] });
                }
                groupedDistricts
                    .find((gd) => gd.group === d.tipo)
                    ?.districts.push(d);
            });
        return groupedDistricts;
    }

    function getNonRegularDistricts(): {
        group: string;
        districts: District[];
    }[] {
        let nonRegularDistricts: { group: string; districts: District[] }[] =
            [];
        districtsList
            .filter((d) => d.tipo !== "regular")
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

    function cleanInfo() {
        info = "";
    }
    onMount(async () => {
        try {
            loading = true;
            holdingsList = await holdingService.get();
            districtsList = await districtService.get();
            await districtService.fillOtherNames(districtsList);

            buildingsList = await buildingService.get();

            holdingsList.forEach((h) => {
                h.primary_district =
                    districtsList.find(
                        (d) => d.key === h.primary_district?.key,
                    ) ?? h.primary_district;

                h.districts = h.districts.map(
                    (hd) => districtsList.find((d) => d.key === hd.key) ?? hd,
                );
            });
        } catch (e) {
            info = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<div class="db_header">
    <h1>District-Buildings Planner</h1>
    {#if loading}
        <button class="info" onclick={cleanInfo}>Loading...</button>
    {:else if info}
        <button class="info" onclick={cleanInfo}>{info}</button>
    {/if}
</div>
<div class="db_container">
    <div class="db_holdings_districts">
        <div class="db_holdings">
            <h2>Holdings</h2>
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
                                Cargar
                            </button>
                            <button onclick={() => removeHolding(i)}>X</button>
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
                            {activeHolding?.primary_district?.translated_key}
                        </div>
                        <div class="sd_actions">
                            <button
                                onclick={() =>
                                    loadDistrict(
                                        activeHolding?.primary_district ??
                                            undefined,
                                    )}
                            >
                                Cargar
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
                        <div>{district.translated_key ?? district.key}</div>
                        <div class="sd_actions">
                            <button onclick={() => loadDistrict(district)}>
                                Cargar
                            </button>
                            <button onclick={() => removeDistrict(i)}>X</button>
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
                    {#each getGroupedDistrictsList() as dt}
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
    </div>
    <div class="db_buildings">
        {#if activeHolding}
            <h2>
                {activeHolding.name}<span class="span_name">
                    ({activeHolding.translated_key})
                </span>
            </h2>
            <div class="holding_districts">
                <div>
                    {activeHolding.primary_district
                        ?.translated_key}{#if activeHolding.primary_district?.other_names}<span
                            class="span_name"
                        >
                            ({activeHolding.primary_district?.other_names})
                        </span>{/if}
                </div>
                {#if activeHolding.districts.length > 0}
                    <hr />
                    {#each activeHolding.districts as district}
                        <div>
                            {district.translated_key}{#if district.other_names}<span
                                    class="span_name"
                                >
                                    ({district.other_names})
                                </span>{/if}
                        </div>
                    {/each}
                {/if}
            </div>
        {/if}

        <!--
        {#if activeDistrict}
            <h2>
                Buildings of {activeDistrict.translated_key}{#if activeDistrict.other_names}<span
                        class="other_names"
                    >
                        ({activeDistrict.other_names})
                    </span>{/if}
            </h2>
            <div class="active_district">
                <div class="primary_builing">
                    {activeDistrict.primary_building}
                </div>
                {#if activeDistrict.buildings.length > 0}
                    <hr />
                    <div class="district_buildings">
                        {#each activeDistrict.buildings as building}
                            <div class="building">{building}</div>
                        {/each}
                    </div>
                {/if}
            </div>
        {:else}
            <h2>Load a district</h2>
        {/if}
        -->
    </div>
</div>
