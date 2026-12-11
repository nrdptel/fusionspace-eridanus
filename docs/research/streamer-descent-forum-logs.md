# Streamer drogues in forum logs: what the Rocketry Forum's archived threads hold

Issue #1264 asks which way HPR Sim's default streamer curve errs above its fitted area, and [large streamer
descent](large-streamer-descent.md) found nothing measured between 0.161 and 7 m². It named six Rocketry Forum
threads that refuse plain fetches. This note reads what the forum's archived copies hold: each post that gives a
streamer drogue's size, the rocket's mass and its descent rate, against the parent note's three readings. They are
the **held curve** (Carruthers and Filippone's eq. 1, C_D = 0.405 AR^−0.494, held at any area above 0.075 m²), the
paper's **trend** (the held curve × (S/0.075 m²)^−0.326) and **appendix C** (OpenRocket's eq. C.6, on the fabric).
C_D is on the one-side planform S = w·l, AR is l/w, a predicted speed is the streamer's alone as HPR Sim flies it,
air is ISA at 0 to 1,500 m unless stated, and **Inference** marks this note's own arithmetic.

**In short: no forum post that a plain fetch or a public archive reaches gives a logged streamer-drogue descent
with the streamer's size and the rocket's mass, so #1264's sign is still unmeasured by a log in the band. The one
near-case, a 24 in × 24 ft streamer on a 50 lb rocket whose main opened at 100 to 110 ft/s, says the held curve
reads too gentle, as the parent note leaned: its streamer alone would carry more drag than the whole fall did.**

- **Reach.** The forum answers 403 and the Wayback Machine lists none of it, but Common Crawl's index files reach
  34,544 archived threads from 2018 to 2025, at most about a fifth of the forum. Of the six named threads only
  134452 (drogueless rates) is there, with no streamer in it; the other five are in none of 127 crawls.
- **Searched:** 111,911 archived posts in the 6,498 threads whose titles hold one of 32 words on recovery,
  flights, logs or builds, then Reddit, an Australian forum's archived topics and a public altimeter-log site.
- **One near-case and two rules of thumb, one sign.** At 0.63, 4.46 and 6.97 m² (all AR 12) the held curve is the
  nearest reading in streamer-only speed, 4.5% to 28% slow, yet, if each stated mass is the falling mass, the only
  one that can't fit: its streamer alone carries 1.10 to 1.93 times the C_D of the whole stated fall. The trend
  and appendix C read 1.25 to 2.2 times fast, and fit if the airframe carried 0.6 to 3.7 times the streamer's
  drag. All three posts are one builder's statements, of unstated method: a lean, not a measurement.
- **The airframe can outweigh a small streamer.** Falls without a drogue reported in the forum carry from under
  0.02 to 0.21 m² of drag area on 0.5 to 3.5 kg rockets, most with the main still bundled, against 0.033 m² for a held
  6 × 72 in streamer. HPR Sim leaves the airframe out, so a small streamer's descent can read up to 2.7 times
  fast, whatever the streamer's own error. One logged fall carried about half the recovery page's level high end.

Confidence: high that the archived copies searched hold no complete case; medium on the sign at several square
meters; low on the size (one unlogged speed). It moves #1264's warning ([M10.2b16, recovery warnings][m10-2b16];
[ADR-414][adr-414]) and the streamer rows of [M2.12, descent rates against the logs][m2-12] ([ADR-338][adr-338]).

## 1. What reaches the forum

| route, tried 2026-12-10 | answer |
|---|---|
| the forum by curl, with a browser's user agent too, or another plain fetch | HTTP 403 |
| the Wayback Machine: index, replay, availability API | no captures listed; replay 403; the API an upstream 403 |
| archive.ph; arquivo.pt | a CAPTCHA page; none of the six (2 forum thread pages in all) |
| index.commoncrawl.org | HTTP 504 or a dropped connection on many tries; it answered on others |
| Common Crawl's own index files on data.commoncrawl.org, by HTTP range requests | works |

The working route, per crawl: a binary search of `cluster.idx` for the key `com,rocketryforum)/`, range fetches of
the matching `cdx-NNNNN.gz` blocks, then each page's WARC record. Every forum page cited here was read that way.

- **The six threads**, in all 127 crawls from CC-MAIN-2013-20 to CC-MAIN-2026-47, under their current addresses
  and the older `showthread.php` forms: only 134452, 21 index lines at 15 times from 2017-12-13 to 2021-12-01.
  Thread 80115, found where expected, served as a positive control.
