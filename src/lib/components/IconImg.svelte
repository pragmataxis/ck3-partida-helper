<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";

  let {
    path,
    alt = "",
    ...rest
  }: { path: string; alt?: string; class?: string } = $props();

  const src = $derived(convertFileSrc(path, "dds"));
</script>

<img {src} {alt} {...rest} />

<style>
  .inline_icon {
    height: 2em;
  }
  .half{
    width: 50%;
  }
</style>
