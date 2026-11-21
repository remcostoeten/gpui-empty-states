<h1 align="center">gpui-empty-states showcase</h1>

A small desktop app that shows every empty state in [`gpui-empty-states`](..).

<p align="center"><img src="docs/showcase.png" alt="The showcase window in the dark palette: a list of the fourteen illustrations on the left, the selected empty state with two actions, a link and two quick guides on the right" width="100%" /></p>

Pick one of the fourteen illustrations in the list and the stage shows it as a full-page `EmptyState` with actions, a link and quick guides.

- The **Loop** button steps through `Float`, `Spread`, `Pulse` and off.
- The **Light** and **Dark** button switches the palette.
- Selecting another illustration replays the entrance.
- In a narrow window the list becomes a button that steps through the illustrations.

The view is one file, `src/lib.rs`, so it doubles as a usage example. The same code builds for the browser as WebAssembly, where GPUI draws on a canvas with WebGPU or WebGL2. That build runs on the [package page](https://www.remcostoeten.nl/packages/gpui-empty-states#browser).

## Development

Rust 2024. The browser build also needs the `wasm32-unknown-unknown` target, `wasm-bindgen` at the version in `Cargo.lock` and `wasm-opt` from Binaryen.

```bash
cargo run               # open the showcase in the dark palette
cargo run -- --light    # open it in the light palette
bin/build-web           # build the browser version into web/dist
```

Set `WASM_BINDGEN` and `WASM_OPT` when the tools are not on the `PATH`. A browser build has no system fonts, so the app loads the Geist files in `assets/fonts`, which are under the SIL Open Font License in the same folder.
