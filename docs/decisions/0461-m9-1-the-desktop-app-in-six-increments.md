# ADR-461: M9.1: the desktop app in six increments, and how the first is built (2026-12-22)

- **Status:** accepted; carries out [M9.1][m9-1] on [ADR-456][adr-456], and amends its §2 on the oldest macOS
- **Summary:** M9.1 ships in six increments, and each one is a window that does something whole: open a file and read its first result (M9.1a), edit and save (b), the flight screen (c), motors and parts (d), logs (e), and the whole app by keyboard and by name (f). Every line of M9.1's *done when* and each of ADR-456's twelve tasks has one increment that must show it. The first increment's engine is a small crate over `hpr::request`, the same one in the window and in a browser, with one suite of checks that runs on both.

[run-1]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/51525168487
[run-2]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/51528357613
[run-3]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/51531812081
[run-4]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/51536838072
[run-5]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/51544955863
[m9-1]: ../decisions-and-roadmap.md#m9-1
[m4-4]: ../decisions-and-roadmap.md#m4-4
[m5-6]: ../decisions-and-roadmap.md#m5-6
[m8-2]: ../decisions-and-roadmap.md#m8-2
[adr-196]: 0196-the-2026-10-07-product-guides.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-387]: 0387-the-apogees-ranges-on-the-readout-and-the-plot.md
[adr-456]: 0456-the-app-is-a-web-ui-on-the-engine-in-a-tauri-shell.md
[adr-460]: 0460-c-and-webassembly-over-one-json-request.md

**Context.** [M9.1][m9-1] asks for a design editor, a simulation runner, plots, import and export, a
part picker and a parts list, on three systems, by keyboard and by screen reader. ADR-456 chose the
toolkit and wrote twelve tasks. That is several sessions' work, so it is split once, here.

**Decision.**

1. **Six increments.** Each is useful alone, and each later one adds to a window that already works on
   the three systems. The task numbers are ADR-456's.

   | Increment | What it adds | Tasks | Waits for |
   |---|---|---|---|
   | **M9.1a** The first window | Open a design, see it from the side and in 3D, read its flight | 1 (but for the landing), 6, 12 | [M4.4][m4-4] |
   | **M9.1b** Edit and save | A panel for each part, undo by name, save, recovery, what a file lost | 2, 3, 7 | [M8.2][m8-2] |
   | **M9.1c** The flight screen | Rail, wind, site and the day's air; plots, landing spread, exports; staged flights | 1 (the landing), 5, 11 | M9.1b |
   | **M9.1d** Motors and parts | Both pickers, a design from nothing, the parts list | 4, 10 | [M5.6a][m5-6] |
   | **M9.1e** Logs | A log alone, a log against its design, what would explain the difference | 8, 9 | M9.1c |
   | **M9.1f** The whole app | All twelve by keyboard and by name, settings, contrast themes, large text, the guide, the scoreboard's rows | all | M9.1a to M9.1e |

2. **What each must show.** M9.1's own *done when* stands, and M9.1f closes it. Each increment also
   has its acceptance pass ([ADR-282][adr-282]) and its captures ([ADR-196][adr-196]) at 1440 by 900,
   1024 by 600 and 390 by 844, in every theme.

   - **M9.1a.** Tasks 1, 6 and 12 pass by script on the built page in Chromium and WebKit. On macOS,
     Windows and Linux the built program passes its self-test: it opens the example, flies it, and
     reads the 3D view's pixels back. Its numbers are `hpr sim`'s, to the last digit, for every public
     `.ork` that flies as one piece. A file cut short is refused in three parts (what, why, what to
     do), and the design that was open stays. The license checks for Rust and for npm each refuse a
     planted package. A capture fails on clipping, and a test forces one. An apogee shows within 2 s
     of launch, or 10 s at the first, and no download is over 30 MB, or 100 MB for an AppImage.
   - **M9.1b.** Tasks 2, 3 and 7 pass by script in the test build's window on the three systems. Each
     public `.ork`, and one saved by OpenRocket's 26.11 series, edited in one field and saved, still
     opens in whichever of 24.12 and 26.11 opened it before, with only that field changed. The program
     killed in the middle of an edit offers the work back.
   - **M9.1c.** Tasks 1, 5 and 11 pass by script. Every public `.ork` that `hpr sim` flies, the app
     flies, the ones that come apart included. An exported flight reads back to the numbers on screen.
     The landing spread shows its count of flights and its bounds. The cautions are grouped by what
     they bear on.
   - **M9.1d.** Tasks 4 and 10 pass by script. Every motor offered fits its mount, and one that
     doesn't fit is never offered (a test on each side of the limit). The parts list has each part's
     maker, number and link, or its sizes.
   - **M9.1e.** Tasks 8 and 9 pass by script. A measured line is solid and a simulated one dashed in
     every plot. Causes that can't be told apart are said to be so.
   - **M9.1f.** M9.1's *done when*, whole: the twelve tasks on three systems, once by keyboard alone
     and once by screen-reader names, and the scoreboard's steps rows, with an apogee in at most 7
     clicks and no typing. At 200% text nothing is cut.

3. **The app's engine is one small crate, `apps/engine`.** It opens a file's bytes, draws a design,
   flies it through `hpr::request` ([ADR-460][adr-460]) and flies the scattered flights behind the
   apogee's ranges. The window calls it as native code and the browser as WebAssembly. It works in SI
   units and adds no physics. The interface's TypeScript types are written from its Rust types, and CI
   fails where they differ.

