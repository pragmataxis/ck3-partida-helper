<script lang="ts">
    import {
        buildingService,
        type Building,
        type BuildingCost,
    } from "$lib/components/modules/seeds/Building";
    import { onMount } from "svelte";

    let icons = {
        gold: "{{icon|gold}}",
        control: "{{icon|control}}",
    };
    function setGood(data: any) {
        return `{{green|${data}}`;
    }

    let groups = $state<Building[]>([]);
    let buildings = $state<Building[]>([]);
    let error = $state("");
    let loading = $state(false);

    // svelte-ignore non_reactive_update
    let newBuilding = true;
    function setNewBuilding(bool: boolean) {
        newBuilding = bool;
    }

    function getBuildingCost(cost: BuildingCost): string {
        let symbol;
        switch (cost.tipo) {
            case "cost_gold":
                symbol = "{{icon|gold}}";
                break;
            case "cost_prestige":
                symbol = "{{icon|prestige}}";
                break;
            case "cost_piety":
                symbol = "{{icon|piety}}";
                break;
            default:
                symbol = "";
        }
        return `${symbol} ${parseInt(cost.value)}`;
    }

    function getConstructionTime(construction_time: string): string {
        let days = parseFloat(construction_time);
        if (days >= 365) {
            let years = days / 365;
            days = days % 365;
            if (years > 1) {
                return `${years} years` + (days ? `, ${days} days` : "");
            } else {
                return `${years} year` + (days ? `, ${days} days` : "");
            }
        } else if (days >= 30) {
            let months = days / 30;
            days = days % 30;
            return `${months} months` + (days ? `, ${days} days` : "");
        } else {
            return `${days} days`;
        }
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
    <button onclick={() => console.log(buildings.at(0))}>púlsame por favor</button>
    <div class="code">
        {#each groups as group}
            <div>
                == {group.tipo} ==
                {#each getBuildingsByGroup(group.tipo) as building}
                    {#if newBuilding}
                        <div>
                            === {building.translated_name} ===
                        </div>
                        <!-- Level | Cost | Construction time |                 Modifiers                               | Requirements -->
                        <!-- Level | Cost | Construction time | Character | County | Duchy capital | Market | Province  | Requirements -->
                        <pre>{"{"}| class="mildtable plainlist"
! rowspan="2" |Level
! rowspan="2" |Cost
! rowspan="2" |Construction time
! colspan="5" |Modifiers
!Requirements
|-
!Character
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
(other names?)
|{#each building.costs as cost}{getBuildingCost(cost)}<br />{/each}
|{getConstructionTime(building.construction_time)}
|(Character)
|(County)
|(Duchy capital)
|(Market)
|(Province)
|todo</pre>
                        {#if !building.next_building}
                            <pre>|{"}"}</pre>
                        {/if}
                    </div>
                {/each}
            </div>
            <br />
        {/each}
    </div>
{/if}

<style>
    pre {
        margin: 0;
        padding: 0;
    }
    .code {
        font-family: monospace;
    }
</style>
