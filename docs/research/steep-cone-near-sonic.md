# A sharp cone's normal-force slope near its sonic angle

This note asks how far a sharp cone's measured normal-force slope departs from Stone's first-order theory as the cone
nears the half-angle at which its surface flow turns sonic, and where Convair's 1955 cone tests can be read. HPR Sim's
shock-expansion march refuses a tip whose surface flow is subsonic, so its cone table serves each angle right up to
the sonic angle; a table extended past 30° ([#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121), among
[M1.14d](../ROADMAP.md)'s first items) needs to know how far short of that edge the theory holds. It builds on
[a sharp cone's normal force past 30°](steep-cone-normal-force.md), whose one near-sonic point read 8% low. Read
2026-12-17, before [ADR-489](../decisions/0489-a-shape-the-march-cant-turn-costs-its-own-share.md), which reads a tip no closer than 2° to that angle; **Inference** marks this note's arithmetic. Slopes are per radian on the base area at α → 0; Δs is the
half-angle minus the sonic angle (negative: short of it), Δd the detachment angle minus the half-angle; theory: [S].

**In short: 1.6° to 5° short of the sonic angle, measured slopes sit −3% to +5% from Stone's theory, as they do far
from it; every point placed within 0.7° of it reads low, by 8% to 26%; past it a steep cone loses up to half its slope.
A table run to the sonic angle overstates the slope there, the conservative side for a stability margin. Convair's
report itself was not found.**

- **Convair's ZA-7-017** (June 16, 1955) was found on none of NTRS, the Internet Archive, HathiTrust, OSTI or the San
  Diego Air & Space Museum's catalog; DTIC's search was offline (§1). Its 17 readings 4.8° or more short of the sonic
  angle sit −1.4% to +2.4% from theory.
- **Short of the sonic angle** (§2): eight points 1.6° to 4.9° short (10° to 50°, Mach 1.16 to 6.83) read −3% to +5%;
  three 0.6° to 1.7° short, −19%, −4.6% and +9%; the four 0.7° short or closer, all 8% to 26% low.
- **Past it, shock attached** (§3): 10° to 25° cones lose 0% to 7% up to 1.6° past; 30° to 50° cones 11% to 53%.
- **Distance from detachment orders the fall** (§4, **Inference**): every point under 3° from detachment reads 13% to
  53% low, every point 5° or more from it within ±5%. Stone's slope stays smooth there; no source sizes the causes.
- **For a table** (§5): 2° short of the sonic angle is 34.6° at Mach 2, 40.8° at 2.5 and 46.7° at 3.5. Today's 30°
  column already serves a tip within 2° of sonic from Mach 1.67 to 1.76; just below, Convair's 30° cone read 11% low.

**How sure:** moderate. 27 points near the sonic angle from six reports, most read off figures to ±2% to ±5%; six of
the eight within 1.7° short of it are 50° cones, and the two between 30° and 45° in HPR Sim's core band are both 40°.

## 1. Convair's ZA-7-017: where it was looked for, and what is known of it

- **Its title:** *Sharp and Blunted Cone Force Coefficients and Centers of Pressure from Wind Tunnel Tests at Mach
  Numbers from 0.50 to 4.06*, Convair, San Diego, June 16, 1955, by W. J. Geudtner Jr. ([1] p. 16).
- **Searched 2026-12-17, no copy:** NTRS (0 hits); DTIC (public search offline, site search empty, no AD number in any
  replot for a Wayback path); Internet Archive and HathiTrust full text (14 and 23 hits, all citing documents or stray
  OCR); OSTI (only Foster [9]); the San Diego Air & Space Museum's ArchivesSpace (0). Its Convair finding aid on the
  Online Archive of California refused automated reads, so it is unchecked.
- **The test, from the replots.** Sharp and blunted 20°, 30° and 40° cones, nose bluntness 0, 0.4 and 0.6; 3-in.
  models in JPL's 20-in. tunnel at Mach 1.33, 1.97, 2.79 and 4.06, 11.25-in. models in WADC's 10-ft transonic tunnel
  at 0.85 and 1.00 ([1] Table 1 p. 2). A 1965 survey also marks runs near Mach 0.47, 0.75, 1.01 and 1.59 ([7] Table I
  Part A p. 64). No replot gives the balance, the tip's sharpness or the model length.
- **Reynolds numbers as printed:** 0.0246, 0.0206, 0.0146 and 0.0072 × 10⁶ per inch at Mach 1.33 to 4.06 ([1] Table
  1), 74,000 down to 22,000 on the diameter (**Inference**). JPL's own runs in the same tunnel read 0.317 to 0.327 ×
  10⁶ per inch, so a units slip can't be ruled out; if real, a thick laminar layer would lower the slope (size unknown).
- **How the replots were made.** JPL's Fig. 4(a) plots per-degree symbols at Convair's four Mach numbers and at two
  more, near 1.6 and at 2.34 ([1] p. 5; read ±0.02 per radian). Owens's Fig. 7 draws curves only; his cross-plots at
  Mach 1.30 to 4.00 are read off them, faired to ±0.04 ([2] pp. 3, 4, 14; Figs. 19 to 23 pp. 26 to 30). Muraca [8],
  Foster [9] and Goodyear [10] replot the curves; none tabulates a number.
- **Far from sonic it matches theory.** All 17 readings 4.8° or more short of the sonic angle (20° from Mach 1.50, 30°
  from 1.97, 40° from 2.75, both replots) sit −1.4% to +2.4% from theory, mean +0.4%: the size of the read error.

## 2. Points short of the sonic angle

Measured against Stone's theory, nearest the sonic angle last. "7 × 7" and "14 × 14" are Owens's two tunnels, in
inches. Campbell's slopes are read from TN D-4719's replot ([3] Fig. 10 p. 39, ±0.0003 per degree).

| Source | Cone | Mach | Δs, ° | Δd, ° | Measured | Stone | Difference |
|---|---|---|---|---|---|---|---|
| Hamner and Leff, correlation [6] | 10° | 1.2 | −4.2 | 9.5 | 1.92 | 1.832 | +4.8% |
| Convair, both replots [1, 2] | 40° | 2.75 to 2.79 | −4.9 | 8.0 | 1.147 to 1.150 | 1.138 | +0.8% to +1.0% |
| Penland, replotted in [5] | 50° | 6.83 | −3.7 | 5.9 | 0.84 to 0.85 | 0.833 | +1% to +2.4% |
| Hamner and Leff, correlation [6] | 33° | 2.0 | −3.6 | 7.7 | 1.295 | 1.317 | −1.7% |
| Owens, 7 × 7 [2] | 25° | 1.58 | −2.6 | 7.7 | 1.506 | 1.493 | +0.9% |
| Owens [2] | 10° | 1.16 | −2.3 (−0.8 to −3.7) | 7.4 | 1.920 | 1.830 | +4.9% |
| Owens, 14 × 14 [2] | 50° | 4.96 | −2.1 | 4.4 | 0.872 | 0.835 | +4.5% |
| Campbell [4] | 50° | 4.63 | −1.6 | 4.0 | 0.814 to 0.848 | 0.836 | −3% to +1% |
| Owens, 14 × 14 [2] | 50° | 4.45 | −1.25 | 3.7 | 0.911 | 0.837 | +9% |
| Owens, 7 × 7 [2] | 50° | 4.39 | −1.1 | 3.6 | 0.682 | 0.838 | −19% |
| Convair, JPL's symbol [1] | 40° | 2.34 ± 0.05 | −0.6 to −1.7 | 4.2 to 5.2 | 1.079 | 1.131 | −4.6% |
| Campbell and Howell [3] | 40° | 2.30 | −0.7 | 4.3 | 1.04 | 1.131 | −8% |
| Owens, 14 × 14 [2] | 50° | 4.00 | −0.25 | 2.8 | 0.736 | 0.843 | −13% |
| Campbell [4] | 50° | 3.95 ± 0.05 | −0.1 ± 0.1 | 2.7 | 0.636 to 0.659 | 0.844 | −22% to −25% |
| Owens, 7 × 7 [2] | 50° | 3.89 | +0.04 | 2.5 | 0.627 | 0.846 | −26% |

- **The tests.** Owens: sharp 10°, 13.32°, 25° and 50° cones, 3.00 in. across in MSFC's 14 × 14-in. trisonic tunnel at
  1.2 to 2.2 × 10⁶ on the diameter, 1.50 in. in the 7 × 7-in. at 0.14 to 0.53 × 10⁶, on a sting balance whose housing
  sat aft of the base in the small tunnel; slopes linear to about ±4°; near-sonic Mach numbers read ±0.03 ([2] Table
  I p. 2, pp. 3, 4; Fig. 1 p. 8). Campbell: an 8.0-in. sharp 50° cone in Langley's 4-ft Unitary Plan tunnel at 2.0 ×
  10⁶, Mach ±0.05 ([4] pp. 3, 4; Fig. 1 p. 10). Campbell and Howell: a 4.80-in. 40° cone in the same tunnel at 0.8 ×
  10⁶ [3]. Penland's Mach 6.8 air points are as TN D-3201's Fig. 7 plots them ([5] p. 40). Hamner and Leff's cone-alone
  values are its ref. 3's, a 1964 Lockheed correlation it does not detail ([6] p. 12); its own slopes are fitted over
  ±4° at 3 to 10 × 10⁶ per foot (pp. v, 4, 6). Its 40° value at Mach 2.0 equals Convair's (Fig. 7).
- **Convair's 40° fairing.** Owens's curve between Mach 1.97 and 2.79 reads −16% at 0.1° short, −7.2% at 1.2°, −4.5%
  at 1.6°, −2.8% at 2.0°, −1.1% at 2.7° and +0.4% at 4.0° ([2] Fig. 7; read ±0.01). At Mach 2.34 it runs 3% below
  JPL's one 40° symbol, meeting it only within that symbol's ±0.05 in Mach, which no table lists: a fairing, not data.
- **Two tunnels, one cone.** Near sonic, at matched Mach numbers, Owens's 7 × 7 reads 0.07 to 0.21 below his 14 × 14 on
  the same 50° shape (**Inference**), at a tenth the Reynolds number with the balance housing aft; neither is sized. The
  14 × 14's +9% at 1.25° short is the only reading near sonic more than 5% above theory, the flattering side.
- **Owens's slender cones read high everywhere:** +3.3% to +4.9% at 10° and +1.0% to +5.2% at 13.32°, Mach 1.47 to 1.99
  ([2] Fig. 7), so his +4.9% near sonic is his bias, not a near-sonic effect (**Inference**).

## 3. Past the sonic angle, with the shock still attached

| Source | Cone | Mach | Δs, ° | Δd, ° | Measured | Stone | Difference |
|---|---|---|---|---|---|---|---|
| Hamner and Leff, correlation [6] | 10° | 1.1 | +0.9 | 3.7 | 1.82 | 1.823 | −0.2% |
| Convair, JPL [1] | 20° | 1.33 | +0.45 | 5.0 | 1.568 to 1.583 | 1.590 | −1.4% to −0.5% |
| Owens [2] | 25° | 1.47 | +0.6 (−0.3 to +1.6) | 4.7 | 1.385 | 1.482 | −6.6% |
| Owens [2] | 13.32° | 1.15 | +1.5 (+0.1 to +3.1) | 3.5 | 1.672 | 1.740 | −3.9% |
| Convair, Owens's fairing [2] | 20° | 1.30 | +1.6 | 3.9 | 1.524 | 1.586 | −3.9% |
| Convair, JPL [1] | 30° | 1.57 to 1.67 | 0 to +2.6 | 2.4 to 4.8 | 1.222 | 1.372 to 1.376 | −11% |
| Owens, 7 × 7 [2] | 50° | 3.60 | +0.9 | 1.7 | 0.571 | 0.858 | −33% |
| Owens, 14 × 14 [2] | 50° | 3.48 | +1.4 | 1.3 | 0.540 | 0.867 | −38% |
| Maddalon, helium [5] | 50° | 20.3 | +1.9 | 0.6 | 0.444 | 0.940 | −53% |
| Owens, 7 × 7 [2] | 50° | 3.26 | +2.3 | 0.5 | 0.456 | 0.907 | −50% |
| Convair, both replots [1, 2] | 40° | 1.97 | +3.9 | 0.25 | 0.725 to 0.733 | 1.198 | −39% |
| Convair, Owens's fairing [2] | 30° | 1.50 | +4.7 | 0.56 | 1.106 | 1.382 | −20% |

- Maddalon's 2.0-in. 50° cone ran in Langley's 22-in. helium tunnel ([5] pp. 1, 5; Table I p. 16; theory at γ 5/3,
  unchecked); it offers "the onset of shock detachment" as a possible cause of its low 50° and 60° slopes ([5] p. 8).
- A cone past its sonic angle is refused by HPR Sim today, so these rows bound what a table run past it would cost.

## 4. What orders the fall, and what theory does there

- **Stone's slope is smooth through the sonic angle.** At Mach 2 it falls from 1.3989 at 30° to 1.1696 at 40°, 3.4°
  past sonic; on a 50° cone it is 0.835 at Mach 4.96, 0.846 at 3.89 (sonic) and 0.907 at 3.26, 0.5° short of
  detachment, rising as the data fall ([S], **Inference**). Sims's tables, meant to start a characteristics solution,
  stop where the conical field stops being fully supersonic ([11] p. 1); he states no failure of the theory there.
- **Distance from detachment sorts the points better than distance from sonic** (**Inference**, §2 and §3 rows): Δd
  under 3°, nine points, all 13% to 53% low; 3° to 5°, ten points, −19% to +9% (Convair's 30° cone, 2.4° to 4.8°,
  −11%); 5° or more, seven points, −1.7% to +4.9%. So slender cones at Mach 1.1 to 1.5, whose detachment sits 4.6° to
  5.5° past the sonic angle, barely notice it; 50° cones near Mach 4, with 2.5° between the two, collapse.
- **Why, by the sources' own account.** Once the flow behind the shock is subsonic, the shoulder's low pressure acts on
  the cone's aft part ([6] p. 9, where agreement near that limit "is poor"), and the downstream field "influences the
  entire shock" ([2] pp. 6, 7). TN D-3201 ties its anomalies to a subsonic field between shock and body once θ + α
  passes 50° to 60° ([5] p. 7). Over a ±4° fit the windward side nears detachment once α nears Δd, and a flight at that
  α does the same (**Inference**).
- **Other causes:** low Reynolds number or an aft balance housing reads lower (§2); 0.8% to 3.6% blockage, sign unknown.

## 5. What it gives a cone table (Inference)

| Mach | 1.5 | 1.7 | 1.76 | 2.0 | 2.25 | 2.5 | 3.0 | 3.5 |
|---|---|---|---|---|---|---|---|---|
| Sonic angle, ° | 25.3 | 30.7 | 32.1 | 36.6 | 40.1 | 42.8 | 46.4 | 48.7 |
| 2° short of it, ° | 23.3 | 28.7 | 30.1 | 34.6 | 38.1 | 40.8 | 44.4 | 46.7 |
| Its Δd, ° | 7.2 | 6.8 | 6.6 | 6.1 | 5.7 | 5.4 | 4.9 | 4.7 |

- **Stopping 2° short** keeps a table inside the −3% to +5% that points 1.6° to 4.9° short read. By distance from
  detachment it is less safe at Mach 3 to 3.5, where Δd falls to 4.9° and 4.7° and points with Δd 4.0° to 5.0° read
  −8% to +4.5%. Stopping also 5° short of detachment costs at most 0.3° there: 44.3° at Mach 3, 46.4° at 3.5 ([S]). The
  evidence is thin at 30° to 45°: two 40° points within 2° of sonic, both low.
- **Running to the sonic angle** overstates the slope there by 9% to 35% (measured 0.74 to 0.92 of theory). On a
  finned rocket that moves the center of pressure forward, so the margin reads low and normal-force loads high.
- **Today's 30° column** already reaches the sonic angle at Mach 1.67 and is within 2° of it up to 1.76, a core-band
  case; there HPR Sim also holds Mach 3's row, +5.0% at Mach 1.75 ([the earlier note's §2](steep-cone-normal-force.md)).
  Convair's 30° cone, at 0° to 2.6° past its sonic angle (Mach 1.57 to 1.67), read 11% low: both overstate the slope.

## What this suggests

- **For #121's extended table:** serve Stone's slope to 2° short of the sonic angle and 5° short of detachment,
  whichever comes first, with the −3% to +5% band; nearer, keep theory and name an overstatement of up to 35%, or
  refuse. Either way the error is on the conservative side for a stability margin.
- **Name the near-sonic overstatement** on the aero page for today's 25° to 30° tips at Mach 1.5 to 1.8 (§5).
- **A fixture of the near-sonic points:** the ten rows of §2 within 2.5° of sonic, each with its read error, as the
  check on where the table stops; Campbell's TN D-3915 and Owens's two tunnels give a sweep through the sonic angle.

## Open questions

- **Not reached:** Convair's report itself (the San Diego Air & Space Museum's finding aid; DTIC, under an AD number no
  replot gives); Holt and Blackie (J. Aeronaut. Sci. 23, 1956, paywalled); Shantz, NAVORD Report 3584 (1953, cones at
  Mach 1.56 to 4.24; DTIC refused the fetch); Penland's TN D-2283; Felix's ABMA report behind Owens's transonic points;
  Lockheed's classified 1964 correlation behind [6]. No AEDC-TR cone report with a sharp cone near sonic.
