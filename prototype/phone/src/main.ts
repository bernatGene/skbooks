import { joinRoom } from "trystero";
import { scan } from "../../app/src/lib/scanner.ts";

const video = document.querySelector("video")!;
const flash = document.querySelector("#flash")!;
const status = document.querySelector("#status")!;
const [roomId, key] = location.hash.slice(1).split(".");

const connected = new Promise<(code: string) => Promise<boolean>>((resolve) => {
  // Join after the camera starts: Safari hides its LAN address from WebRTC until then
  video.onplaying = () => {
    video.onplaying = null;
    status.textContent = "Waiting for desktop";
    const room = joinRoom(
      // Loading Trystero's saved identity can hang and stall the handshake; we don't need one
      { appId: "cat.bernatgene.skbooks.prototype", password: key, identity: "none" },
      roomId,
    );
    const action = room.makeAction<string, boolean>("scan", { kind: "request" });
    room.onPeerJoin(({ peerId }) => {
      status.textContent = "Connected";
      resolve((code) => action.request(code, { target: peerId, timeoutMs: 5000 }));
    });
    room.onPeerLeave(() => (status.textContent = "Disconnected"));
    room.onError((e) => (status.textContent = `${e.code}: ${e.message}`));
  };
});

const showError = (e: unknown) => (status.textContent = String(e));

async function submit(code: string) {
  const send = await connected;
  await send(code);
  flash.animate({ opacity: [0.8, 0] }, 500);
}

if (key) scan(video, "environment", (code) => submit(code).catch(showError)).catch(showError);
else status.textContent = "Scan the QR code shown in the desktop app";
