<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { joinRoom, type Room } from "trystero";
  import { renderSVG } from "uqr";
  import { phoneUrl, scan } from "#lib/scanner.ts";

  type Scan = { id: number; code: string; source: string; scanned_at: string };

  let scans = $state<Scan[]>([]);
  let error = $state("");
  let cameraError = $state("");
  let video: HTMLVideoElement;
  let flash: HTMLDivElement;
  let phoneStatus = $state("waiting");
  let phoneError = $state("");

  let qr = $state("");
  let room: Room | undefined;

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

  // Each room is used for one pairing, so a broken one is never reused
  function pair(message = "") {
    room?.leave();
    const roomId = crypto.randomUUID();
    const key = crypto.randomUUID();
    qr = renderSVG(`${phoneUrl}${roomId}.${key}`);
    phoneStatus = "waiting";
    phoneError = message;

    const current = joinRoom(
      // Loading Trystero's saved identity can hang and stall the handshake; we don't need one
      { appId: "cat.bernatgene.skbooks.prototype", password: key, identity: "none" },
      roomId,
    );
    room = current;
    const restart = (reason: string) => room === current && pair(reason);

    current.onPeerJoin(() => {
      qr = "";
      phoneStatus = "connected";
      phoneError = "";
    });
    current.onPeerLeave(() => restart("phone disconnected"));
    current.onError((e) => {
      if (room !== current || phoneStatus === "connected") return;
      phoneError = `${e.code}: ${e.message}`;
      // Relays fail when offline, so don't retry in a tight loop
      setTimeout(() => restart(phoneError), e.code === "relay-failed" ? 5000 : 0);
    });
    current.makeAction<string, boolean>("scan", { kind: "request" }).onRequest(async (code) => {
      await invoke("add_scan", { code, source: "phone" });
      run();
      return true;
    });
  }

  onMount(() => {
    run();
    let prev = "";
    scan(video, "user", ["EAN13"], async (code) => {
      if (code === prev) return;
      prev = code;
      await run("add_scan", { code, source: "webcam" });
      if (!error) flash.animate({ opacity: [0.8, 0] }, 500);
    }).catch((e) => (cameraError = String(e)));
    pair();
  });
</script>

<div class="preview">
  <!-- svelte-ignore a11y_media_has_caption -->
  <video bind:this={video} bind:videoWidth bind:videoHeight muted playsinline
  ></video>
  <div class="guide"></div>
  <div class="flash" bind:this={flash}></div>
</div>

<p>Camera: {videoWidth}x{videoHeight}</p>
<p>{cameraError}</p>

{#if qr}
  <div class="qr">{@html qr}</div>
{:else}
  <button onclick={() => pair()}>New QR</button>
{/if}
<p>Phone: {phoneStatus} {phoneError}</p>
<p>{error}</p>

<ul>
  {#each scans as scan (scan.id)}
    <li>
      {scan.id} | {scan.code} | {scan.source} | {scan.scanned_at}
      <button onclick={() => run("delete_scan", { id: scan.id })}>Delete</button
      >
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
  .qr {
    width: 240px;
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
  .flash {
    position: absolute;
    inset: 0;
    background: lime;
    opacity: 0;
  }
</style>
