<script lang="ts">
    import { goto } from "$app/navigation";
    import { listen } from "@tauri-apps/api/event";
    import { onMount } from "svelte";

    let { children } = $props();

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
        <!--
        <nav>
            <a href="/">home</a>
            <a href="/admin/terrains">terrains</a>
        </nav>
        -->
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
