import { scan } from "../../app/src/lib/scanner.ts";

const video = document.querySelector("video")!;
const flash = document.querySelector("#flash")!;
const status = document.querySelector("#status")!;
const codes = document.querySelector("#codes")!;

video.onresize = () => (status.textContent = `Camera: ${video.videoWidth}x${video.videoHeight}`);

scan(video, "environment", (code) => {
  const item = document.createElement("li");
  item.textContent = code;
  codes.prepend(item);
  flash.animate({ opacity: [0.8, 0] }, 500);
}).catch((e) => (status.textContent = String(e)));
