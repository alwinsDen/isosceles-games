# AGENTS.md

Bevy game monorepo (`isosceles-games`). Rust workspace, edition 2024, resolver "3".

## Commands
- Build/check workspace: `cargo build` / `cargo check`
- Run the game: `cargo run -p v-26-2026`
- Run the Tauri desktop app: `TAURI_APP_PATH=isosceles-desktop-system cargo tauri dev` — from repo **root**, not the crate dir (`tauri.conf.json` paths are root-relative; `beforeDevCommand` runs `trunk serve` for `isosceles-desktop-ui` on port 1420). Requires the Tauri CLI: `cargo install tauri-cli --version ^2 --locked` (repo is Tauri **v2**; an unpinned install pulls a 3.0 alpha built for Tauri v3). There is no Homebrew formula for tauri-cli.
- Install CLI system-wide (debug build): `cargo install --path isosceles-cli --debug`
- Tests (unit only, no integration suites): `cargo test -p isosceles-core` / `cargo test -p isosceles-cli`
- No CI, no linters. Formatting: plain `rustfmt.toml`, except the Leptos UI crate which is formatted with `leptosfmt` (install: `cargo install leptosfmt`; wired into rust-analyzer via `rust-analyzer.toml`).
- Conventional commit messages (e.g. `feat:`, `fix:`, `chore:`).

## Bevy quirks
- Bevy `0.20.1` from crates.io. The workspace dep is `default-features = false`, so crates must opt into features explicitly (the game uses `bevy = { workspace = true, features = ["3d"] }`); a bare `bevy = { workspace = true }` dep compiles with almost nothing enabled.
- Build profiles live in the root `Cargo.toml` only; per-package `[profile.*]` tables are ignored by Cargo (warns only).
- Game assets live in the **root** `assets/` dir, not the crate: `v-26-2026/src/main.rs` points `AssetPlugin` at `CARGO_MANIFEST_DIR/../assets`, so `environment/LowPolyTrunk_v1.glb` resolves to `assets/environment/…`. Put new models/textures there.
- Models are Blender-authored glTF exports (`.glb`) placed in `assets/<category>/` (e.g. `environment/`). `opencode.json` registers a local Blender MCP server (`uvx mcp-for-blender`) for authoring these.
- Bevy 0.20's scene/glTF API differs from most online tutorials (written for 0.17–0.19): spawn a model with `commands.spawn(WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("environment/x.glb"))))` — both types are in `bevy::prelude` via the `3d` feature. The `bsn!`/`bsn_list!` scene macros (`SceneList`, `asset_value`, `template_value`) exist in 0.20 but are not used in this repo yet. When in doubt, read the vendored sources and examples under `~/.cargo/registry/src/*/bevy*-0.20.1/` instead of web docs.
- The game uses avian3d (`PhysicsPlugins` in `main.rs`) alongside Bevy.

## Layout
- `v-26-2026/` — active game binary (orthographic, fixed-camera). Feature modules under `src/` (`scene/`, `player_system/`, `pickup_system/`, `environment_tooling/`, `utils/`) follow a `mod.rs` + child-module pattern; add new scenes/systems there and register them in `main.rs`.
- `custom-plugins-bevy/` — lib of reusable Bevy plugins; expose new plugins from its `src/lib.rs`.
- `isosceles-cli/` — ratatui TUI launcher, standalone crate.
- `isosceles-core/` — shared constants/utils consumed by the CLI and desktop crates.
- `isosceles-desktop-system/` — Tauri v2 backend (workspace member; owns `tauri.conf.json`). `isosceles-desktop-ui/` — Leptos CSR frontend, built/served by Trunk, loaded by the Tauri window.
- `js-sdk/` — vendored bootstrap css/js; not a build target.
- `.zed/` — git submodule (shared editor settings), not build-relevant.
- `_docs_Isosceles_Games/` — Obsidian notes vault mirroring the README; not build-relevant.
