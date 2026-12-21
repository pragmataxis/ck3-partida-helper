<script lang="ts">
    import type { Building } from "$lib/components/modules/seeds/Building";
    import { districtService } from "$lib/components/modules/seeds/District";
    import { onMount } from "svelte";

    let error = $state("");
    let loading = $state(false);

    let buildings = $state<Building[]>();
    let distinct_buildings = $derived([
        ...new Set(buildings?.map((b) => b.name)),
    ]);

    function getDistinctBuildings(filter: string): Building[] {
        return buildings?.filter((b) => b.name == filter) ?? [];
    }

    function cleanInfo() {
        error = "";
    }

    onMount(async () => {
        try {
            loading = true;
            buildings = await districtService.getBuildingDistricts();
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
        <h1>Districts where a building can be built</h1>
    </div>
    <hr />
    <div class="page_content">
        {#if loading}
            <div>Loading...</div>
        {:else}
            <table>
                <thead>
                    <tr>
                        <th>Building</th>
                        <th>Districts</th>
                    </tr>
                </thead>
                <tbody>
                    {#each distinct_buildings as distinctBuilding}
                        <tr>
                            <td>{distinctBuilding}</td>
                            <td>
                                {#each getDistinctBuildings(distinctBuilding) as building}
                                    <div>{building.grupo}</div>
                                {/each}
                            </td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        {/if}
    </div>
</div>
