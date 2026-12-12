# What flyers ask of a flight log, and how often

This note asks which kinds of flyer bring a flight log to a tool and what each wants from it, counted four ways:
threads on The Rocketry Forum, posts on r/rocketry, altimeter makers' own support pages with public how-to
articles, and the rules of contests, certifications and records. It serves the emulated flyers' pass
([M10.2b7][m10-2b7]), whose personas may come only from a cited public source ([ADR-377][adr-377] §2).
[The seeds page](flyer-log-questions-seeds.md) holds fourteen such seeds, from a first altimeter to a university
team. Everything was read 2026-12-12. It builds on [the tools note](log-analyzer-tools.md), which says what the
tools do, not what flyers ask. **Inference** marks this note's reasoning.

**In short.**

- **The most common question comes before any analysis: getting the data out.** It is 31 of the 67 forum
  questions found, and 13 of 15 makers answer it. The title rules that found the threads look for words such
  as data and download, so its forum share is inflated.
- **"Why did my apogee miss the simulation" is asked steadily and explained by no maker.** It is 7 of 67 forum
  questions and 3 of 24 on Reddit. No maker's page of 15 takes it up (one advertises the comparison); 5 of 12
  articles do, and two call it frequently asked. NASA Student Launch makes it a deliverable.
- **Whether a charge fired, and when, is the makers' second subject** (7 of 15) and 9 of 67 forum questions.
  Both certifying bodies fail a Level 3 dual-deploy flight whose main opens before its programmed altitude.
- **A drag figure and a certification record are nobody's opening question** (0 in both frames). A drag figure
  from the flight is what rules and articles tell a flyer to want (2 rule sets, 5 of 12 articles). No
  certification level, of six read, asks for a log.
- **The rules add wants beyond the six first listed:** descent rate and landing energy against a limit, a required
  plot and raw file, the peak before the ejection spike, and what a reading means at another temperature.
- **No seed comes from a forum.** The Rocketry Forum's terms bar reuse of its content. This note carries only
  counts from it and from Reddit, and whether those may stay is the maintainer's call.

## How it was read

**Forum frame.** Common Crawl holds 34,544 thread addresses of The Rocketry Forum, 2018 to early 2025 [1]. Four
title rules (device and data words, data and flight words, device and problem words, a simulator word beside a
measured one) matched 202 threads. The opening posts of 201 were read by hand (one page was gone and was
classed by its title), and 46 are a flyer's question about a log or device already flown. Two body rules over
6,210 opening posts cached by an earlier note added 20, and a sample added 1: **67 questions**. Seeded samples,
read by hand, bound what the rules missed (Clopper–Pearson, 95%): 1 of 100 (at most 5.45%) and 0 of 291 (at
most 1.26%) among cached threads no rule matched, and 0 of 92 (at most 3.93%) among threads with no device,
data, simulator or flight word in the title. Another 1,451 threads have such a word and match no rule; none was
read, so 67 is a floor. Each thread counts once, by its main question.

**Reddit frame.** r/rocketry posts for ten search terms came from the Pullpush archive [2]: 2,034 distinct
posts, 2010-07-29 to 2026-10-03. Keyword rules and a title scan picked the posts to read. **24 questions**.
This frame was not sampled for misses.

**Makers and articles.** Fifteen makers' FAQ, support and manual pages [6]–[20] and twelve how-to articles
[21]–[32]. A page counts for a question only where it poses the question or tells the owner how to read, or how
far to trust, that answer. A feature-list mention does not count. No maker's whole site was read: floors too.
The rules are eleven rule sets of eight organizers, cited on [the seeds page](flyer-log-questions-seeds.md).

**Terms.** The Rocketry Forum's terms of service bar using its data or content in commercial, personal or
non-profit projects "in any capacity whatsoever". They license personal use only, with no derivative use, no
downloading beyond page caching and no data-gathering tools [3]. Reddit's user agreement leaves posts with their
authors and bars scraping without Reddit's prior written consent [4]. Common Crawl offers its crawl under its
own terms of use [5]. Until the maintainer decides how the project treats these terms, this note gives counts
only. It names no thread, quotes no post and takes no seed from either site.

