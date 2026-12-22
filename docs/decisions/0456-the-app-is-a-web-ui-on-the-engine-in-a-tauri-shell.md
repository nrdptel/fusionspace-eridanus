# ADR-456: M9.0: the app is a web interface on the engine, in a Tauri 2 shell (2026-12-21)

- **Status:** accepted; meets [M9.0][m9-0]; keeps [ADR-164][adr-164] §5's default, Tauri 2; answers [ADR-191][adr-191] on the watch link and amends its §2 on where another license lives (trigger T4 of [the repo layout note][layout]); answers [ADR-209][adr-209] §11 and replaces its §12's list of axes; answers [ADR-315][adr-315] §3 on the app's license; uses [ADR-001][adr-001]'s clause for the Mozilla license; writes the *done when*s of M9.1 to M9.4; adds no model and changes no tolerance or reference
- **Summary:** The same 3D flight replay was built twice as a trial: as a web page on the engine compiled to WebAssembly, and as an all-Rust page. On the one Mac that ran both, frame rate didn't separate them, but the web page's first download was 1.49 MB against 2.30 MB with WebGL2 in both, and it took about half the code. The app is therefore a web interface, in a Tauri 2 window on the desktop, then as an installable web page, and later in Tauri 2 on phones. The app's own code, in `apps/`, is under `FSL-1.1-ALv2`; the engine stays `MIT OR Apache-2.0`. It aims to win on a free, offline replay of a log against its simulation, on that log explained, and on an error beside every number.

[adr-001]: 0001-license-and-workspace-layout.md
[adr-164]: 0164-the-fusionspace-product-system.md
[adr-191]: 0191-the-2026-10-06-ideas-web-tools-watches-repo-layout-hardware.md
[adr-196]: 0196-the-2026-10-07-product-guides.md
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-241]: 0241-steps-to-a-first-answer.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-315]: 0315-the-2026-11-01-licensing-layers.md
[adr-452]: 0452-the-1-0-cut-list.md
[layout]: ../research/repo-layout.md
[lessons]: ../research/loft-lessons.md
[survey]: ../research/app-survey.md
[trials]: ../research/app-toolkit-trials.md
[two-logs]: ../../validation/reports/two-logs.md
[watches]: ../research/suite-watches.md
[m4-4]: ../decisions-and-roadmap.md#m4-4
[m8-2]: ../decisions-and-roadmap.md#m8-2
[m9-0]: ../decisions-and-roadmap.md#m9-0
[m9-1]: ../decisions-and-roadmap.md#m9-1
[m9-2]: ../decisions-and-roadmap.md#m9-2
[m9-3]: ../decisions-and-roadmap.md#m9-3
[m9-4]: ../decisions-and-roadmap.md#m9-4
[m13-1]: ../decisions-and-roadmap.md#m13-1

**Context.** [M9.0][m9-0] asks for a choice between a web interface on the engine compiled to
WebAssembly (WASM) and an all-Rust one, from a trial of each, measured by size, frame rate on a
phone-class profile and development effort. [ADR-164][adr-164] §5 sets the default, Tauri 2, and
says only a measured reason replaces it. Four more questions wait on this record: the app's winning
axes, its license, the watch link's owner, and the *done when*s of M9.1 to M9.4.

Three findings shaped it:

- **The rivals moved.** [The survey][survey] found that a 3D replay of a log beside its simulation
  exists in two tools, one at $30 a month and one a web service whose free simulations stop at one
  stage and 3 kg. Landing spreads, apogee ranges, the web and the Mac no longer set an app apart.
- **The maintainer's two earlier apps are web apps.** Loft and Debrief are React and TypeScript,
  MIT-licensed and his own, with 19,611 and 16,585 lines of interface components and Playwright
  tests in both.
- **Loft's lesson P15** ([lessons][lessons]): dragging parts to shape them was built and rejected,
  and so was a wall of parameters.

**What was measured.** [The trials note][trials] has the method, every figure and what it can't
show. Both trials open the same public `.ork`, fly it with the same engine, and draw the same scene.

| | Web page | All Rust |
|---|---:|---:|
| First visit, compressed, WebGL2 included | 1.49 MB | 2.30 MB |
| First visit, compressed, WebGPU only | not built | 1.51 MB |
| Frames a second, phone-class profile, four rounds | 431 to 790 | 390 to 909 |
| Main-thread work a frame, same profile | 0.8 to 1.8 ms | 0.7 to 2.0 ms |
| Page open to ready with one extra flight, same profile | 0.66 to 0.73 s | 0.53 to 0.67 s |
| Code written, blank lines left out | 137 lines | 265 lines |
| Rust packages under a license off `deny.toml`'s list | 0 | 0 |

