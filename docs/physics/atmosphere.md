# Atmosphere

Learn how HPR Sim builds the air at each height from a standard atmosphere, field conditions or a
sounding, and what an altimeter reads.

## In short

- **What it models:** the air's temperature, pressure, density, speed of sound and viscosity by
  height. It covers the 1976 U.S. Standard Atmosphere, optionally shifted to field conditions,
  humid air, and weather-balloon soundings or forecasts. It also gives the pressure altitude a
  barometric altimeter reads.
- **Sources:** the *U.S. Standard Atmosphere, 1976*; the WMO's *Guide to Instruments and Methods
  of Observation* (WMO-No. 8, 2023); the CIPM-2007 moist-air density formula (Picard et al.,
  2008).
- **How well it is validated:** every value within 0.1% of the 1976 tables at 32 altitudes in the range
  −2 to 86 km (−1.2 to 53 mi). Humid density is within 0.05% of CIPM-2007 over the formula's range, 15–27 °C.
  Against RocketPy, its density agrees within 4e-4 over the 23 heights its parachute descents
  sample ([Recovery](recovery.md#against-rocketpy)). Its pressure altitude matches two flight
  logs' own altimeter readings of their pressure, to 0.195 m (0.64 ft) and 1.321 m (4.33 ft)
  ([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md)).
  The air itself has no real-flight check.
- **What it leaves out:** a real day's changes aloft. A field-condition offset holds all the way
  up, so higher flights need a sounding. An offset of +20 K at a field elevation of 1,400 m (4,593 ft) puts
  density +30% off the standard's at 30 km (19 mi). Viscosity ignores humidity, which lowers it 2.1% at 30 °C and
  saturation.

## Code and sources

Code: `hpr_atmos::ussa76` (the standard and its offsets), `hpr_atmos::moist` (humid air),
`hpr_atmos::profile` (soundings and forecasts), `hpr_atmos::column` (whether a file's levels could
be air on Earth), and the `Atmosphere` trait in `hpr_atmos::air`.

Sources:

- **[USSA]** *U.S. Standard Atmosphere, 1976*, `NOAA-S/T 76-1562`, part 1, pinned as
  `us-std-atmosphere-1976`. Equation, table and page numbers below are its own.
- **[WMO]** WMO-No. 8, *Guide to Instruments and Methods of Observation*, Vol. I (2023),
  `wmo-no8-vol1-2023`.
- **[CIPM]** A. Picard et al., "Revised formula for the density of moist air (CIPM-2007)",
  *Metrologia* 45 (2008) 149–155, `picard-2008-cipm-2007`.
- **[310]** MIL-HDBK-310, *Global Climatic Data for Developing Military Products*, U.S. Department
  of Defense (1997), section 5.3.1, `mil-hdbk-310`.
- **[extremes]** World Meteorological Organization, [Archive of Weather and Climate
  Extremes](https://wmo.asu.edu/content/world-meteorological-organization-global-weather-climate-extremes-archive).

## The standard atmosphere

The height datum, the 1976 standard, offsets for a site's conditions, and pressure altitude.

### Height datum

Every atmosphere is queried with **geometric height above mean sea level** (`height_msl_m`). The
core's heights are ellipsoidal ([Frames](frames.md)), so the flight engine subtracts the geoid undulation
first: $H_{\mathrm{msl}} = h - N$. Samples carry an `extrapolated` flag, set whenever a model answers outside
the range it is defined or tabulated over.

A flight doesn't collect that flag sample by sample. It compares its own lowest and highest
heights above mean sea level (the ground, and the highest point any body reached) with the end
levels of a tabulated wind and air (`Wind::table_heights_msl_m`, `Atmosphere::table_heights_msl_m`),
and records each end it went past, and by how much, in `hpr::Flight::beyond_tables`. `hpr sim`
and `hpr mc` print each as a warning at the profile's file
([issue #1222](https://github.com/nrdptel/fusionspace-eridanus/issues/1222)). Past the top, the
wind is the top level's held, so where the real wind keeps its direction and grows with height,
the drift there reads short and the landing too far upwind, which for a flight that drifts
downwind of the pad is too close to it: the flattering side for a range safety officer. The
issue's worked case: a profile cut at the 500 hPa pressure level, its top about 5.6 km (3.5 mi)
up, under a jet stream whose wind grows from 20 m/s (66 ft/s) at the top level to 30 m/s
(98 ft/s) at 7.2 km (4.5 mi) and 38 m/s (125 ft/s) at 9.2 km (5.7 mi). A flight to 9.0 km
(5.6 mi) on a drogue falling at 25 m/s (82 ft/s) drifts about 1.3 km (0.81 mi) short on the way
down to the top level alone.

### The 1976 standard, −5 km (−3.1 mi) to 86 km (53 mi)

Seven layers in geopotential altitude $H$, each with a constant gradient of the molecular-scale
temperature $T_M$. The last ends at 84.852 km (52.72 mi) of geopotential, and the standard atmosphere defines
them all ([USSA] Table 4):

| base $H_b$ (km′) | $L_{M,b}$ gradient (K/km′) |
|--:|--:|
| 0 | −6.5 |
| 11 | 0 |
| 20 | +1.0 |
| 32 | +2.8 |
| 47 | 0 |
| 51 | −2.8 |
| 71 | −2.0 |

Eq. (18) gives the geopotential altitude $H$ from the geometric altitude $Z$, with $r_0$ the
Earth's effective radius (below). Eq. (23) gives the temperature from the layer's base values
$H_b$ and $T_{M,b}$:

$$
\begin{aligned}
H &= \frac{r_0 Z}{r_0 + Z}, \\
T_M &= T_{M,b} + L_{M,b}\, (H - H_b)
\end{aligned}
$$

Pressure follows eq. (33a) where $L_{M,b} \ne 0$ and eq. (33b) where $L_{M,b} = 0$, with the
exponent $n = g_0' M_0/(R^* L_{M,b})$:

$$
\begin{aligned}
P &= P_b \left(\frac{T_{M,b}}{T_M}\right)^{n}, \\
P &= P_b \exp\left(-\frac{g_0' M_0 (H - H_b)}{R^* T_{M,b}}\right)
\end{aligned}
$$

Then eqs. (42), (22), (50), (51) and (52):

$$
\begin{aligned}
\rho &= \frac{P M_0}{R^* T_M}, \\
T &= \frac{T_M M}{M_0}, \\
a &= \left(\frac{\gamma R^* T_M}{M_0}\right)^{1/2}, \\
\mu &= \frac{\beta T^{3/2}}{T + S}, \\
\nu &= \mu / \rho
\end{aligned}
$$

- The constants:
  - $R^*$ is $8314.32\,\mathrm{J/(kmol \cdot K)}$ (p. 3), not CODATA's $8314.46$. Table 2 misprints the exponent's sign.
  - $M_0 = 28.9644\,\mathrm{kg/kmol}$, $g_0 = g_0' = 9.80665$, $r_0 = 6\,356\,766\,\mathrm{m}$.
  - $P_0 = 101325\,\mathrm{Pa}$, $T_0 = 288.15\,\mathrm{K}$, $\gamma = 1.40$, $\beta = 1.458\times10^{-6}$.
  - $S = 110.4\,\mathrm{K}$ (p. 19). Table 2 and p. 4 print 110 K, but the tables use 110.4 K: sea-level $\mu$
    is 1.7894e-5 Pa·s with it and 1.7912e-5 with 110.
- In the range 80 to 86 km (50 to 53 mi), $M/M_0$ comes from Table 8, interpolated linearly in $Z$. The printed tables
  leave it out there and print $T = T_M$ (p. 9). This model follows the equations, so its
  kinetic temperature there is up to 0.036%, and its viscosity up to 0.031%, below the print.
- Below the standard's range, under −5 km (−3.1 mi), the first layer continues. Above this model's ceiling
  of 86 km (53 mi), the atmosphere is isothermal at 186.87 K. Both are flagged. The real standard
  atmosphere is also isothermal from 86 to 91 km (53 to 57 mi), then warms, and its composition
  changes above 86 km (53 mi). Pressure and density there are rough, but tiny.
- Loft got this wrong (Loft lessons [L2](../decisions-and-roadmap.md#l2) to [L4](../decisions-and-roadmap.md#l4)):
  - It fed geometric altitude to geopotential formulas. At 11 km (6.8 mi) it gave 216.65 K and 22,632 Pa,
    against 216.774 K and 22,699.96 Pa.
  - It had only four layers, so at 70 km (43 mi) it gave 335 K against 219.6 K.
  - Its Sutherland constants gave a sea-level viscosity 1.3% above the standard's printed one.

### Offsets and launch-site conditions

`Ussa76::with_offset(ΔT, P₀)` adds $\Delta T$ to $T_M$ at every geopotential height and integrates eqs.
33a/33b from $P_0$, so the atmosphere stays hydrostatic. `Ussa76::anchored(Z, T, P)` picks $\Delta T$ and
$P_0$ so the profile passes through a measured temperature and pressure, such as field conditions.

This is **not** the aviation convention (ESDU 77022), which offsets temperature at equal pressure
altitude. Both are hydrostatic, but they differ aloft. At $H = 3000\,\mathrm{m'}$ with $\Delta T = +20\,\mathrm{K}$, the
aviation convention gives 289.95 K where this gives 288.65 K, and densities 0.38% apart
(`validation/oracles/atmosphere/conventions.py`). This choice keeps the lapse rate attached to
height, like a sounding; see [the atmosphere decision][adr-004].

**An anchor's offset holds all the way up,** which a real hot or cold day doesn't. Anchoring
+20 K at a field elevation of 1,400 m (4,593 ft), at the standard's pressure there, gives these densities against the
standard (`conventions.py`):

| height | how far the offset moves density off the standard's |
|--:|--:|
| 3 km (1.9 mi) | −5.7% |
| 20 km (12 mi) | +14% |
| 30 km (19 mi) | +30% |

Field conditions suit flights of a few kilometers; higher flights need a sounding.

### Pressure altitude: what a barometric altimeter reads

A [barometric altimeter](../glossary.md#barometric-altimeter) measures pressure, not height. It
turns the pressure into the height at which the 1976 standard has that pressure, its **pressure
altitude**, and subtracts the pad's. `Ussa76::pressure_altitude_m(P)` computes the same number,
so HPR Sim can read its own flight the way a logged flight was read
([Accuracy: real flights](../accuracy.md#real-flights)).

It inverts eqs. 33a and 33b in the layer whose base pressures bracket $P$. The first line below
is for $L_{M,b} \ne 0$, the second for $L_{M,b} = 0$, and $n$ is the exponent above:

$$
\begin{aligned}
H &= H_b + \frac{T_{M,b}}{L_{M,b}} \\
&\quad \times \left[\left(\frac{P}{P_b}\right)^{-1/n} - 1\right], \\
H &= H_b - \frac{R^* T_{M,b}}{g_0' M_0} \ln\frac{P}{P_b}
\end{aligned}
$$

In the standard's troposphere this is the altimeter formula

$$
\begin{aligned}
H &= 44330.8\,\mathrm{m} \\
&\quad \times \left[1 - \left(\frac{P}{101325\,\mathrm{Pa}}\right)^{0.190263}\right].
\end{aligned}
$$

The result is in
[geopotential](../glossary.md#geopotential-height) meters, m′, as an altimeter's is.

**A worked example.** An altimeter on a pad at 86,000 Pa reads 1,361.8 m (4,468 ft)′ there. At 58,000 Pa it reads
4,464.4 m (14,647 ft)′, so it logs a climb of 3,102.6 m (10,179 ft)′. Now make the day 20 K warmer than the standard all the way up,
with the same sea-level pressure. The same two pressures then lie 3,318.0 m (10,886 ft)′ apart. The rocket climbed
6.9% more than its altimeter says, and the altimeter reads 6.5% less than the climb. Warm air is
less dense, so pressure falls more slowly with height. In the troposphere, with the sea-level
pressure unchanged, the ratio is exactly $(T_0 + \Delta T)/T_0 = 308.15/288.15$.

**Where it is used.** The simulator's flights don't use it: they fly in the air of the day. The
real-flight comparison reads the simulator's height through it when the log is barometric
(`hpr_validate::real_flight::Barometer`). It takes the ERA5 pressure at the center of mass. Two logs
record their pressure, Prometheus's and Juno III's. Over the rows compared, their height column is
this reading less the first row's, to 0.195 m (0.64 ft) and 1.321 m (4.33 ft)
([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md)).

## Moist air and weather

Humid air, and profiles built from a sounding or a forecast.

### Moist air

An ideal mixture of dry air ($M_0$, $\gamma = 1.4$) and water vapor ($M_v = 18.01528\,\mathrm{kg/kmol}$,
[CIPM] §2.1). The first line is [WMO] Annex 4.B, eq. 4.B.1, in hPa with $t$ in °C. The density's
second form is [WMO] eq. 12.18:

$$
\begin{aligned}
e_w(t) &= 6.112 \exp\left(\frac{17.62\, t}{243.12 + t}\right), \\
e &= U e_w(T), \\
x_v &= e / p, \\
\rho &= \frac{p \left[(1 - x_v) M_0 + x_v M_v\right]}{R^* T} \\
&= \frac{p}{R_d T_v}, \\
C_p &= (1 - x_v) \frac{7}{2} R^* + x_v \cdot 4 R^*, \\
\gamma &= \frac{C_p}{C_p - R^*}, \\
a &= \left(\frac{\gamma R^* T}{M}\right)^{1/2}
\end{aligned}
$$

- Relative humidity is taken with respect to liquid water at every temperature, as
  radiosondes report it ([WMO] §12.1.2). No enhancement factor is applied. Near the surface it
  would raise $e$ by about 0.47%. That changes density by as much as 0.013% (at 40 °C and
  saturation), and less in cooler or drier air.
- The moist-air model's accuracy:
  - Density agrees with CIPM-2007 (a real-gas equation) to 0.047% over its range: 15–27 °C,
    600–1,100 hPa, dry to saturated. Ignoring humidity entirely is 0.4% off in air at 20 °C and 50% relative humidity.
  - Water vapor's $C_p$ is taken as $4R^*$, and its real value in air near 300 K is about 1% higher.
    In saturated air at 30 °C that moves $a$ by 0.009%.
  - Viscosity stays dry air's Sutherland value. By Wilke's rule with IAPWS R12-08 vapor
    viscosity, saturation at 30 °C lowers it 2.1%, which moves turbulent skin friction about
    0.4%.
  - All these numbers come from `validation/oracles/atmosphere/moist_air.py`.

### Sounding and forecast profiles

`SoundingProfile` takes the site's latitude and levels of geometric height, temperature, optional
pressure, optional relative humidity, and optional wind speed and direction. Humidity and wind
are given on every level or on none. A given pressure must be below the level beneath it, which
catches hPa entered as Pa.

- The profile works in WMO geopotential height $Z(z, \varphi)$ ([WMO] eqs. 12.15–12.16). Its
  gravity is the normal gravity at the site's latitude.
  - Surface gravity runs from 9.780 m/s² at the equator to 9.832 m/s² at the poles, ±0.27%
    around the standard's $g_0$.
  - Over 2 km (1.2 mi) of air at 293 K the same sounding's pressure falls 0.12% more at the pole than at the
    equator.
  - A latitude-free geopotential would leave errors of that size.
- Between levels, interpolation runs in $Z$:
  - $T$ and $U$ are linear in $Z$.
  - Pressure uses

    $$
    \begin{aligned}
    \ln P &= \ln P_i \\
    &\quad + \ln\frac{P_{i+1}}{P_i} \\
    &\qquad \cdot \frac{\ln(T/T_i)}{\ln(T_{i+1}/T_i)},
    \end{aligned}
    $$

    which is
    exact for a dry hydrostatic layer with $T$ linear in $Z$ and passes through both levels'
    pressures.
  - Levels sampled from the standard at its geopotential levels reproduce it between them to
    1e-12, at any latitude.
- Missing pressures above the lowest level are filled hydrostatically, with virtual
  temperature linear in $Z$ ([WMO] eqs. 12.17–12.18).
  - A dry fill agrees with direct integration under WGS 84 normal gravity to 2e-8. The limit is
    WMO's rounded surface gravity constants, 3–6e-8 low.
  - A humid fill agrees to 2e-5, because vapor pressure is exponential in $T$ and so not
    quite linear across the layer.
- Beyond the levels, the profile continues as the standard atmosphere anchored at the end
  level, and flags the sample. It evaluates the standard at the same geopotential, so still with
  the local gravity.
  - Below, it holds relative humidity.
  - Above, it holds the vapor mole fraction, capped at saturation, so a humid top doesn't
    carry water into the cold stratosphere.
  - The continued pressure is the dry standard's. It is hydrostatic for dry air. In humid air
    it falls up to $x_v(1 - M_v/M_0)$ faster (that share is 1.6% of the gradient at 30 °C and saturation).
- Soundings (Wyoming's `HGHT`) and forecasts (Open-Meteo's `geopotential_height`) report
  geopotential meters above sea level. Convert them with `geometric_from_wmo_geopotential_m`. At
  30 km (19 mi) that is 29.932 km (18.60 mi) of geopotential at 80° N and 29.7785 km (18.504 mi) at the
  equator. The standard's latitude-free $r_0$ formula is only for the standard itself.
- From an ERA5 file, `hpr_io::era5` builds this profile over a launch site at launch time from
  the day's reanalysis; see [ERA5 weather files](../format/era5.md).
- From Open-Meteo, `hpr_net::open_meteo` builds it from a forecast, or an archived one, on
  pressure levels; see [Launch-day weather](../weather.md).
- From a weather balloon, `hpr_net::wyoming` builds it from a radiosonde's sounding in the
  University of Wyoming's archive; see [Weather-balloon soundings](../soundings.md).
- Loft's "today's conditions" kept the standard lapse from the field up, ignored humidity and
  never used sounding temperatures ([Loft lesson L5](../decisions-and-roadmap.md#l5)).

### Could these levels be air on Earth?

A level whose numbers no air on Earth has is left out of the profile and listed. When a file's
ground is wrong, or half of a forecast's levels are, the whole file is refused. A damaged file, or
one in another unit than it says, can otherwise give a surface pressure of 86,000 hPa for 860 hPa, or
a wind of 18,882 m/s (42,238 mph).

All four weather readers hold their levels to the same check, `hpr_atmos::column`:
[Open-Meteo](../weather.md), [Wyoming's soundings](../soundings.md), [GFS and RAP](../nomads.md)
and [ERA5](../format/era5.md). It has three rules.

**1. Each number is within what the Earth's air has shown.**

| number | kept | what has been seen ([310]) |
|---|---|---|
| pressure | 0.001 to 1,200 hPa | at most 1,084 hPa at sea level. The Dead Sea's shore, 430 m (1,411 ft) lower, adds about 5% |
| geopotential height | −1 to 90 km (−3,281 to 295,276 ft) from sea level | a whole GFS file's top level is near 80 km (262,467 ft) above sea level |
| temperature up to 5 km (16,404 ft) above sea level | −95 to 80 °C | 58 °C at the ground; −89.2 °C at Vostok in Antarctica, 1983 ([extremes]), and −68 °C at the ground elsewhere |
| temperature from there to 30 km (98,425 ft) above sea level | −110 to 80 °C | −88 °C, at 18 km (59,055 ft) above sea level, Antarctica left out |
| temperature past that | −150 to 80 °C | a 1% threshold of −145 °C, at 80 km (262,467 ft) above sea level |
| wind up to 5 km (16,404 ft) above sea level | up to 130 m/s (291 mph) | 95 m/s (213 mph) at the ground; 57 m/s (128 mph) at 2 km (6,562 ft) and 76 m/s (170 mph) at 4 km (13,123 ft) above sea level |
| wind from there to 30 km (98,425 ft) above sea level | up to 200 m/s (447 mph) | 153 m/s (342 mph), at 10 km (32,808 ft) above sea level |
| wind past that | up to 300 m/s (671 mph) | a 1% threshold of 213 m/s (476 mph), at 50 km (164,042 ft) above sea level |

A wind speed below zero isn't kept either. A 1% threshold is a value passed 1% of the time in the
worst place and month. The handbook gives those above 30 km (98,425 ft), where it has no records. A
balloon's sounding has two tighter limits, 0.1 hPa and 60 km (196,850 ft).

**2. The levels fit each other.** Two pressures and the air's temperature between them set how thick
the layer between them is, the *hypsometric equation* ([WMO] eqs. 12.17–12.18):

$$
\begin{aligned}
\Delta Z &= \frac{R_d}{g_0}\, \overline{T_v} \\
&\quad \cdot \ln\frac{P_1}{P_2}
\end{aligned}
$$

Here $P_1$ is the pressure at the bottom of the layer and $P_2$ at its top. $R_d$ is dry air's gas constant, $\overline{T_v}$ the mean
[virtual temperature](../glossary.md#virtual-temperature) and $\Delta Z$ the thickness in
geopotential meters. A level's height may miss it by an *allowance*: 30 m (98 ft), plus 5% of the
thickness, plus what the pressures' rounding hides. The mean of a layer's two ends says less the
deeper the layer is, and a forecast's or a reanalysis's file may hold few levels. So where the
pressure falls by more than a factor of e, 2.72, between two of them, the 5% grows with the number
of such factors. From 1,000 to 100 hPa there are 2.3 of them, so the allowance is 11.5%. The
standard atmosphere's own layer there is 5.4% thinner than its two ends say.

For example, air at 290 K between 800 and 700 hPa is 1,134 m (3,720 ft) thick. So the 700 hPa level
may lie up to 88 m (289 ft) from that height above the 800 hPa one. The levels kept are the longest
chain in which each fits the one before it, passing by at most 10 at a time. The
[soundings page](../soundings.md#how-the-answer-becomes-a-sounding) works through one.

Nor may a level be so cold that its air is denser than the air under it. Such air is top-heavy and
turns over by itself. Density stays the same with height where the temperature falls by
$g_0/R_d$ = 34.2 K/km, the *autoconvective lapse rate*. That follows from the ideal gas law and the
hydrostatic equation. So a level may be colder than one below it by that rate, plus 5 K. A
forecast's ground gets 10 K more, as its temperature is the air's 2 m (6.6 ft) up over ground the
sun heats. A balloon's row gets 10 K in all, as its sensor can come wet out of a cloud.

This finds one level's wrong temperature, which the thickness can't when the levels are close. Say
one level of a file reads 40 K too warm, and the next is 250 m (820 ft) up. That makes the layer
between them work out less than 18 m (59 ft) thicker, which the 30 m (98 ft) allow. But the air above
it would then cool at some 160 K/km, where the limit is 34.2 K/km plus 5 K.

Nor may a level be warmer than one below it by more than 45 K, plus 10 K for each kilometer
(3,281 ft) between them. Cold ground lies under warmer air, an *inversion*, but not without limit.
Nothing lies under the ground, so this alone finds one read far too cold.

A forecast's ground may miss by a further 15% share of its own height. A forecast service can work a
site's pressure out from sea level's, with the temperature at 2 m (6.6 ft) standing for the air between.
If that temperature is wrong by a 15% share, such as air at a temperature of 270 K taken 40 K too warm, the ground
can be misplaced by a 15% share of its height above sea level.

**3. The lowest level's pressure is one its height has had.** It may lie up to 10% outside the
lowest and highest pressures recorded at its height, or past the 1% thresholds above 30 km (98,425 ft)
([310]). At 1,000 m (3,281 ft) those are 842 and
930 hPa, so 758 to 1,023 hPa pass. This rule tells a file whose pressures are all 100 times too
small, since such levels still fit each other.

More than half of a forecast's or a reanalysis's levels must pass, or the file is refused. The
refusal names one wrong number. When one mistaken unit explains them all, it names that too: hPa for
Pa, feet for meters, geopotential in m²/s² for meters, or °C for kelvins. That is for you to check.
The simulator never converts a number on a guess.

> **How far to trust it.** The check catches gross errors only. A wind of 30 m/s (67 mph) that should
> be 15 m/s (34 mph) passes. So does a wind from the wrong direction, or one in knots read as m/s,
> which nearly doubles the drift. A wrong temperature, pressure or height can pass too, by as much as
> the list below says.
>
> Rule 1's limits lie past the records by a margin we chose. The other limits, the allowances and
> shares of rules 2 and 3, are judgments too. True air past one of them would be left out or refused.

These errors pass:

- **Temperature.** In the standard atmosphere, with levels 250 m (820 ft) apart, one level can read
  11.9 K too cold in a forecast, and 16.9 K in a balloon's sounding. The ground can read 49 K too cold
  in either. More passes where levels lie farther apart. In a GFS file, a temperature 20 K too cold at
  the 800 hPa pressure level is kept.
- **Pressure and height.** A height 30 m (98 ft) off passes, and 5% of the layer beside it more.
  That is 42 m (138 ft) with levels 250 m (820 ft) apart, and 88 m (289 ft) between the 800 and
  700 hPa levels above. A pressure error that moves the thickness by less than that passes too. The ground of a forecast can be about
  280 m (919 ft) off, at a site 1,500 m (4,921 ft) up whose next level is 500 m (1,640 ft) higher.

An error that passes can matter. Air read too cold is too dense, which adds drag and makes an apogee
read low. By how much isn't measured. So look down the temperatures `hpr weather` prints before you
rely on them for a waiver.

## Comparison and tests

Notes on RocketPy's atmosphere for the code-to-code comparison, and the tests that pin this one.

### RocketPy 1.13.0, for the code-to-code comparison

These are findings from reading `refs/rocketpy` for the RocketPy comparison of
[the validation milestone](../decisions-and-roadmap.md#m2-1), not yet pinned by fixtures:

- Its standard atmosphere has ISO 2533 layers from −2 to 80 km (−1.2 to 50 mi), with $R = 287.05287$ (the same as
  $R^*/M_0$). Temperature is linear in geometric height between converted layer boundaries.
  Pressure is sampled at 100 altitudes and splined.
- In its custom profiles:
  - Every quantity, pressure included, is linear in height above sea level, with constant
    extrapolation.
  - Linear pressure differs from hydrostatic by as much as 0.06% between the 1,000 and 925 hPa
    pressure levels, and 1.15% between the 700 and 500 hPa pressure levels (`conventions.py`).
    Between the 50 and 30 hPa pressure levels it differs by as much as 3.4% (`conventions.py`).
  - [Those comparisons](../decisions-and-roadmap.md#m2-1) need a RocketPy-compatible option or levels dense enough that
    this doesn't matter.
- Humidity is not used anywhere.
- Wyoming heights are converted from geopotential with a radius only (no latitude).
  - The helper's default radius, 63,781,370 m (39,632 mi) in `rocketpy/tools.py:972`, is ten times the
    Earth's.
  - Check which callers rely on that default before [those comparisons](../decisions-and-roadmap.md#m2-1).

### Tests that pin this

- `ussa76::tests::matches_the_1976_tables_at_32_altitudes` is the *done when* of
  [the atmosphere and wind milestone](../decisions-and-roadmap.md#m1-2):
  - It covers $T$, $T_M$, $H$, $P$, $\rho$, $a$, $\mu$ and $\nu$ at 32 altitudes in the range −2 to 86 km (−1.2 to 53 mi).
  - Every value is within 0.1%, and within one count of its last printed digit.
  - The exceptions to the last-digit match are those above (the range 80–85.5 km (50–53 mi), where the printed $T$ equals $T_M$).
    The 84 km (52 mi) density is another. It prints 9.6940E-6 where the equations give 9.69387e-6; the row's
    own $\rho/\rho_0$ agrees with the equations.
  - The fixture was transcribed from the page images and cross-checked by
    `validation/oracles/ussa76/tables.py` against mpmath and `ambiance`.
- The Loft lessons:
  - `geometric_11_km_matches_the_1976_tables` ([Loft lesson L2](../decisions-and-roadmap.md#l2))
  - `fifty_km_is_270_65_k_and_79_779_pa` ([Loft lesson L3](../decisions-and-roadmap.md#l3))
  - `sea_level_viscosity_is_1_7894e_5` ([Loft lesson L4](../decisions-and-roadmap.md#l4))
  - `profile::tests::sounding_temperature_overrides_standard_lapse` ([Loft lesson L5](../decisions-and-roadmap.md#l5))
- For pressure altitude:
  - `pressure_altitude_inverts_the_1976_tables`: each printed pressure's altitude is the printed
    geopotential altitude at all 32 rows, to what the prints resolve.
  - `pressure_altitude_is_the_altimeter_formula_in_the_troposphere`, and its refusals.
  - `pressure_altitude_inverts_the_pressure`: a property test over offsets and heights, the
    extrapolated layers included.
- For the constants and the structure:
  - `constants_match_the_transcription` checks the constants and Tables 4 and 8.
  - Hydrostatic balance $\mathrm{d}P/\mathrm{d}Z = -\rho g$ is checked in every layer, and as a property test over
    offsets.
  - Anchors reproduce their conditions, and layers join continuously.
- `moist::tests`:
  - WMO 4.B.1 against the formula evaluated separately in mpmath (WMO prints no table of it).
  - Dry air equals the standard.
  - CIPM-2007 density, to a tolerance of 0.05% in 36 cases.
- `profile::tests`:
  - Standard levels are reproduced at latitudes 0°, 45° and 80°.
  - Dry fills at latitudes 0°, 33° and 90°, and a humid fill, match direct integration under WGS 84 normal
    gravity.
  - Pressure falls faster at the pole.
  - The continuation beyond the levels is hydrostatic when dry, with the humid shortfall pinned.
  - WMO geopotential values.
  - Errors (including rising pressures) and serde.
- `column::tests`: values at and past each limit; the standard atmosphere and the recorded pressures
  pass, also from two levels far apart; a level too warm or too cold is left out, and a bad level
  alone; a ground far too cold is refused, and the coldest recorded kept; a file in each wrong unit is refused and the unit named.

[adr-004]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0004-atmosphere-wind-turbulence-and-the-seeded.md