- **Searched, nothing within 2°:** Ferri's tests (NACA Report 1045) [12]; Cooper and Webster (TN 2190); Centolanzi's
  20° cone (TN 3967) [13]; Swalley's 40° cone (TN D-959); Walchner (TM 1122); TN D-5048's 55° to 75° cones (detached).
- **No point between 30° and 40° near sonic** (Mach 1.8 to 2.3), none at 45°: the margin there rests on 40° and 50°.
- The near-sonic fall at a flight's angle of attack: the tests fit ±4°; how far the fall grows at 10° is unmeasured.

## Sources

Read 2026-12-17. NTRS marks every NASA and NACA report here "public use permitted" ([1] also carries a 1964 JPL
copyright line); Foster [9] states no license and is cited only. All are cached under the ignored `refs/`.

1. Nichols and Nierengarten, *Aerodynamic Characteristics of Blunt Bodies*, JPL TR 32-677, 1964: Table 1 p. 2, Fig.
   4(a) p. 5, pp. 15, 16. <https://ntrs.nasa.gov/citations/19650003700>
2. Owens, *Aerodynamic Characteristics of Spherically Blunted Cones at Mach Numbers from 0.5 to 5.0*, NASA TN D-3088,
   1965: Table I p. 2, pp. 3 to 7, Figs. 1 p. 8, 7 p. 14, 19 to 23 pp. 26 to 30.
   <https://ntrs.nasa.gov/citations/19660002849>
