# Streamer drag at drogue speeds: C_D from 20 to 50 m/s

Every streamer drag coefficient HPR Sim flies was measured at 6 to 18.9 m/s: Carruthers and Filippone's tunnel curves
(the default, [recovery](../physics/recovery.md#streamers)) and OpenRocket's appendix C (6 to 12 m/s), yet the
large-streamer note puts a 6 × 72 in drogue streamer at 25 to 45 m/s. This note gathers what measures a fabric strip's
drag above 20 m/s, to ask whether C_D keeps falling with speed, levels off or rises. It builds on [large
streamers](large-streamer-descent.md), whose "too gentle by up to about 40%" had no bound if C_D kept falling, and on
[streamer and tumble drag](streamer-and-tumble-drag.md). C_D is on the one-side planform `S = w·l`, AR is `l/w`, a
*factor* is C_D over its 18.9 m/s value, and **Inference** marks this note's own arithmetic.

**In short: C_D was still falling at 18.9 m/s, nothing of AR 5 or more is measured from there to 101 m/s, and no
measurement shows C_D rising far past flutter onset. Carried to 45 m/s, every measured rate gives 0.75 to 1.00 of the
18.9 m/s value. That bounds the speed term #1264 lacked: a large, light streamer on HPR Sim's default reads up to
about 49% slow, not 40%.**

- **The tunnel's own top end.** In Carruthers and Filippone's 18 streamer series (AR 10 to 30), C_D's slope on speed
  over the top seven speeds (12.9 to 18.9 m/s) is V^−0.31 to V^+0.02, median V^−0.14: as steep as over the whole
  range, so no floor is in sight. Polyester and free-luff series run V^−0.12 to V^−0.31 (**Inference**).
- **Either side of the band.** Small AR 8 ribbons in a body's wake fall 16% to 26% from 101 to 270 m/s. Full-size
  gunnery banners (AR 4 to 7.5) hold 0.029 to 0.044 with no trend from 123 to 237 m/s, and flagpole flags towed at
  27 to 49 m/s fit a constant C_D. The one ribbon result inside the band is a simulation (AR 2.5): 0.72 at 45 m/s.
- **Only Reynolds number moves, and nothing rises.** For a 6 × 72 in strip, fabric weight over dynamic pressure is
  under 0.0032, stiffness negligible and Mach 0.13 or less; skin friction falls to 0.86 by 45 m/s. Rises were measured
  only on short, stiff sheets near flutter onset, and snaps raise the peaks, not the mean.
- **The default starts 5% high.** Eq. 1, the curve HPR Sim holds at 0.075 m² and above, is a trend through every
  tunnel speed; the paper's 18.9 m/s points sit at 0.95 of it at AR 10, 20 and 30 (**Inference**).

Confidence: high on what each source states; medium that C_D falls or holds rather than rises; low on the size, which
carries rates measured below 19 m/s or above 100 m/s across the band. It moves #1264's warning (M10.2b16,
[ADR-414][adr-414]) and M2.12's streamer-drogue rows ([ADR-338][adr-338]).

## 1. Carruthers and Filippone at the top of their range

The tunnel ran eleven speeds from 6.6 to 18.9 m/s for every streamer, clamped at the luff or hung on a free one
([1] pp. 5–6, 17–18). Eq. 1 (0.405 AR^−0.494 at 0.075 m²) is a trend line through the data "over the full range of
velocities tested" (p. 8), not a fit at the top speed. Figure 4's letter markers (p. 18) put C_D at 18.91 m/s at
0.123, 0.088 and 0.072 for AR 10, 20 and 30: 0.948, 0.955 and 0.956 of eq. 1 (**Inference**).

Slopes of ln C_D on ln V, read from the markers of Figures 2 to 4 and 9 to 12 (pp. 17–18, 21–22), and each top-end
slope carried to 45 m/s (all **Inference**):

| series | count | slope, 12.9 to 18.9 m/s | slope, all 11 speeds | factor at 45 m/s |
|---|--:|---|---|---|
| cotton (177 g/m²), clamped | 9 | −0.19 to +0.02, mean −0.10 | −0.20 to −0.07 | 0.85 to 1.01 |
| nylon, clamped | 2 | −0.14 and −0.09 | −0.06 and +0.03 | 0.89 and 0.92 |
| polyester (64 g/m²), clamped | 3 | −0.16 to −0.15 | −0.17 to −0.01 | 0.87 to 0.88 |
| free luff (cotton, nylon, polyester) | 4 | −0.31 to −0.12, mean −0.23 | −0.42 to −0.19 | 0.77 to 0.91 |
| all | 18 | −0.31 to +0.02, median −0.14 | mean −0.15 | 0.77 to 1.01, median 0.89 |

- **Not yet level.** The mean slope is −0.14 ± 0.02 over the top seven speeds and −0.15 over all eleven; 17 of 18
  series fall. Each slope is good to ±0.02 to ±0.05 from its points' scatter; each point is a mean of nine records.
- **Light fabric and a free luff fall faster:** the seven polyester or free-luff series average −0.19, the nine
  clamped cotton ones −0.10. A rocket's streamer is light, and its luff is free.
- **Causes, in words only:** at low speed large, slow flapping dominates; at higher speed the streamer is pulled out
  flat, with small, fast flapping at the trailing edge, which frayed at the top speeds ([1] pp. 7, 11).

## 2. Strips towed above 20 m/s

- **Gunnery banners, level from 123 to 237 m/s** [2]: US Army flight tests (1975, an A-7D on 500 ft of cable) and a
  tunnel point, on nylon or polypropylene rectangles of 78 to 156 g/m², 2.2 to 3.3 m², AR 4 to 7.5 (Table 2, p. 6),
  each on a towbar along its leading edge that carries about 6% of the drag (p. 4): held like a flag. On the one-side
  planform (Fig. 3, p. 10) the standard 2 × 12 ft nylon banner reads 0.0364 in flight and 0.0357 in the tunnel (p. 3);
  Table 1 runs 0.0293 to 0.0386 (p. 5). Flight points at 123 to 237 m/s scatter from 0.031 to 0.044 with no trend
  (Fig. 3), over Re 1.9 to 4.0 × 10⁷ on length (**Inference**); the tunnel test's speed isn't given. Carried to the
  banner's 3.66 m length, the tunnel's 18.9 m/s laws give 0.027 to 0.061 (polyester as tested to cotton with its
  width factor; **Inference**), so the banners can't tell a fall below 123 m/s from none.
- **Projectile ribbons, falling from Mach 0.3 to 0.85** [3]: two free 20 × 160 mm branches (AR 8) of woven flag fabric,
  41 or 27 g/m² (Table 1, p. 4), held at the root in a finned body's base, in its near wake. At about 101 to 270 m/s
  (Table 2, p. 5; at 288 K), C_D on the ribbons' own planform falls from 0.079 to 0.059 and from 0.062 to 0.052, factors
  of 0.74 and 0.84 (Fig. 5b, p. 12, from the body's frontal area, matching Fig. 6b, p. 13; all **Inference**). The
  paper's fit is skin friction times a flapping factor that holds at 18.1 to 18.2 (eqs. 17–18, p. 20; p. 23), so the
  fall is friction's, about 4% of it from a Mach factor. Carried down as a power of dynamic pressure, Mach part and all,
  the rates give 0.75 to 0.85 at 45 m/s (**Inference**).
- **One simulation inside the band** [4]: a fluid–structure model, checked against small flags at 10 and 12 m/s
  within 9% (Table 2, p. 5), of a 0.2 × 0.08 m ribbon (AR 2.5) of 55.5 g/m² held at one end, with no gravity
  (pp. 5–6). C_D is 0.233 at 20 m/s, 0.212 at 25, 0.201 at 30, 0.179 at 40 and 0.157 at 50 (Fig. 12, p. 8), about
  V^−0.4: 0.72 at 45 m/s on its 20 m/s value (**Inference**). Flutter drag is most of its total (p. 8). No strip of
  AR 5 or more has a measured speed series from 18.9 to 101 m/s.

## 3. Flags against speed

| source | AR | material | held | speeds | C_D with speed |
|---|---|---|---|---|---|
| Virot and others, 2013 [5] | 1.4 to 2.9 | paper, 120 g/m² | on a pole | 3 to 18 m/s | rises, then levels |
| Raynaud and Mulleners [6] | 0.5 to 4.5 | paper | clamped | Re 3 × 10⁴ to 1.5 × 10⁵ | rises to a plateau |
| Padilla, 2021 [7] | 2.1 to 3.9 | acetate film | clamped | to 22.6 m/s | rises; one levels |
| Wilk and Skuta, 2009 [8] | 0.5 to 2 | satin, cotton, polyester | on a hoop | 4.3 to 13.4 m/s | falls, all 42 |
| Fairthorne, R&M 1345 [9] | to 4 | cloth | on a pole | one speed | none |
| flagpole tests, 1984 [10] | about 1.5 | nylon, one polyester | towed by aircraft | 27 to 49 m/s | level, by its fit |

- **Virot, Amandolese and Hémon:** the longest flag (286 × 100 mm) rose from 0.15 just past onset to 0.30 at 1.4
  times its onset speed, then fell toward 0.22 near 2.2 times (Fig. 17b, p. 398). Past 1.8 times its flapping lost
  its rhythm and snaps briefly passed 3 times the peak drag (pp. 397, 399), but the mean did not rise.
- **Others:** Raynaud and Mulleners' coefficient goes from 0 at onset to a plateau of 0.15 to 0.35 (p. 20). Padilla's
  79 mm acetate strip dipped to 0.089, then climbed to about 0.29 at 22.6 m/s, within 2.7 times onset (Fig. 6.2,
  pp. 29–30; **Inference**). Fairthorne tested at one speed: 80 ft/s by Hoerner ([9] p. 3-25), 30.5 m/s by Virot.
- **The flagpole tests** towed five nylon flags of 3.7 to 56 m² and one polyester flag through a load cell at 60 to
  110 mph [10]. The fit W = 0.0730 V²√A "reasonably" matches (p. 3; §4.1 note, p. 9) and makes C_D = 0.119/√S at
  every speed (**Inference**), but no residuals or fitted exponent are given, and the report wasn't found.

## 4. What sets the trend

From 18.9 to 45 m/s, for a 0.152 × 1.829 m strip in sea-level air (all **Inference**): Re on length goes from 2.4 to
5.6 × 10⁶, Mach from 0.056 to 0.132, and m″g/q from 0.0018 to 0.0031 (ripstop of 40 to 70 g/m²) or 0.0007 to 0.0016
(Mylar of 12 to 25 µm, 1.39 g/cm³ [12]) to 0.0006 or less. Smooth friction on both faces (0.455/(log Re)^2.58, [9]
p. 2-5) is 0.95, 0.90 and 0.86 of its 18.9 m/s value at 25, 35 and 45 m/s.

- **Fixed or negligible.** The mass ratio ρl/m″ (32 to 56 ripstop, 64 to 134 Mylar) is fixed; compressibility adds
  under 0.5% to q. With bending stiffness of 0.016 to 99 µN·m for the fabrics of [11] (Table 1, p. 3) and 4.9 GPa for
  Mylar [12], the reduced speed U·l·√(m″/D) ([5] eq. 2, p. 389) is 695 or more (fabric) and 2,552 to 5,318 (Mylar)
  at 18.9 m/s, against flutter onset near 10 ([6] p. 2).
- **The mechanism.** A flapping strip's extra drag is tension carried by its moving tail: Raynaud and Mulleners write
  Thoma's rope result as C_D = ⟨v_tip²⟩/(M*·U²) and test it on their 48 flags ([6] eq. 3.12, p. 21). M* is fixed, so
  the flapping term moves with speed only as the tail's motion does; the floor, friction, falls with Reynolds number.
- **Falls:** the tunnel streamers, Wilk and Skuta, Virot's long flag after its peak, the ribbons. Friction alone, on
  the paper's floor (25% to 31% of C_D here), gives only 0.96 to 0.97 at 45 m/s; the measured slopes are steeper, so
  the flapping term was still falling at 18.9 m/s (**Inference**). **Levels:** Raynaud and Mulleners' plateau, Virot's
  asymptote ([5] p. 399), the flagpole fit and the banners, all far past onset or large.
- **Rises:** only near onset: Padilla's stiff strips, and Virot's switch from one neck to two, which doubles the mean
  ([5] p. 400). Nothing of AR 5 or more is measured from 18.9 to 101 m/s; the flagpole flags (AR 1.5) show no rise.

## 5. Factors at drogue speeds, and a 6 × 72 in streamer

Each trend is written as C_D ∝ V^n above 18.9 m/s, and the last column is the descent speed's rise at 45 m/s, as
C_D^−½ (all **Inference**):

| reading | n | 25 m/s | 35 m/s | 45 m/s | speed at 45 m/s |
|---|---|--:|--:|--:|--:|
| level: banners, flagpole fit, flag plateaus | 0 | 1.00 | 1.00 | 1.00 | 0% |
| friction alone, on the paper's floor | about −0.04 | 0.99 | 0.97 | 0.96 to 0.97 | +2% |
| the paper's top-end slopes, median of 18 | −0.14 | 0.96 | 0.92 | 0.89 | +6% |
| polyester and free-luff series | −0.12 to −0.31 | 0.92 to 0.97 | 0.83 to 0.93 | 0.77 to 0.91 | +5% to +14% |
| projectile ribbons, carried down | −0.19 to −0.33 | 0.91 to 0.95 | 0.82 to 0.89 | 0.75 to 0.85 | +9% to +15% |
| simulated ribbon, on its 20 m/s value | about −0.4 | 0.91 | 0.81 | 0.72 | +18% |

**A 6 × 72 in streamer on 1.5 kg at sea level** (0.279 m², AR 12), each fall solved with C_D following its trend
above 18.9 m/s (**Inference**):

- HPR Sim's default reads 26.9 m/s on eq. 1; at the curve's own 18.9 m/s level, 27.6 m/s; with the measured trends,
  27.6 to 29.8 m/s (30.4 on the simulated rate). From speed alone the default reads 3% to 10% slow.
- The large-streamer note's fastest estimate (section 6: polyester a/l + b as tested, 44.6 m/s) becomes 44.6 to
  52.7 m/s (55.3 simulated): the default reads 40% to 49% slow against it (51% simulated), not a flat 40%.

## What this suggests

- **#1264's warning** (M10.2b16) can state a bounded speed term: above 18.9 m/s a streamer's C_D most likely keeps
  falling, to 0.75 to 1.00 of its 18.9 m/s value by 45 m/s, so a large, light streamer on the default model reads up
  to about 49% slow, not 40%, on the flattering side.
- **A model to consider** (an idea): hold the paper's curves at their 18.9 m/s level (0.95 of eq. 1 at 0.075 m²) and
  add a speed term above it, V^−0.14 at the median, both from the paper's own points. A light streamer near 45 m/s
  would fall about 3% to 9% faster than now. Choosing the exponent needs the band measured first.
- **M2.12's streamer-drogue rows:** cases at V^−0.14 and V^−0.33 beside the held value would show how much of a
  logged drogue rate the speed term can explain: up to +15% at 45 m/s.
- **A measurement that would settle it:** a strip of AR 10 or more towed from one end on a load cell at 20 to
  80 m/s (a car roof covers 20 to 40 m/s), at two lengths, in ripstop and in Mylar.

## Open questions

- **Auman's ribbon papers** (AIAA 2000-270, 2001-2011, 2005-1618; AR 4 to 75 to about Mach 2, [1] p. 3) are closed:
  the publisher's pages refuse plain fetches, the abstracts are withheld [13], and no DTIC copy was found. A search
  summary of 2000-270 gives horizontal-tunnel runs at 90 to 180 ft/s, the drogue band itself: unread, so unverified.
- **Unread:** Fairthorne's ARC R&M 1345 (AERADE, HTTP 502); the 1984 flagpole report and a 2007 article on it
  (aisc.org, HTTP 403); Taneda (1968; HTTP 403); Martin's 2006 and Virot's 2015 theses; AIAA 97-1525; Pepper and Post
  (1971); the banner report's 1969 and 1978 references; the kite-tail paper ([14], a listing only).
- **Unbounded:** the banners' flight bias (tip vortices, exhaust); ripstop's roughness and porosity at 0.4 to
  1.2 kPa; how much twist cuts a ribbon's drag; whether a free luff keeps falling faster than a clamped one.

## Sources (all read 2026-12-10; those marked CC BY or public release may be cached, with credit; the rest cite only)

1. A. C. Carruthers and A. Filippone, "Aerodynamic Drag of Streamers and Flags", *J. Aircraft* 42(4), 2005, 976–982,
   https://doi.org/10.2514/1.9754; author post-print, pp. 3, 5–8, 11, 17–18 (Figs. 2–4), 21–22 (Figs. 9–12),
   https://pure.manchester.ac.uk/ws/files/29884977/POST-PEER-REVIEW-NON-PUBLISHERS.PDF
2. G. Morr and D. Rubin, "Drag Investigations of Towed Target Banners", TR T-79-5, US Army MIRADCOM, 1978 (public
   release: may be cached), pp. 3–6, 10. Wayback 20250202072351 of https://apps.dtic.mil/sti/tr/pdf/ADA065479.pdf
3. S. Wang, H. Wang and W. Ruan, "Forebody–Wake Interference and Drag Prediction of a Projectile–Flexible Ribbon
   System", *Aerospace* 13(10), 911, 2026 (CC BY), pp. 4–5, 12–13, 20, 23. https://www.mdpi.com/2226-4310/13/10/911
4. H. Tan and W. Ruan, "Fluid-structure Interaction Study on Drag Characteristics of Flexible Ribbon", *J. Phys.:
   Conf. Ser.* 2660, 012011, 2023 (CC BY 3.0), pp. 5–8. https://doi.org/10.1088/1742-6596/2660/1/012011
5. E. Virot, X. Amandolese and P. Hémon, "Fluttering flags: an experimental study of fluid forces", *J. Fluids
   Struct.* 43, 2013, 385–401, https://doi.org/10.1016/j.jfluidstructs.2013.09.012; author copy, pp. 389–400,
   http://emmanuelvirot.free.fr/virot2013flutteringflags.pdf
6. G. Raynaud and K. Mulleners, "On the wake and flapping dynamics of different aspect ratio flags",
   arXiv:2602.06237, 2026 (CC BY 4.0), pp. 2, 20–21. https://arxiv.org/abs/2602.06237
7. R. Padilla, "Characterizing Aerodynamics and Flutter Behavior of Flags in a Free Jet Flow", MS thesis, University
   of Idaho, 2021, pp. 29–31. https://objects.lib.uidaho.edu/etd/pdf/Padilla_idaho_0089N_12218.pdf
8. A. Wilk and M. Skuta, "Laboratory tests of the aerodynamic drag coefficient of the flag as a body with low
   stiffness", *TASK Quarterly* 13(1–2), 2009 (CC BY 4.0), pp. 10–13. https://bibliotekanauki.pl/articles/1943232.pdf
9. S. F. Hoerner, *Fluid-Dynamic Drag* (1965), pp. 2-5, 3-25 (Fig. 46, after Fairthorne, ARC R&M 1345).
10. ANSI/NAAMM FP 1001-07, *Guide Specifications for Design of Metal Flagpoles* (2007), p. 3; §4.1 note, p. 9.
    https://acmelingo.net/wp-content/uploads/2021/01/FP1001-07.pdf
11. F. K. Fuss, "Drag measurements of fluttering fabrics and their application for sportswear", *Sports Eng.* 27:38,
    2024 (CC BY 4.0), Table 1, p. 3. https://epub.uni-bayreuth.de/8277/1/s12283-024-00477-1.pdf
12. TAP Plastics, "Mylar", technical data T-22 (2018). https://www.tapplastics.com/uploads/pdf/Tech_Data-_Mylar-2018.pdf
13. Semantic Scholar records for DOIs 10.2514/6.2000-270, 6.2001-2011 and 6.2005-1618 (closed, abstracts withheld).
    https://api.semanticscholar.org/graph/v1/paper/DOI:10.2514/6.2001-2011
14. AIAA AVIATION 2026 program, LTA-01, AIAA 2026-4048.
    https://aviation.aiaa.org/wp-content/uploads/2026/08/AVIATION26_Final-Matrix-06.25.26.pdf

[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-414]: ../decisions/0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
