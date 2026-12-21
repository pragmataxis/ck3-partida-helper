<script lang="ts">
    import "$lib/styles/general.css";
    import "$lib/styles/table.css";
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
    </header>
    <main>
        {@render children()}
    </main>
    <footer></footer>
</div>

