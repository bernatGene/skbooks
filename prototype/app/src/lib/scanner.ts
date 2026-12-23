import { readBarcodes, type ReadInputBarcodeFormat } from "zxing-wasm/reader";

export const phoneUrl = "https://bernatgene.github.io/skbooks/#";

export function isIsbn(code: string) {
  const sum = [...code].reduce((acc, d, i) => acc + Number(d) * (i % 2 ? 3 : 1), 0);
  return /^97[89]\d{10}$/.test(code) && sum % 10 === 0;
}

export async function scan(
  video: HTMLVideoElement,
  facingMode: "user" | "environment",
  formats: ReadInputBarcodeFormat[],
  onRead: (text: string) => void,
) {
  video.srcObject = await navigator.mediaDevices.getUserMedia({
    video: { facingMode, width: { ideal: 1280 }, height: { ideal: 720 } },
  });
  await video.play();

  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  let lastRead = "";

  while (true) {
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    ctx.drawImage(video, 0, 0);
    const results = await readBarcodes(ctx.getImageData(0, 0, canvas.width, canvas.height), {
      formats,
    });
    const text = results.map((r) => r.text).find((t) => isIsbn(t) || t.startsWith(phoneUrl));
    // Misreads can pass the check digit, so require two matching reads in a row
    if (text && text === lastRead) onRead(text);
    lastRead = text ?? lastRead;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
}
