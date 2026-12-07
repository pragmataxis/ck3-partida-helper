<script lang="ts">
    import { onMount } from "svelte";
    import "./style.css";
    import "$lib/styles/table.css";

    import {
        districtService,
        type District,
        type DistrictTipo,
    } from "$lib/components/modules/seeds/District";

    let info = $state("");
    let loading = $state(false);

    let districtsTipos = $state<DistrictTipo[]>([]);

    let selectedDistrict = $state<District>();
    let addedDistricts = $state<District[]>([]);
    let activeDistrict = $state<District>();

    function addDistrict() {
        if (selectedDistrict) {
            if (
                addedDistricts.find((sd) => sd.name === selectedDistrict?.name)
            ) {
                info = `${selectedDistrict.translated_name} already added`;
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
            districtsTipos = await districtService.get();
            await districtService.fillOtherNames(districtsTipos);
            await districtService.fillBuildings(districtsTipos);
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
        </div>
        <div class="db_districts">
            <h2>Districts</h2>
            <div class="added_districts">
                {#each addedDistricts as district, i}
                    <div class="added_district">
                        <div>{district.translated_name ?? district.name}</div>
                        <div class="sd_actions">
                            <button onclick={() => loadDistrict(district)}>
                                Cargar
                            </button>
                            <button onclick={() => removeDistrict(i)}>X</button>
                        </div>
                    </div>
                {/each}
            </div>
            <div class="add_district">
                <select
                    name="selectedDistrict"
                    id="selectedDistrict"
                    bind:value={selectedDistrict}
                >
                    {#each districtsTipos as dt}
                        <optgroup label={dt.tipo}>
                            {#each dt.districts as d}
                                <option value={d}>
                                    {d.translated_name ?? d.name}
                                </option>
                            {/each}
                        </optgroup>
                    {/each}
                </select>
                <button onclick={addDistrict}>Add district</button>
            </div>
        </div>
    </div>
    <div class="db_buildings">
        {#if activeDistrict}
            <h2>
                Buildings of {activeDistrict.translated_name}{#if activeDistrict.other_names}<span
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
