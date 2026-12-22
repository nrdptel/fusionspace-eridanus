# The app's toolkit, tried twice: what each trial measured

Measured 2026-12-21.

This note is the measurement behind [ADR-456, the app's toolkit][adr-456], which [M9.0][m9-0] asked for. One screen of
the app, a 3D replay of a logged flight beside its simulation, was built twice: once as a web page in TypeScript on
the engine compiled to WebAssembly (WASM), and once in Rust alone. The trials were thrown away; the figures are kept
here.

> **How far to trust it.** One Mac took every figure. No real phone, Windows or Linux machine ran either trial, and
> the phone-class profile slows only the page's main thread: workers, the browser's graphics process and the graphics
> chip run at a Mac's full speed. The frame rates move by up to a factor of two between rounds, so only a gap that
> shows in every round counts here.

**In short.**

- **Frame rate doesn't choose.** Each frame costs either page's main thread about 2 milliseconds or less on the
  phone-class profile, against the 16.7 that 60 frames a second allows.
- **Size leans to the web page.** Its first visit is 1.49 MB compressed. The Rust page is 2.30 MB if it is to run
  without WebGPU, and 1.51 MB if it isn't.
- **Effort chooses.** The Rust page took nearly twice the code, because its 3D renderer had to be written by hand.
- **The desktop window works, on the one Mac tried.** The web page in a Tauri 2 window is an 11.1 MB program in a 4.9
  MB download, held 60 frames a second, and would have its first flight ready about half a second after launch, or 3.5
  s the first time.

## What was built

Both trials open the Level 1 guide's public `.ork` file, fly it with this repository's engine, and draw the same
scene:

- the ground, a grid and distant hills, 51,200 triangles;
- a predicted flight as a dashed line, and a second flight standing in for a log as a solid one;
- 200 more flights as faint lines, 100 points each, with their landing points;
- two rockets that move with a time slider, beside a chart of height and four numbers.

The "log" is invented: the same design with more drag and another wind. No real flight's log was read, so nothing here
says how well the engine predicts one.

| | The web page | All Rust |
|---|---|---|
| Interface | TypeScript 7.1.2 | Leptos 0.8.23 |
| 3D | three.js 0.188.0 on WebGL2 | wgpu 31.0.1 on WebGPU, WebGL2 behind it |
| Build | Vite 8.4.5, wasm-bindgen 0.2.130, wasm-opt 132 | wasm-bindgen 0.2.130, wasm-opt 132 |
| Engine | this repository's, as WASM | the same crates, in the same binary |

The web page was then put in a Tauri 2.13.1 window, with the engine also compiled in as native code.

## Size

A first visit's download, in thousands of bytes. "Compressed" is gzip at its highest setting; Brotli is a tighter kind
that browsers also read. The WebAssembly was built for size, and the desktop's native engine for speed.

| | Raw | Compressed | Brotli |
|---|---:|---:|---:|
| The web page | 6,377 | 1,495 | 1,165 |
| All Rust, WebGPU with WebGL2 behind it | 8,310 | 2,302 | 1,749 |
| All Rust, WebGPU only | 6,226 | 1,510 | 1,162 |

Each total includes the same three fonts (58 kB) and the design file. Of the web page's 1,495 kB the engine is 1,281
and the JavaScript, mostly three.js, is 153. React, which the trial left out, would add 67 kB (measured on an empty
React page). So the engine is most of either download, and the choice of interface moves the rest.

The WebGPU-only build matches the web page's size, but it can't be the app: [Tauri's own table of web
views][tauri-webview] includes WebKitGTK on Linux, whose build has WebGPU [turned off][webkitgtk], and the iPhone has
it [only from iOS 26][bcd].

**On the desktop.** The Tauri window with this page and the native engine inside is one 11.1 MB program, 4.9 MB as a
compressed Mac disk image. The motor catalog is in it, and in each web total above. It has no icon, signature or
design editor, so the app will be larger. Windows and Linux packages weren't built; Tauri's documents say a Linux
AppImage, which carries its own libraries, [passes 70 MB][tauri-appimage].

## Frame rate

**The profile.** A 402 by 874 point screen at three pixels a point, an iPhone's size, in Chromium with the page's main
thread slowed four times and its frame cap off. The view is 1,206 by 1,683 pixels. Each round plays the flight for 4
seconds on each page in turn; four rounds, on a machine that was also building software.

| Rounds 1 to 4 | Frames a second | Main thread, ms a frame | 95% of gaps under, ms |
|---|---:|---:|---:|
| The web page, WebGL2 | 431, 731, 790, 783 | 1.8, 1.3, 1.2, 0.8 | 3.2, 2.6, 2.5, 2.0 |
| All Rust, WebGPU | 568, 610, 657, 909 | 1.3, 1.1, 1.0, 0.7 | 2.6, 2.4, 2.5, 1.7 |
| All Rust, WebGL2 | 390, 406, 747, 668 | 2.0, 1.9, 0.8, 0.9 | 3.4, 3.3, 2.1, 2.4 |

Against Rust on WebGPU the order changes with the round, though Rust spends less main-thread time in all four, by 0.1
to 0.5 ms, about 3% of a frame at most. Rust on WebGL2 was slower than the web page in all four. A later run of the
scene with one extra flight reversed that, so it isn't settled.

**Harder and other cases.**

- With four times the pixels (2,412 by 3,366), two rounds gave the web page 365 and 451 frames a second, Rust on
  WebGPU 494 and 754, and Rust on WebGL2 317 and 449. Here Rust on WebGPU leads in both, with 0.7 and 1.4 ms less
  main-thread time, up to 8% of a frame. That goes against this project's choice, and it is the case to watch if the
  replay grows heavy.
- In WebKit, Safari's engine, unslowed and capped at 60, the web page and the Rust page on WebGL2 both held 60 in both
  rounds.

These rates say the scene is light for either toolkit. They don't say what a phone's graphics chip will do with it.

## Starting, and flying

| Main thread slowed four times, one extra flight, three runs | Page open to ready, ms |
|---|---:|
| The web page | 660, 663, 727 |
| All Rust, WebGPU | 526, 544, 554 |
| All Rust, WebGL2 | 656, 667, 674 |
| All Rust, WebGPU only | 505, 514, 541 |

These runs drew one extra flight in place of 200. The web page's time includes its first drawing; the Rust page's
stops just before it, so Rust's lead on WebGPU, about 0.1 s by the middle runs, is a little smaller than the table
shows. The files came from the same machine, which leaves out the download. One flight takes 123 to 134 ms of it.

**The spread is the slow part.** All 200 flights take 2.1 to 2.2 s in WASM at full speed, and 8.1 to 8.9 s slowed four
times, on the page's main thread, in both trials. So the web app must show the first flight and draw the spread as it
arrives, from a worker.

**In the desktop window,** six launches, unslowed, on the Mac's own web view:

| | Launches 1 to 6 |
|---|---|
| Launch to a first drawing without the spread, s | 3.5, 0.47, 0.47, 0.53, 0.51, 0.49 |
| Frames a second, capped at 60 | 60 in all six |
| 200 flights in WASM, s | 2.4, 2.1, 2.2, 2.2, 2.1, 2.1 |
| 201 flights as native code, back in the page, s | 3.9, 4.6, 2.3, 1.8, 1.6, 1.8 |

The first row is the measured wait less the spread's time, since the trial draws nothing until the spread is in, about
2.6 s after launch. The first launch took 3.5 s, most of it setting up the 3D view and drawing it once; the cause
wasn't found, so M9.1 gives its first launch a budget of its own. The native flights were no faster until the fourth
run. They ran on one thread of a machine busy with other builds, so this shows no reliable gain on one thread. Native
code can also use every core and read files directly; the trial's page used one thread, and workers could give it
more.

## Effort

Measured as what had to be written, a rough stand-in for time. Blank lines aren't counted, nor is the style sheet both
share.

| | Lines | Bytes |
|---|---:|---:|
| The web page: interface, 3D and the engine's binding | 137 | 13,928 |
| All Rust: interface, 3D and shaders | 265 | 26,575 |

The web page was written first, so the Rust one copied a finished design, which flatters it.

What the Rust page needed by hand, that three.js brings: the shaders; lines of a set width, dashes and dots; surface
normals; smoothing of edges; and resizing. The parts were ordinary once written. They are also code this project would
then own, for each new camera, label and terrain tile of the replay.

Three things aren't in the count. Loft and Debrief, the maintainer's earlier apps, have 36,196 lines of React
components to draw on, and tests beside them. A web page brings text selection, zoom, contrast settings and a screen
reader's tree to both trials' panels; Rust in a window of its own brings only some of these, by toolkit and by system.
And one language for engine and interface is worth something, which the Rust page alone has.

## Dependencies and their licenses

| | Packages from crates.io | Beyond the engine's own | Outside the license list |
|---|---:|---:|---:|
| The web page's WASM | 89 | 0 | 0 |
| All Rust | 301 | 212 | 0 |
| The Tauri shell | 408 | 319 | 5 |

The web page also ships one npm package, three.js; with its build tools that is 75. One of the tools, Vite's
`lightningcss` with its platform packages, is under the Mozilla Public License 2.0; no part of it is in the page.
Nothing in the repository checks npm licenses yet.

The Tauri shell's five are `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`, all under that
license too. It covers changes to those files only, not the program that uses them, but `deny.toml` doesn't list it.
Of the shell's packages, 235 have names that this repository's root lock file doesn't hold; that file lists 304.

Four of the five come with an HTML reader: Tauri's build step uses it on every system, and `wry`, the crate that shows
the web view, uses it on Android. `option-ext` finds the user's folders, for Tauri everywhere and for `wry` on Apple's
systems and Linux.

## What this can't show

- **A real phone.** The profile has a Mac's graphics chip and memory. [M9.2a][m9-2] keeps the frame budget on this
  profile, and [M9.4][m9-4] asks for a real phone of each platform.
- **Linux and Windows.** Linux's web view is the known risk: [Tauri's page on it][tauri-linux] tells of blank windows
  and slow WebGL that reports no error. M9.1 starts with the window's self-test on both systems for that reason, and
  CI looks at the window from outside, since a blank one could still report a good frame rate.
- **Memory and battery.** Neither was measured.
- **A whole app.** One screen says little about a design editor's forms.
- **Other Rust toolkits.** egui, Bevy, Slint, iced and Dioxus were judged from their documents, not built (ADR-456).

[adr-456]: ../decisions/0456-the-app-is-a-web-ui-on-the-engine-in-a-tauri-shell.md
[m9-0]: ../decisions-and-roadmap.md#m9-0
[m9-2]: ../decisions-and-roadmap.md#m9-2
[m9-4]: ../decisions-and-roadmap.md#m9-4
[bcd]: https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API#browser_compatibility
[tauri-appimage]: https://v2.tauri.app/distribute/appimage/
[tauri-linux]: https://v2.tauri.app/develop/debug/linux-graphics/
[tauri-webview]: https://v2.tauri.app/reference/webview-versions/
[webkitgtk]: https://github.com/WebKit/WebKit/blob/main/Source/cmake/WebKitFeatures.cmake