The profile is a phone-sized screen at three pixels a point, with the page's main thread slowed four
times, on an Apple M5 Mac. The Rust column spans its WebGPU and WebGL2 paths where the row doesn't
name one. In a Tauri window on the same Mac the web page held 60 frames a second. Less the time of
its 200 extra flights, which the trial waits for, it was ready 0.5 s after launch, or 3.5 s the
first time. That program is 11.1 MB, 4.9 MB to download.

Read plainly:

- **Frame rate doesn't choose.** Both are far under the 16.7 ms a frame has. Against Rust on WebGPU
  the order changes from round to round; Rust on WebGL2 was slower in all four, but a later run of a
  lighter scene reversed it. With four times the pixels, Rust on WebGPU led both rounds by up to 1.4
  ms a frame, which goes against this choice. It also starts about 0.1 s sooner, less its first
  drawing, which the trial's clock left out.
- **Size leans to the web page,** by a third, as long as the app has to run without WebGPU. It does:
  Linux's web view has none, and an iPhone's only from iOS 26.
- **Effort chooses.** The Rust page took nearly twice the code, for a renderer three.js already is,
  and that code would grow with every camera, label and terrain tile.

**Decision.**

1. **A web interface in a Tauri 2 shell.** TypeScript with React and Vite. Tauri 2 gives the window,
   menus, dialogs and files on macOS, Windows and Linux, and later on phones. No measurement speaks
   against it, so ADR-164 §5's default stands. Size and effort favor a web interface over a Rust one
   inside that shell. React, because Loft's and Debrief's components port to it. It adds 67 kB
   gzipped to a page.
2. **three.js on WebGL2 for 3D, with a flat view behind it.** The app asks for macOS 12, iOS 15 or
   later, whose web views have WebGL2, as do those of Windows, Linux and Android; WebGPU is missing
   from Linux's and from older macOS and iOS, so nothing needs it. Tauri's documents warn that on
   some Linux machines the window opens blank, or WebGL runs slowly with no error. So the replay
   also has a side view and a map drawn as SVG. The app switches to them when WebGL2 is missing or
   the first second's median frame takes over 50 ms, says so, and lets the user switch back. The
   switch is always in sight.
