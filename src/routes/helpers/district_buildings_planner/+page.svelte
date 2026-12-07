<script lang="ts">
    import { onMount } from "svelte";
    import "./style.css";
    import "$lib/styles/table.css";

    import {
        districtService,
        type District,
    } from "$lib/components/modules/seeds/DistrictAlternate";
    import {
        holdingService,
        type Holding,
    } from "$lib/components/modules/seeds/Holding";

    let info = $state("");
    let loading = $state(false);

    // Holdings
    let holdingsList = $state<Holding[]>([]);
    let selectedHolding = $state<Holding>();
    let holdings = $state<Holding[]>([]); // selected holdings
    let activeHolding = $state<Holding>();
    function addHolding() {
        if (selectedHolding) {
            if (holdings.find((h) => h.key === selectedHolding?.key)) {
                info = `${selectedHolding.translated_key} already added`;
            } else {
                holdings.push(selectedHolding);
            }
        }
    }
    function removeHolding(i: number) {
        holdings.splice(i, 1);
    }
    function loadHolding(h: Holding) {
        console.log(h);
        activeHolding = h;
    }

    // Districts
    let districtsList = $state<District[]>([]);

    let selectedDistrict = $state<District>();
    let addedDistricts = $state<District[]>([]);
    let activeDistrict = $state<District>();

    function addDistrict() {
        if (selectedDistrict) {
            if (addedDistricts.find((sd) => sd.key === selectedDistrict?.key)) {
                info = `${selectedDistrict.translated_key} already added`;
            } else {
                addedDistricts.push(selectedDistrict);
            }
        }
    }
    function removeDistrict(i: number) {
        addedDistricts.splice(i, 1);
    }

    function loadDistrict(d: District) {
        activeDistrict = d;
    }

    function cleanInfo() {
        info = "";
    }

    onMount(async () => {
        try {
            loading = true;
            holdingsList = await holdingService.get();
            districtsList = await districtService.get();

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
                {#each holdings as holding, i}
                    <div class="selected_list">
                        <div>{holding.translated_key}</div>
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
                    bind:value={selectedHolding}
                >
                    {#each holdingsList as h}
                        <option value={h}>
                            {h.translated_key}
                        </option>
                    {/each}
                </select>
                <button onclick={addHolding}>Add</button>
            </div>
        </div>
        <div class="db_districts">
            <h2>Districts</h2>
            <div class="selection_list">
                {#each addedDistricts as district, i}
                    <div class="selected_list">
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
                    bind:value={selectedDistrict}
                >
                    <!--
                    {#each districtsTipos as dt}
                        <optgroup label={dt.tipo}>
                            {#each dt.districts as d}
                                <option value={d}>
                                    {d.translated_name ?? d.name}
                                </option>
                            {/each}
                        </optgroup>
                    {/each}
                    -->
                </select>
                <button onclick={addDistrict}>Add</button>
            </div>
        </div>
    </div>
    <div class="db_buildings">
        {#if activeHolding}
            <h2>{activeHolding.translated_key}</h2>
            <div class="holding_districts">
                <div>{activeHolding.primary_district?.translated_key}</div>
                {#if activeHolding.districts.length > 0}
                    <hr />
                    {#each activeHolding.districts as district}
                        <div>{district.translated_key}</div>
                    {/each}
                {/if}
            </div>
        {/if}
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
    </div>
</div>