- **The whole forum**, listed from 86 crawls (2018 to 2026): 60 hold a status-200 thread page, CC-MAIN-2018-26 to
  CC-MAIN-2025-13; six later ones list only the forum's 403s, and the 2026 crawls read list none. 183,670 index
  lines give 34,544 thread addresses with a status-200 capture, 34,524 ids, the highest 190,863: at most about a
  fifth of the forum (**Inference**).
- **Attachments** (the plotted logs): the forum answers 403, and Common Crawl holds none in the two crawls checked.

## 2. The six named threads

- **134452, "Please Post Your Drogueless Descent Rates Here"**: 26 posts, May 31, 2016 to December 5, 2017, the
  same 26 in a 2018 copy. "Streamer" appears twice, both for a chute: a reefed chute that "may act as a pseudo
  streamer" (#2) and a folded 48 in chute called a "semi-streamer" (#25). Its rates bound the airframe (section 5).
- **167944, 47427, 91533, 159022 and 13882** are in no crawl under any address. Search-engine excerpts hint at
  what they hold (Open questions); none was read, so none is used.

## 3. The forum's other threads, and other places

- **Filter:** titles holding any of 32 words (streamer, drogue, descent, dual, Mylar, ripstop, recovery, chute,
  flight, launch, cert, altimeter, GPS, fps, report and others): 6,498 threads, 7,490 pages, 7,416 parsed,
  111,911 posts. The 28,046 archived threads titled otherwise were not read.
- **Scans:** three pattern scans (a streamer with a speed; a streamer drogue with a logger or a size; a streamer of
  0.09 m² or more) flagged 78 threads; every matching passage was read, and 20 threads whole. A looser pass in a
  separate check found 73 posts in 62 threads naming a streamer and a speed, and 5 posts with a streamer's size, a
  mass and a speed: none a complete case in the band.
- **Found:** no complete case. Four posts give a streamer's size and a mass but no rate (0.23 to 20.7 m², AR 10
  to 322, 2.5 to 14.5 kg); one gives two rockets' masses and rates under a visibility streamer of unstated size
  (section 5); one gives a 2 × 40 in streamer's stated 25 to 30 ft/s with no mass, below the band; others give a
  size alone.
- **Elsewhere:** Reddit via the Arctic Shift archive (r/rocketry posts naming a streamer 35, a drogue 92, a descent
  76; 12 r/modelrockets comments): one plan, an 8 × 80 in drogue on 20 lb, no flight result. The Australian
  Rocketry forum's Wayback copies, 154 of 314 topics: five name a streamer, none with a rate. Altimeter Cloud's one
  streamer flight is a low-power model with no streamer size. 23 web searches surfaced the same threads.

## 4. The near-case and the same builder's sizing rules

One builder wrote all three. The near-case gives the speed at which a main was opened under the streamer; the two
rules are expected rates for another poster's rocket. Each percent is the streamer-only speed predicted against
the stated one, over both masses and 0 to 1,500 m; the held C_D is 0.119 in all three. No post names the fabric,
so appendix C takes 1.1 to 1.9 oz/yd² ripstop, 37 to 64 g/m² (**Inference** throughout).

| post, streamer | S, m² | mass, kg | stated, m/s | held | trend | appendix C |
|---|--:|--:|--:|--:|--:|--:|
| 138110 #28, 24 in × 24 ft | 4.46 | 20.4 to 22.7 | 30.5 to 33.5 | −26% to −7.5% | +44% to +80% | +41% to +111% |
| 135034 #13, 30 in × 30 ft | 6.97 | 15.9 to 20.4 | 22.9 to 24.4 | −28% to −6% | +51% to +96% | +39% to +116% |
| 134794 #10, 9 in × 9 ft | 0.627 | 0.85 | 15.2 | −11% to −4.5% | +25% to +35% | +54% to +99% |