## How often each question recurs

| The flyer asks | Forum, of 67 | Reddit, of 24 | Makers, of 15 | Articles, of 12 | Rule sets that state it |
|---|---|---|---|---|---|
| How to get the data out, or into a plot or sheet | 31 | 3 | 13 | 1 | Student Launch, IREC, EuRoC |
| Why the trace spikes, dips or looks odd | 9 | 8 | 4 | 1 | NAR code, Tripoli records |
| Whether a charge fired, and early or late | 9 | 3 | 7 | 2 | Student Launch, both Level 3s, FAR |
| Why the apogee missed the simulation | 7 | 3 | 0 | 5 | Student Launch, IREC, EuRoC |
| Why the radio or GPS track was lost | 3 | 0 | not counted | not counted | none |
| Whether the top speed can be believed | 2 | 3 | 6 | 1 | none |
| Why two devices, or two numbers, disagree | 2 | 0 | 3 | 1 | FAR |
| How fast it came down | 2 | 0 | 2 | 3 | Student Launch, ARC, NAR, Tripoli, FAR |
| What the motor delivered | 1 | 2 | 6 | 1 | none |
| The altitude a contest or record takes | 1 | 1 | 2 | 1 | ARC, IREC, EuRoC, NAR, FAR, Tripoli |
| Whether a tilt trace shows stability | 0 | 1 | not counted | not counted | none |
| A drag figure for the next flight | 0 | 0 | 2 | 5 | Student Launch, ARC |
| How far to trust the altitude (air, vent holes) | not a kind | not a kind | 6 | 3 | ARC, NAR code |
| What record a certification flight needs | 0 | 0 | 0 | 0 | none of six levels |

The forum and Reddit columns sum to 67 and 24. ARC is the American Rocketry Challenge, once TARC. The last
column is this note's reading of the seeds page's rules (**Inference**).

- **Getting the data out.** The forum's 31 are 20 who can't download or decode the beeps and 11 who have a
  file and can't plot or convert it. Thirteen makers document an export [6], [7], [9]–[16], [18]–[20]; one
  gives a nine-page spreadsheet walk-through [11]. The 95% interval on the forum's share is wide (20 of 67:
  19.3% to 42.3%; 11 of 67: 8.5% to 27.5%), and the title rules look for words such as data and download.
- **Odd traces** lead Reddit (8 of 24, 15.6% to 55.3%). Makers explain a spike as a charge firing [13], bad
  readings above Mach as poor static ports [10], and noise as wind or light on a bare sensor [15]. In one
  article an ejection spike makes a peak-reading altimeter report 1,117 ft against about 925 ft [21, pp. 8-9].
- **Charge timing.** The forum's 9 are 6 early or late events and 3 devices that did not fire. Makers answer
  with event marks and voltages [7], [9]–[13], [20].
- **The simulation gap.** One maker's log service lists checking a flight against a simulator's prediction
  among its uses [7]; no maker's page read says why the two differ. *Peak of Flight* 380 calls the question
  "oft-asked" [21, p. 2]; OpenRocket's tutorial calls its own version "a frequently asked question" [28]. The
  first says to check the motor file (two files for one motor moved its result 21%), the weighed mass, the
  weather and the altimeter, and to expect no better than about 10% [21, pp. 3-9].
- **Drag.** Nobody opens with it; it is a stated aim in 3 forum threads (one outside the 67) and 1 Reddit
  post. One article's author calls it the question asked "every year" by contest teams [24, p. 2]. Two makers'
  tools fit one [14], [15]. NAR's Level 3 asks for an estimate before the flight, which is not counted here.
- **The motor.** Six makers report burn time, thrust or impulse [7], [9], [11], [14], [15], [20]; one says its
  tool reads total impulse 15% to 20% low [14, p. 57]. Flyers rarely ask (1 and 2), and no rule set does.
