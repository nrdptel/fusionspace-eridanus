# The app's code

This folder is the FusionSpace HPR app: a window on the simulator in this repository. This page is
for someone changing it. To build and use it, read [The app](https://hpr.fusionspace.co/app.html).

It is its own workspace, with its own lock file, `deny.toml` and license ([`LICENSE.md`](LICENSE.md),
`FSL-1.1-ALv2`), while the libraries it uses stay `MIT OR Apache-2.0`
([ADR-456](../docs/decisions/0456-the-app-is-a-web-ui-on-the-engine-in-a-tauri-shell.md),
[ADR-465](../docs/decisions/0465-m9-1-the-desktop-app-in-six-increments.md)).

| folder | what it is |
|---|---|
| `engine` | What the interface asks: open a file, describe and draw it, fly it, scatter its flight. No I/O. Its answers' types carry JSON Schemas |
| `desktop` | The window (Tauri 2): reads files, owns the menus and recent files, and runs its own `--self-test` |
| `engine-web` | The same engine as WebAssembly, for the page in a browser |
| `bindgen` | Writes that engine's JavaScript side, so there is no tool to install |
| `ui` | The interface: React, an SVG side view, a three.js 3D view |

## Rules the code keeps

- **The interface computes nothing.** Every number comes from `engine`. `ui/src/units.ts` only
  converts and rounds, and it rounds as `hpr sim` does: the margin and the rail speed down, the
  top speed up, a range's ends outward.
- **A figure that can flatter says so beside it,** in bold, and not only among the cautions. `Flown`
  in `engine/src/flight.rs` has a field for each.
- **One contract, two engines.** `ui/src/engine/engine.ts` says what an engine does, `native.ts` and
  `web.ts` do it, and `contract.ts` is the one test both pass: in the browser tests, and in the
  window's own self-test.
- **The page never names a path.** It asks for "the dialog's file", "recent file 2" or "the file
  just dropped", and the shell opens it.
- **`ui/src/engine/types.ts` is written, not edited:** from the Rust types, by the first two commands
  below.

## Commands

From `apps/`, for a changed answer type:

```bash
cargo run --quiet -p fusionspace-app-engine --example schema > schema.json
(cd ui && npm run types -- ../schema.json)
```

What CI checks, in an order that fails early. CI also writes the types again to see that they match,
and builds the installer:

```bash
cargo deny --locked check   # once: cargo install --locked cargo-deny
cd ui
npm ci --ignore-scripts && npm run licenses
npm run engine && npm run build && npm test
npm run ui
cd ..
cargo fmt --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p fusionspace-hpr-app
cargo build --locked --release -p fusionspace-hpr-app --example blank-window
BLANK_WINDOW=target/release/examples/blank-window node ui/scripts/self-test.mjs target/release/fusionspace-hpr
```

The last line launches the program six times, with a blank window beside it to time the system's own
share. On Linux leave `BLANK_WINDOW` out, and with no desktop put `dbus-run-session -- xvfb-run`
before `node`.

`npm run ui` needs Playwright's browsers once: `npx playwright install chromium-headless-shell webkit`.

## Traps

- **Build the page before the desktop crate.** It builds `ui/dist` into the program and doesn't
  compile without it.
- **`@playwright/test` is pinned with `playwright-core`** under `overrides`, because the
  accessibility package would bring a second copy whose types don't match.
- **Chromium keeps the old layout when the text size changes after a page loads,** so the large-text
  tests set it before the first layout.
- **three.js expands `#include` only at the start of a line.** Anywhere else the shader doesn't
  compile, and its part is missing from the picture. The browser tests fail on any error the page logs.