- **The near-case** (#28, January 4, 2017): "I've blown mains at 100-110 FPS without issue. That was a 50-pounder
  on a 24" x 24' streamer". Not stated: how the speed was found, the fabric, the site, and whether 50 lb is the
  falling mass (22.7 kg) or the liftoff mass (20.4 kg if about 5 lb of it burned; **Inference**).
- **The rules:** a 30 in × 30 ft streamer would "put you 75-80 FPS" for the opening post's 35 to 45 lb rocket, and
  a "9 x 9 streamer" gives "right around a 50 FPS descent rate" for about 30 oz, read as 9 in × 9 ft (**Inference**).
  The 30 oz is the asker's estimate before the build, for a J motor whose spent case it may leave out.
- **Why the held curve can't fit them:** the whole fall's drag area, 2mg/(ρv²), is 0.29 to 0.45 m² in the
  near-case, but the held curve's streamer alone carries 0.53 m². The rules give 0.43 to 0.72 against 0.83 m², and
  0.059 to 0.068 against 0.074 m². An airframe can only add drag, so if each stated mass is the falling mass, the
  held curve reads too gentle whatever the airframe did: by at least 7.5% in speed in the near-case and 6% on the
  30 ft rule. The 9 ft rule's 4.5% is a margin 10% more falling mass would erase (**Inference**).
- **The trend and appendix C fit** if the airframe carried 1.1 to 2.2 (the trend) or 1.0 to 3.5 (appendix C)
  times the streamer's drag in the near-case, 0.9 to 3.7 times on the 30 ft rule and 0.6 to 3.0 times on the
  9 ft rule. Section 5's falls make that possible; nothing here measures how the airframe hung (**Inference**).

## 5. The airframe: what drogueless falls carry

HPR Sim leaves the airframe's drag out under a deployed device and prints a second landing with it level, C_D 1.2
on length times largest diameter, a stated high end ([recovery: what the airframe's own drag would
add](../physics/recovery.md#airframe-drag)). Falls in the forum, C_D·A = 2mg/(ρv²), ρ 1.058 to 1.225 kg/m³:

| post | mass, as stated | main, instrument | rate, ft/s | C_D·A, m² |
|---|---|---|--:|--:|
| 134452 #9 | 17 oz (0.48 kg) without motor | bundled; AltimeterThree, 1,319 ft in 32 s | 41.2 | 0.049 to 0.057 |
| 134452 #26 | 1,400 g dry; 1.78 m, 57.5 and 39.5 mm sections | bundled; AltimeterThree | 63 | 0.061 to 0.070 |
| 134452 #3 | about 40 oz (1.13 kg) loaded, 4 in | bundled; not stated | 40 to 45 | 0.097 to 0.141 |
| 134452 #25 | 5.0 lb (2.27 kg) | held folded; not stated | 52 | 0.145 to 0.167 |
| 134452 #11 | 36.3 to 40.8 oz (1.03 to 1.16 kg), falls level, spins | bundled; AltimeterThree | 33 | 0.163 to 0.212 |
| 135693 #8 | about 4 lb (1.81 kg) after burnout | bundled; AltimeterThree | about 43 | 0.169 to 0.196 |
| 135693 #8 | about 7 lb (3.18 kg) after burnout | bundled; not stated | 66 | 0.126 to 0.145 |
| 134452 #21 | 2.90 to 3.48 kg | bundled; not stated | over 150 | under 0.022 to 0.031 |
| 134452 #26 | the same rocket, never deployed | AltimeterThree | 130 to 190 | under 0.014 to 0.017 |

- **It spans more than 15 times,** from under 0.014 m² for a rocket that never deployed and was still speeding up
  (nose first, its poster guesses; 0.007 to 0.008 at its 190 ft/s impact) to 0.21 m² for a booster falling level
  and spinning. The 135693 rockets also trailed a small visibility streamer. All **Inference**.
- **Against a small streamer:** a held 6 × 72 in streamer carries 0.033 m² (the parent note's example, 1.5 kg).
  The bundled falls of 0.48 to 2.27 kg carried 0.049 to 0.21 m², 1.5 to 6.4 times that. An airframe dragging so
  under the streamer would make the streamer-only descent read 1.6 to 2.7 times fast, by √(1 + A_airframe/A_streamer)
  (**Inference**). How an airframe hangs under a streamer rather than falling free is not measured here.
- **The level high end against one log:** #26's 1.78 m by 57.5 mm gives 0.123 m² at C_D 1.2. Its logged fall
  with the main bundled carried 0.061 to 0.070 m², 0.49 to 0.57 of it, bundle included (**Inference**).

## 6. The sign, with the parent note's cases

Above 0.075 m², the held curve ties with the trend on the two drops (held −16% and +20% in C_D, the trend −25%
and −6%) and is the nearest reading in streamer-only speed on the three forum cases (4.5% to 28% slow) and OMEN's
log (−6% to +16%). The near-case and the 30 ft rule add a sign the airframe can't reverse, if their masses are the
falling masses: too gentle. The trend fits them only with a large airframe share; at OMEN, whose airframe carried
about a tenth of the drag, it carried 4 to 5 times too little. The parent note's band for a 6 × 72 in streamer on
1.5 kg (held 9% fast to 40% slow) stands.

## What this suggests

- **#1264's warning** ([M10.2b16][m10-2b16]) can keep the parent note's sign for the default model, too gentle
  above 0.075 m², now with a builder's stated main-opening speed at 4.46 m² and two rules of thumb that agree.
- **M2.12's streamer-drogue rows** ([M2.12][m2-12]): for a small streamer the airframe HPR Sim leaves out can
  matter more than the streamer's own C_D: up to 2.7 times in speed for a 6 × 72 in streamer, against up to 40%
  for its C_D. A log signs the streamer's own error one way only: too gentle, where the modeled streamer alone
  outweighs the logged fall, as here. A too-fast reading can be the airframe's.
- **The recovery page's airframe example** could cite #26: one logged fall at about half the level high end.
- **A route for forum research:** Common Crawl's index files, read by range requests, reach 34,544 archived threads.
- **What would settle the band** is unchanged: a logged streamer drogue with its size and the falling mass, or the
  parent note's tow or high drop of a 6 × 72 in streamer at 20 to 35 m/s.

## Open questions

- **The five uncaptured threads, the forum's search and its attachments** need a browser, as do 31 post ids seen
  only in search snippets (thread 162320 among them). Excerpts, unread and unused here, put in 91533 a 5 in × 6 ft
  Mylar streamer on a 14 lb, 5.5 in rocket at a "measured" 60 fps: a fall with 10 to 14 times the streamer's drag
  area, if it holds (**Inference**). Another gives a 24 in × 25 ft streamer at about 60 fps, no mass, thread unsure.
- **Not finished:** 160 of the 314 Australian topics; r/rocketry's comments (the search timed out); two crawls'
  thread lists (CC-MAIN-2026-25 failed twice; CC-MAIN-2024-38 read empty between full neighbors).
- **The near-case:** whether 100 to 110 ft/s came from a log, and whether 50 lb was the falling mass.

## Sources (all read 2026-12-10; forum posts and archive copies cite only, cached in the private refs)

1. The Rocketry Forum, "Dual Deployment Main Deployment Descent Rate Question", post #28 (Coop, January 4, 2017),
   https://www.rocketryforum.com/threads/138110/; Common Crawl CC-MAIN-2024-22, capture 20240519122503.
2. The Rocketry Forum, "Recommended drogue sizing", posts #1 (the asker) and #13 (Coop), July 1, 2016,
   https://www.rocketryforum.com/threads/135034/; CC-MAIN-2021-21, capture 20210517220402.
3. The Rocketry Forum, "L2 streamer for drogue", posts #1 (the asker, June 19, 2016) and #10 (Coop, July 1, 2016),
   https://www.rocketryforum.com/threads/134794/; CC-MAIN-2020-40, capture 20200922001016.
4. The Rocketry Forum, "Please Post Your Drogueless Descent Rates Here", posts #2 to #26 (May 31, 2016 to December
   5, 2017), https://www.rocketryforum.com/threads/134452/; CC-MAIN-2021-49, capture 20211201094812, against
   CC-MAIN-2018-17, capture 20180420030512.
5. The Rocketry Forum, "Harness set up for a Jolly Logic Chute Release", post #8 (Howie, February 23, 2017),
   https://www.rocketryforum.com/threads/135693/; CC-MAIN-2021-17, capture 20210423022457.
6. The Rocketry Forum, partial cases: threads 153837 #4 (CC-MAIN-2020-50), 155287 #9 and #13 (CC-MAIN-2020-10),
   11094 #27 (CC-MAIN-2021-21) and 5263 #26 (CC-MAIN-2023-14), each at https://www.rocketryforum.com/threads/<id>/
7. Common Crawl: the crawls, https://index.commoncrawl.org/collinfo.json; index and WARC files under
   https://data.commoncrawl.org/; terms, https://commoncrawl.org/terms-of-use (a limited permission to use).
8. Arctic Shift's Reddit archive, https://arctic-shift.photon-reddit.com/api/; the Australian Rocketry forum
   (ausrocketry.com) through the Wayback Machine; Altimeter Cloud, https://altimetercloud.com
9. A. C. Carruthers and A. Filippone, "Aerodynamic Drag of Streamers and Flags", *J. Aircraft* 42(4), 2005, eq. 1;
   OpenRocket Technical Documentation v13.05, appendix C, eq. C.6; both as read in
   [large streamer descent](large-streamer-descent.md), which also holds OMEN and the two drops.

[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-414]: ../decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m10-2b16]: ../decisions-and-roadmap.md#m10-2b16
