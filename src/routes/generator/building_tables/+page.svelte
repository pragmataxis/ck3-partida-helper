<script lang="ts">
    import { building } from "$app/env";
    import {
        buildingService,
        type Building,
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

    // svelte-ignore non_reactive_update
    let newBuilding = true;
    function setNewBuilding(bool: boolean) {
        newBuilding = bool;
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
            groups = await buildingService.getGroup();
            buildings = await buildingService.get();
        } catch (e) {
            error = String(e);
        }
    });
</script>

<h1>Building tables</h1>
{#if error}
    <p style="color: red">{error}</p>
{/if}

<div class="code">
    {#each groups as group}
        <div>
            == {group.tipo} ==
            {#each getBuildingsByGroup(group.tipo) as building}
                {#if newBuilding}
                    <div>
                        === {building.translated_name} ===
                    </div>
                {/if}
                <!-- Si no tiene next building: es el último de una lista, o es único -->
                {setNewBuilding(!building.next_building)}

                <div>
                    <pre> <!-- If not preformatted then shows up all in a single line and it doesnt work -->
{"{"}| class="mildtable plainlist"
!Level
!Cost
!Construction time
!Modifiers
!Requirements
|-
|{building.translated_name ?? building.name}
(other names?)
|{icons.gold} amount
|{getConstructionTime(building.construction_time)}
|god help us with this
|todo
|{"}"}
                    </pre>
                </div>
            {/each}
        </div>
        <br />
    {/each}
</div>

<style>
    .code {
        font-family: monospace;
    }
</style>
