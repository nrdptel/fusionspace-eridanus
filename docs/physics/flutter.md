# Fin flutter

See how HPR Sim applies Martin's criterion for fin flutter, where bending and twisting feed each
other, to your fins and your rocket's flight.

## In short

- **What it models:** whether a fin may [flutter](../glossary.md#flutter), meaning its bending and
  twisting feed each other until the fin shakes itself apart. HPR Sim gives two readings of one
  criterion. The first is Martin's own chart check: is the fin on the flutter side of the line his
  flight data draws? The second is the ratio of the criterion's flutter speed to the rocket's
  airspeed at the flight's peak [dynamic pressure](../glossary.md#dynamic-pressure). Below
  Mach 2 the first decides; the second alone is not a safe line. Above Mach 2 the first can pass a
  fin that flies faster than its flutter speed, and HPR Sim warns of that
  ([#1769](https://github.com/nrdptel/fusionspace-eridanus/issues/1769)). [When fins flutter](../when-fins-flutter.md), a
  guide, reads both on the guides' rocket.
- **Sources:** D. J. Martin's criterion in NACA TN 4197 (1958), eq. 18, and his figure 3
  ([References](#references)). The figure separates missile and wind-tunnel wings that fluttered
  from those that didn't. The fin's stiffness enters as its
  [shear modulus](../glossary.md#shear-modulus). The simulator has one, with its source, for 14 of
  its built-in materials.
- **How well it is validated:** HPR Sim reproduces Martin's formula and both of his worked examples
  ([Tests](#tests)). That includes his verdicts on three metals and his titanium design. His
  safe/unsafe line is a band that this project measured off his printed chart: 0.25 to 0.31
  ([The line in Martin's data](#the-line-in-martins-data)). His unfailed wings flew to at least
  Mach 1.3. Nothing here is checked against a hobby rocket, but for one fin seen fluttering in
  flight whose material is inferred (below; [evidence row G22](../evidence.md#g22)). Where the
  source allows two readings, the simulator takes the one with the lower flutter speed, with three
  exceptions ([Readings where the source leaves room](#readings-where-the-source-leaves-room)). That
  doesn't make the whole result conservative: nothing shows that it is. Of the published tests the project has set against
  HPR Sim's speed, at least four kinds of fin or wing fluttered below it, the flattering side. Each
  figure is HPR Sim's speed (from eq. 18, with the thickness ratio taken over the root chord) over
  the measured onset, so above 1 means HPR Sim's speed is too high:
  - plies that couple bending to twist, as an off-axis layup's do. MIT's washout plates, plies at an angle of 30° or 45°, twist tip nose down as they
    bend. Over two theses' onsets at 27 to 29 m/s (89 to 95 ft/s) and two sets of ply properties, their ratios
    are 1.06 to 1.45 ([laminate flutter onsets][laminate-note], §2);
  - built-up wings, a skin over spars: the RAE's rocket-flown designs of ARC Report
    2944, 0.92 to 1.41 over all 22 wings (Mach 0.44 to 0.98), median 1.13, 21 above 1, and 1.24 to
    1.41 on the wings with a 25% spar flown at Mach 0.75 to 0.98, the top resting on one reading
    of the report's stiffness column ([measured flutter onsets][onsets-note], §3); and up to 1.47
    on ARC Report 2949's swept wings, their stiffness taken normal to the sweep
    ([transonic flutter onsets][transonic-note], §4);
  - stiffness inboard with the tip and trailing edge soft, such as a fin that tapers in thickness
    or a stiff core with soft edges: Langley's rocket-model wings W2 (1.05), W4 (1.14) and D2
    (1.43 or more, a lower bound) ([fin flutter tests][tests-note], §2);
  - solid swept fins: in Langley's transonic tunnel, tested at Mach 0.66 to 1.42, each wing's
    worst point 1.21 to 1.37, from a 60° compreg wing (1.37), a 45° resin-paper wing (1.31) and a
    45° solid magnesium wing (1.21), and the 60° wings read high at every Mach number tested; other
    readings of the 60° wing's stiffness move its worst point
    anywhere from 0.91 to 1.80 ([transonic flutter onsets][transonic-note], §2 and §3); and ARC
    Report 2949's four solid spruce swept wings, rocket-flown, 1.17 to 1.31, or up to 1.42 with
    their stiffness taken normal to the sweep (the same note, §4).

  A tunnel wing in light air reads high too: AGARD wing 445.6's weakened model, 1.24 to 1.50 at
  Mach 0.90 to 1.07, where the air was thinnest; eq. 18 has no term for the air's mass against the
  wing's, so it reads high there ([measured flutter onsets][onsets-note], §5, a test too different
  from a fin to count).

  A wash-in layup, which twists tip nose up as it bends, can diverge instead: a static failure
  that eq. 18 has no term for. On five MIT plates that diverged at 11.7 to 18 m/s (38 to 59 ft/s), HPR Sim's speed
  was 1.23 to 3.14 times the divergence speed. Mounting sets the sign: one thesis's wash-in plates
  were its washout plates turned over about the span ([laminate flutter onsets][laminate-note],
  §4). All these laminates are one lab's, roots clamped, at 11 to 29 m/s (36 to 95 ft/s), and none is a bound.

  Wood grain at an angle to the span couples bending to twist too. Read as a free strip, HPR Sim's
  speed is high for it, an inference from handbook tables ([Shear moduli](#shear-moduli)). One
  report's three laminated spruce wings, flown with their outer plies at an angle to the span, read
  the other way, on the safe side ([fin flutter tests][tests-note], §2). They sat on plates welded
  to a sleeve, and their center ply ran streamwise, so the grain's own effect isn't isolated. Its
  sign is open.

  Flat plates and other fins of one material read below 1, the safe side, as tested: 0.14 to 0.65
  on the counted plates, all clamped at the root ([measured flutter onsets][onsets-note]), and 0.35
  to 0.84 on the uniform fins of [fin flutter tests][tests-note], a few held more softly (the ASROC
  plate clamped over 6.0 in of its 8.9 in root, Liège's plates not rigid in plunge). A hobby
  rocket's fin seen fluttering in flight, PSAS's LV2c, reads 0.49 to 0.82 if its fins were G10, as
  inferred, and 1.23 to 1.51 if they were aluminum, at the speed it was seen fluttering, which may
  lie above the onset (§5). A softer root lowers the onset. On two partial-root tests the highest
  safe-side ratios, 0.82 to 0.84, would become 0.90 to 1.09 ([fin flutter tests][tests-note], §4,
  an inference). With its root restraint cut, the ASROC missile fin's plate reads up to 1.10 on its printed air density but
  0.88 on its printed dynamic pressure. That row is left out because the two disagree (§3).

  Root springs cut the onset further ([root mounting stiffness][mount-note], §2). In a supersonic
  tunnel, small fighter-wing panels flew on a root pitch spring. Halving it cut the onset speed to
  0.63 to 0.65 on one wing and 0.44 to 0.51 on another, in the same air. These are fits near the top of the stiffness range tested; lower in it the drop was larger.
  On either factor the 0.82 to 0.84 ratios would read well above 1 (an inference). Half-scale
  missile elevators pitch on a spring. Softening it onto coincidence, bending and pitch frequencies
  matched, cut the flutter speed below 0.42 of a speed a stiffer spring reached without flutter. Past coincidence the sign turns: softening that
  elevator's spring further raised its flutter speed 1.57 times, at one Mach number. That is no
  reason to count on a softer root helping a fin.

  None of these was a fin glued to a tube. None is a bound: a fin may flutter further below HPR
  Sim's speed than any of them did. HPR Sim's flutter speed takes no mounting factor, so it carries
  none of these effects.
- **What it leaves out:** sweep, and how the fin is mounted. Martin's wings were clamped at the
  root. A glued root's stiffness against a clamp is unmeasured: no test has set a fin glued to a
  tube beside the same fin clamped. One carbon fin epoxied through the tube wall rang at 1.17 times
  the first bending frequency of another fin of its design clamped on a bench. That is stiffer in
  bending, not softer. Its twisting, which drives flutter, wasn't measured
  ([root mounting stiffness][mount-note], §1). Also left out are stall flutter at high
  angles of attack and Mach-number effects, such as a dip near Mach 1. So are the rocket body's
  own bending and fins that aren't trapezoids. Aerodynamic heating is left out too: every built-in
  modulus is a room-temperature value. A fin's surface temperature climbs toward about 345 K
  (72 °C) at Mach 1.05 at sea level. At Mach 2 and 3 km (1.9 mi) up, that temperature is 460 K
  (187 °C). A warm fin is softer, so its flutter speed is lower than the one given: the flattering
  side, by an amount not measured here ([Moduli in a warm fin](#moduli-in-a-warm-fin)). G10/FR-4,
  the commonest fiberglass fin sheet, has no built-in modulus ([Shear moduli](#shear-moduli)).

## The model

What flutter is, Martin's criterion for its speed, and what that speed means against the line his data draw.

### What flutter is

Air pushing on a fin twists it a little. The twist changes the fin's angle to the air, so the push
changes, and the fin bends. Below a certain speed the fin's stiffness damps this out. Above it, each
cycle feeds the next, and a fin can fail within a second. The speed depends on the fin's shape and
thickness, how stiff its material is in shear, and the air it flies through.

### The criterion

Martin starts from Theodorsen and Garrick's flutter speed for a wing that bends and twists (his
eq. 1, from their NACA Report 685 of 1940). He reduces it to a few numbers from one fin's outline.
For a trapezoidal fin with root chord $c_r$, tip chord $c_t$, span $s$ and thickness $t$:

| Symbol | Meaning | For a trapezoid |
|---|---|---|
| $A$ | Panel aspect ratio: span over the chord halfway out | $2s/(c_r + c_t)$ |
| $\lambda$ | Taper ratio: tip chord over root chord, 0 to 1 | $c_t/c_r$ |
| $t/c$ | Thickness ratio | $t/c_r$ |
| $G_E$ | The fin's effective shear modulus, Pa | the material's ([Shear moduli](#shear-moduli)) |
| $p$, $a$ | The air's static pressure and speed of sound | from the atmosphere |
| $\varepsilon$ | Where the section's mass sits: this fraction of the chord behind the quarter chord | 0.25, at mid-chord |
| $\gamma$ | Air's ratio of specific heats | 1.4 |

Eq. 18 gives a flutter speed $V_f$ through a denominator $D$, in pascals:

$$
\begin{aligned}
\left(\frac{V_f}{a}\right)^2 &= \frac{G_E}{D}, \\
D &= \frac{24\,\varepsilon\gamma}{\pi}\, p\, K\, \frac{\lambda + 1}{2}, \\
K &= \frac{A^3}{(t/c)^3\,(A + 2)}
\end{aligned}
$$

Martin prints the constant in pounds per square inch (psi) at sea-level pressure $p_0$,

$$
\begin{aligned}
&24 \cdot 0.25 \cdot \frac{1.4}{\pi} \cdot 14.696\,\mathrm{psi} \\
&\quad = 39.29\,\mathrm{psi},
\end{aligned}
$$

which he rounds to 39.3. His $X$ (eq. 19) is $39.3\,K$ psi, and $D = X \cdot (\lambda + 1)/2 \cdot p/p_0$. The constant is derived, not fitted. Stiffer or
thicker fins flutter faster: $V_f$ grows as $\sqrt{G_E}$ and as $(t/c)^{1.5}$. At a fixed speed of sound,
thinner air raises it as $1/\sqrt{p}$.

**A flutter dynamic pressure.** The air enters only through $\rho a^2 = \gamma p$, and the dynamic pressure
is $q = \tfrac12 \rho V^2$. So the criterion fixes a dynamic pressure at $V_f$, the same at every height:

$$
q_f = \frac{\pi\, G_E}{24\,\varepsilon K\,(\lambda + 1)}
$$

A fin flying at dynamic pressure $q$ is below $V_f$ by the ratio $V_f/V = \sqrt{q_f/q}$. That makes
the flight's least ratio the one at its peak dynamic pressure, "max q", which
[Flight metrics](metrics.md#peaks) already finds between the integrator's steps.

### The line in Martin's data

Eq. 18's $V_f$ is not the speed at which a fin is known to flutter. Martin plots $D$ against $G_E$
for missiles and wind-tunnel models (his figure 3). Wings that fluttered or failed lie above a
shaded band, and wings that flew to at least Mach 1.3 without known failure lie below it.

This project measured the band on a 250 dots-per-inch scan of the figure. Both log axes were
calibrated on their tick marks. The band's edges were traced in 69 pixel columns from $G_E$ =
0.05 to 10 × 10⁶ psi. The band runs at $D/G_E$ = 0.25 to 0.31 all along that range, from wood to
steel. In eq. 18's terms that is $(V_f/a)^2$ = 3.2 to 4.0, so Martin's line sits where $V_f$ is 1.8
to 2.0 times the speed of sound. HPR Sim calls this ratio $D/G_E$ the *figure 3 ratio*:

| Figure 3 ratio $D/G_E$ | Martin's data |
|---|---|
| above 0.31 | mostly wings that fluttered or failed (a few that didn't lie there too) |
| 0.25 to 0.31 | the band: marginal |
| below 0.25 | wings that flew to at least Mach 1.3 without known failure |

Martin takes $p$ where the wing flies. At the launch site's pressure, the highest a flight sees, the
ratio is at its largest. Figure 3's axis runs from 0.05 to 20 × 10⁶ psi (0.34 to 138 GPa) in $G_E$.
Balsa's modulus is left of it, so its ratio is an extrapolation.

**Which reading decides.** Below Mach 2 the figure 3 ratio does: it is Martin's own check, and a
fin must be below the band. $V_f/V$ alone is not a safe line, at 1 or at any fixed number. At the flight's
max q the two are tied by $D/G_E = 1/(M \cdot V_f/V)^2$, with $M$ the Mach number there. So the
band is at $V_f/V$ from about $1.8/M$ to $2.0/M$. A fin is below the band only if $V_f/V$ is above
about $2.0/M$: 1.5 at Mach 1.3, but 4.0 at Mach 0.5.
Martin's data show nothing about a fin above the band on a rocket slower than Mach 1.3: treat it as
not shown to be safe. Above Mach 2 neither reading is shown to decide (next).

**Above Mach 2.** There $2.0/M$ is below 1, so the figure 3 reading can pass a fin that flies
faster than its own $V_f$. At Mach 2.5, a fin whose $V_f/V$ is 0.88, so faster than its $V_f$,
sits below the band, at $D/G_E$ = 0.21. Which way the reading errs there is not established:

- Martin expects a wing that is flutter-free around Mach 1 to stay so at higher Mach numbers
  (pp. 4–5). That would put such a fin on the safe side. But he shows it on wings of
  full-span aspect ratio 7, "for the higher aspect ratios". He adds that wings of other aspect
  ratios and sweeps may have another critical Mach range and need another stiffness.
- His unfailed wings flew to at least Mach 1.3, and he doesn't say how far past it.
- A fin warms in fast flight, which lowers its true $V_f$, the flattering side
  ([Moduli in a warm fin](#moduli-in-a-warm-fin)).

So HPR Sim gives both readings as they are, and warns of
[#1769](https://github.com/nrdptel/fusionspace-eridanus/issues/1769) on such a fin
(`FlutterPanel::issues`). Treat it as not shown to be safe.

**The halved constant.** Loft, this project's predecessor, wrote the constant as
$1.337 \cdot (\lambda + 1)/2$ per psi, half of $39.3/14.696 = 2.674$. So its flutter speeds were $\sqrt{2}$ too
high, about 41%, on the unsafe side ([a lesson from Loft](../decisions-and-roadmap.md#l32)).
Apogee Components' *Peak of Flight* newsletter printed the same halved form in issues #291 (2011)
and #411 (2016), and corrected it in #615 (2023). [When fins flutter](../when-fins-flutter.md)
shows what it does to the guides' rocket.

## Worked examples

Martin's two examples, then a rocket's fins in a flight.

### Martin's worked examples

Martin gives two examples (pp. 6–7). The first is a wing with $A = 2$, 4% thick, untapered and
ground-launched. He reads its $X$ off his figure 4 as "about 1.25 × 10⁶ psi" and judges the wing by
material. The second picks titanium and holds figure 3's ordinate to 0.8 × 10⁶ psi, well under
titanium's modulus, "to allow a reasonable margin of safety". It then asks how thick the wing must
be at each aspect ratio.

| Example | Martin | HPR Sim from eq. 19, psi or % | Difference |
|---|---|--:|--:|
| $X$ for $A = 2$, 4% thick | "about 1.25 × 10⁶" psi | 1.228 × 10⁶ psi | −1.8% |
| Titanium at 0.8 × 10⁶ psi, $A = 1$ | 2.5% thick | 2.54% | +1.6% |
| Same, $A = 2$ | 4.5% | 4.61% | +2.4% |
| Same, $A = 3$ | "about 6.5"% | 6.43% | −1.1% |

Martin read these off a log-scale chart. He printed them on grids of 0.05 × 10⁶ psi and half a
percent (his thicknesses all end in .5). Each of HPR Sim's values rounds to his on that grid.

His verdicts on the first wing are the margin half of the example. The titanium row is his second
example, at the ordinate he chose. HPR Sim checks them with the moduli Martin marks on figure 3's
axis, each a small box read off the same scan:

| Material | Martin's mark, 10⁶ psi | Figure 3 ratio | Martin says | Against the band |
|---|--:|--:|---|---|
| Magnesium | 2.40 to 2.63 | 0.47 to 0.51 | "in the flutter region" | above |
| Aluminum | 3.82 to 4.28 | 0.29 to 0.32 | "marginal" | on it |
| Steel | 8.92 to 11.3 | 0.11 to 0.14 | "probably safe" | below |
| Titanium, his second example at 0.8 × 10⁶ psi | 5.78 to 6.34 | 0.13 to 0.14 | his design, with "a reasonable margin of safety" | below |

### A rocket's fins

The example program `fin_flutter` (in `crates/hpr/examples/`) takes the repository's synthetic
54 mm (2.1 in) rocket. Its three fins are 3.175 mm (0.125 in) thick. Each has a 150 mm (5.9 in) root, a 60 mm (2.4 in) tip
and a 70 mm (2.8 in) span.
It flies the rocket on an I175 motor from a site 200 m (656 ft) up, and prints:

<!-- quote: crates/hpr/examples/fin_flutter.output.txt -->
```text
Panel: aspect ratio 0.667, taper ratio 0.400, thickness ratio 0.0212
Max q: 69024 Pa at 2.08 s, 423 m above the pad
Top speed: 346 m/s at 2.09 s; top Mach number: 1.02 at 2.09 s
Martin's band (figure 3): D/G_E from 0.25 to 0.31

material            G (GPa)   q_f (kPa)   V_f 0 m (m/s)   V_f 3 km (m/s)   V_f/V at max q   D/G_E
aluminum_6061        26.200       836.3            1169             1356             3.48   0.083
carbon_fiber          4.826       154.1             502              582             1.49   0.450
birch_plywood         0.750        23.9             198              229             0.59   2.893
basswood              0.511        16.3             163              189             0.49   4.246
balsa                 0.138         4.4              85               99             0.25  15.680

warning, for aluminum_6061, carbon_fiber, birch_plywood, basswood, balsa:
  issue #675: no measured flutter onset of a hobby rocket's fin checks this criterion. In
  published tests, coupled laminates, built-up wings, soft-edged wings and solid swept wings
  fluttered below its speed. One soft-edged wing did though it passed figure 3's band too. It
  leaves out how a fin is mounted. Take its readings as a screen, not a bound. The built-in
  moduli are room-temperature values. A fin warms in flight, toward about 345 K at Mach 1.05 at
  sea level and 460 K at Mach 2 at 3 km up. It is hotter lower down or on a hot day. A section
  thinner toward its edges than an airfoil's, such as a double wedge, is softer in torsion than
  its material's modulus gives. Either puts the flutter speed high (#1807 names both). The
  built-in wood and plywood moduli are averages, so a sheet softer than average flutters below
  the speed given too
help: https://github.com/nrdptel/fusionspace-eridanus/issues/675
```

The columns `V_f 0 m` and `V_f 3 km` are eq. 18's flutter speed in standard air at sea level and
3 km (1.9 mi) above it. `D/G_E` is the figure 3 ratio at the launch site's pressure.

- **Aluminum** passes both readings. Its figure 3 ratio is well below the band, and at max q the
  rocket flies at under a third of $V_f$. A ratio below the band is no guarantee on its own:
  Langley's D2 wing, its stiffness inboard, sat below it at 0.17 to 0.18 and fluttered from about
  Mach 1.69 ([fin flutter tests][tests-note], §2).
- **Carbon fiber** fins 3.175 mm (0.125 in) thick have $V_f/V$ of 1.49. But their figure 3 ratio, 0.45, is above
  the band, where most of Martin's wings fluttered or failed: not shown to be safe. The
  modulus is a unidirectional ply's of one aerospace prepreg. A ±45° layup of it would be stiffer,
  but wet-laid or woven hobby sheet may be softer.
- **Plywood, basswood and balsa** fins of this size fail both: at max q the rocket flies at 1.7
  times plywood's $V_f$.
- **The warning** after the table comes from
  [`FlutterPanel::issues`](../api/hpr_sim/flutter/struct.FlutterPanel.html#method.issues). Every
  reading carries [#675](https://github.com/nrdptel/fusionspace-eridanus/issues/675): no measured
  flutter onset of a hobby rocket's fin checks the criterion ([In short](#in-short)). The same
  warning names [#1807](https://github.com/nrdptel/fusionspace-eridanus/issues/1807): the moduli
  are room-temperature values and a fin warms in flight
  ([Moduli in a warm fin](#moduli-in-a-warm-fin)), and a section thinner toward its edges than an
  airfoil is softer than its material
  ([Readings where the source leaves room](#readings-where-the-source-leaves-room)). Each puts the
  flutter speed high. A fin the
  figure 3 reading passes above Mach 2, though it flies faster than its $V_f$, carries
  [#1769](https://github.com/nrdptel/fusionspace-eridanus/issues/1769) too
  ([The line in Martin's data](#the-line-in-martins-data)).

CI checks that the program still prints exactly this.

In code, with a [`FlutterPanel`](../api/hpr_sim/flutter/struct.FlutterPanel.html) (its API page
has a worked example that CI runs):

```rust,ignore
// `fin_set` is a design's `FinSet`; `summary` a flight's `FlightSummary` (Flight metrics).
let panel = FlutterPanel::of_fins(&fin_set)?;
let g = materials::shear_modulus_of(&fin_set.material).unwrap().shear_modulus_pa;
let chart = panel.figure_3_ratio(g, launch_pressure_pa)?; // against FIGURE_3_BAND
let margin = panel.margin(g, &summary)?; // V_f/V at max q; `None` if it never flew
let issues = panel.issues(g, launch_pressure_pa, Some(&summary))?; // #675, and #1769 where it holds
```

`FlutterPanel::new` takes $A$, $\lambda$ and $t/c$ directly. Martin's figure 4 covers $A$ from 0.5 to 3
and $t/c$ from 1% to 10%. The example's 0.667 is inside. Outside that range the numbers are an
extrapolation.

## Readings and materials

Readings and shear moduli.

### Readings where the source leaves room

Most of these give the lower of the flutter speeds the source allows. Three can go the other way.
They are the modulus of a fin that thins toward its edges, Martin's taper factor near a
rectangle, and a booster's max q.

- **Thickness ratio at the root.** Martin's wings keep one thickness ratio from root to tip. A
  hobby fin keeps one thickness, so its ratio grows toward the tip. The simulator takes the root's,
  the smallest.
- **A solid fin's $G_E$ is its material's $G$.** Martin says a solid wing of aluminum plots at
  aluminum's modulus (p. 6), and the simulator does the same. His definition,
  $G_E = 6JG/(c t^3)$ (eq. 12, p. 13), assumes a thin airfoil's torsion constant
  $J \approx c t^3/6$ (eq. 10, p. 12). A flat plate's is $c t^3/3$, which would double $G_E$ and
  raise the flutter speed by $\sqrt{2}$. The simulator keeps the lower reading. But a fin that
  thins toward its edges can have a $G_E$ below $G$, as the next reading shows.
- **A fin that thins toward its edges.** Summed over thin strips of the chord, a thin section's
  torsion constant is $J = \tfrac13 \int t^3\,\mathrm{d}x$. NASA's *Astronautic Structures Manual*
  adds up $bt^3/3$ over a section's thin elements, each at least ten times as long as it is thick,
  and allows a section whose thickness varies (section B8.4, pp. 8–12). Take $\tau$ as the local
  thickness over the largest, at a share $\xi$ of the chord. Eq. 12 then gives

  $$
  \frac{G_E}{G} = 2\int_0^1 \tau^3\,\mathrm{d}\xi
  $$

  A flat plate gives 2, the reading above. A NACA four-digit section gives $G_E/G = 0.946$, so
  the simulator's $V_f$ for it is up to 2.9% high (rounded up from $1/\sqrt{0.946} = 1.0281$). A
  double wedge, thinning from mid-chord to a sharp edge at each end, gives $G_E/G = 0.5$: its
  $V_f$ is 41.4% high. A plate beveled over a share $b$ of the chord at each edge gives $2 - 3b$.
  That's below 1 once $b$ passes a third, and at $b = 0.4$, $V_f$ is 12% high. For a wedge or a
  long-beveled fin, pass its $G$ times this ratio as $G_E$, the `g` in the code above. Passed the
  material's $G$, its $V_f$ reads high, on the flattering side.
- **Martin's taper factor.** His derivation carries a factor $1/(f_1^2 f_2^2)$. Here $f_1$ corrects the
  twisting frequency for taper (his eq. 8) and $f_2$ gives the chord three-quarters of the way out
  (his eq. 14). He replaces the factor with $(\lambda + 1)/2$. The two agree at $\lambda = 1$ and are 3% apart
  at $\lambda = 0$. Between, $(\lambda + 1)/2$ is as much as 47% larger (at $\lambda \approx 0.31$), which lowers $V_f$ there by
  as much as 17.5%. Near a rectangle it turns: from $\lambda = 0.870$ to 1, $(\lambda + 1)/2$ is the
  smaller, so $V_f$ reads high, by up to 1.04% at $\lambda = 0.943$. The simulator keeps his
  form, since his figure 3 was drawn with it.
- **Every fin set sees the whole flight's max q.** A booster's fins leave at the separation, so the
  flight's max q can come after they are gone. Their true $V_f/V$ is then at least the one given.
  That holds as long as the booster's own dynamic pressure after the separation stays below the
  flight's peak. The simulator doesn't check that.
- **It reads one fin set at a time.** Read every set on the rocket, and judge it by the one with the
  least $V_f/V$. On the repository's synthetic two-stage design, both sets cut from one sheet, the
  sustainer's $V_f/V$ is 2.17 times the booster's.
- **A flight cut short on the way up has no margin.** Where a time cap or the step limit ends a flight before its
  apogee, the largest dynamic pressure may be still to come, so `FlutterPanel::margin` refuses it. One cut
  short in the fall is given a margin, though a rocket that falls faster than it climbed may meet its largest
  after that. Then the margin reads high.

### Shear moduli

The criterion needs the fin's shear modulus in its own plane. `hpr_design::materials::SHEAR_MODULI`
gives it for 14 built-in materials, each with its source, page and the web address it was read
from. `shear_modulus_of` finds a design's copy of a built-in material by its name and density. Where a source gives a
range, the lower value is kept. The woods and the plywood have no range, only averages, so about
half of all sheets are softer than the value here ([how much](#wood-varies)). Metals are given in ksi (1,000 psi) and Msi (10⁶ psi); 1 Msi is
6.895 GPa.

| Material | shear modulus $G$ (GPa) | Source | Basis |
|---|--:|---|---|
| Aluminum 6061 | 26.2 | MIL-HDBK-5J, Table 3.6.2.0(b1): 3.8 × 10³ ksi | stated |
| Aluminum 7075 | 26.9 | MIL-HDBK-5J, Table 3.7.6.0(b1): 3.9 × 10³ ksi | stated |
| Steel (plain carbon) | 75.8 | MIL-HDBK-5J, Table 2.2.1.0(b): 11.0 × 10³ ksi | stated |
| Titanium Ti-6Al-4V | 42.7 | MIL-HDBK-5J, Table 5.4.1.0(b): 6.2 × 10³ ksi. TIMET gives 6.2 and 6.66 Msi | stated |
| Carbon fiber/epoxy | 4.83 | NCAMP (a composite-material qualification program) report on Hexcel 8552 AS4 tape: in-plane $G_{12}$ 0.70 Msi, room temperature | stated |
| Birch plywood | 0.750 | Riga Wood *Plywood Handbook*, Table 4.11: mean modulus in panel shear | stated, an average |
| Birch (yellow) | 1.04 | Wood Handbook ratio × bending modulus × 1.10 | derived, an average |
| Oak (northern red) | 1.11 | same | derived, an average |
| Maple (sugar) | 0.873 | same | derived, an average |
| Spruce (Sitka) | 0.725 | same | derived, an average |
| Basswood | 0.511 | same | derived, an average |
| Balsa | 0.138 | same | derived, an average |
| Acetal (Delrin) | 1.06 | data sheet $E/(2(1 + \nu))$ | derived |
| Nylon 6/6 | 0.490 | data sheet $E/(2(1 + \nu))$, conditioned | derived |

How the derived values are made:

- **Woods:** $G_{\mathrm{LT}}$ is the shear modulus in the plane along the grain and along the growth rings.
  The simulator takes the Wood Handbook's ratio $G_{\mathrm{LT}}/E_{\mathrm{L}}$ (Table 5-1) and multiplies it by an
  estimate of $E_{\mathrm{L}}$, the stiffness along the grain. As the table's footnote says, that estimate
  is the wood's bending modulus at 12% moisture raised by 10%. $G_{\mathrm{LT}}$ is the smaller of the two in-plane ratios
  for every wood listed. Eastern white pine is not in Table 5-1, so it has none. Martin marks solid
  wood at 0.070 to 0.120 × 10⁶ psi (0.48 to 0.83 GPa). The handbook's birch and oak are above that.
  $G_{\mathrm{LT}}$ holds with the grain along the span or the chord; a fin set records no grain
  direction. Grain at an angle, as along a swept leading edge, couples bending to twist, the
  coupled class of [In short](#in-short). With the grain 30° to 45° off the span or the chord, a
  free strip of the wood twists more easily. Read that way, $V_f$ is 1.47 to 1.59 times high for
  balsa and 1.17 to 1.34 for birch, spruce and basswood. These are inferences from Tables 5-1 and
  5-2 ([Tests](#tests)). A plate clamped at its root resists that coupling, so its sign is open.
- <a id="wood-varies"></a>**How much wood varies:** the Wood Handbook's tables give averages (Table 5-1, "average values"),
  and so does Riga's for its birch plywood ("mean modulus of rigidity"). The Handbook puts the bending
  modulus's coefficient of variation, the spread between pieces as a share of the average, at 22%
  (Table 5-6, p. 5-26). It gives none for $G$. If $G$ varies as much, one board in 20 has a $G$
  under 0.64 of the average. Such a fin flutters at 0.80 of the speed given here, or lower, since
  $V_f$ goes as $\sqrt{G}$. A fin given 200 m/s (656 ft/s) would then flutter at 160 m/s (525 ft/s).
  Riga gives no spread for its plywood. To cover a
  soft board, pass 0.64 of the value as your own $G_E$.
- **Plastics:** an unfilled plastic taken as isotropic (the same in every direction), from its data
  sheet's tensile modulus $E$ and Poisson's ratio $\nu$. Nylon soaks up water. Its *conditioned*
  value, measured after it has, is less than half the dry one.
- **Carbon fiber:** a unidirectional ply's in-plane $G_{12}$. That is a 0/90 laminate's in-plane
  shear modulus. Plies at ±45° raise it several times, so for such a laminate this reads low.
  That holds for flutter: on the built-in $G_{12}$ in place of each plate's own stiffness, the
  ratios are 0.52 to 0.72 on MIT's flat plates' onsets. It doesn't for a wash-in layup's
  divergence, where they are 1.00 to 1.29 on four of five plates
  ([laminate flutter onsets][laminate-note], §5). Those plates are one lab's, roots clamped, at
  11 to 29 m/s (36 to 95 ft/s), in air taken as 1 atm and 15 °C (59 °F), and no ratio is a bound.

No source found states a shear modulus for G10/FR-4: its data sheets give flexural moduli
only. There is none for PLA, ABS, PETG, polycarbonate or acrylic
either. For those, pass your own $G_E$ from a measurement or your supplier. A woven glass/epoxy
laminate is not isotropic, so $E/(2(1 + \nu))$ doesn't apply to it.

### Moduli in a warm fin

Every modulus in the table is a room-temperature value. MIL-HDBK-5J's tables give room-temperature
values (its section 1.4.1.1), and its figures the effect of temperature, as on the modulus of the
table's Aluminum 6061 (section 3.6.2.1). NCAMP tested its carbon ply at room temperature, 70 °F
(21 °C). A fin in fast flight is warmer, and a warm material is softer. So a warm fin's $G_E$ is
lower, and its flutter speed lower than the one given: the flattering side.

The air slowed against the fin's surface turns its speed into heat. The surface heats toward the
recovery temperature, the temperature at which it would stop taking in heat. Its rise above the
air's temperature grows with the square of the Mach number $M$ (NACA TN 2077, eq. 1, p. 2):

$$
T_{\mathrm{aw}} = T\left(1 + r\,\frac{\gamma - 1}{2}\,M^2\right)
$$

Here $T_{\mathrm{aw}}$ is the recovery temperature, $T$ the air's, $\gamma = 1.4$ air's ratio of
specific heats, and $r$ the recovery factor. In the turbulent boundary layer of a flat plate at
Mach 2.4, TN 2077 measured $0.884 \le r \le 0.897$ (p. 1). With $r = 0.89$ in the standard
atmosphere, a fin at Mach 1.05 at sea level, just past the example rocket's top Mach number of 1.02,
heats toward a temperature of 345 K (72 °C). At 3 km (1.9 mi) up, that temperature is 376 K (103 °C)
at Mach 1.5, 460 K (187 °C) at Mach 2 and 699 K (426 °C) at Mach 3. Lower down it is hotter: at Mach 2 at sea
level, 493 K (220 °C), and 528 K (254 °C) there on a day at 35 °C.

The leading edge, where the air stops, heats toward the stagnation temperature, $r = 1$. At Mach 2
and an altitude of 3 km (1.9 mi), that temperature is 484 K (210 °C).

How much a material softens depends on the material. NCAMP's carbon ply, soaked with moisture and
tested at a temperature of 250 °F (121 °C), had $G_{12} = 0.34\,\mathrm{Msi}$. That's under half
its $0.70\,\mathrm{Msi}$ at room temperature (Table 3-3). Its resin's glass transition
temperature, where it turns soft, is 400 °F (204 °C) dry and 321 °F (161 °C) wet.

$V_f$ goes as $\sqrt{G_E}$ and the figure 3 ratio as $1/G_E$. Take the carbon fins of
[A rocket's fins](#a-rockets-fins), and soften them as far as NCAMP's hot, wet ply. Their $V_f/V$
would fall to $1.49\sqrt{0.34/0.70} = 1.04$, and their figure 3 ratio rise to
$0.45 \cdot 0.70/0.34 = 0.93$. A fin at Mach 2 and an altitude of 3 km (1.9 mi) heats toward
460 K (187 °C), a temperature past this resin's wet glass transition. Its leading edge's
temperature, 484 K (210 °C), is past the dry one too, so it could be softer still.

No source here gives a fin's temperature over a boost, so how far a fin softens in flight isn't
measured. For a fin near Martin's band, a modulus measured at the fin's flight temperature is the
one to pass.

## Tests and references

The tests that pin the criterion, and the sources it comes from.

### Tests

In `crates/hpr-sim/src/flutter.rs`, unless named otherwise:

| Test | What it pins |
|---|---|
| `flutter_denominator_matches_tn_4197_eq_18` | The constant against Martin's 39.3 psi, and $D$ against eq. 18 on three panels at two pressures, to his rounding; twice Loft's constant ([its lesson](../decisions-and-roadmap.md#l32)) |
| `martins_worked_examples` | Both of Martin's examples on his grid, and his three verdicts and his titanium design against the band, through `figure_3_ratio` (the tables above) |
| `scaling_laws_in_thickness_shear_modulus_and_pressure` | $V_f$ as $(t/c)^{1.5}$, $\sqrt{G_E}$, $1/\sqrt{p}$ and $a$, to 1e-12; $q_f$ the same in three atmospheres |
| `the_halved_constant_reads_a_higher_flutter_speed` | The halved constant printed in *Peak of Flight* #291 and #411, and Loft's, reads $\sqrt{2}$ above eq. 18's flutter speed on three panels in two airs, and $V_f/V$ higher by the same factor: the flattering side, which [When fins flutter](../when-fins-flutter.md) marks |
| `taper_factor_against_the_frequency_factors` | $(\lambda + 1)/2$ against $1/(f_1^2 f_2^2)$: 3% at $\lambda = 0$, as much as 47% at $\lambda = 0.308$; from $\lambda = 0.870$ the smaller, $V_f$ up to 1.04% high at $\lambda = 0.943$ |
| `angled_wood_grain_reads_the_flutter_speed_high_on_a_free_strip` | Wood grain 30° to 45° off the span or the chord, read as a free strip from the Wood Handbook's Tables 5-1 and 5-2: $V_f$ 1.47 to 1.59 times high for balsa, and 1.17 to 1.34 times for birch, Sitka spruce and basswood |
| `a_fin_past_its_flutter_speed_below_the_band_warns` | At Mach 2.5, a fin at $V_f/V$ 0.88 lies below the band and warns of [#1769](https://github.com/nrdptel/fusionspace-eridanus/issues/1769); at 1.02, and at 0.78 in the band, it doesn't. Cases just either side of each edge warn on the warning side only. Every reading warns of [#675](https://github.com/nrdptel/fusionspace-eridanus/issues/675), with a flight or without |
| `the_margin_is_the_flights_least_at_its_peak_dynamic_pressure` | On the flight of Valetudo (a RocketPy example rocket), the margin is at max q and at or below every row of a 1 ms record; $V_f$ from each row's pressure and speed of sound agrees with $\sqrt{q_f/q}$, to 1e-12; no peak gives `None`, a peak that isn't a number is refused |
| `a_flight_cut_short_in_its_boost_has_no_margin` | A time cap at 0.8 s, in Valetudo's boost, would read $V_f/V$ over 1.5 times high, and is refused; one after the apogee keeps its margin |
| `a_rockets_weakest_fin_set_is_not_always_its_first` | The synthetic two-stage design's two fin sets against $q_f$ worked by hand: the second set flutters at about a fifth of the first's dynamic pressure |
| `a_trapezoidal_fin_set_gives_its_panel`, `out_of_range_inputs_are_refused` | A fin set's $A$, $\lambda$ and $t/c$; elliptical and reverse-tapered fins, a taper outside 0 to 1 and inputs that aren't positive are refused by name, from code and from JSON |
| `hpr_design::materials::tests::shear_moduli_reproduce_the_sources` | Each built-in modulus against its source's numbers |

### References

- D. J. Martin, *Summary of Flutter Experiences as a Guide to the Preliminary Design of Lifting
  Surfaces on Missiles*, NACA TN 4197, 1958. Flutter past Mach 1, pp. 4–5; appendix, eqs. 1 to
  19, pp. 11–15; examples, pp. 6–7; figures 3 and 4, p. 19.
- T. Theodorsen and I. E. Garrick, *Mechanism of Flutter: A Theoretical and Experimental
  Investigation of the Flutter Problem*, NACA Report 685, 1940. Martin's ref. 6, the source of his
  eq. 1; not read for this project.
- MIL-HDBK-5J, *Metallic Materials and Elements for Aerospace Vehicle Structures*, 2003.
- Forest Products Laboratory, *Wood Handbook*, FPL-GTR-190, 2010, Tables 5-1, 5-2, 5-3a and 5-5a.
- NCAMP, *Hexcel 8552 AS4 Unidirectional Prepreg Qualification Statistical Analysis Report*,
  NCP-RP-2010-008 Rev D, 2011, Table 3-3.
- J. R. Stalder, M. W. Rubesin and T. Tendeland, *A Determination of the Laminar-,
  Transitional-, and Turbulent-Boundary-Layer Temperature-Recovery Factors on a Flat Plate in
  Supersonic Flow*, NACA TN 2077, 1950. Eq. 1, p. 2; the measured factors, p. 1 and p. 13.
- NASA Marshall Space Flight Center, *Astronautic Structures Manual*, volume II, NASA TM X-73306,
  1975. Section B8.4, torsion of thin-walled open sections, pp. 8–12.
- Riga Wood, *Plywood Handbook*, 2022, Table 4.11.
- Celanese, Zytel 101L NC010 data sheet, 2023; Delrin 100P NC010 data sheet.

The decision behind these choices is [ADR-078][adr-078], from the
[M1.10b milestone](../decisions-and-roadmap.md#m1-10b).

[adr-078]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0078-fin-flutter-by-naca-tn-4197-the-lower-reading.md

[onsets-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flutter-measured-onsets.md
[transonic-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/transonic-fin-flutter-onsets.md
[tests-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-flutter-tests.md
[laminate-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/laminate-fin-flutter-onsets.md
[mount-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-root-mounting-stiffness.md
