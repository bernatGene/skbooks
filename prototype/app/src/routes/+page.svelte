<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type Scan = { id: number; code: string; source: string; scanned_at: string };

  let scans = $state<Scan[]>([]);
  let error = $state("");

  async function run(command?: string, args?: Record<string, unknown>) {
    try {
      if (command) await invoke(command, args);
      scans = await invoke("list_scans");
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  run();
</script>

<!-- Temporary, until the camera adds scans -->
<button onclick={() => run("add_scan", { code: "9780306406157", source: "webcam" })}>
  Add test scan
</button>

<p>{error}</p>

<ul>
  {#each scans as scan (scan.id)}
    <li>
      {scan.id} | {scan.code} | {scan.source} | {scan.scanned_at}
      <button onclick={() => run("delete_scan", { id: scan.id })}>Delete</button>
    </li>
  {/each}
</ul>