3. Campbell and Howell, *Supersonic Aerodynamics of Large-Angle Cones*, NASA TN D-4719, 1968: pp. 5 to 7, Fig. 10 p.
   39. <https://ntrs.nasa.gov/citations/19680022079>
4. Campbell, *Longitudinal Aerodynamic Characteristics of Several High-Drag Bodies at Mach Numbers from 1.50 to
   4.63*, NASA TN D-3915, 1967: pp. 3 to 5, Fig. 1 p. 10, Fig. 7 p. 32. <https://ntrs.nasa.gov/citations/19670013966>
5. Maddalon, *Aerodynamic Characteristics of the Sharp Right Circular Cone at Mach 20.3 and Angles of Attack to 110°
   in Helium*, NASA TN D-3201, 1966: pp. 1, 5, 7, 8, Table I p. 16, Fig. 7 p. 40.
   <https://ntrs.nasa.gov/citations/19660006768>
6. Hamner and Leff, *Linear Aerodynamic Loads on Cone-Cylinders at Mach Numbers from 0.7 to 2.0*, NASA CR-413, 1966:
   pp. v, 4, 5, 9, 12, Figs. 4, 7(f) to (i). <https://ntrs.nasa.gov/citations/19660010161>
7. Arnold, Simmons and Miller, NASA CR-66037, 1965: p. 56, Table I Part A p. 64.
   <https://ntrs.nasa.gov/citations/19660006100>
8. Muraca, NASA TN D-3283, 1966: p. 6, Fig. 3(b) p. 37. <https://ntrs.nasa.gov/citations/19660010176>
9. Foster, Sandia SC-R-64-1311, 1965: Figs. 242 to 247, ref. 72. <https://www.osti.gov/biblio/4653868>
10. Alexander and Lau, NASA CR-66141, 1966: Fig. 28 p. 77. <https://ntrs.nasa.gov/citations/19660027566>
11. Sims, *Tables for Supersonic Flow Around Right Circular Cones at Small Angle of Attack*, NASA SP-3007, 1964: p. 1.
    <https://ntrs.nasa.gov/citations/19640015103>
12. Ferri, *Supersonic Flow Around Circular Cones at Angles of Attack*, NACA Report 1045, 1951: p. 1063.
    <https://ntrs.nasa.gov/citations/19930090960>
13. Centolanzi, NACA TN 3967, 1957: pp. 1, 3, 5. <https://ntrs.nasa.gov/citations/19930084789>

[S] The scripts of [steep-cone-normal-force.md](steep-cone-normal-force.md) (Taylor–Maccoll and Stone's first-order
theory, plain Python), run unmodified 2026-12-17.
