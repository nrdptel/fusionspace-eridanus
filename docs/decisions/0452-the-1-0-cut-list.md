# ADR-452: The cut list for release 1.0 (2026-12-21)

- **Status:** accepted; amends [ADR-162][adr-162] §2's release train and [ADR-163][adr-163]'s release order (0.3 and 0.4 become one release, 0.5 becomes 1.0's beta download, a release 1.1 follows 1.0); moves ten milestones after 1.0; splits [M7.4][m7-4] and [M9.2][m9-2] in two; moves [ADR-377][adr-377] §4's twelve-flyer study from release 0.5 to the beta
- **Summary:** On 2026-12-20 the maintainer chose what moves after release 1.0. Release 0.3 takes release 0.4's checklist. Release 0.5 becomes a beta download of the app before release 1.0, and the app's shell is built once, for both. Airbrakes, the design assistant, the catalog's parachutes and motor hardware, and the field kit move to release 1.1. The web app, RockSim files, more makers, other tools' columns and robust optimization move later. The 3D replay ships a first part for release 1.0 and fault diagnosis one for release 0.3. Nothing that checks shipped physics is cut. The padded estimate for release 1.0 moves from the end of July 2028 to the end of February 2028.

[queue]: ../ROADMAP.md#queue
[m0-7b]: ../decisions-and-roadmap.md#m0-7b
[m7-4]: ../decisions-and-roadmap.md#m7-4
[m9-2]: ../decisions-and-roadmap.md#m9-2
[m10-3]: ../decisions-and-roadmap.md#m10-3
[m10-4]: ../decisions-and-roadmap.md#m10-4
[m10-5]: ../decisions-and-roadmap.md#m10-5
[m10-6]: ../decisions-and-roadmap.md#m10-6
[m10-7]: ../decisions-and-roadmap.md#m10-7
[adr-162]: 0162-the-suite-and-its-releases.md
[adr-163]: 0163-the-second-pass-products-and-priorities.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-377]: 0377-no-release-waits-on-users-and-release-0-2-comes-next.md
[estimates]: ../research/release-estimates.md
[plan]: ../plan.md

**Context.** On 2026-12-21 release 0.2.0's pages were set to say it is out, for its publishing.
The roadmap then had three releases before 1.0 (0.3, 0.4, 0.5). By [the padded estimates][estimates] of December 4, 1.0 would come
by the end of July 2028. On 2026-12-20 the maintainer asked for 1.0 at the start of summer 2027 and
approved a list of what moves after 1.0. The
list was drawn up from the three kinds of users 1.0 is for:

- high-power fliers leaving OpenRocket and RockSim;
- university competition teams;
- developers who want a library they can plug models into.

They switch for predictions they can trust, an analyzer that explains a bad flight, safety numbers
that never flatter, a modern app with the 3D ghost, and their `.ork` files opening as saved. Every
cut keeps correctness, the validation of shipped physics, and the docs.

**Decision.**

1. **Releases.** Release 0.4's checklist joins release 0.3's ([M10.3][m10-3]), which becomes
   *accuracy, diagnosis and the competition kit*. [M10.4][m10-4] stays as an entry that is met
   when M10.3 is, so the links to it from older records still resolve. Release 0.5 becomes the
   app's beta download ([M10.5][m10-5]): an unofficial build, offered about two months before 1.0,
   so real machines and users can try the app before the release. Its draft waits for the
   maintainer to publish it, as every release does. The app's shell is built once, in M9.1, not
   first as a preview and then again. One release still stands between 0.2 and 1.0; it keeps the
   number 0.3, so the public sequence has no gap.
2. **Release 1.1, the competition season** ([M10.7][m10-7]), first after 1.0: M6.4 airbrakes,
   M8.1 the design assistant, M5.6b and M5.6c (the catalog's parachutes and motor hardware) and
   M6.8 the field kit.
3. **Later, after 1.1:** M9.3 the web app (the desktop app covers 1.0), M3.4 RockSim files
   (OpenRocket converts `.rkt` files), M5.6d more makers, M2.9 the other tools' columns (it moves
   no HPR Sim number) and M6.2e robust mode.
