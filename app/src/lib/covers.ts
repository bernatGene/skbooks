import { convertFileSrc } from "@tauri-apps/api/core";
import { appDataDir, join } from "@tauri-apps/api/path";

export const coverUrl = async (name: string) =>
  convertFileSrc(await join(await appDataDir(), "covers", name));