3. **One engine behind one interface.** On the desktop and on phones the engine runs as native code
   in the shell, where it can use every core, and hands results over as raw bytes. On the web it is
   [M4.4's][m4-4] WASM package in a worker. The interface code sees one TypeScript type with two
   implementations, and one test suite runs on both. The interface holds no physics: every number on
   a screen comes from the engine, and the interface only converts its units and rounds it. Edits go
   through [M8.2's][m8-2] edit model, in Rust.
4. **`apps/` in this repository, as its own workspaces.** The shell adds 235 packages that the root
   lock file doesn't have, against the root's 304, so the note's T3 fires as well as T2: it stays
   out of the root workspace, with its own lock file, `deny.toml` and CI job. The shell also brings
   five packages under the Mozilla Public License 2.0 (`cssparser`, `cssparser-macros`,
   `dtoa-short`, `option-ext` and `selectors`), which the root's `deny.toml` rejects. All but
   `option-ext` come with an HTML reader that Tauri uses in its build step, and that `wry`, which
   shows the web view, uses on Android; `option-ext` finds the user's folders. That license covers
   changes to those files, not the program around them. [ADR-001][adr-001] asks for a decision
   record first and foresaw `option-ext`. This one lets `apps/`'s own `deny.toml` name those five,
   by name and for that license only; the root's rule stands. A check in CI holds the interface's
   npm packages to the same list, with two exceptions under the same license, neither in what is
   shipped: `lightningcss` and its platform packages, which Vite builds with, and `axe-core` and its
   Playwright package, which decision 9 tests with. The maintainer confirmed
   the five Rust packages and decision 5's license on 2026-12-22; the npm ones are confirmed before
   M9.1's first merge.
5. **The app is under `FSL-1.1-ALv2`.** That covers what is under `apps/`: the interface, the
   screens and the shell. Anyone may read, run and change it for any purpose except a commercial
   product or service that competes with it, and each version becomes Apache-2.0 two years after it
   ships. The reasons: a reseller would rebrand the app, not the engine (ADR-315), a hobby flyer or
   a team loses nothing by it, and it lapses by itself. The costs: it isn't open source by the Open
   Source Initiative's definition, so the pages say *source-available*, never open source;
   Homebrew's core won't take it, though a cask can; and an outside contribution needs a note that
   it may ship under these terms and the app stores'. The engine, and [M4.4's][m4-4] WASM package
   that the app is built on, stay `MIT OR Apache-2.0`. T4 sent any other license to its own
   repository, "so the root's license checks stay simple". T3 and T2 already take the app out of the
   root workspace, so those checks never see it. T4 now reads: a directory with its own workspace
   and `LICENSE`, which no root crate depends on, or else its own repository. One repository keeps
   an engine change and the screen that shows it in one pull request.
6. **The phone's native shell owns the watch link.** Not the interface, which may not be running
   when a watch sends a message, and which can't reach a watch from a web page at all. On an iPhone
   a Swift plugin holds the phone's `WCSession`; on Android a Kotlin one holds the Data Layer
   listener. Both pass bytes to the Rust side, which encodes and decodes [M13.1's][m13-1] message;
   the interface only shows the link's state. Whether a Tauri plugin catches a message that wakes
   the app in the background is untested; if it can't, the shell's own app delegate holds the
   session. The watch keeps its own small native app ([watches][watches]).
7. **The winning axes** are [the survey's][survey]: the replay against the log, free, offline and
   honest about which part was measured; the log explained by its simulation in the same window; and
   an error beside every number. This replaces ADR-209 §12's list: the Mac and the web are expected
   now, not won. M9.2a shows the first, M9.1's tasks 8 and 9 the second, and every result screen the
   third. `.ork` files come back with nothing lost, checked in OpenRocket's stable release and its
   newest one.
8. **How it is used,** from P15 and [the product system](0164-the-fusionspace-product-system.md):
   - Click a part in the drawing or the tree to select it; its numbers open in a small panel beside
     it. Nothing is shaped by dragging. Escape closes the panel and focus goes back to the part.
   - A panel shows at most eight fields; the rest wait behind *More*. No screen lists every
     parameter.
   - The result follows each edit, with its range, and every edit can be undone by name.
   - Phones are designed upright first, one column, not a squeezed desktop.
9. **Playwright takes the captures; WebdriverIO drives the window.** Playwright runs the web build
   in Chromium and WebKit at fixed sizes, checks every box against the screen's safe shape
   ([ADR-196][adr-196] §3) and runs axe's accessibility rules. It can't reach a packaged Mac or
   Linux window. WebdriverIO's Tauri service can, on all three systems, through a small server that
   only the test build holds; it runs the tasks below. It may stand in for the system's file
   dialogs, which WebDriver can't reach, so the acceptance pass opens and saves through the real
   ones on each system. The file that ships has a hidden self-test instead, which opens a design,
   flies it, draws it in 3D and prints what it saw; CI runs it on each system. What it prints can't
   show that the window had anything in it, so CI also captures the window from outside, and fails
   when the 3D area is one flat color; a build whose 3D view is blanked on purpose proves that the
   check fails. On a Mac the trial's window opened, flew and held its frame rate in six launches.

**What M9.1 to M9.4 must show.** The roadmap's entries carry these; each also needs its acceptance
pass ([ADR-282][adr-282]), its guide (ADR-196) and its platform's checklist in the product system.

- **[M9.1][m9-1], the desktop app.** The twelve tasks below pass by a script in CI's test build on
  macOS, Windows and Linux, and each system's own file passes the self-test, with decision 9's
  capture from outside and its blanked build. Its clicks and typed entries fill the scoreboard's
  steps rows ([ADR-241][adr-241]): an apogee in at most OpenRocket 24.12's 7 clicks and no typing,
  and then the landing spread that 24.12 can't give. Each public `.ork` in the repository, and one
  saved by OpenRocket's 26.11 series, is edited in one field and saved. It still opens in whichever
  of 24.12 and 26.11 opened it before, with only that field changed. A capture test fails when a
  label is moved past an edge. Two budgets, checked in CI: one flight's apogee within 2 s of launch,
  or 10 s for the first launch after an install, and no download over 30 MB, or 100 MB for a Linux
  AppImage, which carries its own libraries. CI also checks the npm packages' licenses, as decision
  4 says.
- **[M9.2a][m9-2], the ghost.** It plays the five public flights that HPR Sim flies today and whose
  log has a position track ([the flights](../../validation/reports/real-flights.md): Prometheus,
  Astra, Genesis, Juno III and Cavour). Other public flights have tracks too, among them Hyperion-II
  and Itzamna, but HPR Sim doesn't fly them yet ([the wind
  report](../../validation/reports/descent-wind.md)). It also plays one logged by a barometer alone.
  A path that was modeled is drawn apart from one that was measured. Every synthetic log whose
  liftoff the reader finds is lined up by itself, 90% of them within 0.1 s of the offset put in; the
  user can line up the rest by hand, and the app says which was done. On two simulated loggers of
  one flight, 90% of the line-ups by liftoff are within 0.084 s today, and the worst is 0.205 s off
  ([report][two-logs]). On the phone-class profile above, whose script the milestone adds to the
  repository, 95% of frames take under 33 ms. The self-test gains the replay. The flat view passes
  the same tasks with WebGL2 turned off.
- **M9.2b, terrain, wind and more cameras.** Terrain comes from a cached, licensed elevation set and
  works offline once fetched; each camera and the wind view is reached in the pass; the frame budget
  still holds.
- **[M9.3][m9-3], the web app.** The desktop's tasks pass in Chromium, Firefox and WebKit with the
  network off after one visit, and a flight's numbers match the desktop's to the digits shown. A
  first visit is under 3 MB compressed, twice the trial's, and the first flight shows before the
  spread is done.
- **[M9.4][m9-4], phones.** Pad day's tasks pass in each platform's simulator, upright, with the
  network off once the day's forecast is in. Each simulator's own screenshot command takes the
  captures. Captures fail outside each device's published safe area, with a test that moves a label
  into a corner. No store release of it goes out until one real phone of each platform has played
  the replay, its frame rate recorded; until then its page says none has.

**M9.1's tasks,** written before the work, as ADR-282 asks:

1. Open the Level 1 guide's `.ork` and read its apogee, its range and where it may land.
2. Open a `.ork` saved by OpenRocket's newest release, and see what the app didn't understand.
3. Change the airframe's length, watch the apogee follow, and undo it.
4. Swap the motor for one from the catalog that fits, and fly it.
5. Set the rail, the wind and the site's height, and see the speed off the rail.
6. Read the static margin off the rail and find where the CG and CP are.
7. Save the design, open it in OpenRocket, and find nothing lost.
8. Open an altimeter's log with no design, read its apogee and its error, and plot it.
9. Open that log with its design, and read phase by phase where the flight and the simulation part,
   and which drag, impulse, wind or mass would explain it, each with its interval.
10. Start a design from nothing: a nose cone, a tube, fins and a motor picked from the catalogs. See
    it in 3D, fly it, and export its parts list.
11. Export the plot and the flight as files.
12. Open a damaged file and learn what is wrong with it, with nothing else lost.

All twelve are done once by the keyboard alone, and once by the names a screen reader gets.

**Alternatives considered.**

- **All Rust in a browser page** (Leptos and wgpu), the second trial. Rejected on the figures above:
  a speed that needs no help, half as much again to download, and nearly twice the code. What it had
  going for it, one language, a start about 0.1 s sooner on WebGPU and more room at high pixel
  counts, doesn't pay for owning a renderer. On the desktop it would still need the same web-view
  shell, or give up some of the page's text and screen-reader support.
- **All Rust in its own window** (egui, Bevy, Slint, iced). Not built. From their documents: egui
  and Bevy leave screen readers off or experimental on some of the app's platforms, iced has none,
  and Slint's open license is the GPL. Each would likely need its own text scaling and contrast
  themes. The product system keeps egui to internal tools for the same reason.
- **Dioxus.** Its desktop and phone apps are web views too, so it shares Tauri's limits without its
  plugins' reach.
- **Electron.** One browser on every system would remove the Linux risk. It ships that browser with
  each download, and the engine would run there as WASM, or through Node bindings the project
  doesn't have. It is the way back if Linux's web view proves unusable.
- **The app in its own repository, as T4 said.** Rejected for now: each engine change that a screen
  needs would take two pull requests and a pinned version between them. Moving a directory out later
  keeps its history; the trigger is an engine packager who can't take the source with `apps/` in it.
- **MIT or Apache-2.0 for the app.** The simplest, and what Astraea does. Rejected: the app is the
  part a reseller would rebrand. **The GPL** would allow that resale, and bar the app stores' terms
  for anyone's contribution. **BUSL-1.1** takes up to four years to open, and each project writes
  its own limits.

**Consequences.**

- M9.1 can start once [M4.4][m4-4] and [M8.2][m8-2] are in. [ADR-452][adr-452]'s order stands.
- The trials' code is thrown away, as the entry asks. The measured figures stay in the note.
- The product system's desktop checklist asks for signed, notarized files. Those need the
  maintainer's Apple and Windows signing accounts, so that line moves from M9.1 to the beta, M10.5.
- **Not verified:** no real phone, Windows or Linux machine ran a trial. The profile slows one
  thread of a Mac, not its graphics, so a phone's frame rate is still unknown until [M9.4][m9-4].
  M9.1's first increment runs the shell's self-test on Windows and Linux in CI, and a failure there
  reopens decision 2.
