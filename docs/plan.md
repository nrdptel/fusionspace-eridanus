# Plan

Read the order of FusionSpace HPR's releases, what each will include, roughly when each may come,
and how likely each goal is to work out.

**The plan was made on October 6, 2026, from the roadmap as it stood that day.** It goes out of
date as work ships or the roadmap changes. Releases come at product boundaries, not on dates.
The release rows and the paragraph under them were brought up to date on November 24, 2026, when
releases stopped waiting on outside users ([the decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md)).
[Estimates of when each release may come](#when-each-release-may-come) were added the same day
and last made again on December 26, 2026.

> **How far to trust it.** Each goal's outlook here is a judgment, from the work done so far. It's
> based on the roadmap and the validation results as of October 6, 2026. The release estimates are
> guesses from December 26, 2026, padded because work has run long, and not promises. For what
> comes next and in what order, rely on [the roadmap](decisions-and-roadmap.md) instead, and for
> what's done, on a published release.

## In short

Releases come in this order. A release is out once Neer, the project's owner, publishes it.
Release 0.2 came out on December 21, 2026. By
[the padded estimates](#when-each-release-may-come), release 1.0 may come by the end of March 2028.

1. Release 0.1, the simulator.
2. Release 0.2, the flight analyzer.
3. Release 0.3, accuracy, fault diagnosis and the competition kit.
4. Release 1.0, the app.
   - First, a beta download of the app, about two months before release 1.0. It comes once
     [the project's own acceptance pass](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0282-the-project-tests-each-ui-milestone-itself.md)
     is done and any changes it turns up are made.
   - Then release 1.0, once its own acceptance pass is done.
5. Release 1.1, the competition season: airbrakes, the design assistant, the catalog's parachutes
   and motor hardware, and the field kit.
6. Everything else on the roadmap that's software comes after release 1.1.

The order was cut on December 21, 2026 to bring release 1.0 closer
([the cut](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0452-the-1-0-cut-list.md)).
Release 0.3 took release 0.4's checklist, release 0.5 became the app's beta download, and ten
milestones moved after release 1.0.

The one goal that isn't only software, an avionics board built and flown, follows Neer's build
and the launch calendar. So it comes in spring 2027 at the earliest.

## The releases

| release | what it adds | also waits on |
|---|---|---|
| 0.1 the simulator | [Monte Carlo from the command line and Python](decisions-and-roadmap.md#m4-6) ([Monte Carlo](glossary.md#monte-carlo) flies many copies of a flight with its inputs scattered); [logged apogees from real flights](decisions-and-roadmap.md#m2-3c1); [release builds and named fixes](decisions-and-roadmap.md#m10-1) | nothing: it came out on 2026-10-08 ([How a release is built](releasing.md)) |
| 0.2 the flight analyzer | [flight-log importers](decisions-and-roadmap.md#m7-1); [readings and smoothing](decisions-and-roadmap.md#m7-2); [a flight against its simulation](decisions-and-roadmap.md#m7-3): residuals, the log drawn beside its simulation, and drag fitted from the log on the command line and in Python, its intervals' one failing test recorded ([M7.3g ended](decisions-and-roadmap.md#m7-3g)); [a spread beside each flight's apogee](decisions-and-roadmap.md#m2-8) | nothing: it came out on 2026-12-21 ([How a release is built](releasing.md)) |
| 0.3 accuracy, diagnosis and the competition kit | the accuracy campaign from [Mach](glossary.md#mach-number) 0 to 2.5 ([M1.14b to M1.14g and M1.14i](decisions-and-roadmap.md#m1-14)); [logged traces](decisions-and-roadmap.md#m2-3c2); [the fit's second, Bayesian interval](physics/flight-fit.md#the-bayesian-option); [diagnosis of the common faults](decisions-and-roadmap.md#m7-4a); [challenge presets](decisions-and-roadmap.md#m6-3); [submission packs](decisions-and-roadmap.md#m6-6); [ejection charges](decisions-and-roadmap.md#m6-7); [RASAero](decisions-and-roadmap.md#m3-5) and [RocketPy](decisions-and-roadmap.md#m3-6) files | its emulated flyers' pass, then Neer publishing it |
| 1.0 the app | [C and WebAssembly bindings](decisions-and-roadmap.md#m4-4); [the user-interface choice](decisions-and-roadmap.md#m9-0); [the desktop editor](decisions-and-roadmap.md#m9-1); [3D replay of a real flight beside its simulated ghost](decisions-and-roadmap.md#m9-2a); [undo and edits](decisions-and-roadmap.md#m8-2); [a catalog of HPR Sim's own](decisions-and-roadmap.md#m5-6a) | [its beta download](decisions-and-roadmap.md#m10-5) with its acceptance pass and emulated flyers' study, then its own acceptance pass and emulated flyers' pass, then Neer publishing it |
| 1.1 the competition season | [airbrakes](decisions-and-roadmap.md#m6-4); [the design assistant](decisions-and-roadmap.md#m8-1); [parachutes](decisions-and-roadmap.md#m5-6b) and [motor hardware](decisions-and-roadmap.md#m5-6c) in the catalog; [the field kit](decisions-and-roadmap.md#m6-8) | its emulated flyers' pass, then Neer publishing it |
| after 1.1 | the web app, RockSim files, more makers in the catalog, robust optimization, other tools' columns on the scoreboard, the replay's terrain, wind and more cameras, the rarer faults, canards, CAD files, phone apps, accounts, the extended Mach band, motor, parachute and avionics design | see below |

A release is out when Neer publishes it. For the app's beta and release 1.0 it also takes the project's own acceptance
pass, and any changes that pass turns up. No release waits on outside users. From release 0.2 on, each has
an emulated flyers' pass instead: three written personas from public sources, each played by a
reviewer who didn't build the release, try its tasks from its files and guide alone. Two or three
defects planted in a copy measure how much they catch, and a pass that catches none doesn't count.
The app's beta download has a larger study: at least twelve emulated flyers and eight to ten planted
defects. The pass for release 0.2 has run ([the flyers' pass](analyzer-flyers-pass.md)).
Emulated flyers are assumed to be more patient than people and to agree with each other more, so a pass shows whether a careful newcomer can finish the tasks, not
whether flyers want the tool ([the decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md)).

### When each release may come

| release | estimate |
|---|---|
| 0.2 the flight analyzer | out on December 21, 2026 |
| 0.3 accuracy, diagnosis and the competition kit | by the end of October 2027 |
| 1.0 the app | by the end of March 2028 |
| 1.1 the competition season | first after release 1.0 |

Neer's plan aims release 1.0 at the start of summer 2027. The padded estimate is later; closing
that gap is a matter of pace, not of what release 1.0 holds
([the cut](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0452-the-1-0-cut-list.md)).

These are [estimates](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/release-estimates.md), made on December 26, 2026, and not promises. A release still comes out only
when its checklist passes, and none is cut short to meet a date. Each estimate counts the
milestones ahead of its release in [the roadmap's queue](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ROADMAP.md#queue).
It sizes each by the pieces finished milestones have taken and goes at the pace of the 29 days
before the estimate. That time is then padded by judgment, one stretch between releases at a time. The stretch
to release 0.3 is tripled, and the stretch to release 1.0, which holds the app, the newest kind of work,
quadrupled.

The padding is there because work has run long so far. [The log importers](decisions-and-roadmap.md#m7-1)
were planned on October 12 as two pieces of work, each shipped on its own, and took 27 such
pieces. Since November 11, planning reviews have added nine milestones to the queue ahead of release 0.3.
A release that slips moves every later one with it, and the later a release, the more its
estimate may move.

The estimates were made again on November 26, November 28, December 1, December 4, December 21 and
December 26, 2026. The
December 1 update moved four releases later: release 0.3 to the end of July 2027, release 0.4 to
the end of October, release 0.5 to the end of January 2028 and release 1.0, by two months, to the
end of July 2028. Release 0.2 stayed at the end of December 2026.

The December 4 update found every date earlier and moved none of the months:

- Merges sped up from 11.6 a week to 12.8, counted over November 5 to December 3. Most of the
  rise is [the check of the figures' digits](decisions-and-roadmap.md#m0-9g). Its pieces after
  the check's first are smaller, a page or a group of pages each, and nine merged in the
  window's last three days. Seven merged after the December 1 estimate, so the check has 4
  pieces left where that estimate counted 11.
  Each padded date came out one to eight weeks earlier than on December 1 ([the
  estimates](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/release-estimates.md)).
  The work after release 0.2 won't go as fast. At the slower pace every date falls inside the
  month posted. So a month moves earlier only when two rechecks in a row find it earlier.
- A new milestone joined the queue ahead of release 0.3: [the top speed of the fast flights
  against the accelerometer logs](decisions-and-roadmap.md#m2-20). It checks how fast each
  simulator says a rocket flies past 227.7 m/s (747 ft/s). Above that speed a barometer can't
  be trusted to log the climb, and a fin's flutter margin rests on it ([why it was added](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md)).
  It adds about 0.8 week to release 0.3 and every release after it.

The December 21 update follows the cut. Release 0.3 now holds the competition kit too, so it
moves from the end of July 2027 to the end of September 2027. Release 1.0 moves from the end of
July 2028 to the end of February 2028. The merges went faster again, 65 in the 29 days before
December 21, but 17 of them were the digits check's small pieces, which the work ahead won't
share. So the months posted come from the slower pace without them, 48 merges; at the faster
pace, release 0.3 would come about July 3, 2027 and release 1.0 about October 21, 2027
([the estimates](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/release-estimates.md)).

The December 26 update moves both releases a month later. Release 0.3 is now estimated for the
end of October 2027 and release 1.0 for the end of March 2028. Fewer pieces of the roadmap merged
in the 29 days before it: 43, against 48 on December 21, both without the digits check's. Part of
that time went to releases 0.2.1 to 0.2.3 and the defects they fix. The queue itself got shorter:
the bindings for C and JavaScript shipped, and so did the choice of how the app is built.

## How feasible each goal is

| goal | outlook | why |
|---|---|---|
| A simulation library on par with RocketPy | high; mostly done | The physics, staging, pods, Monte Carlo, optimization and Python bindings have shipped. |
| Accuracy: a target of 5% mean apogee error on real flights, at least as good as OpenRocket | medium | Against 12 public real flights, HPR Sim's apogees miss by 8.8% on average ([Accuracy](accuracy.md#real-flights)). Against 60 more real flights from a private collection, rechecked against its catalog, HPR Sim's apogees miss by 12.1% on average (mean absolute) and OpenRocket's by 11.3%. Signed, HPR Sim's are +8.0% above the logs on average and OpenRocket's +6.7%. Neither meets 5%, and HPR Sim is close to OpenRocket ([Accuracy](accuracy.md#real-flights-of-the-private-collection)). On real flights, the inputs limit accuracy too: motors vary in impulse, logged masses are off, the weather is uncertain. Matching OpenRocket is likely; the 5% mean may not hold everywhere. If the campaign stalls, its gaps are written down rather than hidden ([the stopping rule](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0143-the-operating-envelope-and-a-stop-rule-for.md)). |
| Accuracy above Mach 1 | medium | Few real flights go supersonic. Of the 12 public flights, only Andromeda passes Mach 1, reaching Mach 1.019 in the simulation. In the project's private collection of flight logs (not published), 5 of the 42 flights that state a top speed reach about Mach 1 or more, and more may show up when the rest of its logs are read. Flights near Mach 2 are rare. |
| File interop: OpenRocket, RockSim, RASAero, RocketPy | high | OpenRocket's files fly today. The others follow known formats and earlier work. |
| Competition design and submission packs | high | Mostly well-defined calculations from cited models. Testing that each safety number errs the safe way adds work, not risk. |
| Flight forensics: logs, fits, diagnosis | high; medium for diagnosis | Importers and fits are well defined. Diagnosis must name the right fault first for at least 80% of 200 simulated faulty flights; real anomalous flights depend on finding logs of them. |
| The app: editor, 3D replay; the web app after release 1.1 | medium | The code can be built steadily. Whether it is good to use is judged by the project's own acceptance pass on each milestone. |
| Phone apps and accounts | medium | They need an app-store account and a hosting provider, both Neer's choices. Neither is part of release 1.0. |
| CAD files | high for meshes and drawings; medium-low for STEP | Few permissively licensed libraries read or write STEP's exact solids. STEP import may need a licensing decision. |
| Motor design | high for solid motors; medium for hybrids and liquids | Hybrid and liquid design waits first on a decision about US export rules for rocket propulsion. |
| Parachute design and avionics software | high | Each is checked against closed forms, published tables or exact round trips. |
| An avionics board | depends on Neer | It needs a board built, bench-tested and flown beside a commercial flight computer. |

## What only Neer can do

- Publish each release.
- See the app's beta and release 1.0 before they go out. His look never holds up their milestones.
- Choose an app-store account and a hosting provider, when phone apps and accounts come up.
- Decide how US export rules apply, before hybrid and liquid design.
- Build and fly the avionics board.

None of these blocks the work before the app's beta.

## What could change the plan

1. New goals, since the plan covers the roadmap as it stood on October 6, 2026.
2. Bug reports. On that day 96 issues were open, 29 of them high priority. Critical ones come
   before milestone work.
3. Hard milestones growing more than expected. Accuracy, diagnosis and the app are the most
   open-ended.

## What release 1.0 includes, and what comes after

Release 1.0 is the simulator, the flight analyzer, the competition kit and the desktop app. Release
1.1 adds airbrakes, the design assistant, the catalog's parachutes and motor hardware and the field
kit; the web app and the rest of the cut list come after it.
Phone apps, accounts, canards, CAD files and the Mach 2.5–3.5 band come after release 1.0. Motor, parachute
and avionics design come after that, one at a time ([the suite decision
record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0162-the-suite-and-its-releases.md)).
Until release 1.0, HPR Sim flies only commercial solid motors.
