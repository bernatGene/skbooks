import { readBarcodes } from "zxing-wasm/reader";

export function isIsbn(code: string) {
  const sum = [...code].reduce((acc, d, i) => acc + Number(d) * (i % 2 ? 3 : 1), 0);
  return /^97[89]\d{10}$/.test(code) && sum % 10 === 0;
}

export async function scan(
  video: HTMLVideoElement,
  facingMode: "user" | "environment",
  onCode: (code: string) => void,
) {
  video.srcObject = await navigator.mediaDevices.getUserMedia({
    video: { facingMode, width: { ideal: 1280 }, height: { ideal: 720 } },
  });
  await video.play();

  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  let prev = "";

  while (true) {
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    ctx.drawImage(video, 0, 0);
    const results = await readBarcodes(ctx.getImageData(0, 0, canvas.width, canvas.height), {
      formats: ["EAN13"],
    });
    const code = results.map((r) => r.text).find(isIsbn);
    if (code && code !== prev) {
      prev = code;
      onCode(code);
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
}
