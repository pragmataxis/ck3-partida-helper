<script lang="ts">
    import "$lib/styles/general.css";
    import { goto } from "$app/navigation";
    import { listen } from "@tauri-apps/api/event";
    import { onMount } from "svelte";

    let { children } = $props();

    // Menú
    onMount(() => {
        const unlisten = listen<string>("navigate", (event) =>
            goto(event.payload),
        );
        return () => {
            unlisten.then((fn) => fn());
        };
    });
</script>

<div class="container">
    <header>
        CK3 Helper
        <!--<nav/>-->
    </header>
    <main>
        {@render children()}
    </main>
    <footer>Footer</footer>
</div>

<style>
    * {
        margin: 0;
        padding: 0;
        font-family: Arial, Helvetica, sans-serif;
    }
    header {
        border-bottom: 1px solid black;
    }
    footer {
        font-size: small;
    }
</style>