- **Trusting the altitude.** One maker says warm air can make a reported altitude low by 10% or more
  [9, Raven4 p. 12]; another gives about 1% of height per 3 °C away from 15 °C [15]. ARC scores the reading
  uncorrected, and NAR's contest code multiplies it by (273.15 + T)/288.15, T in °C (seeds 2 and 4).
- **Also on makers' pages:** above ground or above sea level (4 makers, 2 articles), nonsense numbers or no
  log at all (4, 0), and this flight beside earlier ones (1, 1).
- **Thin credits.** Eight rest on a short passage (Missile Works, MARSA and Altimeter Cloud twice each, article
  [29] and Eggtimer once), so the cells for charge timing, top speed, two numbers and export could each be lower.
- **Devices named.** Across the forum's 67: Jolly Logic 15, Eggtimer 12, PerfectFlite 11, Missile Works 8, Altus
  Metrum 7, Featherweight 5. Across Reddit's 24: Missile Works 6, Altus Metrum 6, PerfectFlite 3, home-built 3.

## Who brings a log, and how many

| Kind of flyer | What makes it want a log | Size, where published |
|---|---|---|
| School contest team (ARC) | a scored altitude and duration; ten logged test flights asked | 1,107 teams, 2026 |
| Student Launch team | a required plot, raw file, miss, drag figure, descent figures | 39 college, 17 school |
| University team at IREC | an official altitude read offline in 45 minutes; a score | 183 listed for 2027 |
| Certification candidate | no log asked; the failure list (main early, landing speed) | not published |
| Contest or record flyer | a corrected altitude; a peak that is not the ejection | not published |
| Sport flyer | the six questions at the table's top | forum and Reddit counts |

Sources for each row are on the seeds page. No question in either frame asks what a certifier needs.

## What the rules fix about a tool's output

- **Student Launch:** altitude and velocity against time, liftoff through landing; raw data as `.csv` or
  `.xlsx`; limits in feet, ft-lbf and seconds. **IREC:** feet above ground from a commercial barometric altimeter.
- **ARC:** feet as the altimeter shows them, uncorrected. **NAR contests:** meters, temperature-corrected,
  with a data file for a record. **EuRoC:** meters above ground, uploaded the same day beside the simulation.

## What the project can use

Rules and handbooks carry no open license: cite only. NASA's handbook is a US government work. Altus Metrum's
manuals are CC BY-SA 3.0 [10] and OpenRocket's tutorial is CC BY-SA 4.0 [28]; the other makers and articles
state no reuse terms: cite only. Forum and Reddit content stays in the private cache.

## What this suggests

1. **Three personas for release 0.2's pass, one per level.** Seed 3 (a school team with a PerfectFlite log,
   asking when ejection came) starts from the format the analyzer's guide names first. Seed 11 (a Student
   Launch flight lead) asks what `hpr compare` and `hpr fit` address; the fit gives a scale on the simulated
   drag, not a drag coefficient. Seed 8 or 7 (a simulation gap; a Level 3 main and landing) is the solo flyer.
2. **Success criteria can quote a rule's own numbers:** a complete liftoff-to-landing plot and a `.csv`, a
   landing under 35 ft/s (Tripoli Level 1), a main at its programmed altitude, a drag figure and a re-run.
3. **A first task could start at the device,** since getting the data out is the top question. The guide could
   say, per maker, how the file leaves the altimeter.
4. **The comparison and fit guides could open with the flyer's own words,** since no maker's page read says
   why a flight misses its simulation.
5. **A printed altitude could say whether it is temperature-corrected,** since two contests take opposite
   rules. A planted unit defect (feet for meters) matches a real difference between those contests.

## Open questions

- May a forum thread be a persona's cited source, and may counts drawn from the forum stay here? Both are the
  maintainer's call on the terms above. Fourteen seeds drawn from threads and posts wait in the private cache.
- The forum count is a floor, tilted toward file handling: 1,451 threads were not read.
- The Reddit frame's selection can't be re-run: its lists were not kept. Two hand counts with no list were
  dropped: questions set on a certification flight, and requests for other people's logs.
- Certifications, record claims and contest entries a year are not published on the pages read. Tripoli's
  record rules need a member login; only its public page was read.
