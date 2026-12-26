# ADR-466: Every part past the tube is the rail's aft end, and a run counts its known issues (2026-12-24)

- **Status:** accepted; replaces [ADR-440][adr-440]'s decision 3, which warned of a part past the rail's aft end and left the aft end as it was; amends [ADR-182][adr-182]'s decision 5, which gave the nominal flight's issue warnings alone; replaces [ADR-118][adr-118]'s decision 5, which kept a transport's error as a `String`; keeps [ADR-061][adr-061]'s rule for a covering mass override's center, with the measurement
- **Summary:** Four issues. The rail's travel runs from the aft-most point of every rigid part, so a motor mount past the tube no longer makes the rail-exit speed read high (#1494), and its warning goes. A tube's mass override that covers its parts keeps the center those parts lay out. OpenRocket moves it to the tube's middle: 190 mm (7.5 in) forward or 167 mm (6.6 in) aft on two invented rockets (#1486). `hpr mc` and Python's `MonteCarlo` count each known issue over the scattered flights (#1264). A motor service's address that refuses is asked at most twice, and the message says how to fly without it (#880).

[adr-061]: 0061-what-a-ork-leaves-unsaid-read-as-openrocket.md
[adr-118]: 0118-m5-1b-http-over-the-cache.md
[adr-182]: 0182-hpr-mc-monte-carlo-from-the-command-line.md
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[mass]: ../physics/mass.md#what-a-ork-leaves-unsaid-and-overrides
[note]: ../research/flattering-side-sort.md

**Context.** Four open issues, each on something HPR Sim read or said one way where a flier would
expect another:

- [#1494](https://github.com/nrdptel/fusionspace-eridanus/issues/1494): the rail's travel was measured
  from the aft-most point of the body, its outside parts and its nozzles. A part inside the body that
  sticks out, an aft shoulder with nothing behind it and a fin's tab were left out, though the
  rocket stands on them. So the travel and the rail-exit speed read high. [ADR-440][adr-440] warned
  of it, and left the fix to an increment of its own.
- [#1486](https://github.com/nrdptel/fusionspace-eridanus/issues/1486): on one flight of the private
  collection the two programs weigh a rocket the same and put its center of mass apart.
- [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264): `hpr mc` gave the nominal
  flight's known issues alone ([ADR-182][adr-182] took them to be the design's). A flight that passes a
  speed the nominal one stays under meets others, and nothing said so. The issue's other two items, the warnings themselves, shipped with ADR-431.

- [#880](https://github.com/nrdptel/fusionspace-eridanus/issues/880): ThrustCurve.org's maintainer wrote in
  October that its API may be turned off for a while, limited or put behind a key. A refusal reached the
  user as `http status: N` with advice to check the options, and each further motor asked again.

**Decision.**

1. **The rail's aft end is the aft-most point of every rigid part that has a copy, and of every
   nozzle.** `hpr_sim::rail` takes each placed part's own aft end: a nose's or a transition's with
   its aft shoulder, a fin's with its tab and its swept tip. A parachute, a streamer or a shock cord
   is no aft end, since cloth and cord hold no rocket up. A part with no copies is none either, and a
   rail button with none is no guide. A design with no guides still travels the rail's whole length,
   and #1201 warns of it.
   - *The start height moves with it.* The rocket stands its aft end at the foot of the rail, so one
     that stands on a part starts higher by what that part reaches past the old aft end, with guides
     or without. That is 10 mm on the test design with its mount 20 mm out and its motor 10 mm inside it.
   - *A part drawn past the tube by mistake counts too.* That shortens the travel, so the speed reads
     low, the safe side beside a minimum. The design check `internal_part_past_parent_end` names a
     part inside the body that sticks out, and one wholly outside is refused. No check names a fin's
     tab or a shoulder with nothing behind it.
   - *A rail that ends below the last guide is refused,* as before. The refusal now gives both
     lengths and names what the rocket stands on, so a part drawn far out of place is easy to find.
   - *The warning goes,* with `KnownIssue::PartPastAftEnd` and its detail, since it has nothing left
     to say. #1201's stays.
2. **A covering mass override with no center keeps the center its parts lay out.** An override that
   states what the tube and its parts already weigh moves no part, so it can't move their center.
   Both programs give that center when there is no override. OpenRocket 24.12 puts the override's
   whole mass at the tube's own center (`validation/oracles/openrocket/covering_override.py`):

   | the 1 m tube holds | center of mass with no override, both | override at the drawn mass: HPR Sim | OpenRocket | HPR Sim's from OpenRocket's |
   |---|---|---|---|---|
   | fins, motor mount and a 250 g mass, all aft | 704.3 mm | 704.3 mm | 513.9 mm | 190.4 mm aft |
   | fins and motor mount aft, and a 400 g mass near the top | 378.5 mm | 378.5 mm | 546.0 mm | 167.4 mm forward |

   - *Neither sign can be promised.* With the contents aft, HPR Sim's margin is the smaller of the
     two; with them forward, the larger.
   - *An override heavier than the parts* scales them all, so HPR Sim takes the extra to sit where
     the parts' weight does. The file doesn't say where it is, and the margin can err to the
     flattering side: with 20% over the drawn mass, the extra really 50 mm from the tube's aft end,
     HPR Sim's margin at launch reads 1.20 calibers high with the contents forward and 0.27 high
     with them aft. With the extra 50 mm from the top it reads 0.39 and 1.16 low. A measured balance
     point settles it, entered from the front of what was weighed, with the motor out: a tube's center
     override is measured from the tube's front, not the nose's tip.
   - *The motor isn't in it.* Both programs put the H128W in that tube's mount at 1.103 m, full and
     spent, under every override.
3. **A Monte Carlo run counts each known issue over its flights** (`hpr::issue_counts`). Each
   scattered flight is asked for its issues as `hpr sim` asks a single one. The count has the failed
   flights beside it, each of which may have met the issue, and the one-sided 95% Clopper–Pearson
   bound, as the envelope's flags have. An issue the nominal flight doesn't meet is given with the
   figures of the first flight that does.
   - *#1264's warning is counted as two,* the streamer's and the motor's. A motor's curve flown as
     measured is on nearly every flight, so one count would hide how often the streamer is past its fit.
   - *The JSON keeps `issues`,* the nominal flight's, and adds `issue_counts`.
   - *What it costs.* 16 flights of the committed two-stage design take 3.2 s of processor time, not 2.6 s
     (test build, one Mac), as each flight's upper stage is modeled again to ask for its issues. One stage
     takes 0.2 s either way.
4. **A service that refuses is left alone** (`hpr_net::Client::fetch`). An answer other than a success is
   a typed refusal, with its HTTP status and the wait its `Retry-After` asks for.
   - *Asked again once at most,* and only after a 429 or a 503 that asks for a wait of 10 s or less. Ten
     seconds is a choice: about as long as someone at a terminal will wait before they want to be told.
   - *Then not asked for the rest of the run.* A 401, a 403, a 429, or a 503 with a wait, is about
     every request, so that client sends the server nothing more until the wait is over. A 404, a 410, a
     503 with no wait or another fault is taken to be about one address, and the next is still asked.
   - *A saved copy answers, however old,* marked stale with the reason. With none, the message says who
     refused and why, and names three ways to fly: a bundled motor, the motor's own `.eng` or `.rse`
     file, or the cache with `--offline`.
   - *Nothing old or swapped goes unsaid.* A result made from several answers is stale if any of them is.
     A curve file wanted by its id that a refusal kept from being looked for gives way to another of
     the motor's files, with a warning that names both.
   - *The refusals tested were written by hand* from the HTTP standards. No service can be asked to
     refuse, so what ThrustCurve.org would send isn't known.
5. **#1486 and #1264 close with nothing corrected,** and [the sort of known issues][note] says so:
   #1486 is a difference from OpenRocket and no error in a printed number, and #1264's warning still
   prints.

**Alternatives.**

- **Take OpenRocket's center under a covering override.** Rejected: an override at the drawn weight
  would then move the center by up to a sixth of the rocket's length with no part moved. A margin read
  from it would be a wrong one, and on the rocket with its contents aft, too high.
- **Warn on every covering override with no center.** Rejected: it would print on many files whose
  center is right, and the design page and [the mass page][mass] say what each program does. An override
  that weighs *more* than its parts does deserve a design check that says the margin may read high. That
  is an increment of its own ([#2241](https://github.com/nrdptel/fusionspace-eridanus/issues/2241)).
- **Keep the rail's warning beside the fix,** for a part drawn out of place. Rejected: the design's
  checks name a part inside the body already, and the rail-exit speed now errs low.
- **Try a refused request several times, waiting longer each time.** Rejected: it is what a service
  refuses for, and a flier at a launch is better served by the saved copy at once.
- **Remember a refusal from one command to the next.** Not done: it would need a file of its own, and one
  refused request a command is no load.
- **Re-fly the first scattered flight that meets an issue, for its message.** Not needed: each
  flight's warnings are in hand as it lands, and the lowest index is kept whatever order the threads
  finish in.

**What it leaves out.** No measured launch checks the rail-exit speed. A rocket standing on its fins'
swept tips or on a rail's stop is flown from its aft-most point all the same: a standoff that holds it
higher is the reader's to take off the rail's length. #1486's private flight is explained by the rule
and not proved by it.
