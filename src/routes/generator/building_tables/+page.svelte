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
                <div>
                    === {building.name} ===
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
|in months / years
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
