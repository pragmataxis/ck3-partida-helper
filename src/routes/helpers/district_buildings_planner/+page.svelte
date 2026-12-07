<script lang="ts">
    import { onMount } from "svelte";
    import "./style.css";

    let error = $state("");
    let loading = $state(false);

    onMount(async () => {
        try {
            loading = true;
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    });
</script>

<div class="db_header">
    <h1>District-Buildings Planner</h1>
    {#if loading}
        <div class="info">Loading...</div>
    {:else if error}
        <div class="error">{error}</div>
    {/if}
</div>
<div class="db_container">
    <div class="db_districts">
        <h2>Districts</h2>
    </div>
    <div class="db_buildings">
        <h2>Buildings</h2>
    </div>
</div>