4. **The ranges move to the library.** [ADR-387][adr-387]'s 50% and 90% ranges, their counts of logged
   flights and the rule that a failed flight only widens one were inside `hpr-cli`. They are now
   `hpr::ranges`, which both call, so the two can't disagree. `hpr sim` prints what it printed.

5. **The page never names a file.** A design comes from the system's dialog, a drop on the window, the
   recent list or the command line. The shell holds each path, and the page asks for "the third recent
   file" and gives the name it showed. The page can listen to the shell's events and call the app's own
   commands, and nothing else: no file, no network.

6. **One suite holds both engines.** `apps/ui/src/engine/contract.ts` asks an engine what the
   interface counts on. Playwright runs it in Chromium and WebKit, and the self-test in the window.

7. **Rounding follows `hpr sim`.** The margin and the speed off the rail round down, the top speed
   rounds up, and a range's edges round outward, so rounding flatters none of these four. The apogee
   itself rounds to the nearest, with its range beside it. Where a figure can still flatter, the app
   says so beside it and not only among the cautions: the speed off the rail
   with no rail buttons, the margin counted in less than the widest body's diameter, the margin of a
   motor whose center of mass is taken at its middle or that is drawn further forward than a real one
   would sit, and a top speed set in a fall with no parachute open. The margin on the pad is the
   large one, as `hpr sim` puts it first, with the one off the rail and the least under it.

8. **macOS 14 or later.** ADR-456 §2 asked for macOS 12. The page's layout uses features that
   system's web view got only in later updates, and nothing here or in CI can run it to see. The
   installer therefore asks for macOS 14, the oldest the page is built for. An older one can be added
   once someone can test it.

9. **What the first increment leaves out, and says so.** It flies from `hpr sim`'s own launch, a
   vertical 1.5 m rail in no wind at sea level, and writes that under the drawing; the flight screen
   changes it. Where the file's own simulations were set to another rod, lean, site height or
   wind, it names them above the figures they would change. It changes nothing in a file. A configuration that comes apart in flight is listed, drawn
   and marked *not flown*. An unstable rocket gets no apogee at all, in place of a number with a warning.

10. **Two of the three windows run when the app changes, and every night.** A pull request's checks get
   five Macs at once and wait for them, so the app's Mac and Windows jobs build only when a change
   touches `apps/` or CI's own file, and in each night's full run. Linux's window and the job that holds
   the app's numbers to `hpr sim`'s stay on every code change. A change elsewhere that breaks only the
   Mac's or Windows's window therefore shows that night, not on its own pull request.

11. **The 2 s budget is held on the median of the five launches after the first.** ADR-456 gives a
   launch 2 s, and the first one after an install 10 s. CI's Windows machines are new each time, so
   the system's web view has never run on them. On eight of them ([one][run-1], [one][run-2], [six][run-3]) the first launch showed its apogee
   after 6.9 to 10.2 s, one of them over its 10 s. The second launch took 1.0 to 4.6 s, over 2 s on
   four of the eight. Most of the later ones took 0.6 to 1.7 s; the two slowest took 2.2 and 3.6 s. Nearly all of the
   slow launches' time went before the page began to load, in making the window ([one][run-2] and [six][run-3] machines). One launch says more
   about the machine than about the app, so the check runs five and takes their median. The first
   launch keeps its 10 s, on the one launch there is. So a check can still fail on a slow machine,
   and a user on a new Windows system may wait longer than 2 s for the first few launches.

   CI's Mac is near the limit too. Its median was [2.2 s][run-4] while the window was made large and
   then shrunk to the screen. Made at its size, its medians over four sets of five on each of two
   machines were [1.2 to 2.2 s][run-5], three of the eight over 2 s. About a second of a slow launch
   there passes between the window and the start of its page, and the cause isn't found.

12. **On Linux the self-test runs in a login session of its own.** On CI's machine the user's message
   bus names desktop services that never start, since nobody is logged in at a desktop. GTK, the
   toolkit that makes the window, asks for one as the program starts and waits 25 s for an answer. In
   a session of its own (`dbus-run-session`) the same program [showed its apogee][run-3] in 3.3 s the
   first time and in 0.4 s on the two later launches that gave a time. A desktop
   whose services are broken in the same way would make the app wait too.

**Alternatives considered.**

- **By screen, not by task:** the editor whole, then the simulation whole. Rejected: the first
  increment would have no result in it, and nobody would open it.
- **The three systems last.** Rejected: whether Linux's web view shows 3D is ADR-456's largest open
  question, so the first increment asks it.
- **Call `hpr-cli`'s library from the window.** It flies staged rockets today. Rejected: it reads files
  and prints text, so the browser couldn't use it, and the app would have two engines. M9.1c brings
  staging to `hpr::request`.
- **A made-up engine for the interface's tests.** Rejected: the tests would show that a page can draw
  made-up numbers. The WebAssembly build is quick enough to test on.
- **A package that writes TypeScript from a schema.** The usual one brings in a package under the
  Python license, which the list refuses. A script of about 120 lines does it, and stops at anything it
  doesn't know.

**Consequences.**

- `apps/` holds a second lock file and a second license list, checked by its own CI job.
- The app has a plain icon until the maintainer chooses one, since the product system's app-icon files
  stay out of builds. Its line icons, such as the one for a fin, are built in unchanged.
- File types aren't registered with the system yet: that comes with the installers, in M10.5.
