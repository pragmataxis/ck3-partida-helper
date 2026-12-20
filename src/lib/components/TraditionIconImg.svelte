<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";

  let {
    layer_0,
    layer_1,
    layer_4,
    alt = "Icon",
  }: {
    layer_0: string;
    layer_1: string;
    layer_4: string;
    alt?: string;
  } = $props();

  const src = (path: string) => convertFileSrc(path, "dds");
</script>

<div class="tradition_icon">
  <img src={src(layer_0)} alt="" />
  <img src={src(layer_1)} alt="" />
  <img src={src(layer_4)} {alt} />
</div>

<style>
  .tradition_icon {
    display: inline-grid;

    > img {
      grid-area: 1/1;
      width: 100%;
      max-width: fit-content;
      object-fit: contain;
    }
  }
</style>
