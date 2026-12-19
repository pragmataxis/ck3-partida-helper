<script lang="ts">
    import {
        cultureService,
        type Culture,
        type HeritageCultures,
        type CultureTradition,
    } from "$lib/components/modules/seeds/Culture";
    import { onMount } from "svelte";

    let loading = $state(false);
    let error = $state("");

    let cultureList = $state<HeritageCultures[]>([]);

    function getTextColor(hexColor: string): string {
        // https://stackoverflow.com/questions/12043187/how-to-check-if-hex-color-is-too-black
        var color = hexColor.substring(1); // strip #
        var rgb = parseInt(color, 16); // convert rrggbb to decimal
        var r = (rgb >> 16) & 0xff; // extract red
        var g = (rgb >> 8) & 0xff; // extract green
        var b = (rgb >> 0) & 0xff; // extract blue
        var luma = 0.2126 * r + 0.7152 * g + 0.0722 * b; // per ITU-R BT.709

        return luma < 60 ? "white" : "black";
    }

    function formatTraditions(traditions: CultureTradition[]): string[] {
        return traditions.map((t) => {
            let tradition = t.tradition_name;
            if (t.required_dlc) {
                tradition += ` (${t.required_dlc})`;
                if (t.fallback_key) {
                    tradition += ` o ${t.fallback_name}`;
                }
            }
            return tradition;
        });
    }

    function cleanInfo() {
        error = "";
    }

    onMount(async () => {
        try {
            loading = true;
            cultureList = await cultureService.get();
            await cultureService.fillCultureParents(cultureList);
            await cultureService.fillCultureTraditions(cultureList);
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
        <h1>District tables</h1>
    </div>
    <hr />
    <div class="page_content">
        {#if loading}
            <div>Loading...</div>
        {:else}
            <table>
                <caption>
                    Cultures <span>(total: {cultureList.length})</span>
                </caption>
                <thead>
                    <tr>
                        <th>Heritage</th>
                        <th>Language</th>
                        <th>Culture</th>
                        <th>Creation</th>
                        <th>Ethos</th>
                        <th>Martial Custom</th>
                        <th>Head determination</th>
                        <th>Traditions</th>
                    </tr>
                </thead>
                <tbody>
                    {#each cultureList as heritage}
                        {#each heritage.cultures as culture, i}
                            <tr>
                                {#if i === 0}
                                    <td rowspan={heritage.cultures.length}>
                                        {heritage.heritage}
                                    </td>
                                {/if}
                                <td>{culture.language}</td>
                                <td
                                    class="culture_name"
                                    style="background: {culture.color_hex}; color: {getTextColor(
                                        culture.color_hex,
                                    )}"
                                >
                                    {culture.name}
                                </td>
                                <td>
                                    <div class="creation_date">
                                        {culture.creation_date}
                                    </div>
                                    <div class="parents">
                                        {culture.parents.join(" and ")}
                                    </div>
                                </td>
                                <td>{culture.ethos}</td>
                                <td>{culture.martial_custom}</td>
                                <td>{culture.head_determination}</td>
                                <td>
                                    {#each formatTraditions(culture.traditions) as tradition}
                                        <div>{tradition}</div>
                                    {/each}
                                </td>
                            </tr>
                        {/each}
                    {/each}
                </tbody>
            </table>
        {/if}
    </div>
</div>
