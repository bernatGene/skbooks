<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { scan } from "#lib/scanner.ts";

  type Scan = { id: number; code: string; source: string; scanned_at: string };

  let scans = $state<Scan[]>([]);
  let error = $state("");
  let cameraError = $state("");
  let video: HTMLVideoElement;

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

<!-- svelte-ignore a11y_media_has_caption -->
<video bind:this={video} width="320" muted playsinline style="transform: scaleX(-1)"></video>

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
