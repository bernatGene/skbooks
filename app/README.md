# skbooks

Desktop app to catalogue a home library. Tauri 2, Rust, Svelte 5.

## Setup

- Node 24 or newer, and pnpm.
- Rust through [rustup](https://rustup.rs), which installs the version in `src-tauri/rust-toolchain.toml`.
- The [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

## Commands

```sh
pnpm install
pnpm tauri dev     # run the app
pnpm tauri build   # build the installer for this system
pnpm bindings      # regenerate src/lib/bindings.ts after changing a Rust command
pnpm format
pnpm check         # everything CI checks; run before each commit
```

Development builds use the app id `cat.bernatgene.skbooks.dev`, so they never touch the real
library.

## Pinned versions

- `specta` and `tauri-specta` are pinned exactly, and upgraded on purpose.
- TypeScript stays on 6.0 until `typescript-eslint` supports 7.