4. **Two first versions.** [M9.2][m9-2] splits in two: M9.2a, the ghost, a time scrubber and one
   camera, for 1.0; M9.2b, terrain, the wind view and the chase, ground and onboard cameras, after
   1.0. [M7.4][m7-4] splits in two: M7.4a, the common faults, for release 0.3; M7.4b, fin flutter
   or fin loss and an airstart failure, after 1.0. Each part keeps M7.4's bars: a seeded benchmark
   of at least 200 faulty flights, top-1 accuracy at least 80% and top-3 at least 95%. M7.4a's
   benchmark draws from the common faults, M7.4b's from the whole library.
5. **Release 1.0** ([M10.6][m10-6]) needs M10.5, M5.6a, M8.2, M9.1 and M9.2a, and one batched
   pass over the open `P-low` wording issues: each fixed or closed with its reason. Until that
   pass, issue cycles skip `P-low` issues but a wrong number.
6. **Kept for 1.0:** M0.13; M1.14's core band, before release 0.3 (its extended band, M1.14h, was
   already after 1.0); the log checks, M2.3c2 and M2.12 to M2.20; flutter and
   the supersonic flights, M2.11 and M2.3c7; M6.3 challenges, M6.6 submission packs and M6.7
   charges; M4.4 bindings; M3.5 and M3.6, RASAero and RocketPy; M5.6a, the basic catalog, and
   M9.1's part picker; the desktop app, M8.2 and M9.1.
7. **Smaller changes.** [M0.7b][m0-7b] no longer waits for M6.8. M0.7c follows M9.1 and M5.6a
   follows M9.0, since release 0.5 is gone. GUI work starts after release 0.3's milestones, not
   0.4's. [The queue][queue] follows all of this.
8. **The estimates** are made again by [the method][estimates] on the new queue: 0.3 by the end of
   September 2027, 1.0 by the end of February 2028 ([the plan][plan]). 0.3 moves two months later,
   since it now holds the competition kit. 1.0 moves five months earlier. The estimate does not
   yet reach the start of summer 2027. Closing that gap is a matter of pace, not scope, and the
   process changes proposed for it are separate from this record.

**What is loosened, and what isn't.** Six *done when*s change, each by this record.

- M10.6 no longer waits on M5.6b, M8.1, M5.6c, M5.6d, M3.4 and M9.3: those move to 1.1 or later,
  each keeping its own *done when*. It needs M9.2a, not all of M9.2.
- M10.3 gains M6.3, M6.6, M6.7, M3.5 and M3.6 from M10.4. Its M7.4 becomes M7.4a, since M7.4's
  rarer causes, fin flutter or fin loss and an airstart failure, move after 1.0.
- M10.4 is met when M10.3 is, so its M6.4, M6.2e and M6.8 leave it.
- M10.5 asks for the app on the desktop only, since the web app moves later, and for M9.2a, not
  all of M9.2. It keeps the whole release checklist, the twelve-flyer study, the acceptance pass
  and the recording.
- M7.4 and M9.2 split in two. M7.4a's benchmark draws from the common faults. M7.4b's draws from
  the whole library at the same bars, and analyzes M7.4a's real flights again.
- M9.2a holds the ghost, a time scrubber and one camera; M9.2b the rest.

No test, tolerance or validation case changes, and M7.4's accuracy bars stand for each half.

**Consequences.**

- The roadmap's [queue][queue] has 60 lines. Release 0.3 is at place 27 and 1.0 at 37.
- Older records that name release 0.4 or 0.5 keep their words. The roadmap's M10.4 and M10.5
  entries say where each went.
- Users who need airbrakes or the design assistant for the 2027–28 competition season get them
  in 1.1, after 1.0, not in 0.4.
