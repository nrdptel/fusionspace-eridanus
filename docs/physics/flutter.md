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
  Mach 1.3.

  Against measurement, HPR Sim's flutter speed is anywhere from 76% below to 81% above the speed at
  which 85 published fins and wings were measured to begin fluttering ([Held to
  measurement](#held-to-measurement)). Above is the flattering side: HPR Sim calls a speed safe at
  which that fin fluttered. Flat plates of one metal, or of printed plastic, all read below. Against
  the root chord, each is at most a quarter as thick as [the example rocket's fins](#a-rockets-fins),
  and all were clamped at the root. That doesn't clear a flat hobby fin up to HPR Sim's speed: a softer
  root can put some of the same plates above, an inference ([A softer root](#a-softer-root)). A plate
  turned forward into the wind reads highest. Wings that thin toward the tip, a weakened one in thin
  air near Mach 1, some laminates, most built-up wings and most solid swept wings read above too. Plates and one wing that
  bent away before they fluttered did it at speeds as low as 0.22 of HPR Sim's flutter speed.

  Martin's line, the reading that decides below Mach 2, puts none of the scored fins on its safe
  side, but most of them are too flimsy to test it. Nine more wings were seen shaking in flight,
  at speeds no table settles. The line puts three of those on its safe side, each with a doubt that
  [the section on them](#martins-line-on-the-same-fins) gives.

  None of them is a fin glued to a tube, and none is a bound: a hobby fin may flutter further below
  HPR Sim's speed than any of these did ([evidence row G22](../evidence.md#g22)). Where the
  source allows two readings, the simulator takes the one with the lower flutter speed, with four
  exceptions ([Readings where the source leaves room](#readings-where-the-source-leaves-room)). That
  doesn't make the whole result conservative.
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

## Held to measurement

HPR Sim's flutter speed, set beside the speeds at which other people's fins and wings were measured
to flutter, and beside two other calculators.

### The fins and the score

The fins come from published tests: wind tunnels at Baghdad, Belgrade, Liège, MIT, NASA's Langley
center and Britain's Royal Aircraft Establishment (RAE), rockets flown by the last two, and a bomb
Langley dropped. There are 92, of 85 designs: seven repeat one of three of the RAE's. A test enters if its
report tabulates the speed at which flutter began in air at a small angle, and if one shear modulus
follows from its text, its tables, a handbook or lamination theory, which works out a layup's
stiffness from its plies'. A fin's size is no reason to leave it out, and neither is its answer.
Three kinds of test stay out all the same: one that may be among the points Martin drew his line
through, an outline that isn't a trapezoid, and a fin whose root was cut away or freed to see what
that does. A plate that bent away before it fluttered is [listed apart](#plates-that-bent-away-first).
Each number is in one file, [`measured-onsets.toml`][onsets-data], with its table and page. Each
outline, modulus and test's air is marked measured, stated, derived or assumed there. The reading of each report is in the
research notes, first among them [measured flutter onsets][onsets-note].

HPR Sim works out each fin's flutter speed $V_f$ the way it does a design's. The error is

$$
\frac{V_f}{V} - 1
$$

with $V$ the speed at which the fin began to flutter. Above zero is the flattering side.
Some fins fluttered at many speeds, each in air of its own density. The one scored is the onset at
the lowest dynamic pressure, where the error is highest. Where a report doesn't give its air, as
the RAE's and MIT's don't, it is taken at sea level. Thinner air than that would raise the error.

Some fins have more than one modulus to choose from, and each is called a *reading* here. A fin of
one metal or plastic has one, its material's. A laminate can have its whole layup's in twist and one
ply's, which is what HPR Sim's built-in carbon fiber gives. MIT's plates have both by two sets of ply
constants, so four. Langley's spruce wings have three: two by a handbook's ratios and one by bench
loads. The RAE's evenly swept wings have two, one measured along the airflow and one square to the
sweep.

A built-up wing has no one material, so its modulus comes from its measured twisting stiffness by
Martin's eq. 12. Don't measure a flat plate that way: eq. 12 reads a flat plate as twice as stiff as
its material, which would put every plate's speed here $\sqrt{2}$ times higher, 41% ([readings where
the source leaves room](#readings-where-the-source-leaves-room)).

Take Belgrade's e-glass plate: 180 mm (7.1 in) at the root, 90 mm (3.5 in) at the tip, 262 mm (10.3
in) in span and 0.65 mm (0.026 in) thick. Over ten runs it fluttered from 19.6 m/s (64 ft/s). On its
laminate's modulus of 7.96 GPa, eq. 18 gives 10.7 m/s (35 ft/s), which is 45% below the test. On the
modulus of one ply, 4.3 GPa, it gives 7.9 m/s (26 ft/s), 60% below the test.

### How far off it is, by kind of fin

Each row gives the range over its designs, on every reading of their stiffness unless the row names
one. It comes from [the validation report][latest], which lists every fin.

| Kind of fin | Designs | Onset Mach number | Error against the tests, lowest to highest |
|---|---:|---:|---:|
| Flat aluminum plates | 11 | 0.08 to 1.64 | −76% to −19% |
| Fiberglass and 3D-printed plates | 2 | 0.03 to 0.06 | −60% to −45% |
| MIT's graphite plates, unswept: the laminate's modulus | 6 | 0.06 to 0.08 | −38% to +47% |
| The same plates: one ply's modulus | 6 | 0.06 to 0.08 | −42% to −20% |
| MIT's graphite plates turned 30° forward: the laminate's | 3 | 0.06 to 0.07 | −8% to +81% |
| The same plates: one ply's | 3 | 0.06 to 0.07 | −26% to −5% |
| Glass/polyester wing with an airfoil section, its stiffness calculated | 1 | 0.16 | +26% |
| Solid steel and aluminum wings that thin toward the tip | 2 | 0.85 to 0.99 | +56% to +57% |
| Solid magnesium wing swept 45° | 1 | 1.15 | +21% |
| Laminated mahogany wing swept 45°, in dense air | 1 | 0.45 | −1% |
| The same design weakened by drilling, in thin air | 1 | 0.95 | +53% |
| Laminated spruce wings on rockets | 3 | 0.98 to 1.15 | −46% to −24% |
| RAE's straight wings on rockets | 16 | 0.44 to 0.98 | −8% to +42% |
| RAE's swept wings on rockets | 31 | 0.47 to 1.42 | −18% to +47% |
| RAE's sharply tapered deltas, six on rockets | 7 | 0.12 to 1.14 | −34% to −6% |

The metal, fiberglass and plastic plates, in the first two rows, are at most about half a percent as
thick as their root chord.
[The example rocket's fins](#a-rockets-fins) are four times that. None of the plates is G10. So their
reading low doesn't say which side a G10 or aluminum fin of a hobby thickness is on.

What puts the speed above the onset:

- **A plate turned forward into the wind.** The largest error against a test, 81%, is on one of
  MIT's graphite plates, turned 30° forward in its clamp. Its tip had bent 20 cm (7.9 in) out of a
  305 mm (12 in) span by the time it fluttered. Eq. 18 knows neither the sweep nor the bend.
- **A wing that thins toward its tip.** Two of Langley's solid wings, one steel and one aluminum,
  are 4% thick at the root and 2% at the tip. HPR Sim takes one thickness for a fin, the root's, and
  reads 56% and 57% above the tests. On the mean thickness it would read 1% and 2% above the
  measured onsets. Two wings can't show that the mean is the right one to take. A fin sanded
  thinner toward its tip would read high the same way.
- **Plies that couple bending to twist.** MIT's plates with plies at +30° or +45° to the span turn
  their tips nose down as they bend. Unswept, on the laminate's own modulus, they read up to 47%
  above the tests. On one ply's, as with the built-in carbon fiber's, every plate that fluttered
  reads below, swept or not. Of 13 plates that bent away first, up to 8 read above on it all the same,
  by up to 1.9 times.
- **Thin air, near Mach 1.** AGARD wing 445.6, a standard test wing weakened by drilling, fluttered
  at Mach 0.95 in air a twentieth as dense as at sea level, where HPR Sim reads 53% high. In dense
  air at Mach 0.34 the same design reads 7% below. Speed matters too: in air nearly as thin it reads
  47% above at Mach 0.87 and 16% above at Mach 1.14. Eq. 18 carries the air's pressure, but neither
  its mass against the wing's nor the Mach number.
- **Solid swept wings.** A solid magnesium wing swept 45° reads 21% above its test at Mach 1.15. The
  RAE's four of solid spruce, swept 20° to 60°, read 17% to 43% above their tests at Mach 0.65 to
  1.10. Nothing here is closer to a solid swept hobby fin flown that fast. Langley's three of
  laminated spruce read 24% to 46% below their tests, so the sign isn't settled.
- **Built-up wings.** The RAE's 54 straight and evenly swept wings include those four of solid spruce.
  Of the 54, 52 read above on at least one reading of their stiffness. Most are a frame with a skin, or a plywood sheet and a spar filled out
  with balsa. The seven deltas scored, whose tips are about a seventh of the root or less, all read below.
  An eighth, of solid spruce, would read 27% above its test if the bursts it flew through were
  flutter ([below](#martins-line-on-the-same-fins)).

The scored onsets run from Mach 0.03 to 1.64, and every fin that reads high fluttered at Mach 1.42
or below. Above Mach 1.64 there are only further onsets of six aluminum plates, up to Mach 3. Those
plates are under 0.3% thick, and all of them read far below. So none of this says how far off HPR
Sim's speed is for a thicker fin at Mach 2.

The fins are 0.22% to 10% as thick as their root chord. Of the 92, 76 lie inside the range of
Martin's figure 4, 1% to 10%. Being inside it doesn't protect a fin: the two solid wings that read
56% and 57% above their tests are 4% thick. The plate that reads 81% above its test is 0.91% thick,
just outside.

**None of this is a bound.** Don't divide HPR Sim's speed by 1.81 and call the result safe. No fin
here is glued to a tube, and some tests left out of the score read higher still ([What was left
out](#what-was-left-out)). The guide says what to do with the speed instead ([When fins
flutter](../when-fins-flutter.md)).

### Martin's line on the same fins

None of the 92 is on the line's safe side, but that says little for the line, because few of these
fins test it. All are on its flutter side or, on one reading of one wing, in its band. The line can
only call a fin safe when its flutter speed, by eq. 18, is past Mach 2. Most of these are far too
flimsy for that: only 21 have a ratio under twice the band's top, on the reading nearest to it. All of them fluttered, so none
shows whether the line passes a fin that is sound. The ratio is taken at the air pressure of each
fin's test.

Nine more wings shook on Langley's and the RAE's rockets, at speeds no table settles, so only the
line can be checked, here at sea-level pressure. Six are on its flutter side. Three are on its safe
side (the codes are the validation report's):

- **A delta with steel let into its middle** (`l54d12a`) fluttered from about Mach 1.7. Langley
  calculated an effective modulus of 13.8 GPa (2.0 × 10⁶ psi) from the section halfway out. On that
  the ratio is 0.18, below the band's 0.25. But a wing of its design was also loaded on a bench. By
  how far that twisted, the modulus is 3.4 to 6.2 GPa (0.5 to 0.9 × 10⁶ psi), depending on how far
  out the twist is read, and the ratio is 0.71 to 0.39, the flutter side. Point loads twist a plate
  more than a pure torque does, so the bench reads low, which favors the line. HPR Sim takes the
  modulus it's given: one worked out from a section can flatter a wing with soft edges.
- **A solid magnesium model of a fighter's wing** (`sl54g29-3`) has a ratio of 0.10. It shook on and
  off from Mach 0.90 to 1.24, weakly, in bending with no twist. Martin's criterion is for bending
  and twist together, so neither the line nor the speed covers that.
- **A solid spruce delta** (`rm-3231-1179`) has a ratio of 0.23. It shook in bursts, most clearly
  near Mach 1.63, and its report couldn't say for certain that this was flutter. If it was, HPR
  Sim's speed is 27% above the one measured.

So a fin on the line's safe side isn't proved sound. Above Mach 2 the line has a gap of its own, in
[#1769](https://github.com/nrdptel/fusionspace-eridanus/issues/1769).

### What was left out

The report lists the tests that were read and not scored, why, and what HPR Sim's speed would be
over it where that can be worked out. These read furthest on the flattering side, or failed some other
way than flutter:

- **MIT's plates held at 8° to 12° to the air.** HPR Sim's speed is up to 2.45 times the one at
  which they fluttered there, and up to 5.6 times on the plates that bend away at small angles. Eq.
  18 is for small angles.
- **The solid magnesium model above,** which shook in bending alone: about three times. An earlier
  model of that airplane, pitching to large angles, shook a little at under a quarter of HPR Sim's
  speed, from flutter or from separated flow.
- **Langley's thin wings on rockets,** which went on fluttering as they slowed, at speeds as low as
  0.45 times HPR Sim's ([fin flutter tests][tests-note], §2). Where the start was seen, HPR Sim's
  speed is at most 14% above it. On the delta with steel in its middle it is 43% above or more, by
  the calculated stiffness.
- **Four of Langley's older wings that broke another way.** Three bent away, by divergence or
  because the model was unsteady, and one broke as its model pitched. HPR Sim's speed is 1.31 to 1.92
  times the one at which they broke.
- **Four of the RAE's straight wings whose skins failed under suction:** 1.38 to 1.51 times the speed
  at which they broke. Their report gives no flutter speed for them.

The highest of the rest is a swept wing of laminated wood in resin (compreg). Its stiffness is
printed only as a curve along the span, and by where on the curve it's read, HPR Sim's speed is
between 9% below and 80% above the onset ([transonic flutter onsets][transonic-note], §2).

One is a hobby rocket's: the fins of the Portland State Aerospace Society's LV2c, seen fluttering on video. What they were made of
isn't stated. HPR Sim's speed is 18% to 51% below the speed they were seen at if they were G10, as
inferred, and 23% to 51% above if they were aluminum ([fin flutter tests][tests-note], §5).

### Plates that bent away first

Thirteen more of MIT's plates didn't flutter first, and nor did one RAE wing built that way. They
bent away and stayed there: divergence, a static failure that eq. 18 has no term for. It takes plies
that turn the tip nose up as it bends, or a plate turned forward into the wind. The plates went at
10 to 24 m/s (33 to 79 ft/s), and HPR Sim's flutter speed was 1.23 to 4.45 times that. The report
lists each one. A fin swept forward, or a laminate laid up that way, can fail far below the flutter
speed HPR Sim gives. Mounting sets the sign: one thesis's plates of this kind were its other plates
turned over ([laminate flutter onsets][laminate-note], §4).

### A softer root

Most of the scored fins tested in tunnels were clamped, bolted or built in at the root. For the RAE's
wings on rockets, the record says only that they were on the body or through it. None was glued to a tube. A softer root mostly lowers the onset, and HPR Sim's speed takes no
account of it: the flattering side. In a supersonic tunnel, halving the stiffness of
a wing's root spring cut its onset speed to between 0.44 and 0.65 times what it was. That is enough
to put some of the flat plates that read below above their onset (an inference). On one missile elevator,
softening the spring past a point raised the flutter speed again, at one Mach number. That is no
reason to count on a softer root helping a fin ([root mounting stiffness][mount-note], §2).

### Two other calculators

RocketPy's flutter function and John Bennett's calculator were run on the same fins and moduli.

- **RocketPy** 1.13.0 reads $\sqrt{2}$ times HPR Sim's speed on every fin, since its constant is
  half of eq. 18's ([the halved constant](#the-line-in-martins-data)). So its largest error is 155%.
  Release 1.14.0's source, as its documentation showed it on January 2, 2027, has the same constant
  ([flutter onsets read for the score][score-note], §4).
- **Bennett's calculator** uses the constant corrected in 2023. It agrees with HPR Sim within 1% on
  a fin symmetric about its mid-chord. On a swept fin it gives a lower speed, by as much as 2.2
  times. On the plates turned forward it stops without an answer. The whole difference is one
  choice. It takes $\varepsilon$, how far the fin's mass sits behind the quarter chord, from the
  whole outline's centroid, the middle of its area; Martin's constant holds the section's at 0.25.
  Divide that out, and the two agree within 0.1% on every fin it answers for and on its own three
  trapezoidal examples, one of them once the millimeter rounding in its outline file is allowed for.
  Its two other examples, `peregrine_rocket.py` and `poly_rocket.py`, aren't trapezoids, so HPR Sim
  has no speed to compare.
  Its largest error is 57%, on the aluminum wing that thins toward its tip.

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
  published tests, coupled laminates, plates turned forward, built-up wings, wings thinner
  toward the tip, soft-edged wings and solid swept wings fluttered below its speed. One
  soft-edged wing did though it passed figure 3's band too. It leaves out how a fin is mounted.
  Take its readings as a screen, not a bound. The built-in moduli are room-temperature values. A
  fin warms in flight, toward about 345 K at Mach 1.05 at sea level and 460 K at Mach 2 at 3 km
  up. It is hotter lower down or on a hot day. A section thinner toward its edges than an
  airfoil's, such as a double wedge, is softer in torsion than its material's modulus gives.
  Either puts the flutter speed high (#1807 names both). The built-in wood and plywood moduli
  are averages, so a sheet softer than average flutters below the speed given too
help: https://github.com/nrdptel/fusionspace-eridanus/issues/675
```

The columns `V_f 0 m` and `V_f 3 km` are eq. 18's flutter speed in standard air at sea level and
3 km (1.9 mi) above it. `D/G_E` is the figure 3 ratio at the launch site's pressure.

- **Aluminum** passes both readings. Its figure 3 ratio is well below the band, and at max q the
  rocket flies at under a third of $V_f$. A ratio below the band is no guarantee on its own:
  Langley's delta with steel let into its middle sat below it, at 0.18 on its calculated stiffness,
  and fluttered from about Mach 1.7 ([Martin's line on the same
  fins](#martins-line-on-the-same-fins)).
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

Most of these give the lower of the flutter speeds the source allows. Four can go the other way.
They are the root's thickness on a fin that thins toward its tip, the modulus of a fin that thins
toward its edges, Martin's taper factor near a rectangle, and a booster's max q.

- **Thickness ratio at the root.** Martin's wings keep one thickness ratio from root to tip. A
  hobby fin keeps one thickness, so its ratio grows toward the tip. The simulator takes the root's,
  the smallest. That holds only for a fin of one thickness. On a fin thinned toward its tip the root's
  thickness reads high: by 56% and 57% on two tested wings ([how far off it
  is](#how-far-off-it-is-by-kind-of-fin)).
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

- **Woods:** $G_{\mathrm{LT}}$ is the shear modulus in the plane along the grain and along the
  growth rings. The simulator takes the Wood Handbook's ratio $G_{\mathrm{LT}}/E_{\mathrm{L}}$
  (Table 5-1) and multiplies it by an estimate of $E_{\mathrm{L}}$, the stiffness along the grain.
  As the table's footnote says, that estimate is the wood's bending modulus at 12% moisture raised
  by 10%. $G_{\mathrm{LT}}$ is the smaller of the two in-plane ratios for every wood listed. Eastern
  white pine is not in Table 5-1, so it has none. Martin marks solid wood at 0.070 to 0.120 × 10⁶
  psi (0.48 to 0.83 GPa). The handbook's birch and oak are above that. $G_{\mathrm{LT}}$ holds with
  the grain along the span or the chord; a fin set records no grain direction. Grain at an angle, as
  along a swept leading edge, couples bending to twist, as the plies of [some plates
  above](#how-far-off-it-is-by-kind-of-fin) do. With the grain 30° to 45° off the span or the chord,
  a free strip of the wood twists more easily. Read that way, $V_f$ is 1.47 to 1.59 times high for
  balsa and 1.17 to 1.34 for birch, spruce and basswood. These are inferences from Tables 5-1 and
  5-2 ([Tests](#tests)). A plate clamped at its root resists that coupling, so its sign is open.
  Three wings of laminated spruce, flown on rockets with their outer plies at an angle to the span,
  read 24% to 46% below. They sat on plates welded to a sleeve, and their center ply ran along the
  stream, so the grain's own effect isn't isolated.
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
| `hpr_validate::flutter::tests::each_fins_error_and_side_are_pinned` | Every measured fin's error and its side of Martin's line, on each modulus, against a separate calculation; multiplying HPR Sim's speed by $\sqrt{2}$ fails it |
| `hpr_validate::flutter::tests::no_other_onset_of_a_fin_reads_higher` | The onset scored is the one with the largest error |
| `hpr_validate::flutter::tests::derived_moduli_follow_from_their_sources` | The laminates', the plastic's, the wood's and the twist-tested panels' moduli, worked out again |
| `hpr_validate::flutter::tests::a_row_that_contradicts_itself_is_refused` | A tabulated onset whose own density, speed and dynamic pressure disagree by more than 4% isn't scored |
| `hpr_validate::flutter::tests::a_printed_mach_number_that_disagrees_with_its_speed_is_not_scored` | The RAE's wings are scored on their speed; three of their Mach numbers disagree with it |
| `hpr_validate::flutter::tests::each_seen_wings_side_is_pinned` | The nine wings whose onset no table settles, against Martin's line |
| `hpr_validate::flutter::tests::rocketpys_speed_is_the_square_root_of_two_above`, `bennetts_calculator_agrees_but_for_its_centroid` | [Two other calculators](#two-other-calculators), on every fin |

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
[score-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flutter-onsets-read-for-the-score.md
[tests-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-flutter-tests.md
[laminate-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/laminate-fin-flutter-onsets.md
[mount-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-root-mounting-stiffness.md
[onsets-data]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/flutter/measured-onsets.toml
[latest]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md#fin-flutter-held-to-measured-onsets
