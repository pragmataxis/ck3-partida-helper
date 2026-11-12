<script lang="ts">
    import { onMount } from "svelte";
    import Database from "@tauri-apps/plugin-sql";
    // when using `"withGlobalTauri": true`, you may use
    // const Database = window.__TAURI__.sql;

    let db: Database | null = null;
    let testData = $state<any[]>([]);
    let error = $state("");

    async function refresh() {
        if (!db) return;
        testData = await db.select<any[]>(
            "SELECT id, name FROM test ORDER BY id",
        );
    }

    function clearTable(){
        db?.execute("DELETE FROM test")
        refresh()
    }

    onMount(async () => {
        try {
            db = await Database.load("sqlite:partidahelper.db");
            db.execute("INSERT INTO test (name) VALUES ($1)", ["User"+Math.random()])
            await refresh();
        } catch (e) {
            error = String(e);
        }
    });
</script>

<main class="container">
    <h1>Welcome to Tauri + Svelte</h1>

    <ul>
        {#each testData as specificData (specificData.id)}
            <li>{specificData.id}: {specificData.name}</li>
        {/each}
    </ul>

    {#if error}
        <p style="color: red">{error}</p>
    {/if}

    <button onclick={clearTable}>Delete all</button>
</main>
