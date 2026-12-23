<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { scan } from "#lib/scanner.ts";

  type Scan = { id: number; code: string; source: string; scanned_at: string };

  let scans = $state<Scan[]>([]);
  let error = $state("");
  let cameraError = $state("");
  let video: HTMLVideoElement;
  let videoWidth = $state(0);
  let videoHeight = $state(0);

  async function run(command?: string, args?: Record<string, unknown>) {
    try {
      if (command) await invoke(command, args);
      scans = await invoke("list_scans");
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => {
    run();
    scan(video, "user", (code) => run("add_scan", { code, source: "webcam" })).catch(
      (e) => (cameraError = String(e)),
    );
  });
</script>

<div class="preview">
  <!-- svelte-ignore a11y_media_has_caption -->
  <video bind:this={video} bind:videoWidth bind:videoHeight muted playsinline></video>
  <div class="guide"></div>
</div>

<p>Camera: {videoWidth}x{videoHeight}</p>
<p>{cameraError}</p>
<p>{error}</p>

<ul>
  {#each scans as scan (scan.id)}
    <li>
      {scan.id} | {scan.code} | {scan.source} | {scan.scanned_at}
      <button onclick={() => run("delete_scan", { id: scan.id })}>Delete</button>
    </li>
  {/each}
</ul>

<style>
  .preview {
    position: relative;
    width: 640px;
  }
  video {
    display: block;
    width: 100%;
    transform: scaleX(-1);
  }
  .guide {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    box-sizing: border-box;
    width: 25%;
    aspect-ratio: 1.4;
    border: 2px solid lime;
  }
</style>
