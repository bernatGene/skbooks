import { getRelaySockets, joinRoom, type Room } from "trystero";
import { phoneUrl, scan } from "../../app/src/lib/scanner.ts";

const video = document.querySelector("video")!;
const flash = document.querySelector("#flash")!;
const status = document.querySelector("#status")!;
const logBox = document.querySelector("#log")!;

let room: Room | undefined;
let link = "";
let send: ((code: string) => Promise<boolean>) | undefined;
let prev = "";

const log = (text: string) =>
  (logBox.textContent += `${(performance.now() / 1000).toFixed(1)}s ${text}\n`);

class LoggedConnection extends RTCPeerConnection {
  constructor(config?: RTCConfiguration) {
    super(config);
    this.addEventListener("connectionstatechange", () => log(`webrtc ${this.connectionState}`));
  }
}

function unpair(message: string) {
  room?.leave();
  room = undefined;
  link = "";
  send = undefined;
  status.textContent = message;
}

function pair(newLink: string) {
  unpair("Connecting");
  const [roomId, key] = newLink.split(".");
  if (!roomId || !key) return unpair("Scan the QR code shown in the desktop app");
  link = newLink;
  log("joining");

  const current = joinRoom(
    {
      appId: "cat.bernatgene.skbooks.prototype",
      password: key,
      // Loading Trystero's saved identity can hang and stall the handshake; we don't need one
      identity: "none",
      rtcPolyfill: LoggedConnection,
    },
    roomId,
  );
  room = current;
  for (const socket of Object.values(getRelaySockets()))
    socket.addEventListener("open", () => log("relay open"), { once: true });
  const fail = (reason: string) => {
    if (room !== current) return;
    log(reason);
    unpair(`${reason}. Scan the QR code shown in the desktop app`);
  };
  const timer = setTimeout(() => fail("No connection after 60 s"), 60000);

  const action = current.makeAction<string, boolean>("scan", { kind: "request" });
  current.onPeerJoin(({ peerId }) => {
    clearTimeout(timer);
    log("paired");
    status.textContent = "Connected";
    send = (code) => action.request(code, { target: peerId, timeoutMs: 15000 });
  });
  current.onPeerLeave(() => fail("Disconnected"));
  current.onError((e) => {
    if (room !== current || send) return;
    // Trystero retries failed peers by itself, but not failed relays
    if (e.code === "relay-failed") return fail(`${e.code}: ${e.message}`);
    log(`${e.code}: ${e.message}`);
    status.textContent = "Connecting, retrying";
  });
}

async function onRead(text: string) {
  if (text.startsWith(phoneUrl)) {
    const newLink = text.slice(phoneUrl.length);
    if (newLink !== link) pair(newLink);
    return;
  }
  if (!send || text === prev) return;
  prev = text;
  const current = room;
  try {
    await send(text);
    if (room === current) status.textContent = "Connected";
    flash.animate({ opacity: [0.8, 0] }, 500);
  } catch (e) {
    if (prev === text) prev = "";
    if (room === current) status.textContent = String(e);
  }
}

const firstLink = location.hash.slice(1);
// A link works once, so a reload must not reuse it
history.replaceState(null, "", location.pathname);

// Join after the camera starts: Safari hides its LAN address from WebRTC until then
video.onplaying = () => {
  video.onplaying = null;
  log("camera on");
  pair(firstLink);
};

log("page loaded");
scan(video, "environment", ["EAN13", "QRCode"], onRead).catch((e) => (status.textContent = String(e)));