- Not read: Launch Canada, UKRA, the Australian competition, the Argonia Cup, FAI's 2026 volume, the video of [27].

## Sources

All read 2026-12-12. "PoF" is Apogee Components' *Peak of Flight* newsletter. A page number is the PDF's own.

1. Common Crawl, captures of rocketryforum.com, 2018 to early 2025. https://data.commoncrawl.org/
2. Pullpush, r/rocketry submissions. https://api.pullpush.io/reddit/search/submission/?subreddit=rocketry
3. The Rocketry Forum, Terms of Service Agreement, opening clause and §2.1. https://www.rocketryforum.com/tos
4. Reddit, User Agreement, effective 2026-07-01. https://redditinc.com/policies/user-agreement
5. Common Crawl, Terms of Use, 2024-03-07. https://commoncrawl.org/terms-of-use
6. PerfectFlite, StratoLoggerCF, Pnut, FireFly and DT4U manuals. http://www.perfectflite.com/Download.html
7. Jolly Logic, AltimeterTwo and AltimeterThree user guides. https://jollylogic.com/support/ ; FlightLab FAQ,
   https://flightlab.jollylogic.com/faq.html
8. Estes, altimeter instructions. https://estesrockets.com/cdn/shop/files/2246-Estes-Altimeter-Instructions.pdf
9. Featherweight, Raven4, Blue Raven, Blue Jay and GPS tracker manuals, from https://www.featherweightaltimeters.com/
10. Altus Metrum, *The Altus Metrum System*, https://altusmetrum.org/AltOS/doc/altusmetrum.pdf ; *MicroPeak
    Owner's Manual*, https://altusmetrum.org/AltOS/doc/micropeak.pdf
11. Eggtimer, Quantum 1.09G and Proton 2.01C manuals and its Excel guide. https://eggtimerrocketry.com/home/support/
12. Missile Works, RRC3 and mDACS manuals v1.71. https://www.missileworks.com/downloads
13. Entacore, AIM USB manual, https://downloads.entacore.com/aimusb/Manual.pdf ; AIM XTRA manual,
    https://entacore.com/downloads
14. Silicdyne, Fluctus documentation v1.7b. https://silicdyne.net/resources/docs/fluctus_fulldoc_v1_7b_EN.pdf
15. Altimeter Cloud, support pages and impulse article (2026-10-18, under `/rocketry-news/`).
    https://www.altimetercloud.com/support/
16. FlightSketch, Mini guide. https://flightsketch.com/media/FSMiniGuide3.pdf
17. Big Red Bee, FAQ. https://www.bigredbee.com/pages/faq
18. CATS, manual. https://www.catsystems.io/manual
19. MARSA, MARSA54L user manual, version 1.4, from https://www.marsasystems.com/
20. Multitronix, Mx220 receiver manual rev 4.2. https://www.multitronix.com/kate-3-documents.html
21. PoF 380, 2014-12-16. https://www.apogeerockets.com/education/downloads/Newsletter380.pdf
22. PoF 208, 2008-05-06. 23. PoF 187, 2007-07-03. 24. PoF 303, 2012-01-03. 25. PoF 651, 2025-05-06.
26. PoF 666, 2025-12-02. Each is `Newsletter<n>.pdf` beside [21].
27. Apogee, page of video 473. https://www.apogeerockets.com/Advanced_Construction_videos/Rocketry_Video_473
28. OpenRocket, tutorial on simulation results. https://openrocket.info/tutorials/sim-results.html
29. Harvey Mudd E178, "CD From Post-Boost Flight Data". https://pages.hmc.edu/spjut/AdvRoc/PDF/CDfromPostBoost.pdf
30. E178, Assignment 4. https://pages.hmc.edu/spjut/AdvRoc/Assignments/assign4.md.html
31. "Altimeter Correction to Account for Launch Site Temperature". https://www.nakka-rocketry.net/apogee.html
32. E178, "Flight Data". https://pages.hmc.edu/spjut/AdvRoc/FlightData.md.html

[m10-2b7]: ../decisions-and-roadmap.md#m10-2b7
[adr-377]: ../decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md
