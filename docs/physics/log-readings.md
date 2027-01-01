# Flight-log readings

See which readings HPR Sim takes from a flight log alone, the bound each states, and when it
withholds one instead of guessing.

## In short

- **What it models:** the readings taken from a [flight log](../glossary.md#flight-log) on its own,
  with no design file and no simulation. They are liftoff, apogee and its time, the top speed in the
  climb, and landing. The rest are the flight time, the mean rate of descent, and each canopy's
  descent rate with the main's opening. They come from any logger's height track. The logger's own barometric altitude
  will do. So will a pressure turned into a height by the 1976 standard atmosphere, or an altitude
  kept in a column of its own. Two logs of one flight
  [go on one timeline](#two-logs-on-one-timeline). An accelerometer along the rocket's axis adds the
  top acceleration
  and burnout. Without one, burnout is a [floor](../glossary.md#floor): the top speed's time less
  its bound. Each reading states a bound on its error and where it came from, or is **withheld**
  with one of 31 reasons. It never guesses. A GNSS (GPS) height gives no reading.
- **Sources:** the [running median](../glossary.md#running-median) is the Hampel filter at threshold
  zero, as Pearson and colleagues define it. An accelerometer's trace is cleaned by the same
  filter at threshold five. The landing's thresholds and the least climb are those of Debrief, the
  project owner's earlier flight-log analyzer. The flat top of a clipped accelerometer and the
  marks that tell the main's descent from the drogue's are Debrief's too, each with HPR Sim's changes. The
  bounds' terms come from the noise model of [the synthetic flights](synthetic-flights.md) and the
  hypsometric equation. They also come from the safety codes' 3:1 thrust to weight and 20° rail.
  Another source is the National Weather Service's rate for a rapid change of pressure. Another is
  the drag that sets a canopy's rate and slows its fall after it opens. The last is the 1976 standard
  atmosphere's density scale height ([References](#references)). The rest are HPR Sim's choices,
  recorded in [ADR-281, readings on every logger][adr-281], [ADR-283, the rest of the
  readings][adr-283], and [ADR-473, a log's start][adr-473].
- **How well it is validated:** on the synthetic flights' [tuning
  set](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#readings-within-their-bounds),
  every reading given stayed within its bound. The set is 171 flights logged by a barometer. Each
  was logged again at 36 rates and steps and cut 6 ways. Each that fires a charge was also logged with
  [three larger transients](synthetic-flights.md#a-charge) at its first. The 71 of them with an accelerometer
  were read again with it at 500, 100 and 20 samples a second. Thirty-eight were read with it set to ±8 g. The largest
  share of its bound any error took was 0.713, on a burnout read off the top speed at 20 samples a second in 100 Pa steps, then 0.711 on an apogee height
  ([Checked against](#checked-against)). The bounds were tuned on those same flights, so this
  shows they are wide enough there, not on flights held apart. On an invented PerfectFlite log,
  every reading lands within its bound. Each but burnout's floor also lands within the tighter
  one its test works out ([evidence row G10](../evidence.md#g10)). A real log has no truth beside
  it. The 1,058 records of the project's sample logs show which readings each logger gives (an
  apogee from 582 of them), not how right they are. All twelve readings' 90% intervals pass the
  two-sided test of [ADR-257, calibrated intervals][adr-257] on the synthetic sets A and B, after
  their points were fitted on 2,000 flights of their own, and a floor's lower end passes that
  test's lower tail, a clipped top's on tops written near an imposed clip
  ([evidence row G34](../evidence.md#g34)).
- **What it leaves out:** the Mach number and dynamic pressure; a lower end on an apogee floor, a top speed floor or
  a top whose burn the log ends in
  ([#1071](https://github.com/nrdptel/fusionspace-eridanus/issues/1071)).
  Loggers noisier than the tuning set's [six simulated logger
  profiles](synthetic-flights.md#the-loggers) and rockets slower off the pad than 2 g can be read
  outside their bound. A [sensor that stops](#a-sensor-that-stays-at-one-height) can go unnoticed if the stay is
  short, or the log is noisy, coarse or slow. The apogee can then read low past its bound, with no note. On the way down, a stop can also pass unnoticed: one that hides little height, one in loud noise or a coarse or slow log, or one where the sensor drifts back or comes back higher. Under a drogue not much faster than the main, a stop just before the main opens can also leave the opening read too high. A canopy's rate or the main's opening can then be past its bound with no note, and a rate can read too slow. Gusts can also make a sound log read a canopy wrong. A sensor that lets go and [catches up slowly](#a-slow-catch-up) can also still leave the apogee low past its bound, with no note. Air more than 15 K from standard is out too. The day's air is corrected for
  only where you give the pad's temperature ([With the day's air given](#with-the-days-air-given)).
  Otherwise it sits in the bound. Where the log records the pad's temperature and
  its height above sea level (from its pressure, an altitude above sea level, or a stated ground
  elevation), a day past 15 K is noted with its size ([A day past 15 K](#a-day-past-15-k)). A
  canopy's filling time isn't in the opening's bound
  ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)). With [a main that opens slowly](#a-main-that-opens-slowly), the opening's time is often past its bound, and the drogue's rate can be. A fall under no
  canopy is read as one canopy's
  ([#780](https://github.com/nrdptel/fusionspace-eridanus/issues/780)). A canopy far above the
  tropopause is out. Accelerometer noise that runs from sample to sample is out; it would narrow burnout's
  bound ([#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787)). A top clipped at
  the high-g part's range is out; no tuning flight reaches one. A board's three axes give no top acceleration
  ([#781](https://github.com/nrdptel/fusionspace-eridanus/issues/781); [What it leaves
  out](#what-it-leaves-out)). Sixteen known issues of these readings print a warning on a log
  that meets them. Five are on the accelerometer's top acceleration and burnout (#787, #789, #1070, #1829 and #1936). Three are on the synthetic logs the intervals were judged on
  ([Warnings that name an issue](#warnings-that-name-an-issue)). The altimeter's own
  temperature isn't in the apogee, and a log where it moved far or fast gets a note
  ([The altimeter's own temperature](#the-altimeters-own-temperature)).

## The method

### Why these rules

Code: `hpr_flightdata::readings`
([API reference](../api/hpr_flightdata/readings/index.html)); on the command line
[`hpr analyze`](../cli.md#hpr-analyze); from Python, `FlightLog.readings()`
([Reading your own logger](../your-own-logger.md#from-python)). The readings came with
[M4.2d](../decisions-and-roadmap.md#m4-2d), the milestone that added `hpr analyze`, on
PerfectFlite's logs alone ([ADR-108][adr-108], the decision on how a log is read).
[M7.2b, readings on every logger](../decisions-and-roadmap.md#m7-2b), takes them from every
logger's height track and gives each a bound held on the synthetic flights
([ADR-281][adr-281]). [M7.2c, the rest of the readings](../decisions-and-roadmap.md#m7-2c), adds the top acceleration and
burnout from an accelerometer along the rocket's axis. It adds the flight time as a reading
of its own, and the descent under each canopy ([ADR-283][adr-283]).

A barometric altimeter's height track is a good record of a flight's heights, with flaws a
reading must survive:

- **Steps.** It moves in steps of its resolution, a foot for a PerfectFlite, so the top of the
  climb sits flat for several samples.
- **Pulses.** When the ejection charge fires, the pressure inside the electronics bay jumps. For a
  tenth of a second the height swings tens of feet away from the truth. Take the highest
  sample as the apogee and you read that swing.
- **Noise and drift.** The sensor's noise is correlated from one sample to the next, so it doesn't
  average away quickly, and its zero drifts.
- **The day's air.** A logger turns pressure into height by the standard atmosphere. So on a day
  warmer or colder than standard, every height is off by a share of itself.

So every height and time comes from the track after a running median, which removes the pulse.
Each reading states a bound that covers the rest. Each has a rule that says when the log can't
support it.

### The height track

Every reading of a height or a time comes from one track, the first of these the log holds. The
code each reading names as its `source` says which:

| `source` | the track | its zero |
|---|---|---|
| `barometer` | the logger's own barometric altitude, the record's primary track | the logger's zero, which it sets on the pad. An RRC3's is its file's first row, usually in the climb, and [the pad is placed below it](#before-the-first-sample) |
| `pressure` | a pressure channel, turned into a height by the 1976 standard atmosphere, as every logger documented does it ([the height formulas note][formulas]) | the pad, found from the samples |
| `altitude_channel` | a barometric altitude kept in a channel, above the ground or above sea level | the ground for the first; the pad, found from the samples, for the second |
| `gnss` | a GNSS receiver's altitude | none: no reading is taken |
| `accelerometer` | not a height: the accelerometer along the rocket's axis, for the top acceleration and burnout alone ([The accelerometer](#the-accelerometer)) | a fall in vacuum reads 0 and the pad +1 g, gravity put back where the logger took it out |

A GNSS height gives no reading. A receiver's navigation filter lags a climb and overshoots its top
by more than a barometer's bounds allow (`receiver_lag`). Its fix drops out or lags at liftoff
(`receiver_dropout`). An altitude whose sensor the log doesn't state, such as a table's `Altitude`
column read by its header, gives none either (`unstated_sensor`). A barometer's bounds can't be
stated for it. A column mapping can mark such a column as the barometer's own track
([Reading your own logger](../your-own-logger.md)).

A track's **step** is the logger's resolution where its reader knows it, a foot for a PerfectFlite.
Otherwise it is the smallest gap between two of the track's values. A pressure's step becomes a
step in height that grows as the air thins, $\Delta h = \Delta p/(\rho g)$, with $\rho$ the
standard atmosphere's density at that height. At sea level, 10 Pa is 0.83 m (2.7 ft).

In a slow log's few heights that smallest gap can be several of the logger's steps. The bounds keep it, and are the wider for it. But
a longer step would also let [a sensor that stays at one height](#a-sensor-that-stays-at-one-height) pass for a flight. So the log is
read twice. The rules for such a sensor take that gap for the step in one reading. In the other they take the step the heights **share**:
the largest that every one of them lies on, in whole steps from the lowest. What either withholds is withheld, a floor in either is
one, and the wider bound stands. Where the two give two top speeds, neither is given: one of them may be the jump
that ends such a stay. The shared step is the
gap, or a half of it, a third and so on, down to a hundredth. A height may be off by 0.05 of a step, as loggers round what they write.
Take nine heights, in meters: 0, 9, 20, 37, 65, 94, 111, 122 and 143. Their smallest gap is 9 m (30 ft), and they share a step of 1 m (3.3 ft).
Heights worked out from a coarse pressure share no even step. A log that holds most of its levels is read once, as the smallest gap is then the logger's step. Such a log has 20 gaps or
more, their mean no more than 1.5 of the smallest.

### The running median

The running median replaces each sample with the median of the samples within $K$ places of it.
The window is cut short at either end of the log. The code sets $K$ from the log's own sample interval
$\Delta t$ so that the window spans 0.3 s. At a PerfectFlite's 20 samples a second, $K = 3$, seven
samples.

Pearson and colleagues define the Hampel filter by the window's median $m_k$ and its scale

$$
S_k = 1.4826 \times \operatorname{median} \lvert x_{k-j} - m_k \rvert
$$

A sample more than $t \cdot S_k$ from $m_k$ is replaced by $m_k$.
At $t = 0$ every sample is replaced, and the filter is the running median (§2, eqs. 1 and 2).

Two properties make it the right tool here:

- **It removes any pulse up to $K$ samples wide.** Such a pulse holds at most $K$ of the window's
  $2K + 1$ samples, so the median is never one of them. On the public log below, the ejection
  pulse's high side is two samples wide.
- **It reads a clean peak a little low, and never high.** At 20 samples a second, the apogee of a
  noise-free trace reads at most **0.077 m (0.25 ft)** low. The steps behind that number:
  1. At the highest sample, $K + 1$ of the window's $2K + 1$ samples lie within $\lceil K/2 \rceil$ places of
     it ($\lceil K/2 \rceil$ is $K/2$ rounded up). So the median is no lower than the altitude that far away.
  2. The true peak lies within half a sample of the highest sample, so that altitude is at most
     $(\lceil K/2 \rceil + \tfrac12)\, \Delta t$ from the true peak in time.
  3. At apogee the vertical speed is zero, so drag has no vertical part and only gravity curves
     the path. In that time the height falls at most $g\, ((\lceil K/2 \rceil + \tfrac12)\, \Delta t)^2/2$.
  4. With $K = 3$ and $\Delta t = 0.05\,\mathrm{s}$, that is $9.80665 \times 0.125^2/2$, or $0.077\,\mathrm{m}$.

<a id="a-log-that-slows-before-its-top"></a>**A log that slows before its top.** Some loggers write fewer samples as the rocket coasts. $K$ counts
samples, not seconds. At 100 samples a second it is 15, a window of 31 samples and 0.3 s. At 2 a second those 31
samples span 15 s, and their median is a height seconds away from the top. So about the top HPR Sim sets $K$ again at each sample.
It takes the longer of the two intervals beside it
([ADR-461, a stopped sensor and a slowing log][adr-461]).

The new windows are used only where a coast falls more than the noise's 3 m (9.8 ft) within the log's own
window. They must also give a top no lower. They start where they first pass [the climb's mark](#the-pad-and-the-climb),
which the log's own window can pass late. An apogee whose old window reaches the log's end is still a floor.

Where the log slows but keeps its own windows, the median's peak bound is $g r^2/2$. Here $r$ is how far the $K$
samples nearest the top reach, and half an interval more. Any sample there no lower than the median's top may be the
true top's, so $r$ is the longest of theirs. Some logs slow so little that their longest windows would lose a
coast no more than 3 m (9.8 ft). They keep the steady log's bound. With new windows the bound is $g s^2/8$. Here $s$
is the longest time that $K + 2$ samples in a row span at the top. A log at fewer than 10 samples a second has the
smallest window already, $K = 1$. Its peak bound is also $g s^2/8$ where that is the larger.

The top's time can be off by as much as those samples reach, as any of them may hold the highest median. So the
time's 90% interval goes at least $r$, or $s/2$, either side of the reading. The height's 90% interval reaches as high as the median may lose. The one [with the
day's air given](#with-the-days-air-given) holds that loss whole, beside its shares of the rest of the bound. Take an invented flight with its top at
28.32 s, logged 100 times a second until 0.3 s before it and 10 times after. Its
top reads 27.96 s. The interval ended at 28.24 s, short of the top. It now ends at 28.63 s.

The flight in [the report of the fault](https://github.com/nrdptel/fusionspace-eridanus/issues/2204) tops out at 131.9 m (433 ft). It is
logged 50 times a second until halfway up, and twice a second from there. With $K$ from the whole log its apogee read 117.1 m (384 ft)
within 12.2 m (40 ft). It now reads within 3 m (9.8 ft) of its top.

Debrief uses the Hampel filter at $t = 4$ over the same window. FusionSpace HPR doesn't, because of
what the public Pnut log shows. Around its ejection pulse the trace dips below itself just before
the pulse and stays lower after it. Those samples sit in the pulse's own window and widen its scale
$S_k$. So the Hampel filter keeps the pulse. The result's highest value is the pulse's 1,028 ft above the
altimeter's zero, against the 1,009 ft apogee the altimeter states. After the running median, the
apogee reads 1,010 ft above the zero, a foot from what the altimeter states.

### The pad and the climb

The readings measure heights from the pad, so the pad must be found first, and only from samples
taken before the rocket moved. Three rules do it, each with a number set from the noise:

1. **The allowance.** The filtered track may sit up to 2 m (6.6 ft) from the pad and still be on
   it. If the pad's own filtered samples stray farther, the allowance is that far instead. One
   step is added to either. The 2 m (6.6 ft) is four times the synthetic flights' fast correlated
   barometer noise, 0.5 m (1.6 ft), HPR
   Sim's choice. Half a foot, the rule before
   [M7.2b](../decisions-and-roadmap.md#m7-2b), read liftoff up to 6 s early on a noisy
   500 Hz barometer. The noise lifted the pad's last samples above it. An allowance of 1 m (3.3 ft)
   read one tuning flight 6.8 s early, against a 4.5 s bound. One of 2 m (6.6 ft) never did.
2. **The climb** begins at the first filtered sample twice the allowance and a step above where
   the log starts. That is 4.61 m (15.1 ft) on a PerfectFlite, whose step is a foot. The pad's
   noise lifts the filtered track by at most the allowance, from below at the start or from above
   at the climb. So twice that is out of its reach.
   Bad samples at the log's very start would move that start, so the first three are held to
   account separately ([below](#a-logs-first-samples)).
3. **The pad** is the median of the samples up to the last one within half that rise of the start,
   before the climb. Half the rise is 2.30 m (7.6 ft) on a PerfectFlite. The median means that no
   one sample's jitter sets the pad, and the half rise means the climb lends it few samples. Where the
   track dips between two rests at one level, the samples further than the rise from that level are left out. A
   track that rests at two levels before the climb is read as *two levels*, below.

**The pad's error.** A log that starts just before liftoff holds little of the pad, and a rocket
may already be moving when its first sample is taken. How far up it may be follows from how long the
track stays within half the rise of its start.

Take a rocket that leaves the pad at $A = 2g$ or more. Noise can hide some of its climb. The rise $r$
is twice the allowance and a step. The track keeps within half of it through the stay, and noise at each end can hide half of it more. So
the stay hides a climb of up to $\tfrac32 r$. From rest at $A$ that climb takes the time
$x = \sqrt{3r/A}$.

The stay also shows less of the climb than its samples span. It is seen through the running median, and the
log's start cuts the first windows short. A cut window's median is the height at its middle, 0.075 s
later than the first sample on a fast log. So a stay whose samples span $t$ shows from $0.075\,\mathrm{s}$ to $t$, which
is $t'$ long with its middle at $m$. When did the rocket leave the pad?

A first window of an even count has no middle sample, so its median is the mean of two heights a time $d$ apart.
On a climb that mean stands $A d^2/8$ above the height midway between them. The stay then hides that much more
than $\tfrac32 r$: 6 mm (0.24 in) at 20 samples a second, 0.4 m (1.3 ft) at 2.5. Where the stay ends at a
[long gap](#a-gap-in-the-heights), its last height is read off a line instead, below a climb that bends up. That
hides more too: 0.12 m (5 in) at 20 samples a second, and more than the $\tfrac32 r$ itself at two or fewer. The formulas below leave out both of these. HPR Sim adds them.

- **Before the stay,** $t' < x$. It climbs through the stay at $\tfrac32 r/t'$ at most, on the mean,
  its speed at the middle at a steady $A$. So by then it has been climbing for
  $\tau = \tfrac32 r/(A t')$ at most.
- **Within it,** $t' \ge x$. It left $x$ before the stay's end at most.

That gives how far up the rocket may be at the first sample, $c$, and at the stay's middle sample,
$h$. The pad is the median of the stay's samples, and on a climb that is its middle one. Where $t' < x$:

$$
\begin{aligned}
c &= \tfrac12 A\,(\tau - m)^2, \\
h &= \tfrac12 A\,(\tau - m + \tfrac12 t)^2
\end{aligned}
$$

Where $t' \ge x$, $c$ is 0, and

$$
h = \tfrac12 A\,(x - \tfrac12 t)^2
$$

Each is 0 where its bracket is negative. From $t = 2x$ up, half the samples or more are the pad's. At
the least rise, 4 m (13 ft), $2x$ is 1.56 s. The pad's error is $h$ and half the rise more, for the
noise a short stay can't average out, or 0 where $h$ is. On a zero the logger set on the pad, it is no more than the
samples stand from that zero. That much enters the liftoff, apogee and landing bounds.

The log's first three samples are set aside in this ([below](#a-logs-first-samples)). So a log in
steps of a foot or finer has no pad error once it holds three seconds of its pad, or ten samples if that is
longer.

The acceleration is the least the safety codes allow. The NAR's high-power code asks that a rocket
weigh no more than a third of its motor's certified average thrust. Tripoli's allows less than 3:1
only with an active stability system. Thrust three times the weight leaves twice gravity to climb
with. The tuning set's slowest rocket averages 30 m/s² over its first 5 m (16 ft).

**A worked example.** The public Pnut log [below](#checked-against) moves in steps of a foot, so its
rise is 4.61 m (15.1 ft). It stays on the pad for 0.40 s. The filter shows 0.325 s of that, with its
middle 0.2375 s after the first sample. So
$\tau = 6.91/(19.61 \times 0.325) =$ 1.085 s, and the rocket may already be 7.0 m (23 ft) up when
the log starts: $c = \tfrac12 \times 19.61 \times (1.085 - 0.2375)^2$. That is past the
2 m (6.6 ft) allowance, so the pad is short, as below. The heights are read from the logger's own zero.

On a track with no zero the same stay would still place the pad. Its error is 10.8 m (35 ft) for the climb and
2.3 m (7.6 ft) for the noise, 13.1 m (43 ft) in all. Without the log's first three samples
([below](#a-logs-first-samples)) the stay runs from 0.15 to 0.45 s and shows 0.225 s of it. That leaves
22.9 m (75 ft) for the climb, and 25.2 m (83 ft) in all, the pad's error. So the same heights written above sea level
give the apogee to within 51.2 m (168 ft). From the logger's zero it is within 26.0 m (85 ft).

<a id="before-the-first-sample"></a>**A short pad.** Some logs start after liftoff, because the logger writes only once it detects the launch. Others hold too little of the pad to place it by. The pad is then short
(`short_pad`). On a track with a zero it is short where the rocket could already be past the 2 m
(6.6 ft) allowance, $c$ over it.

On any track it is also short where its samples may be a coast's. A log that starts near the top of the
flight holds a level stretch too. A coast that climbs through the stay at $\tfrac32 r/t'$ on the mean was faster
earlier. At the stay's middle sample, $\delta$ before the middle of what the filter shows, it went at
$v = \tfrac32 r/t' + g\,\delta$. It then goes $v^2/(2g)$ higher, or no more than $\tfrac38 r$ if its top lies in the stay. A coast whose top lies in the stay
spends no longer than $2\sqrt{3r/g}$ in it, 2.4 s on a PerfectFlite, so a longer stay can't hold one. So the track's top must
stand higher above the stay than the larger of those, and the rise more for the noise.

What happens next depends on the track's zero:

- **A zero set on the pad**, the logger's own altitude as its format's reader reads it: the
  heights are read from that zero. Liftoff is withheld unless a sample before apogee sits
  within the allowance of the zero. The top speed is withheld too if it peaks within 0.5 s of the
  log's start. So it is where it doesn't rise from the first fit to its peak by more than the noise of three fits, 15 m/s (49 ft/s). The fits
  whose medians the log's start cuts short don't count, as they read a steady climb slow. A
  faster climb may have come before the first sample there. The same goes for any pad that dips by more than the rise,
  since the climb is searched from as far above the pad as the dip is deep. There the slowest fit takes the first one's place.
- **An RRC3's zero, usually in the climb.** Once the rocket passes the arming altitude $H$, an RRC3 writes the
  second before, 20 samples, then the rest (*RRC3+/RRC3 User Manual*, version 1.71, p. 23). Its CSV
  export counts heights from the first of those rows, where the rocket is usually some way up. HPR Sim
  takes the 20th row for the first past $H$, 300 ft (91 m) as the altimeter ships, so the pad lies
  below the first row by $H$ less the height there. With $h_n$ the height of row $n$ above the first
  row, the readings take the middle of the 19th and 20th rows:

  $$
  d = H - \tfrac12 (h_{19} + h_{20})
  $$

  Each $h_n$ is the median of its row's height and its two neighbors', so one bad sample moves it by no
  more than a row's climb.

  - *How well it does.* That the 20th row is the one that passed is HPR Sim's inference from the manual's 20
    samples. No real file has a measured pad height to test it on. On 50 of the project's 51 sample files, the
    rule places the pad 13.9 m (46 ft) below the first row at the median, and 3.9 to 25.8 m (13 to 85 ft) for four in five.
    On 34 of them the last 3 s span under 3 m (10 ft). 28 of those come to rest within 5 m (16 ft) of the pad placed, and all
    within 11.2 m (37 ft). That is the rule's error only if each rocket landed level with its pad. Those rests
    also favored the 20th row over its neighbors, so this isn't a separate test. These figures were measured once, and no
    committed report holds them. Releases up to 0.2.2 take the first row for the pad, so they read the apogee of an RRC3 armed
    at 300 ft low by $d$.
  - *Its error.* The altimeter can be set to arm from as low as 100 ft (30 m), which starts the file nearer the
    pad, and the file doesn't say. So the pad's error takes in every place from the first row, or a little above it for a quick rocket, down to
    $H - h_{18}$, read a row early in case one is bad, and 3 m (9.8 ft) of noise more. That error is 16.0 m (52 ft) at the median of the 50 files and 11.6 to
    68.7 m (38 to 225 ft) over them all, and it widens the apogee's bound and its 90% interval by as much, the interval corrected for the day's air too.
    On an altimeter armed at 100 ft, unless the file holds its pad (below), the apogee can read about 61 m (200 ft) too high, inside that bound
    ([#2222](https://github.com/nrdptel/fusionspace-eridanus/issues/2222)). A surge of pressure in the first rows, on an
    altimeter set to arm under 300 ft, can put the pad outside this range. Nothing in the file shows it.
  - *What is withheld.* Liftoff came before the file, so it is withheld as `short_pad`, or as `disturbed_pad` where the
    first rows dip, and the flight time with it. A file that breaks the maker's rule has every height withheld as
    `disturbed_pad`: one more than 3 m (9.8 ft, the allowance for noise) past $H$ by its 18th row, as one sample file that opens in a surge of pressure is, or one whose first
    21 rows aren't 0.05 s apart. The altimeter's raw `.rff` download holds pressures with no zero, so all 6 sample downloads
    have every height withheld. Export the flight as CSV from mDACS instead.
  - *A bad first row* moves the zero itself. Where the next three rows, run back, all show the first row read low, the
    pad's error takes that in too. A file whose first row isn't its zero, or too short to have a 21st row, may start anywhere from
    the pad to $H$.
  - *A file that holds its pad* is read as any other log. None of the 51 does. There are two kinds:
    - *Level:* its second row's height is within the limit of 19.9 m (65 ft) from its zero, and its 20th row's is within a limit of
      2 m (6.6 ft) from the second's.
    - *Armed at 100 ft (30 m), on the pad:* its first three rows stand within 1 m (3.3 ft) of zero, and its 20th is the first past
      100 ft. It climbs under 17 m (56 ft) into that row from the one 0.05 s before, slower than about the speed of sound. Its 11th row has climbed at most a
      quarter as far as its 20th. The public Juno III log is one. At a steady acceleration, a rocket already off the pad at
      the first row, or leaving it right then, has made more than 27% of that climb by its 11th. Noise aside, it fails this test, so the
      rule above places its pad and its apogee reads high.
- **A zero only a word vouches for.** A mapped table's altitude, or a channel whose header calls
  it above the ground ([#646](https://github.com/nrdptel/fusionspace-eridanus/issues/646), a
  wrong unit or a wrong zero in a mapping). Such a zero may sit anywhere within 19.9 m (65 ft) of
  the pad ([below](#before-any-reading)). With no pad of samples, nothing places it better
  than the first sample does. That sample reads $s$ above the zero after a climb of up to $c$, give
  or take the barometer's 3 m (9.8 ft) of noise, $N$. So the zero stands between $s + N$ below the
  pad and $c - s + N$ above it. The heights are read from it, as from a zero set on the pad. The
  larger distance, and no more than 19.9 m (65 ft), enters the liftoff, apogee and landing bounds as
  the pad's error. A log too sparse to bound the climb before it takes the whole 19.9 m (65 ft).
- **Any other track**, a pressure or an altitude above sea level, has only its samples to place the
  pad by. If they may be a coast's, every reading is withheld. Otherwise they place it, with the pad's error in
  the bounds. If that error is larger than the rest of the apogee's bound, every reading is withheld. For the readings to be given on a 1,000 m
  (3,281 ft) flight, the stay must last about 0.19 s or more at 500 samples a second and 0.35 s at 20, counted from the log's
  first sample. A lower flight needs a longer one. A gap between *two
  levels* (below) isn't counted there. The top acceleration is withheld with the rest, as it is searched for up to
  apogee.

**A disturbed pad.** A rocket on the pad doesn't sink below it. Yet some logs fall tens to hundreds
of meters straight into the climb, by its look a pressure pulse at ignition
([#1101](https://github.com/nrdptel/fusionspace-eridanus/issues/1101)). If the fall's samples
counted as pad, every height would read high. Where the filtered track falls below its start by more
than the rise plus 0.015 m/s (0.05 ft/s) of drift since the log began, then climbs without resting,
the top speed is withheld (`disturbed_pad`). To rest is to stay within half the rise of one height
for as long as a rocket at $A$ takes to cross the rise, 0.69 s on a PerfectFlite; a fall to a level
the track holds is no disturbance. The apogee is still read, from the samples resting before the
fall, else the logger's zero; with no zero, nothing is. Liftoff's bound reaches back over the fall
to the last sample on the pad, and with no such sample it is withheld. Neither it nor the flight time has a 90% interval. On the two such
records that state their apogee, the reading comes within about 0.3 m (1 ft) of it; the first sample as the pad
reads up to 268.8 m (882 ft) high, the fall's end up to 339.9 m (1,115 ft)
([the survey's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/log-import.md#disturbed-pads-against-stated-apogees)).

**Two levels.** A logger switched on above the pad and carried down to it rests at two levels, and
so does a reading the pressure moves before liftoff. The track can't tell the two apart. Where it
falls as above and the medians of its stay at the start and of its last rest before the climb lie
more than the rise apart, the pad is that last rest, read back from the rest's end while its
samples stay within the rise of each other. The gap between the two levels enters the pad's
error, as either may be the pad, so the bounds hold whichever of the two it was, while the pad's
noise stays within the rise and bar the short stay below. The pad reported is the last rest's
level alone ([#1158](https://github.com/nrdptel/fusionspace-eridanus/issues/1158)). A synthetic log resting
30 m (98 ft) up for 5 s, then 3 s on the pad, reads its 98.1 m (322 ft) apogee as 97.96 m
(321 ft) on the logger's zero, with a bound of 40.9 m (134 ft)
(`the_pad_is_the_last_rest_before_the_climb`). The climb is still found from the log's start. A
fall from the last rest into the climb is a pulse, as one from the start is.

### A log's first samples

A logger's first sample or two can be bad: a register not yet filled, or a sensor still settling. No
log shows that its own are good. A bad pair at the height the climb is about to pass looks just like
a pad there. An apogee measured from it reads low. So the readings are held to the log without its first three
samples too. At most two of the three are taken to be bad, which is HPR Sim's choice. All three together at a level of their own
are taken for the track's.

First, one or two of the three are left out if they stand far above the samples after them. The samples after are the
median's window, and at least five. Far is more than the rise and 9 m (30 ft) above the second lowest of those,
three times the barometer's noise. Two cases are left alone:

- All three stand that far above. That is a fall of the track's own, which reads like a pressure
  pulse on the pad at ignition. Eight sample logs do this, then fall 31 to 654 m (102 to 2,146 ft)
  into the climb: a disturbed pad, above.
- The track stays at their level again, for at least as long as a rocket at 2 g takes to leave
  that band. Its top then stands further above it than a coast through the band reaches. That level is
  the pad. A low stretch far below it counts in the pad's reach, so the apogee is withheld as
  `no_climb`.

Then the pad is placed twice, once with those left of the three and once without any of them. The second never holds
a bad one.

- **The pad stands without them.** Where both place it alike, within half the rise, the log is read
  whole, on the larger of the two pad errors. Where they don't, one or two are bad. The
  log is then read without all three. They aren't bad where the first start is a level of the track's own. That is so where all three
  stand off the later pad within the rise of each other, as before a fall on the pad: one of them at least is good. It is so too where the
  track rests at that level again and a pad can lie there. A pad can lie there if that level is below the later pad, or if the track
  jumps back to it faster than a rocket at 100 g could climb. Any other level above the later pad may be one where the sensor stuck in the climb. And where a climb takes all three off the later pad by no more than its error, the log is read
  whole as well.
  Where all three stand off the later pad and none of that holds, one at least is still good, so the pad has moved since. On a zero,
  each within 19.9 m (65 ft) of it may be the pad, and with no zero each of the three. The farthest goes in the pad's error. Where a zero
  bears out none, every reading is withheld (`short_pad`). A long pad further than that from the logger's own zero is
  treated so too, where one of the three stands on the zero.
- **A sensor stuck in the climb makes a level too.** Take a log that starts in the air and climbs for three samples before its
  sensor sticks for a second or two. The level looks like a pad, and the three good samples like bad ones. The apogee would then read
  low by the level's height. So before the three are left out,
  the level is asked for a sign that it is the pad. On the logger's own zero, either it or one of the three must stand within
  19.9 m (65 ft) of the zero. With no zero, two signs together say that it isn't the pad. One is that the three climb to it. They start more than
  the rise below it, never fall by more than the noise and never pass it by more than half the rise. They climb no faster than
  1,200 m/s (3,937 ft/s), about Mach 3.5. The other is that the level lasts no longer than a rocket's climb from there. With $H$ from the level to the
  top and $v$ the mean speed from the first sample to the first on the level, the track reaches its top within $H/v + \sqrt{2H/g}$
  and 1 s of when the level begins. A pad lasts longer. A top no higher above the level than twice the noise and two steps says nothing of the
  time: the sensor may have let go after the rocket's own top. Every reading is then withheld (`short_pad`). One of the
  three alone may show such a climb, as the others may be bad. That is withheld too, unless the first or second of the
  three stands on the level. Where the level is within 19.9 m (65 ft) of a zero, those two signs put the gap to it in the pad's error. The rest at the level still counts as a stuck sensor's. So does any level more than 19.9 m (65 ft) above the logger's own zero, where one
  of the three stands within that much of it. No zero drifts so far. Liftoff is withheld there too, as the rocket may have left before
  the level. A log with no zero, a low bad sample and only a short pad
  after it is withheld with them. So is one whose three samples stand on the level but, read with them, holds no pad.
- **The pad rests on them.** After its third sample the log holds too little of the pad to place it by. What
  is left places the pad only roughly: at the logger's own zero, or at a word's zero give or take its
  error. With neither, it is what the samples allow, as above. The pad's
  error takes in the farthest of those. On the logger's own zero, samples within half the rise of it
  are borne out, and nothing widens. Further than 19.9 m (65 ft) from it, every reading is withheld
  (`short_pad`). Where the pad is read from that zero, one of the three that stands below it, by up to 19.9 m (65 ft), goes in the pad's error.
  No climb takes a rocket down, so if it is a good one the pad is there. If only one stands so low that the track never comes back to it, the rocket may be in the climb already. Then
  the whole 19.9 m (65 ft) goes in. One that has climbed to the zero by then shows no gap, and a low flight can read low by it. A short pad that far above the zero can still read the apogee high by the gap between them. A log may start further
  below the logger's own zero than 19.9 m (65 ft) and half the rise. If it climbs on from there, it is withheld too (`short_pad`). The
  zero may be wrong, or the air at the sensor's port disturbed. If a later sample falls below all three first, by more than the rise, that is no climb, and the
  zero stands. One or two bad ones among the three can hide a start that far below the zero, where the good
  ones hold too little of it. The apogee then reads low. In a slow log on a short pad, a
  bad low sample can look like such a start, and a sound log is then withheld. On a word's
  zero, the pad's error is given whole, not withheld. It may be twice 19.9 m (65 ft), as the samples and the zero
  may each stand that far off. With no zero, the coast's check and the apogee bound's, above, apply. On any track, the pad the three give may also stand
  too high. That is more than the rise above the zero or, with no zero, above what the rest of the log allows. If one of them is then below it, and the
  track climbs to it and stays there, every reading is withheld (`short_pad`). The sensor may have stuck there, with one or two bad samples at the same height.
- **The track rests again at the level of one of the three, off the pad read.** A dip just after a log's start does this, where the
  bad samples hide which level came first. Either level may be the pad. So the gap between them goes in the pad's error, and liftoff's
  bound reaches the last rest at either. The level may also be a height where the sensor stuck in the climb, with a bad sample at
  the same height, such as the end of its range. So a long rest there still counts as [a sensor that stays at one
  height](#a-sensor-that-stays-at-one-height), and hides the top. The one exception is a level within half the rise of the log's zero that the track
  jumps to faster than a rocket at 100 g could climb. Three cases can still make the apogee read low. One is a sensor that
  fails on the pad, at a height two bad samples also stand at, and reads on after the top. Another is a pad more than half
  the rise below the zero, with a bad first sample at the zero and a sensor that sticks just there. The third is a word's zero with two bad first
  samples, where a sensor sticks near them. The drift a word's zero may have hides the jump that ends it (1 of 294 invented logs). On a slow log, two bad samples a few meters above the pad widen its allowance. If the
  sensor then sticks within it, the apogee is withheld, but liftoff can read late past its bound.
- **The climb or the top rests on them.** Every reading is withheld where the track doesn't climb
  without them (`no_climb`). So it is where the top's own median window reaches them, or the top without them
  isn't the same one (`too_short`). A long gap beside the top is asked [how high the rocket may have gone in
  it](#a-gap-in-the-heights) without them too, and the higher answer is taken. So is a stretch where [the sensor stays at one
  height](#a-sensor-that-stays-at-one-height). Whether there is such a stretch is asked without them as well, and one that either answer finds counts.
  A bad sample at the same height would hide it.

**Liftoff** is withheld (`short_pad`, or `track_gap` beside a long gap) where only those three are within the pad's allowance. A logger that
writes its zero first and then the climb looks the same as one that reads its first samples wrong. Where it reads
elsewhere without them, its bound and its interval hold both. The median's first windows are cut short, and lean to the climb. So
a sample there still counts as on the pad where it, and each before it, stands no higher than the allowance as logged.

The **top speed** is held to the climb without them too. Its first fits, over 0.5 s, can hold them on a
log written from launch. The speed is read again without them. Its bound then takes in the second
reading's, and it is withheld (`short_pad`) where the two lie further apart than that. It is withheld too where its fit
holds a dip below the pad by more than the rise. The jump back up is no climb.

On release 0.2.1's rules, bad samples like these could read an apogee outside its bound. Tests now sweep five invented flights, to between
86 m (282 ft) and 1,214 m (3,983 ft). Their logs run from 20 samples a second to one every 2 s. One or two of the first three samples are
set to heights from −1,000 to 800 m (−3,280 to 2,625 ft), every 17 to 29 m (56 to 95 ft). A coarser sweep, every 307 m (1,007 ft), does the
same at 50 to 500 samples a second. Every reading must hold its bound or be withheld ([ADR-473][adr-473]). A bound isn't always given: with no zero and few samples of the pad, the
tests let every apogee be withheld.

### Each reading

Each reading names its `method` and its `provenance`. The provenance is `measured` when the
reading is read straight off the track, and `derived` when it is worked out from it. It is
`clipped` for a top acceleration at its part's range or held flat at its top. Such a top is a
floor, its `clip` saying which ([The accelerometer](#the-accelerometer)). There are nine methods:

| reading | rule | `method` | `provenance` |
|---|---|---|---|
| liftoff | the last sample before apogee whose filtered height is within the pad's allowance | `last_on_the_pad` | `measured` |
| apogee | the filtered track's highest value; its time the middle of the run of samples that hold it | `highest_filtered` | `measured` |
| time to apogee | apogee's time less liftoff's | | |
| top speed | the steepest least-squares slope of the filtered track over 0.5 s, from liftoff to apogee | `steepest_slope` | `derived` |
| landing | the first sample after apogee back within the pad's allowance that stays below it, 3 m (9.8 ft) and a step for a second, and no sooner than a fall from rest in vacuum could lose that height | `back_on_the_pad` | `measured` |
| flight time | landing's time less liftoff's | `liftoff_to_landing` | `measured` |
| mean descent rate | the filtered height lost from apogee to landing, over the time taken, part of landing's reading | | |
| top acceleration | the axial accelerometer's highest reading over the burns, searched from liftoff's earliest time (the log's start if liftoff is withheld), gravity in; a floor where it clipped, where the thrust doesn't end on the channel, or where it was sampled less than about 100 times a second | `highest_reading` | `measured`, or `clipped` |
| burnout | from the accelerometer: where its reading is least after it falls through zero, the end of the thrust's fall | `least_after_thrust` | `measured` |
| | without it: a floor, the top speed's time less its bound; the reading is the top speed's time | `speed_peak` | `derived` |
| drogue descent | the filtered height lost from apogee to the main's opening, over the time taken | `leg_chord` | `derived` |
| main descent | the same from the main's opening, found back from landing, to landing; from apogee where the descent shows one canopy | `leg_chord` | `derived` |

Liftoff is the last sample before the track shows the rocket climbing out of the pad's reach. So
it comes after the true liftoff by the time that climb took.

**A floor** holds one way only, and has up to three numbers. The reading is where the rule lands. For
burnout without an accelerometer, that is the top speed's time, 2.20 s on the invented PerfectFlite flight
below. The floor is that reading less its bound: 2.20 s less
1.32 s, 0.88 s, which `hpr analyze` prints as "no sooner than 0.88 s". The truth is at or after
the floor, or for a top acceleration at or above it. It may be later, or higher, by any amount.
The third, the **lower end**, is tighter: the figure the truth stayed above in about 19 of 20
synthetic flights ([A floor's lower end](#a-floors-lower-end)). The floor is the limit nothing fell
below on the tuning set. The errors the tuning set reports for a floor are the reading's, not the
floor's ([Checked against](#checked-against); the [glossary](../glossary.md#floor)).

The **top speed** is HPR Sim's own, worked out from the heights rather than read from a speed
column a logger writes. Every logger's track can give one, and its bound can be stated. A 0.5 s
fit averages the barometer's correlated noise down to a few meters a second. It is short enough to
keep most of the peak. It needs at least 5 samples in the fit, so a climb sampled slower than every
0.125 s has none (`sampled_too_slowly`). An Eggtimer's 2 samples a second after apogee cost it nothing. It is withheld at 227.7 m/s (747 ft/s) and above
(`transonic`). That is Mach 0.8 in the coldest air the bounds allow below 20 km (12 mi). The
standard atmosphere's 216.65 K less 15 K gives that air. From Mach 0.9 the
pressure behind an ogive's shoulder jumps on its way to Mach 1.0 ([the Mach error note][mach] §1–2).
So a speed derived from the heights there can be far off. Debrief's two refusals stay (`implausible_speed` and `noisy_speed`; [When a reading is
withheld](#when-a-reading-is-withheld)).

**Landing** is the first sample within the pad's allowance, at least Debrief's 2 m (6.6 ft) and no more than the rise and a step, that
meets one more test. From it, the track stays under the allowance and 3 m (9.8 ft) more, and a
step, for Debrief's second. So it comes before touchdown by the time the last few meters took. That is about 0.4 s
under a main at 6 m/s (20 ft/s) on a PerfectFlite's log. A barometer drifts during a flight, so the ground
can read a little above or below the pad.

An RRC3's pad is placed only to within some meters ([a short pad](#before-the-first-sample)), so its landing is
read on the ground its file ends on. The altimeter takes the rocket for landed once it falls no faster than 3 ft/s
(0.9 m/s) for 2 s (its manual, p. 10). Where the file's last 2 s are that still, and within the pad's error of the pad
placed, HPR Sim takes that for the ground. Otherwise the landing is withheld as `ends_before_landing`. A canopy that rising
air holds up for those 2 s would read as landed. Nothing in the file shows it.

Ground 2.3 m (7.5 ft) or more above the pad is past the allowance. A track that rests there never
lands by that rule, unless noise or the day's drift takes it under the allowance later. So the landing is withheld (`down_above_the_pad`) where the track took
too long over its last few meters. Those run from the last sample above the second test's height, 5.6 m
(18 ft) on a PerfectFlite. The rocket's rate is taken over the 5 s before that sample, or more on a track
with a coarse step. If the last meters took longer than that rate and the landing's bound allow, the
rocket was already down. A track that didn't fall in those 5 s was at rest, and any time after is too long.
Where the landing comes later than that rate would take it, but inside the
bound, the rocket may have rested on the ground first. Over that time a canopy would read slow. So
the canopies are read to that sample too. They are given to the landing where the two agree: each leg read
in both or in neither, and its two rates within half its bound. Otherwise they are given to that sample.

Ground below the pad does the reverse. The track passes the pad's level while the rocket still falls, so
the landing reads early by the time the rest of the fall takes. The bound takes in a few meters of that and no
more.

The mean descent rate covers the drogue and the main
together. Each canopy's own rate is read from the shape of the descent
([The canopies](#the-canopies)).

The **flight time** is a reading of its own, `flight_time`: landing's time less liftoff's, its
bound the sum of theirs, so it needs both. Landing's reading doesn't carry it.

The **top acceleration** comes only from an accelerometer, never from the heights. Differencing
twice turns a track's steps into spikes: at 20 samples a second, a one-foot step differenced twice
is $0.3048/0.05^2 = 122\,\mathrm{m/s^2}$, over 12 g. So a log with no accelerometer gives none
(`no_accelerometer`), and its burnout is a floor: the top speed's time less its bound.

### The accelerometer

The top acceleration and burnout come from an accelerometer along the rocket's axis, and only from
one the log names as that axis ([ADR-283][adr-283] §1–4). A table in the code lists each logger
family's axial column, such as AltOS's `acceleration` or the Raven's `Axial Accel (Gs)`. It also
lists whether the family says its readings hold gravity, and the part's range where the family
states one. A column whose name holds the word `axial`, as a table's or a mapping's may, is read
with neither known. A board's three axes don't say which lies along the rocket, and their
magnitude never falls below zero at burnout. So they give neither reading (`axis_unstated`).

AltosUI writes `acceleration` for every board, but an EasyMini or a TeleMini has a barometer and
no accelerometer (the Altus Metrum manual's specifications). So on one the column is the board's
estimate from its barometer, not a sensor's reading. It gives no reading here. Each AltOS board
with an axial accelerometer adds columns to the file. They are an inertial unit's (`accel_x` and
on: TeleMega, EasyMega) or a GPS receiver's (`latitude` and on: TeleMetrum). So an AltOS CSV with
neither is taken for a barometer-only board's and gives no top acceleration
(`no_accelerometer`). Its burnout comes from the top speed. An export that lost those columns
loses its reading too.
A TeleGPS, a GPS receiver with no accelerometer, would pass if its export wrote the column. On
the sample logs 17 records are so withheld, 16 AltOS CSV and one AltOS table.

**What an accelerometer reads.** It doesn't feel gravity's pull. It feels every other force on the
rocket, over its mass: the [specific force](../glossary.md#specific-force). Along the axis that is
the thrust less the drag, over the mass. Standing on the pad, the part reads +1 g, the pad's push.
Coasting, it reads the drag's pull back, below zero. Falling in vacuum, it would read 0. Some
loggers write what the part reads; others take gravity's 1 g out on the pad, so the pad reads 0. HPR
Sim puts the 1 g back where it was taken out, so every reading is the specific force, +1 g on the
pad. So is the top acceleration: it holds the 1 g, where `hpr sim`'s `max_acceleration_m_s2` is the
rocket's own acceleration, from the equations of motion. Less 1 g, the top acceleration is the
rocket's own acceleration up on a vertical climb.

**Which way up, by three witnesses.** A part mounted nose down writes the thrust negative, and its
readings are turned over. Which way up is settled as gravity is (below), by three witnesses. Each
is read on the trace as written, before it is turned. Each rests on physics that holds whether
or not the logger takes gravity out. Each reads its level to a tolerance of 0.25 g:

- **the pad,** the steady level before the trace first moves 1 g from it, either way. That counts
  if it comes no later than liftoff's latest time by the heights. At rest a part that holds gravity reads +1 g
  nose up and −1 g nose down. One that takes it out reads 0 either way. So about 1 g says nose up,
  about −1 g nose down, and about 0 says nothing;
- **the coast,** the last 1 s before apogee's earliest time, read only where a coast was flown.
  The window is after liftoff's latest time (the log's start, where liftoff is withheld). It is also
  after the trace first moves from its pad, and before an apogee the log doesn't end at.
  Coasting, a part reads the drag's pull back, $-D/m$, or $-D/m - 1\,g$ where
  gravity is taken out. It is never above 0 nose up while it coasts, its thrust ended and no canopy
  open, and the mirror nose down. So a reading below 0 by at least
  0.75 g says nose up, and one above it by at least 0.75 g says nose down. A drag only pushes the reading further.
  Nearer 0 says nothing;
- **the thrust,** on the cleaned trace, found as the burns are (both below), from liftoff's
  earliest time. The first span, in either sign, that holds past 2 g for 0.5 s says its sign.
  The exception is a span of the other sign that comes first. A short burn's span does so before
  a heavy drag's, and a knock's rebound before the thrust. The thrust then says nothing. Where no span holds that long, the
  sign every span shares says, a short burn's; spans both ways, or none, say nothing. The
  span that says must rise by liftoff's latest time, as the thrust is what lifts the rocket.
  Where liftoff is withheld because the log starts in the climb, it must rise within 0.5 s of the log's
  start. One that rises later is a drag after a thrust too weak to read past 2 g, or a second
  burn, and says nothing.

The way is settled when the pad or the thrust says and no witness disagrees. A thrust read at the
start of a log whose liftoff is withheld settles only beside a coast that says the same way. A log
that starts after burnout has the drag there instead, past 2 g the other way. With no pad to
tell by, nothing else could catch it. The coast alone
settles nothing. Its second can hold a weak thrust still burning or a canopy opened early,
either of which reads the other way. So it can only disagree. Otherwise the top
acceleration and burnout from the accelerometer are withheld (`direction_unstated`), and burnout
comes from the top speed. So are they where the trace, turned and with gravity put back, never
passes 2 g, as a rocket leaving the pad does. Such a trace shows no thrust. The thrust's witness reads the
trace as written. So on a log that takes gravity out, a thrust under about 3 g reads under 2 g and
says nothing, and the pad decides. Where the pad says nothing too, as on a log that takes gravity
out, both readings are withheld. Two AltOS CSV records of the sample logs are withheld so: their short
burn comes before a heavy drag. A knock on the pad before liftoff's earliest time
isn't searched, and a canopy's shock, however large, comes after the thrust.

**A worked example.** On the tests' short burn, gravity in, the part reads 40 g for 0.3 s. Then a drag of −8 g eases to
nothing by 6 s. The drag's span holds past 2 g for about 1.7 s and the burn's for 0.3 s, but the
burn's comes first. So the thrust says nothing. The pad's 1 g says nose up, and the top reads 40 g.
Turned by the drag's span alone, as an earlier rule turned it, the top read 7.9 g. Eight sample
logs are withheld as `direction_unstated`; [Checked against](#checked-against) says why.

A sample that isn't a number or has no time is left out. So is one that repeats the time of the
last kept, the first kept, as the height track keeps AltOS's rows that share a time. A part sampled
faster than every 0.002 s, 500 times a second, the fastest the bounds were checked at, gives neither
reading (`sampled_too_fast`). Burnout then comes from the top speed.

**A cleaned trace.** A charge's shock or one bad sample could turn the readings over, end the thrust
early or pass for burnout. So those are found on a cleaned trace. A Hampel filter over 0.1 s puts
each sample back to the window's median if it is more than five robust standard deviations from
it. A robust standard deviation is 1.4826 times the window's median absolute deviation, as Pearson
and colleagues define it. The filter takes out a
spike narrower than half its window and keeps a step or a steady run as it was. The 0.1 s and the
five are HPR Sim's choice. The top acceleration is read off the samples themselves, not the cleaned
trace.

**Gravity, by three witnesses.** Whether gravity is in the readings is settled by three witnesses,
each reading its level to a tolerance of 0.25 g:

- **the family's word,** where the logger's maker says;
- **the pad,** read off the accelerometer itself: the steady level before the thrust lifts it by 1
  g. That counts if it comes no later than liftoff's latest time by the heights. About 1 g holds gravity;
  about 0 doesn't;
- **the coast,** the last 1 s before apogee's earliest time, where a rocket falls freely but for a
  small drag. About 0 holds gravity; about −1 g doesn't. It is read only where a coast was flown:
  after the trace first moves from the pad and before an apogee the log doesn't end at. Unlike the
  direction's coast, it isn't also held to liftoff's latest time: coarse heights put that time
  late, past a coast that was flown, and a family's word the coast would contradict then settled
  alone.

A witness that reads neither level, such as the pad of a log that starts in the thrust, says
nothing. Gravity is settled when at least one witness says and none disagrees, with one exception:
a coast at about −1 g doesn't settle it alone. A part that holds gravity reads its drag there, and
a rocket still fast at apogee, arcing over, can drag about 1 g, which reads as gravity out would.
Putting 1 g back on that log would read its top 1 g high
([#806](https://github.com/nrdptel/fusionspace-eridanus/issues/806)). A coast at about 0 can
still settle it alone: without gravity a coasting part reads −1 g or below, drag only pushing it further
down. So reading 0 within the 0.25 g tolerance takes a net push forward, thrust less drag, of between about
0.75 and 1.25 g. A motor still burning in the coast's second gives such a push
([#1131](https://github.com/nrdptel/fusionspace-eridanus/issues/1131)). But it stops before the top, and a part
that takes gravity out then reads −1 g until the top. So a lone coast at 0 counts only where the averaged trace is seen to stay
above −0.75 g from there to apogee, with no gap in it. A charge that jolts the logger back before the top can break that too, and
the top acceleration is then withheld although gravity was in.
Otherwise the top acceleration is withheld (`gravity_unstated`), and burnout comes from the top
speed. The 0.25 g is HPR Sim's choice, set out in [What each bound holds](#what-each-bound-holds).
The pad is read off the accelerometer rather than as the samples before liftoff's earliest time by
the heights. Most Raven logs start about 0.5 s before liftoff, against a liftoff bound near 0.9 s.
That rule, tried when this one was chosen, withheld 69 of the 80 Raven CSV records. The coast
settles the Raven's logs that start in the thrust, whose family doesn't say ([ADR-283][adr-283]).
On the sample logs no record's gravity rested on a coast at −1 g alone, or on a coast read off the
pad: with both rules the committed report reproduces, its per-family counts of readings given
and withheld unchanged.

**The top acceleration** is the highest specific force while the motor burns. A burn runs from a
cleaned reading past 2 g to where the cleaned trace, averaged over 0.05 s, next falls through zero.
Where it doesn't, the burn runs to apogee. A span counts as a burn only if the cleaned trace holds past 2 g for
0.5 s in all. A canopy's or a charge's shock or a knock doesn't. Where none does, the first span
is the burn, a short motor's. This was measured once, when the rule was chosen, on the sample logs.
Of the spans after the first, every one that started within 3 s of apogee held past 2 g for at most 0.47 s.
Every longer one started more than 3 s before it, though nothing beside those logs says which of
the longer ones are burns. The 0.5 s is HPR Sim's choice. The burns are searched from liftoff's
earliest time by the heights, or from the log's start where liftoff is withheld. A rocket at rest
reads 1 g, so anything more before it moves is a knock or a bump on the pad. A charge or a canopy's
shock in a coast lies outside the burns, so
it isn't taken for the top. A second burn, an air start's or a sustainer's, is searched too. No top
or burnout earlier than liftoff's earliest time is given. Its bound adds the part's own errors, the
noise around the top and what a peak between samples can hide:

$$
\begin{aligned}
b_a &= s_A\, a + \beta + p \\
&\quad + g(1 - \cos 20^\circ) \\
&\quad + 5\sigma + \Delta + j
\end{aligned}
$$

Here $s_A a$ is a tenth of the reading $a$, for the part's scale. $\beta$ is 0.05 g of bias. $p$ is
how far the pad strays from the level it witnessed. $g(1 - \cos 20^\circ)$, 0.06 g, is the share of
gravity a part that zeroes on a tilted rail takes out. It is counted only where the logger took gravity
out. $\sigma$ is the noise, measured within 0.5 s either side of the top. $\Delta$ is a step, and
$j$ is the jump to the sample either side. On the tests' trace, a thrust rises to a top of 6 g,
58.8 m/s². The scale alone is 5.9 m/s² of the bound, and the bias 0.49 m/s².

**Clipped.** A part reads no higher than its range. A top is `clipped`, for one of two causes the
JSON's `clip` keeps apart. It is `range` where the top reaches the part's range as its family
states it, within two steps and 0.25 g. The part read no more. Otherwise it is `flat` where the
top holds flat for 4 samples or 0.05 s, whichever is more samples. That is how Debrief tells a part that
clipped. A part that clipped at a range other than the one stated, or with none stated, writes
such a top. Flat means within Debrief's 0.3% of the top or 0.25 m/s². That is narrowed to half the part's
noise where that is less, and never below half a step. A part at its range writes one value, while
a thrust's plateau read by a quiet part still scatters by its noise. Debrief's tolerance alone was tried when the rule was
chosen, before the tuning set held a log whose tops reach its part's range. It
called 82 of its 284 tops clipped ([ADR-283][adr-283]). A clipped top is a
[**floor**](../glossary.md#floor): the truth is no lower than the reading less its bound, and may
be higher by any amount. The JSON marks it `is_floor`, its provenance `clipped` and its cause in
`clip`, and gives the part's range as `range_m_s2` where the family states one. `hpr analyze`
says "clipped at the part's range" only for `range`. For `flat` it says the top held flat at its
top, so it may have been clipped. Either way the top may have been higher.

**A thrust held in part.** A top is a floor too where the accelerometer holds the thrust only in
part. With no end to it, the last burn never falls through zero before the accelerometer's
samples end or apogee. That happens when the log, or the accelerometer alone, stops while the
motor still pushes. The top may lie past the samples. Burnout isn't read off such a trace, and comes from
the top speed instead. With no start, the trace is already past the 2 g threshold at its first sample searched,
as when a log starts in the climb. The top may have come before it, as a motor's ignition
spike can. With a gap in it, or between liftoff's earliest time and the first burn shown, the top may lie
in the gap. Such a gap is over 0.1 s between two of the
accelerometer's own samples, and over twice the interval it samples at on either side. A gap can cut a burn
short. So a brief one that meets a gap counts as a burn, unless it starts in the last second before the
top's latest time. That is an ejection charge's jolt: a motor that reads past 2 g for half a second gains at least 4.9 m/s
(16 ft/s). It then coasts on for about as long, so it starts at least a second before the top. A jolt can come
earlier too. So a brief one beside a gap makes the top a floor, but its own acceleration is never the top. Only a burn held
for half a second, or the first, sets that. A gap of half a second or more cuts a burn in two here. What comes after it
must then be held that long on its own. If a gap lies between liftoff's earliest time and the first burn, and no
burn was held that long, the top acceleration is withheld (`track_gap`) where the first one shown starts after the top
speed's time, or the top speed is withheld. Each way a floor is
`measured`, its `clip` `null`, and `hpr analyze` says the accelerometer holds the thrust only in part. The synthetic report counts this cause apart, as
`thrust_in_part`: on their own logs 21 of the tuning set's 33 AltOS-like tops read so, as those files start by liftoff.

<a id="an-accelerometer-sampled-too-seldom"></a>**An accelerometer sampled too seldom.** A motor's peak can be shorter than the time between two
samples. The highest sample then misses it, and the samples beside it show no jump. So a top is a floor
too where the accelerometer took less than about 100 samples a second over the burn. That is an interval
past 0.0105 s, which leaves 5% for a clock that runs slow. The interval is the median or the
mean, whichever is longer. A clock written to 0.01 s gives a log at 70 samples a second a median of 0.01 s. Only the
mean then tells it from one at 100. Steps over 2.5 times the median are left out of the mean as samples lost. If two
follow one another, or they cover more than a tenth of the burn, they are a slower part of it. Their own mean is then the interval, as a
logger may start slowly and miss an ignition's peak. Both limits are HPR Sim's choices. Such a top states no 90% interval. `hpr analyze` says how often it was sampled, and
the JSON gives the interval as `burn_interval_s`.

For a load, that matters: a top that reads low flatters the airframe. An invented flight on a Cesaroni
56F31's curve peaks at 166 m/s² (16.9 g). Logged 20 times a second, it can read 100 m/s² within 12 m/s²
(10.2 g within 1.2 g).

The limit comes from real motors. Each of the 924 bundled motors with a curve was flown as a thrust
over a falling mass, 8 g at liftoff on average. Its log was started at 64 even phases. The last column takes only the
607 motors whose curve peaks within 5% of the peak thrust their ThrustCurve.org record states. So
a spike that only a file holds isn't counted:

| samples a second | logs whose top is past its bound | motors, of 607, past it in over 1 log of 10 |
|---:|---:|---:|
| 100 | 0.06% | 0 |
| 75 | 0.17% | 4 |
| 50 | 0.61% | 10 |
| 20 | 2.6% | 35 |
| 10 | 4.3% | 49 |

On those 607 motors, the worst top reads 33% low at 100 samples a second, 38% at 50 and 54% at 10. Between 95
and 99 samples a second, inside the 5% allowed, one of the 607 can be past its bound in over 1 log of 10. It is AeroTech's
H999N, in up to 14% of them. The test `a_motors_peak_is_held_from_100_samples_a_second` holds the table's counts.

**At 100 samples a second a top can still miss, and nothing says so.** The table's flights have no drag and no noise. Drag
slows a burn's end, so the top is more often the ignition's short spike. Take a drag that would hold the rocket at
120 to 300 m/s (390 to 980 ft/s). Then 2 or 3 of the 607 are past the bound in over 1 log of 10 at 100 samples a second.
AMW's 2245K1075-P is, in about half of its logs or more, and Cesaroni's 159G125-14A, in a quarter. At the top of that range so is Cesaroni's
2304K815-P, in a seventh. Over all 607 it is about 1 log in 500 to 750. At 20 samples a second it is 40 to 42 motors. The test
`with_drag_a_few_motors_are_missed_at_100_samples_a_second` holds the counts at 100. For a load, take the motor's own peak
thrust over the rocket's burnout mass, as well as the log's top.

**What it can't see.** A logger may write its rows faster than its accelerometer reads, each value repeated until the
next. The rows then look fast enough, and the top reads as whole when the part's own rate would make it a floor.
Look in the log's file for values that repeat in runs through the burn. Nor is a burn's short slow start seen where its steps
are less than 2.5 times the rest's: they count only in the mean, so a peak between them can be missed.

**Burnout from the accelerometer.** In the climb the reading is $(T - D)/m$, the thrust $T$ less the
drag $D$ over the mass $m$. It is above zero while the thrust beats the drag, below zero once it doesn't,
and after burnout $-D/m$, which eases as the coast slows. So the reading falls through zero as the
thrust tails off. It is least at burnout, where the thrust's fall ends and the drag's easing
begins. Debrief takes the fall through zero as burnout, which comes earlier, by as long as the
thrust takes to tail off below the drag. The cleaned trace is first averaged over about 0.05 s, an
odd number $2h + 1$ of whole samples. That is 27 at 500 samples a second, 7 at 100 and 3 at 20. Their first
and last lie $2h$ intervals apart, 0.052, 0.06 and 0.10 s. That cuts its noise by the square root of
the $n$ samples averaged. With $N$ five times the averaged noise and a step,

$$
N = 5\sigma/\sqrt{n} + \Delta,
$$

an averaged sample lies within $N$ of its truth but about once in 1.7 million samples. So the
samples next to burnout read within $2N$ of the least. The thrust falls steeply and the coast's drag
eases slowly, so burnout lies near the first of them. The reading is that first sample, less half
the window, $h$ intervals, since the average reads the least late by that much. Its bound is the
span of those samples, an interval, and the window's $2h$ intervals, at least two intervals.

The search for the least ends once the averaged trace climbs $4N$ above it. If it never does before
apogee, the accelerometer gives no burnout. It gives none either if the least lies within $3N$ of zero, too little drag to see, or if
the thrust ends in a gap in its samples, as burnout may lie anywhere in it. An ejection charge that
fires by the top can jolt the logger back by more than a slow rocket's drag. The jolt then reads
least. So a burnout whose bound reaches past apogee's earliest time isn't given either. A charge that
fires earlier can still be read as burnout. Nor does the accelerometer give one after more than one
burn. The tuning set's ten designs each fly one motor in one stage, so it holds no bound for the end of
a second.

**When the thrust may have ended.** The least alone can miss burnout, early or late:

- **A thrust that holds for a moment as it tails off** ends later than the least. If the drag eases by more than the
  thrust's last fall, the trace never reads as low again. A gap in the samples can hide that fall too.
- **A drag that rises after burnout** can put the least later than burnout. Air brakes, a stage's separation or a gust do it.

So the reading stays by the least, and its bound runs on to where the thrust may have ended. That takes the *apparent
drag*: the reading, turned positive, over the speed's square. In a coast it stays about level, as the drag goes as
the speed squared. A thrust still burning holds the reading up, so the apparent drag is short by the thrust and rises when
the thrust ends.

The speed is the trace's own, less gravity, summed from the burn's start. A part that clips, a log that starts in the thrust or a
lean each make that sum fall short. A rocket still climbs until apogee, so the sum is lifted by whatever it takes to reach apogee no slower than zero.

A real drag coefficient isn't quite level, so a coast is allowed to ease its drag as slowly as this, as it slows:

- **Slower than 295 m/s (968 ft/s),** the least speed of sound in the standard atmosphere, as $v^{1.6}$. A drag of turbulent friction
  alone goes as $v^{1.8}$, and its correction for compressibility brings that to 1.6 by Mach 0.95.
- **Faster,** as $v$. That is a drag whose coefficient falls as $1/M$, as [the flat base's](aero.md#the-flat-base) does. A fin's wave drag can
  fall faster near Mach 1. Where that is most of a rocket's drag, the bound grows for nothing: too wide, not too narrow.

Take the last moment after which some later sample reads more drag than such a coast could reach. A thrust may still have been burning then, so the bound runs on to the first sample
that shows it. The excess has to pass $2N$, and what an offset of the part's bias could fake as the rocket slows. That bias is 0.05 g and however far its pad strays.

Within the half second after that moment, a sample must also read more drag for its speed, by $2N$, than any in the half second before it. Otherwise a charge's jolt
forward would count, as the trace drops back from it to the same coast. Up to 236 m/s (774 ft/s), Mach 0.8 in the coldest air, a coast's drag is taken to go as $v^2$ there. Faster, it is taken to go
as $v^5$, as the drag coefficient falls while the rocket slows through Mach 1. One that doubles between Mach 0.8 and 1.1 stays within that. The cost is that a jolt at those speeds does widen the bound,
to the jolt, by seconds.

The search ends once the rocket has lost half its speed since the fall through
zero, when its drag is about a quarter.

Two more times go in the bound:

- **The end of a gap** in those samples, unless the drag either side of it leaves no room for a thrust of $4N$ to have ended in it. That takes the
  drag to go as $v^5$ at most, at any speed. On a quiet
  accelerometer almost any gap leaves room, so the bound runs to its end.
- **The first time the fall stops,** when the trace falls by less than $2N$ over the next 0.1 s. Burnout may be there, with the least by a
  drag that rose later.

The bound then reaches past those times by half the averaging window and a sample, or by the whole window and a sample past a gap, read off the clock itself. So a clock that speeds up just after burnout is in
it too. The 90% interval runs on to the bound's end on the side that grew.

The accelerometer's burnout isn't given if the bound reaches apogee's earliest time, as with a charge's jolt above. Nor is it if the samples
stop before apogee while the rocket still has over half the speed it had as the reading fell through zero. The floor from the top speed stands in its place. If the top speed is
withheld too, as from 227.7 m/s (747 ft/s) up, no burnout is given.

> **What this can't see.** Two kinds of thrust can end after the bound. One, which may be strong, dies away about as slowly as the drag eases, so the trace shows no end.
> The other goes on until the rocket has lost half its speed, as a weak sustaining thrust can. The search has stopped by then, and on an invented flight the bound was 5 s short.

Each of the 910 thrust curves in HPR Sim's motor catalog that last from 0.1 to 12 s was flown on three invented rockets, each with a level drag coefficient, and read at two noise levels.
Of 5,342 burnouts read off the accelerometer, 145 (2.7%) lay outside the bound. Each was read early, and the true one came up to 2.1 s after the bound. So burnout can still
read early on a motor with a long tail.

Some smaller limits follow from the rule:

- **A thrust that stops, then burns again for under half a second,** reads as a charge's jolt does. Slower than 236 m/s (774 ft/s) its end lies outside the bound.
- **A drag that starts to rise within about 0.15 s of burnout** leaves no level trace between the two. Burnout then reads late by as long as the
  drag goes on rising.
- **A hold weaker than $4N$ or the part's bias,** 0.05 g and however far its pad strays, can end unseen.
- **A part that clips for most of the burn** shows a flat top with no noise in it. $N$ then falls to about one step of the part, and the bound grows for nothing, by seconds.
- **A hold that ends near Mach 1** can be covered by a drag that eases faster than the least a coast is allowed. On two invented drag rises, 4 of 1,152 holds that fell in 0.15 s or less
  ended after the bound, by up to 0.4 s. With falls of up to 0.3 s, 19 of 400 did, by up to 0.9 s.

**An example.** A synthetic flight of RocketPy's Cavour example has a motor whose thrust falls
only from 119 N to 114 N (26.8 to 25.6 lbf) over 0.07 s, about 0.3 s before it ends. The trace climbs by 0.2 m/s²
(0.7 ft/s²) there, then falls to nearly twice as low. On a quiet accelerometer burnout reads 0.33 s early. The
bound reaches the true time. Releases 0.2.0 to 0.2.3 state 0.06 s.

**A worked example.** Take the tests' trace again, sampled 100 times a second with a noise $\sigma$ of 0.087 m/s². The thrust falls
through zero to −0.6 g at burnout, 4.1 s, at 46.7 m/s (153 ft/s). The drag then eases as the speed's square. Averaged
over seven samples, $N = 5 \times 0.087/\sqrt{7}$, 0.16 m/s². The drag eases at 4 m/s² a second at
first. So the samples within $2N$ of the least span about 0.08 s. With an interval
and the window's 0.06 s, the bound is about 0.15 s. The reading falls within a sample, 0.01 s, of 4.1
s.

**Burnout from the top speed.** A rocket gains speed only while the thrust beats the drag and its
weight. So the top speed comes at or before burnout, the last burn's end. Where the accelerometer
gives no burnout, or the log has none, burnout is a floor. Its reading is the top speed's time,
and the floor is that time less its bound. Burnout came no sooner than the floor, and may have come
later by any amount. A motor whose thrust tails off below the drag and the weight burns on after
the rocket stops gaining speed. The bound adds three times. The first is the time a coast slowing
at $g$ takes to lose twice the speed's 5 m/s (16 ft/s) noise. The fit can place the peak that
much late. The others are half the 0.5 s fit and an interval. On the invented PerfectFlite
flight, which has no accelerometer, the first is $2 \times 5/9.81 = 1.02\,\mathrm{s}$. That, half the fit's
0.25 s and the 0.05 s interval add to 1.32 s. So `hpr analyze` reads burnout no sooner than 0.88
s, the top speed's time, 2.20 s, less that bound. The true burnout is 2.10 s, 0.10 s before the top
speed's time. The JSON gives such a burnout's reading as `time_s` and its bound as `bound_s`, and
marks it `is_floor`. A top speed withheld, as `transonic` on a fast flight, withholds it too.

### The canopies

Each canopy's descent rate comes from the filtered height track, its legs split where the main
opens. The opening starts from Debrief's walk back from landing ([ADR-283][adr-283] §6). The
walk stops at the first rate past a *mark*, a limit set from the main's own descent rate; the
next paragraph defines both. HPR Sim compares rates at the ground's density, smooths them with a
running median, and since [ADR-366][adr-366] takes the opening at the likeliest single change of
the descent, not the walk's first stop.

**The main's opening.** Near the ground the rocket hangs under its main. The descent's rate is
the least-squares slope of the filtered track over 1 s, widened where needed to hold four of the
track's steps. A fit that would need more than 10 s is refused (`step_too_coarse`). The main's
rate is the median of that rate over the last 2 s before landing, or the fit's span where that
is longer. The last 0.25 s is left out.
Walking back from landing, the run of samples whose rate stays within the main's mark is the
main's descent. The mark is 1.6 times the main's rate, or 3 m/s (9.8 ft/s) more than the rate if
that is more. The run's first sample is the opening.
The 1.6 and the 3 m/s (9.8 ft/s) are Debrief's, set on its own logs.

That walk stops at the first rate past the mark, however short. A real descent passes it more
than once: the rocket swings under its main, and a coarse log's rates scatter. So HPR Sim asks
where one change in the descent is likeliest ([ADR-366][adr-366]). Call a rate *slow* if it is
within the mark and *fast* if it is past it. Split the descent's $n$ rates, from apogee to
landing, at $s$, with $a$ slow ones among the $s$ before the split and $c$ among the $n - s$
after it. If the rates were
independent, slow with one chance before the split and another after, the split's log-likelihood
at the best two chances would be

$$
\begin{aligned}
\Lambda(s) &= \ell(a, s) + \ell(c, n - s), \\
\ell(k, m) &= k \ln\frac{k}{m} \\
&+ (m - k) \ln\frac{m - k}{m}
\end{aligned}
$$

Here $\ell(k, m)$ is for a side of $m$ rates with $k$ slow ones, and a term with nothing in it
counts as zero. This is the change-point of a two-valued sequence (D. V. Hinkley and E. A.
Hinkley, "Inference about the change-point in a sequence of binomial variables", *Biometrika* 57,
1970, pp. 477–488).
A side that is all slow or all fast has $\ell = 0$, the most it can be. A side that mixes them
has less, and the more evenly it mixes, the less. The main's descent starts at the split with the
greatest $\Lambda$. The code's comments write it $\Lambda$ too; [ADR-366][adr-366] writes it $L$.
HPR Sim adds one condition: the later side must hold the larger share of slow
rates, since the main is the slower canopy. Of two splits as likely, the one nearer landing is
taken.

- **Where the rates go from fast to slow once**, after the slow start from rest at apogee, the
  split is the walk's. A test tries every such descent of its sizes.
- **A fast stretch under the main** is weighed against the slow rates before it. Moving the
  split past it would put those slow rates into the drogue's leg. Which costs more depends on
  the two lengths and on how long the drogue's leg is: the worked case below shows one balance.
- **The split is never later than the walk's.** Every rate after the walk's start is slow, and
  adding slow rates to an earlier side that holds a fast one only lowers its $\ell$.

A worked case: 100 fast rates of a drogue, then 8 slow, a bounce of 10 fast, and 30 slow to
landing. The walk stops after the bounce, after 118 rates. There
$\Lambda = \ell(8, 118) + 0 = -29.25$: eight slow rates sit in the drogue's leg. After 100 rates, the
first slowing, $\Lambda = 0 + \ell(38, 48) = -24.56$: ten fast rates sit in the main's. The split is
there. With a drogue's leg of 20 rates and 4 slow ones before a bounce of 6, the balance falls
the other way, and the split is after the bounce.

The rates aren't independent, since they are a running median of overlapping fits. So the
likelihood is the rule's reason and gives no confidence of its own. The opening's bound, under
*The opening's bound* below, is derived for a descent whose rates go from fast to slow once.
There the split is the walk's start. Where the rates change more often, the split can be earlier
than the walk's start, and the log alone can't say which is the opening:

- **A swing under the main** makes the walk's start late. The split is right
  ([#903](https://github.com/nrdptel/fusionspace-eridanus/issues/903)).
- **A drogue falling near the mark,** slow for a few seconds and then fast just before the main
  opens, makes the split early. If that is what happened, the walk is right
  ([issue #1593](https://github.com/nrdptel/fusionspace-eridanus/issues/1593)). Take 30 slow rates,
  200 fast, 100 slow, 25 fast and 1,000 slow, the main opening at the 355th. The split is at 230:
  125 rates early, 6.25 s at 20 rates a second.

So where the two differ, the opening's bound adds the time between them
([ADR-374][adr-374]). It holds an opening at the split or at the walk's start, each with the
margin it would have alone. The 90% interval runs from the lower end of the interval about the
split to the upper end of the interval about the walk's start, each with the bound about that one
place. On the swinging flight below it runs from 0.51 s before the reading of 90.00 s to 18.33 s
after it. A wide bound is a finding: the log can't place the opening, or where the two legs meet,
any closer. The reading, and the opening's height, are still
the split's.

The two legs meet at the split, so the stretch between the two belongs to the main's leg. Where
that stretch falls slower than the rest of the drogue's leg, as in issue #1593's shape, the
drogue's rate reads fast. Where it falls faster, it reads slow, the flattering side for a
descent-energy figure. The main's rate errs the other way round: fast where the stretch falls
faster than the main, slow where it falls slower. Neither rate's bound is widened for this.
After a [slow opening](#a-main-that-opens-slowly) the drogue's leg ends before the split. The time from there to the split belongs to neither leg.

A test invents issue #1593's shape: a drogue at 18 m/s (59 ft/s) slowed to 6 m/s (20 ft/s) for
8 s, then back to 18 m/s (59 ft/s) for 3 s before the main opens. The opening lies within its bound, and
the interval's upper end lies within 1 s of the opening. The drogue's rate reads more than 0.5 m/s (1.6 ft/s)
faster than the true rate over the leg from apogee to the opening. That lean is shown on this
one invented shape, not on a sweep of shapes.

Three tests hold the rule to the cases that showed the walk wrong
([#903](https://github.com/nrdptel/fusionspace-eridanus/issues/903)). Two invent a flight with
a drogue at 18 m/s (59 ft/s) and a main opened 750 m (2,461 ft) up.

- **A swing.** Under a main at 5 m/s (16 ft/s), 40 s after it opened, the rocket holds its height
  for two and a quarter seconds, then falls 4.5 m/s (14.8 ft/s) faster than the main's rate for two and a half. The walk
  stopped at the swing. The split reads the opening and each leg's rate within its bound, on a
  smooth log at 20 Hz, one in 0.3048 m (1 ft) steps, and one at 5 Hz.
- **A coarse log.** 732 logs at 5 Hz in 0.93 m (3.1 ft) steps, with noise within 1.7 m (5.6 ft)
  either way: the main at 4 to 7 m/s (13 to 23 ft/s) in steps of 0.05 m/s (0.16 ft/s), each under 12 draws of
  the noise, 61 rates by 12 draws. The split reads two canopies on all 732, the opening and each
  leg's rate within its bound.
- **The real flight that showed the fault**, a StratoLogger CF's log from a public forum thread
  (cited in the issue, not committed). Its rocket swings under the main. The issue measures the drogue's
  descent at about 17.3 m/s (56.8 ft/s) and puts the opening between 87 and 92 s, the log's
  header giving the main charge at 87.15 s. The walk read the opening at 108.45 s and the
  drogue's descent at 14.6 m/s (48 ft/s). The split reads 90.00 s and the drogue's descent
  17.3 m/s (57 ft/s), within 1.4 m/s (5 ft/s). The opening's bound is 19.41 s: 0.96 s around the
  split, and 18.45 s more to the walk's start at the swing. The log alone can't rule that out. The charge fired 2.85 s before the reading: the
  bound leaves out the time a canopy takes to come out and fill.

The third test reads its log only where it is cached, under the untracked `refs/` folder. Where
the file is absent, as it is in CI, the test stops early and passes without checking anything.
So CI runs the two invented cases and not the real flight's.

The real flight above is one with a logged charge time ([evidence row G10](../evidence.md#g10)).
A second, the public Genesis flight, has a simulation beside its log: the walk read the log as
one canopy, and the split puts the main's opening 806.2 m (2,645 ft) up, where the simulation
opens it at 797.30 m (2,616 ft). That main's rate is now withheld:
[its last seconds fell faster](#a-canopy-that-fails). The reason gives the height. No bound is stated for that height, and the simulation's
drogue rate is outside the log's interval, so this shows the two agree roughly, no more
([the residuals report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md)).
How the split's opening compares with a logged charge time on others hasn't been measured, and a canopy's filling time is still outside the bound
([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)). The survey's real logs
have no truth to hold a reading to. On them the rule reads a drogue's descent on more logs than
the walk did, and on fewer in no family of loggers; [ADR-366][adr-366] has the counts, and
[the survey's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/log-import.md#readings)
the readings as they stand.

The rates it splits are their running [median by time](#a-rate-counts-for-its-time) over 2 s, or twice the fit where that is longer. So a
spike of the fit's noise on a long leg is taken out, while a step, the opening, stays where
it is. The raw rate was tried when the rule was chosen. On 2 of the 64
tuning flights whose main's opening their own logs gave then, the walk missed the drogue. A noise spike on a 125 s main leg stopped it 125 s
after the opening.

<a id="a-rate-counts-for-its-time"></a>**A rate counts for the time it stands for.** Many altimeters log fast on the way up and slowly on the way down
([ADR-478][adr-478]). Counted by samples, the slow first second of a fall can then outweigh the drogue's whole leg. So in each
median here, and in the split, a rate counts for half the interval either side of it, in the log's usual intervals. A gap counts as one
interval, as nothing in it was seen. In a log at one rate every rate counts the same.

Take a logger that drops from 100 samples a second to 5, 1.1 s after the top. The drogue then holds for 14 s. That is 110 samples
of the slow start and 70 of the drogue's fall, but 1.1 s of one and 14 s of the other. Counted by samples the descent read as one canopy, with its
main falling at 14.0 m/s (46 ft/s) for a true 7.5 m/s (25 ft/s). Counted by time, such flights read as two.

A rate needs five samples in its fit. Where the usual 1 s holds fewer, the fit reaches the two samples either side, up to 10 s
in all. The opening's bound takes in half of that longer fit. The rate near the ground still needs the usual fit, so a log
that is slow all the way down has its canopies' rates withheld as `sampled_too_slowly`.

**At the ground's density.** A canopy falls at the speed where its drag balances the weight,
$v = \sqrt{2mg/(\rho C_D S)}$ (the [descent rate](../glossary.md#descent-rate)). So its rate goes as
$\rho^{-1/2}$. Up high, in thinner air, one canopy falls faster than it does near the ground. From
a high apogee its early descent would read as a drogue's. So HPR Sim scales each rate, read
at the height $h$ above the pad, to the ground's density:

$$
v_0 = v \exp(-h/2H)
$$

$H$ is the troposphere's least density scale height, 7,000 m (22,966 ft). In the 1976 standard
atmosphere, whose temperature falls by $L$, 6.5 K/km, the density falls as $\exp(-h/H)$ near any
height. Here $H = RT/(g - RL)$ for air's gas constant $R$ and the temperature $T$. At the coldest
the bounds allow, the tropopause's 216.65 K less 15 K, $H$ is 7,289 m (23,914 ft). It is taken down to
7,000 m (22,966 ft). Where the air cools with height, as through the standard troposphere, a
canopy's rate grows by no more than $\exp(h/2H)$ at the least $H$. So the scaling can
only slow a rate read high up, never quicken it, and one canopy doesn't read as two. A surface
inversion, air that warms with height, is the exception, as $L$ is negative there and $H$ shrinks.

**A worked example.** At 260 K, warming by 20 K/km, $H$ is about 4,800 m
(15,748 ft). Over an inversion 300 m (984 ft) deep, a canopy's rate then grows by 3.2% from the
ground to its top. The scaling, with $H$ at 7,000 m (22,966 ft), takes out 2.1%. So a rate read there is
about 1% quicker than near the ground, which is small beside the mark's 1.6.

The rule was chosen because comparing each rate at its own density named a main on a tuning flight that opened one canopy at
apogee.

**A drogue, or one canopy.** A drogue came before the main only where the descent shows its leg.
That needs two things. First, the 2 s just before the run, at the ground's density, fell faster
than the run's mark. This is HPR Sim's addition: a drogue whose rate crosses the mark leaves the
run's start inside the drogue's leg. Second, the descent from apogee to the opening fell faster
than 1.4 times the main's rate, by its median, as Debrief asks. Otherwise the descent shows one canopy (`one_canopy`): the
drogue's descent is withheld, and the main's runs from apogee to landing. So a drogue no faster
than the mark reads as one canopy, whatever its ratio to the main. The main's descent is then
the whole descent's. In the tests, a drogue at 15 m/s (49 ft/s) over a main at 10 m/s (33 ft/s)
reads as one canopy. The main's mark is 16 m/s (52 ft/s). Debrief's ratio of 1.4 alone would tell
them apart. A rocket that came down under none reads the same way.

<a id="a-main-that-opens-slowly"></a>**A main that opens slowly.** Its rate can hang near the mark, or swing about it, for some seconds before it settles. The
opening is then found after that, and the 2 s before it aren't fast. So if they aren't, HPR Sim looks further back for the last
place where the rate falls below the mark. The rate must have been above it for most of the 2 s before, or of the fit where that is longer. It must also have been above it for more of the time since the top than below it.
The fall up to there must also be more than 1.4 times as fast as the main's leg, both by their medians. Then HPR Sim takes the descent to have had a drogue.
One canopy can land slower than it fell, as in rising air. It passes this last test only if it fell that much faster.

Next, in any descent with a drogue, and no gap that may hide the main's opening, HPR Sim asks when the rate last stood nearer the drogue's than the mark. If that is longer before
the opening than a fit and a median can blur, the drogue's leg ends there. The main's leg still starts at the opening found. The opening's bound reaches back over the
time between, and its height is given as a floor. That place is itself read late, as an opening is. So the 90% interval starts sooner than it, by
[the same share of the bound](#the-90-intervals) an opening's does ([ADR-493][adr-493]).

The log can't tell this from a drogue that comes out late, after a faster fall. So the drogue's bound takes in the rate to the main's opening too.
Take an invented rocket that falls from 793 m (2,602 ft) at up to 40 m/s (131 ft/s). At 230 m (755 ft) its drogue comes out late, and at 105 m (344 ft) its main opens.
In between it falls at 14 m/s (46 ft/s) for 8 s. The log looks like a main opening slowly at 230 m (755 ft). HPR Sim ends the drogue's leg there, at about 33.3 m/s (109 ft/s).
The true rate to 105 m (344 ft) is 27.6 m/s (91 ft/s), and the drogue's bound reaches it.

**Each leg's rate** is the filtered height it loses over the time it takes. The drogue's leg runs
from apogee to the main's opening, and the main's from there to landing. After a slow opening the drogue's leg ends earlier, and the stretch between belongs to neither. A leg that loses no more than 3 m
(9.8 ft) or a tenth of its top's height, Debrief's least, is withheld (`short_leg`). Its bound is
the error two heights of the same track can hold between them, over the leg's time
([What each bound holds](#what-each-bound-holds)).

<a id="a-canopy-that-fails"></a>**A canopy that fails.** A leg's rate is a mean. Where a main tears or tangles near the ground, the
rocket lands far faster than that mean. So the leg that ends at landing is held to its last seconds
([ADR-476][adr-476]). HPR Sim takes every stretch of at least 2 s that ends at landing, or one sample before.
From the height the track loses in that stretch, it takes off what the heights could be wrong by. That is 6 m (20 ft) of noise, 3 m (9.8 ft) at either end, and a step at each.

If the rest still falls faster than the leg's rate and bound together, the main's descent is withheld as
`lands_faster`. The reason gives the height lost, the seconds it took and the rate that makes. It also gives the
leg's mean, and when and how high the main opened where that is read. The rocket may have landed faster still, as the stretch can
start before the canopy failed.

An invented main falls at 6 m/s (20 ft/s) and tears 40 m (131 ft) up, so the rocket lands at 12 m/s (39 ft/s).
Its leg's mean rate read a little over half of that, within a bound that didn't reach it, and nothing said more. It is now withheld.

The track can't tell a failed canopy from rising air. A light rocket that hangs in lift and then sinks also lands
faster than its mean, and its rate is withheld the same way. On the project's sample logs the rule withholds 25 of the
451 main rates read without it. No truth stands beside those logs, so how many were canopies that failed isn't known.

On ground below the pad the landing is read early, at the pad's level. So the last seconds run on while the
track falls by more than the noise, and the reason says so. A pressure port under water just after touchdown looks the same.

The stretch is 2 s or more, so a canopy that fails in the last 2 s or so before landing can still pass
([what it leaves out](#what-it-leaves-out)). A log written less often than every 2 s near the ground can miss an earlier one.
The test `a_canopy_that_fails_in_a_slow_log_gives_no_landing_speed` slows invented logs to one sample every 2.1 to 3 s.
No main in it that failed 3.5 s or more before landing gave a rate. Where the main's leg is read to end well above the
pad, its rate says nothing of the fall below that.

A gust down can cost a sound main its rate too. We tried air that lifts the rocket, then sinks it, on the logs of
some synthetic flights. At 2 m/s (6.6 ft/s) for the last 2 s it cost no main its rate. Nor did a swing of 2 m (6.6 ft) either way every 4 s. Air sinking 3 m/s (9.8 ft/s) for 3 s cost most of them theirs.
The test `a_gust_and_a_swing_keep_a_mains_rate` holds this.

A leg from apogee starts
at rest, so its mean is always below its end. Its last seconds are held to the steady speed a body from rest
reaches that loses the same height $h$ in the same time $t$. That speed $v$ solves $h = (v^2/g) \ln\cosh(g t/v)$, the fall
under quadratic drag (Taylor, *Classical Mechanics*, 2005, §2.4). The height put in is the track's plus all that the height lost could
be off by, as near free fall a little more height lost means a clearly faster landing. The speed is also capped at $g t$, raised by the
same share as the height. No fall from rest is faster after that long.

So a rocket that comes down under no canopy at all mostly [still reads as one canopy's](#what-it-leaves-out). One that falls slowly side-on,
then turns its nose down, can land faster than any fall of one drag. Its rate may then be withheld too.

**The opening's bound.** A fit centered half a window before the opening sees only the drogue's
descent, faster than the mark. So the run starts no sooner than half a window and a sample
before the opening. After the opening the main slows the fall as quadratic drag slows any
falling body (Taylor, *Classical Mechanics*, §2.4),

$$
\frac{\mathrm{d}v}{\mathrm{d}t} = -g\left(\frac{v^2}{v_m^2} - 1\right),
$$

and from any speed it reaches the mark $v_1$ within

$$
\tau = \frac{v_m}{2g} \ln\frac{v_1 + v_m}{v_1 - v_m},
$$

where $v_m$ is the main's rate at the opening's height, or, for [a main that opened slowly](#a-main-that-opens-slowly), at the
higher place where the descent let go of the drogue's rate. HPR Sim reads it two ways and takes the
faster ([ADR-493][adr-493], the opening's bound takes the faster of two rates). One is the rate near
the ground grown by $\exp(h/2H)$. It is read over the last 2 s before landing. On a coarse log, or
under a swinging rocket, those few samples can read it slow, by a fifth or more. The bound would
then allow too little time. The other comes from the main's whole leg, which averages the scatter
out. A leg that loses $h$ in $T$ falls at $v_m = (2H/T)\,(\exp(h/2H) - 1)$ at its top. The leg is
taken from the walk's start, since from an earlier split it could hold a fast stretch of the drogue.
So the run starts no later than $\tau$, half a window and a sample after the opening. The rates' own
scatter near the mark can still hold it back. The margin below holds one sample of that, and no more.

The bound is $\tau$, half the fit (1 s, or longer in a slow log) and two sample intervals. One interval is for the sample the run
starts on, and one more is HPR Sim's margin. A canopy's
[filling time](../glossary.md#inflation-and-filling-time) isn't in it: the synthetic flights open
each canopy at once ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779), the
opening's bound and a canopy's filling time). Where the split is earlier than the walk's start,
the bound adds the time between them ([ADR-374][adr-374]). Its two sample intervals are then
the coarser of the two places'.

High up, the main's rate can itself be past the mark, and then no slowing time is bounded. The bound
holds the whole time since apogee, and no 90% interval is given. Where the last 2 s read true, that
takes an opening 6.6 km (21,600 ft) up. Where they read a third slow, about 900 m (2,950 ft) is enough.

**A worked example.** On the invented PerfectFlite flight, the main's rate near the ground is 6.0 m/s (20 ft/s), so the
run's mark is 9.6 m/s (31.5 ft/s). That is 1.6 times the rate, more than 3 m/s (9.8 ft/s) above it. The
run back from landing starts at 21.40 s, 148.4 m (487 ft) up. There the main's rate is 6.06 m/s
(19.9 ft/s), the rate near the ground grown by $\exp(148.4/14{,}000)$. The whole leg gives a
little less, so the first is taken. From there the main slows
any fall to the mark within

$$
\tau = \frac{6.06}{19.6} \ln\frac{15.66}{3.54} = 0.46\,\mathrm{s},
$$

so the opening's bound is $0.46 + 0.50 + 0.10 = 1.06\,\mathrm{s}$, as `hpr analyze` prints it.
The main truly opened at 21.14 s, 150 m (492 ft) up. The reading is 0.26 s late, as the 1 s fit
still sees some of the drogue's faster fall just after the opening. The drogue's leg loses
241.7 m (793 ft) in 11.125 s, 21.7 m/s (71 ft/s). That is below the drogue's true 25 m/s
(82 ft/s), as the leg starts at apogee, where the rocket falls from rest. Over the same span the
true rate is 21.74 m/s (71.3 ft/s).

## Bounds and refusals

### What each bound holds

Each reading states the bound its error stays within. A bound is a sum of terms, each the size of
one error the synthetic flights draw, or measured on the log itself. Most of an apogee's bound
is the day's air.

- **Apogee height.** The day's air and the barometer's gain as shares of the height $h$, the
  gain's share growing with the height. The noise, the pad's error and the drift since the log
  began. Last, a step at the pad and one at the peak, and the median's peak bound:

  $$
  \begin{aligned}
  b_h &= \bigl(s_T + s_G(h)\bigr)\, h + n \\
  &\quad + e_{\mathrm{pad}} + d\, t_a \\
  &\quad + \Delta_0 + \Delta_a + b_{\mathrm{med}}
  \end{aligned}
  $$

  Beside [a gap in the heights](#a-gap-in-the-heights), add how much higher a coast through its ends
  could have been. A [sensor that stays at one height](#a-sensor-that-stays-at-one-height) adds the same.
- **Apogee time.** The time the top of a coast takes to fall by the noise and a step,
  $\sqrt{2 (n + \Delta_a)/g}$. Plus the longer interval either side of the peak's flat run, or the
  time to the far end of a gap beside it. In [a log that slows](#a-log-that-slows-before-its-top) it is no less than the
  reach of the samples about the top.
- **Liftoff.** The time a rocket at $A = 2g$ takes to climb out of the pad's reach, $\sqrt{2H/A}$, with
  $H = 2a + \max(2 e_{\mathrm{pad}}, \tfrac12 r)$. That is the allowance once above the pad and once below. It is also
  half the rise for the noise in the pad's own level, or twice the pad's error if that is more. Plus the longer interval
  either side of the sample, twice. A gap that opens just after the sample counts as the one after it.
  A [hole](#a-gap-in-the-heights) that starts within the bound also stretches it to the hole's end. Where the next sample
  stands high above the pad, the bound can reach back further, by the longest climb there
  ([a pad's height held](#a-sensor-that-stays-at-one-height)).
  A long pad can drift up out of the allowance while the rocket still sits on it, and liftoff then reads
  early. So the bound also reaches the last sample before apogee within the rise of the pad and the drift since
  the pad's first sample, at the drift rate $d$ below. Where liftoff reads elsewhere without the log's first three samples,
  the bound reaches that reading's own too.
- **Top speed.** The day's air and the gain as shares of the speed $v$. The gain's share is its
  slope, $G \exp(h/H_p)$, taken at the height $h$ of the top speed ($G$ and $H_p$ are in the table
  below). The port's error (the
  port is the hole that lets the outside air in to the barometer) while the rocket accelerates at
  $a_1$, $0.02\, v a_1/g$. The fit cutting the peak, $(a_1 + a_2)\, w/4$. Here $a_1$ and $a_2$ are
  the climb's change of speed before and after it, measured on the fits. Last, the noise in a speed.
- **Landing.** The time the descent takes to fall the allowance, the noise, the pad's error, the
  logger's height above the ground, a step and the drift. It takes the descent at its rate near the
  ground, taken slow by a step and twice the noise. Plus the longer interval either side of the
  sample, twice.
- **Flight time.** Liftoff's bound and landing's, added. Add any time across a gap that the
  speeds beside it don't bear out.
- **Mean descent rate.** The apogee's height bound and the height landing is read early by, then
  the rate times the apogee's and landing's time bounds. All of it is over the descent time.
- **Top acceleration.** The part's scale as a tenth of the reading, its bias and how far the pad
  strays. A tilted rail's share for a part that took gravity out. Last, five times the noise,
  a step and the jump to a neighboring sample ([The accelerometer](#the-accelerometer)). A clipped top's bound
  is one-sided: the truth is no lower than the reading less it.
- **Burnout.** From the accelerometer, the span of the averaged samples within $2N$ of the least.
  Add an interval and the averaging window, or two intervals if that is more. Where [the thrust may have ended](#the-accelerometer) sooner
  or later, the bound runs on to that time. From the top speed, a
  floor: $2 \times 5\,\mathrm{m/s}/g$, half the fit and an interval.
- **Each canopy's rate.** The day's air and the barometer's gain as shares of the height the leg
  loses. The gain's share is its slope $G \exp(h/H_p)$ at the leg's top. The noise at either end, the drift over the leg and a step at either end. For a leg from
  apogee, add the median's peak bound. All of it is over the leg's time. Then add what the leg's
  gaps move its rate by. The bound is on the leg's mean, so
  [a canopy that fails](#a-canopy-that-fails) near the ground is asked about apart.
- **The main's opening.** The time the main takes to slow the fall to the run's mark, half the
  fit (1 s, or longer where the log samples too slowly for that) and two intervals. Where the walk back from landing starts later than the split, add the
  time between them ([The canopies](#the-canopies)). Where gaps may have hidden it, the opening is read past them.
  The time added is then the larger of the time back to the split and the time on to the walk's start.
  The opening's height has no bound. Where a gap may have hidden the opening, or HPR Sim sees that the [main opened slowly](#a-main-that-opens-slowly), it may have opened any amount
  higher, and the reading says so. That height can itself read a few meters high, as a
  fit beside a gap leans on the samples after it. Under a drogue not much faster than the main, noise can pass for the
  main ([#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805)). The height can then read tens of meters high.

<a id="the-gain-higher-up"></a>**The gain higher up.** A barometer's gain error is a share of the
pressure that has fallen since the pad. Higher up, air is thinner, so the same pressure spans more
height, and the gain moves a larger share of it. By the
[hypsometric equation](../glossary.md#hypsometric-equation) it moves a height $h$ by at most
$G H_p (\exp(h/H_p) - 1)$. Its share of the height is $s_G(h)$ below. The speed and the canopies'
rates take its slope, $G \exp(h/H_p)$. $H_p$ is the pressure's scale height, not the density's $H$
below, and the bound holds to a top 20 km (12 mi) above sea level. With the pad at sea level on a
standard day, the synthetic flights' MS5607 barometer chip reads 0.26%, 0.29% and 0.43% off at 1 km (0.62 mi), 3 km (1.9 mi) and 9 km (5.6 mi), inside the bound's 0.27%, 0.32% and 0.55% in the table below, as the test
`the_ms5607_gain_stays_within_the_readings_growing_share_of_the_height` prints
([#1741](https://github.com/nrdptel/fusionspace-eridanus/issues/1741)).

| term | size | source |
|---|---|---|
| $s_T$, the day's air | 6.92% | a height read by the standard atmosphere is off by $\Delta T/T$ of itself over the layer it spans (the hypsometric equation); $\Delta T$ is the synthetic flights' 15 K range of air ([ADR-280][adr-280] §2), and $T$ no colder than the standard atmosphere's 216.65 K below 20 km (12 mi). Near the ground it is about 0.35% a kelvin |
| $s_G(h)$, the barometer's gain | $G (e^x - 1)/x$, $x = h/H_p$: 0.27% at 1 km (0.62 mi), 0.32% at 3 km (1.9 mi), 0.55% at 9 km (5.6 mi) | $G$ = 0.25%, the widest of the synthetic flights' parts, an MS5607 barometer chip. It is a margin between the ±0.125% and ±0.31% that the two rows of its datasheet make, and reading its error as a gain is an inference. The sheet allows the whole ±1.0 mbar at any height, and under about 4 km (2.5 mi) of climb that is more than this gain ([the pressure's terms](synthetic-flights.md#the-pressure)). $H_p$ = 6,342 m (20,806 ft), the pressure's scale height at the standard atmosphere's coldest, 216.65 K. Why it grows: [the gain higher up](#the-gain-higher-up) |
| $n$, the noise | 3 m (9.8 ft) | the fast and slow correlated noise, the part's white noise, the pad's median and the port's error at apogee's sideways speed, added and tuned on the tuning set |
| $d$, the drift | 0.015 m/s (0.049 ft/s) | the synthetic flights' fastest drift, 3 Pa in 30 s ([ADR-280][adr-280] §3), at the density of air 5 km (3.1 mi) up, 0.74 kg/m³ |
| $\Delta$, a step | the track's step | the rounding of the logger's numbers; a pressure's step at the height it is read at |
| $b_{\mathrm{med}}$, the median's peak bound | 0.077 m (0.25 ft) at 20 samples a second; more where the log slows down by its top | gravity's bend over the median's reach ([The running median](#the-running-median)) |
| $e_{\mathrm{pad}}$, the pad's error | 0 on a long pad; up to 19.9 m (65 ft) on a zero, twice that where a word's zero and the first samples may both be off; with none, up to the rest of the apogee's bound; and any gap between two levels | how far the pad may stand from where it is read ([The pad and the climb](#the-pad-and-the-climb)) |
| $a$, the allowance | at least 2 m (6.6 ft), and a step | four times the fast correlated noise, HPR Sim's choice |
| the logger above the ground | 3 m (9.8 ft) | a tall rocket's electronics bay on a rail, HPR Sim's choice: it lands lower than it started by as much |
| the port, while accelerating | a pressure coefficient of 0.02 | the ogive-cylinder's measured −0.02 one caliber behind its shoulder below Mach 0.9 ([the Mach error note][mach] §1–2), the largest the synthetic flights draw |
| $w$, the fit's width | 0.5 s | HPR Sim's choice; a fit cuts a peak by about $(a_1 + a_2)\, w/8$, and twice that is allowed |
| the noise in a speed | 5 m/s (16 ft/s) | tuned on the tuning set |
| $s_A$, the accelerometer's scale | 10% | the ADXL375 accelerometer chip's ±10% sensitivity (Analog Devices' ADXL375 data sheet, Rev. B, Table 1, p. 3; the [sensor noise note][noise], §4), the widest of the synthetic flights' parts ([the acceleration](synthetic-flights.md#the-acceleration)) |
| $\beta$, the accelerometer's bias | 0.05 g, chosen | the bias the synthetic flights leave after the pad's zero, the top of the range, 0.01 to 0.05 g, the [sensor noise note][noise] calls a guess, as no source states one |
| a tilted rail | 0.06 g, $g(1 - \cos 20^\circ)$ | the 20° from vertical the NAR's and Tripoli's high-power safety codes allow a rail (the NAR's model rocket code allows 30°, 0.13 g): a part that zeroes on the pad takes out $g \cos\theta$ |
| the accelerometer's noise | 5σ | measured on the log, within 0.5 s of the top, or from the top to a second past the fall through zero for burnout; a normal noise passes it, either way, about once in 1.7 million samples |
| gravity's witnesses | 0.25 g | a 20° rail's 0.06 g, a part's zero offset and the small drag near apogee, HPR Sim's choice |
| the descent's fit | 1 s, widened to hold four steps, at most 10 s | a canopy's rate changes slowly, so a fit twice the climb's averages the noise down; four steps keep a step from reading as a spike, HPR Sim's choice |
| $H$, the density scale height | 7,000 m (22,966 ft) | the 1976 standard atmosphere's 7,289 m (23,914 ft) at its coldest less 15 K, taken down ([The canopies](#the-canopies)) |

The two tuned terms are the noise's setting, 3 m (9.8 ft), and the speed noise's setting, 5 m/s (16 ft/s). They were set on the same flights the bounds are held on
([Checked against](#checked-against)).

### A worked example

The invented PerfectFlite log is the one the command line's own example reads
([`hpr analyze`](../cli.md#hpr-analyze) prints it). HPR Sim reads the log's apogee as 390.1 m (1,280 ft), 10.275 s into the
log, on a track in one-foot steps sampled 20 times a second. The log's filtered track stays within
2.30 m (7.6 ft) of its start for 0.80 s. That is shorter than the 1.68 s that would settle the pad by its
samples alone. But the samples' median stands on the logger's own zero, so the pad's error is zero. The bound adds up so:

| term | worked out, in m, m/s or s | bound term, m |
|---|---:|---:|
| the day's air | 0.06924 × 390.144 m | 27.01 |
| the barometer's gain | 0.002578 × 390.144 m, its share at that height | 1.01 |
| the noise | | 3.00 |
| the pad's error | | 0.00 |
| the drift | 0.015 m/s × 10.275 s | 0.15 |
| a step at the pad, and one at the peak | 2 × 0.3048 m | 0.61 |
| the median's peak bound | | 0.08 |
| the bound | | 31.86 |

`hpr analyze` prints it rounded up, as it prints every bound: "within 31.9 m (105 ft)". The flight's true apogee is 390.31 m
(1,280.5 ft), so the reading, before it is rounded, is 0.165 m (0.54 ft) low. That is about a two-hundredth of its bound, as it
should be on a log written from the true heights with no noise. About 85% of the bound is the day's
air, which a real log can't rule out.

### The 90% intervals

A bound is the size every error stayed within on the tuning set. A 90% interval is narrower: it
says where the truth usually lies, over the days and loggers the synthetic flights draw. Twelve
readings state one. `hpr analyze` prints each after its bound, rounded outward, such as a 90% interval of 370.4 to 410.1 m
(1,215 to 1,346 ft). A floor's lower end prints as "95% lower end". `hpr analyze --json` and Python's
`readings()` carry each as `low` and `high`, under its reading's key: `liftoff.interval_s`, `apogee.height_interval_m`,
`apogee.time_interval_s`, `max_speed.interval_m_s`, `landing.interval_s`,
`flight_time.interval_s`, `landing.mean_descent_rate_interval_m_s`,
`max_acceleration.interval_m_s2`, `burnout.interval_s`, `drogue_descent.interval_m_s`,
`main_descent.interval_m_s` and `main_descent.opening.interval_s`. A floor has no interval: a
clipped top acceleration states `lower_end_m_s2` and a burnout floor `lower_end_s`, as
[A floor's lower end](#a-floors-lower-end) sets out; an apogee or top speed floor states neither.

An interval need not hold its reading. Liftoff is read late, so its interval lies before the reading. The worked example's liftoff reads 0.80 s, with an interval of 0.41 to 0.64 s.

Each interval comes from the reading's own bound. The synthetic flights' calibration set is 2,000
flights on a seed no other set shares ([the sets](synthetic-flights.md#the-sets)). Each of its flights' own logs was read. 362 of them are the GNSS-only tracker's, which give none of these
readings, so 964 are left for the height track's. The top speed is also withheld at or above 227.7 m/s
(747 ft/s), where the barometer's port may read the transonic flow over the nose
([Each reading](#each-reading)), which leaves 594 top speeds. The rest have fewer for reasons of
their own. 964 files start early enough to give a liftoff and so a flight time. 640 logs hold an accelerometer. 148 of the AltOS-like ones state a top
acceleration that isn't a floor. Of the 641, 565 state a burnout that isn't a floor. 636
logs show a drogue, so 636 give its rate and the main's opening, and 1,318 the main's rate. An Eggtimer's never do: its 2 samples a second after apogee are too few. Each reading's error was then taken
as a share of its bound: the reading $r$ less the truth, over the bound $b$. The interval runs
from the reading less the 95% point of those shares times the bound, to the reading less the 5%
point times the bound:

$$
\left[\, r - q_{95}\, b,\; r - q_{05}\, b \,\right]
$$

Each point is the $\lfloor 0.05 (n + 1) \rfloor$-th from its end of the $n$ sorted shares, the
split-conformal rank (Lei and colleagues, 2018): the 81st of 1,638, the 48th of 964 and the 28th of the 578 top
speeds. Each tail then misses about 5% on average over flights drawn as those are. The main's
opening, where the split and the walk differ, takes the interval about each of the two places
([The canopies](#the-canopies)). Burnout, where its bound runs on to where [the thrust may have ended](#the-accelerometer), has
its interval by the least alone, run on to the same end. Its two shares are fitted on the bound as given.
The wider bounds in that fit make them smaller, so the interval is a little short on a log whose bound didn't grow. Both test sets below still hold it.

Most of those flights' logs start within half a second of liftoff, as real ones do. They stand on a zero the
logger took on the pad, so they carry no pad error. An RRC3's does ([a short pad](#before-the-first-sample)): its
error is taken as a share of the whole bound, the pad's part in it. The interval takes its shares of the rest of the bound, and
then widens by the pad's part each way. So an RRC3's is wider than 90 in 100 needs.

Those pads don't swing by the whole allowance as the rocket leaves, either. Liftoff's bound allows for that,
with 0.14 s at the least rise and 0.15 s in steps of a foot. The shares of liftoff, the flight time and the offset between two logs leave
it out. The readings corrected for the day's air and the offset between two logs do the same.
Where liftoff's bound reaches a later sample because the pad drifted, its interval reaches it too.

| reading | 5% point $q_{05}$ (share of the bound) | 95% point $q_{95}$ (share of the bound) |
|---|---:|---:|
| liftoff | 0.203 | 0.481 |
| apogee height | −0.626 | 0.618 |
| apogee time | −0.39 | 0.218 |
| top speed | −0.218 | 0.271 |
| landing | −0.302 | 0.178 |
| flight time | −0.366 | −0.0614 |
| descent rate | −0.468 | 0.474 |
| top acceleration | −0.523 | 0.555 |
| burnout | −0.292 | −0.0226 |
| drogue rate | −0.615 | 0.592 |
| main opening | 0.126 | 0.529 |
| main rate | −0.582 | 0.575 |

Some points lean. Liftoff is the last sample within the pad's allowance, which the rocket leaves
only after climbing it, so it is read late, and both its points are above zero: its interval lies
wholly before the reading. The flight time runs from that late liftoff to a landing read early, so
it reads short, and its interval lies wholly after the reading. Burnout is read early, as a thrust that dies away
smoothly comes within the noise of its end before it gets there, so its interval lies just after the reading. That rests
on the base keeping its drag while the motor burns, which no hobby rocket's base has been measured for
([#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667)). The apogee time's errors reach
further early than late, so its interval reaches further after the reading than before it. The
main's opening is read after the canopy has slowed the descent, so it is read late, and its interval
lies wholly before the reading. Where the walk back from landing starts later than the split, the
interval still starts before the reading but runs on to just before the walk's start
([The canopies](#the-canopies)). `cargo
xtask synthetic` fits the points again and fails unless they equal the library's.

**A worked example.** The invented PerfectFlite log's apogee of 390.1 m (1,280 ft) has a bound
of 31.86 m (104.5 ft) ([above](#a-worked-example)). Its interval is worked from the reading and the bound before they are rounded. The interval runs from 390.144 − 0.618 × 31.858 =
370.46 m to 390.144 + 0.626 × 31.858 = 410.09 m (1,215 to 1,345 ft). The true apogee, 390.31 m
(1,280.5 ft), lies inside. Most of the width is the day's air, as most of the bound is. The same
log's flight time reads 45.00 s with a bound of 3.06 s. The interval leaves out the 0.15 s of it that is
the swing of the pad's noise, and takes shares of the other 2.91 s. So it runs from
45.00 + 0.0614 × 2.91 = 45.17 s to 45.00 + 0.366 × 2.91 = 46.07 s, each rounded outward. It doesn't hold the reading:
the flight time reads short, so the interval says the flight most likely lasted a little longer.

**Checked against sets A and B.** The points never saw the two test sets. But three of the
rules here were chosen after counts on those sets were read: which logs' top accelerations are fitted, which readings' narrowed intervals are judged on both sets together, and which offsets
between two logs are counted ([ADR-483](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0483-synthetic-loggers-written-like-their-families-files.md), the record of making the synthetic logs like real loggers' files). A fourth came the same way: how long [a stop that ends on the ground](#a-sensor-that-stops-on-the-way-down) must last. The two sets each pass the
test of [ADR-257, calibrated intervals][adr-257]
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#the-readings-90-intervals)).
The truths below an interval and those above it are each counted, so an interval that misses on
one side only fails. Each count gets its 99.9% Clopper-Pearson band, the range of shares that
count rules in. The test fails unless both sides' bands hold 5% and the inside count's holds 90%:

| set | reading | readings compared | truths below | truths inside | truths above |
|---|---|---:|---:|---:|---:|
| A | liftoff | 492 | 17 | 447 | 28 |
| A | apogee height | 820 | 53 | 724 | 43 |
| A | apogee time | 820 | 35 | 745 | 40 |
| A | top speed | 293 | 11 | 263 | 19 |
| A | landing | 820 | 39 | 745 | 36 |
| A | flight time | 492 | 21 | 451 | 20 |
| A | descent rate | 820 | 45 | 735 | 40 |
| B | liftoff | 520 | 27 | 467 | 26 |
| B | apogee height | 845 | 42 | 761 | 42 |
| B | apogee time | 845 | 45 | 763 | 37 |
| B | top speed | 291 | 10 | 269 | 12 |
| B | landing | 845 | 38 | 766 | 41 |
| B | flight time | 520 | 23 | 469 | 28 |
| B | descent rate | 845 | 39 | 762 | 44 |
| A | top acceleration | 88 | 5 | 81 | 2 |
| A | burnout | 308 | 11 | 288 | 9 |
| A | drogue rate | 334 | 28 | 295 | 11 |
| A | main opening | 334 | 24 | 292 | 18 |
| A | main rate | 639 | 38 | 574 | 27 |
| B | top acceleration | 90 | 7 | 77 | 6 |
| B | burnout | 323 | 22 | 284 | 17 |
| B | drogue rate | 352 | 18 | 321 | 13 |
| B | main opening | 352 | 12 | 320 | 20 |
| B | main rate | 676 | 28 | 621 | 27 |

The GNSS-only logs, 180 of A's and 155 of B's, give none of these readings. The transonic
mark withholds 527 more top speeds on A and 553 on B. An RRC3's file that starts past the fastest of the climb withholds one on B. So the top speed is tested on fewer than 300 readings a set. There a tail passes with a
wider share of misses either way: 4 to 28 of 291 (1.4% to 9.6%), against 22 to 63 of 820. Every interval
narrowed to 0.8 of its width fails the test. So does every one widened to 1.25 or shifted
down one standard error, the top speed's included. That is on each set where it compares 400 of a reading or more. Fewer can't fail
the narrowed one 96 times in 100, so there the narrowed, widened and shifted ones are judged on the two sets together. On set A alone the top acceleration's narrowed interval passes. Those readings are the top speed, the top acceleration, burnout, the drogue's rate and the main's opening. Past the mark, though, the rule lets through only
the top speeds that came out low. The two Calisto designs mostly fly past it, and of the 18 top
speeds they gave on A and B, 8 left the truth above the interval (the report's *By design*).

Six of the readings have a flattering side: a reading too low makes the flight look safer than
it was. A low apogee height flatters a waiver, and a low top speed a fin's margin. The top speed
is vertical; a fin's airspeed is higher on an angled climb, by 6% on a 20° one. A low top
acceleration flatters the load the airframe took. A low mean descent rate, or a low rate under
either canopy, says the descent was gentler than it was. The mean rate runs from apogee to landing,
drogue and main together, so it is no landing speed: that is the main's rate. Where
[the last seconds fell faster](#a-canopy-that-fails), the main's rate is withheld. The
report gives each one's mean error, the reading less the truth, with its sign and at the figures
of its largest error, as its later digits differ from one computer to another. The apogee height's
is +1 m (3 ft) on A and, on B, 0 m (0 ft). Its errors run up to 229 m (751 ft). The top speed's is +1.2 m/s (3.9 ft/s) on A and +1.4 m/s (4.6 ft/s) on B, against errors up
to 22.6 m/s (74.1 ft/s). The top speed's misses lean the other way all the same: 19 truths above to 11 below on A, 12 to 10 on B. The descent rate's is low, the flattering side. It is −0.07 m/s (−0.23 ft/s) on A and −0.05 m/s (−0.16 ft/s) on B.
Its errors run up to 6.34 m/s (20.8 ft/s). The other three
are none of them low on average: +0.5 m/s² (1.6 ft/s²) or less on the top acceleration, against errors up to 14.6 m/s²
(47.9 ft/s²). It is 0.03 m/s (0.098 ft/s) or less on each canopy's rate, against errors up to
1.5 m/s (4.92 ft/s) on the drogue's and 5.78 m/s (19.0 ft/s) on the main's.

The test pools the five loggers that give these readings and the ten designs. The 90% is over the
days the flights draw, spread evenly within 15 K of the standard atmosphere, and the misses aren't
spread over those days. A barometric height is off by about the day's offset from standard over its
temperature, and so are the speed and the rates taken from it. On days within 10 K of standard, no
height and no rate of descent missed, and 5 of 370 top speeds did. On days warmer than that, above
about 25 °C (77 °F) at a sea-level field, a warm day reads low, so the truth lay above the interval:
for the height, 43 of 137 on A and 42 of 156 on B
([#1055](https://github.com/nrdptel/fusionspace-eridanus/issues/1055)); for the descent rate, 40 of
137 and 44 of 156; for the main's rate, 27 of 109 and 27 of 123; for the drogue's, 11 of 54 and 13
of 67; for the top speed, 18 of 58 and 12 of 69
([#1061](https://github.com/nrdptel/fusionspace-eridanus/issues/1061)). On a hot day, then, expect
each of them above its interval's top far more often than 1 time in 20. So for a waiver, take
the apogee plus its bound; for a fin's margin, the top speed plus its bound; for a landing, the
main's rate plus its bound; for a load, the top acceleration plus its bound. None of these holds
if the reading is a floor, which has no upper figure. Each bound holds the day's air to 15 K. The bounds, too, were measured
only on synthetic flights. Given the pad's temperature, `hpr analyze` also corrects the height, the
top speed and the mean descent rate for the day's air, with intervals of their own that pass the
test in each band of it ([below](#with-the-days-air-given)). A band holds 34 to 554 flights, too few
to show a small lean. A true miss of 8% to 22% on one side, not 5%, would pass half the time.

The times lean by logger. An Eggtimer log's rate drops from 20 to 2 samples a second at
apogee. There 22 of 185 apogee times on A and 14 of 186 on B lie later than the interval. On the AltOS logs, which drop from 100 to 10, 19 of 185 and 15 of 186 do. On the 500 Hz IMU logs more lie earlier, 16 of 171 and 26 of 182 ([#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056)).
Liftoff on the PerfectFlite and Eggtimer logs leaves its truth above the interval more often than below (14 to 0 of 125 and
8 to 1 of 63 on A). On the AltOS and 500 Hz IMU logs it lies below more often. On the 500 Hz IMU logs, landing and the
flight time leave theirs above it, 21 of 171 and 15 of 171 on A. On the Eggtimer logs both leave theirs below it. For landing that is 12 of 181 on A and 17 of 169 on B, and for the flight
time 22 of 63 and 37 of 83. This lean by logger is an open issue ([#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062)).
Burnout's interval leans too. On the 500 Hz IMU logs 8 of 171 truths on A and 12 of 182 on B lie after it and none before.
On the AltOS logs 11 of 137 and 22 of 141 lie before it, and 1 and 5 after.
The top acceleration's one pair of points serves two accelerometers. The AltOS-like part's scale is off by up to 10%,
the 500 Hz IMU's by up to 3%, and one bound covers both. So the pair is fitted and tested on the AltOS logs alone. There 7 of 88 truths on A and 13 of 90 on B lie outside the interval, 2 and 6 of them above it. On the IMU's the interval is wider than it needs to be. On a part whose scale is off by more than 10% it would be too narrow
([#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070)). The report's bold rows
mark each group whose counts alone fail. The report also counts each reading on each design of each
set, and 28 of those 212 counts fail. So a reading can hold on the set and miss on a design. The Cavour's
landing time lies inside its interval in 86 of 163 flights. The report gives each design's, each
logger's and each band's counts. A day more than 15 K from standard, or a logger noisier than these,
can see more misses still. No real flight has checked an interval ([evidence row
G34](../evidence.md#g34)).

#### A floor's lower end

A [floor](../glossary.md#floor)'s truth may lie any amount above it, so it can't state an interval.
It states a lower end instead, the figure the truth stayed above in about 19 of 20 synthetic flights:
the reading less its own 95% point times its bound, $r - q_{95}\, b$. That end is tested alone. The
band on the share of truths below it must hold 5%, the lower tail of the same test. As that test is
two-sided, too few truths below fail it as too many do. The probes are deliberately wrong lower ends:
raised by one standard error, or lowered by two, each must fail. The standard error here sizes those
probes. It is the 95% point less the median, times the bound, over 1.645, as an interval's is its width
over twice 1.645. Lowering by one isn't enough to fail on a few hundred floors: of 217, a band still
holds 5% with 2 truths below.

| floor | floors fitted | 95% point $q_{95}$ (share of the bound) | median (share of the bound) | where the lower end falls |
|---|---:|---:|---:|---|
| burnout, from the top speed's peak | 447 | −0.0411 | −0.196 | just after the reading |
| top acceleration, clipped | 350 | 0.25 | −0.129 | just below the reading |

| set | floor | floors compared | truths below | truths below, raised one standard error | truths below, lowered two |
|---|---|---:|---:|---:|---:|
| A | top acceleration | 181 | 2 | 49 | 0 |
| A | burnout | 217 | 12 | 62 | 0 |
| B | top acceleration | 187 | 3 | 43 | 0 |
| B | burnout | 217 | 6 | 52 | 0 |

Every floor as stated passes, and every raised or lowered one fails.

**Why a clipped top is fitted near the clip.** No synthetic flight's accelerometer reaches its own
range, so the top acceleration's floors come from each flight's log written again with the
accelerometer clipping at 8 g. The AltOS part has no such setting; its log clips there too, to reach
a count the test can fail on, and its reader tells the clip by its flat top.

How far past a clip a top goes depends on the design, and no log says. A first fit, on tops as
flown, found most of them far past it, so its 95% point came out negative and put the lower end
above the reading. It held on A (8 of 252 below) and failed on B (31 of 285): one of the ten
synthetic designs, the Bella Lui, whose tops only just pass 8 g under B's model, left 21 of 22 truths below it.

So the fit takes the one place where the log's own error can put a truth below a clipped reading: a
top under the clip that reads as clipped. A part's scale error, its gain, can be off by up to $s$,
±3% on the 500 Hz IMU and ±10% on the AltOS part. The reader calls a top clipped from 0.25 g under the
range, and the part's bias of up to 0.05 g helps it there, so a truth from
$(1 - 0.3/8)/(1 + s)$ of the clip can be read as clipped: 0.934 of it on the IMU and 0.875 on the AltOS
part. Past $1/(1 - s)$ of the clip, 1.03 and 1.11, every such part clips.

Each flight's true top is moved to a point of its own in that window, a different point on the
calibration set and on each of A and B. A top that then reads whole isn't a floor and isn't counted;
the report gives how many. Of the rest, only a top under the clip that the gain carried up to it can
miss. A top truly past the clip lies above the reading. On the tops as flown, none of A's 252 and none
of B's 281 lie below the lower end. That check is close to certain by construction, so the test on the
moved tops is what the result rests on.

So read the lower end as how far the part's own gain can carry a reading above the truth, not as how
far past the clip the top went. The result rests on the window as well as on the flights. The window's
edges come from the parts' stated scale errors and the reader's own threshold, but they were set after
A and B had been read, so these two sets don't hold it apart as they do the other points
([ADR-308][adr-308]). Probes not in the report show how far it moves. They were made on earlier logs, of flights from before the
flat base's drag was measured, where this window gave 0.259. With both parts' window set
to the range 1.00 to 1.10 of the clip, no top lies under it, and the 95% point goes to −0.0496 (a share
of the bound): a lower end above the reading that the test no longer supports. With the range 0.90
to 1.10, that share is 0.236.
On A and B the lower end misses less than its 5%, 2 of 181 and 3 of 187, all on the AltOS logs. That is an
error to the safe side, and the test's band still holds 5%. It is stated only on a clipped top: a
floor whose burn the log ends in has none, as an apogee floor has none, since no set reads one to test
([#1071](https://github.com/nrdptel/fusionspace-eridanus/issues/1071)).

A burnout floor's lower end lies a little after the reading, by 0.0411 of the bound, as burnout
usually comes after the top speed. How far after depends on the motor's tail-off, so it can lean by
design: on the Bella Lui, 9 of 61 truths lie below it on A
([#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070)).

**A worked example.** With an invented clipped top reading 78.5 m/s² (8.00 g) and a bound of
9.00 m/s², the lower end is 78.5 − 0.25 × 9.00 = 76.3 m/s² (7.78 g). The floor, the reading less the
whole bound, is 69.5 m/s² (7.09 g). The true top is most likely above the first and, on what the
tuning set held, no lower than the second. Both are lower limits: neither sizes a load, as the true
top may be much higher than either. Use the reading plus its bound only for a top that isn't a floor
(`is_floor` false).

- J. Lei, M. G'Sell, A. Rinaldo, R. J. Tibshirani and L. Wasserman, "Distribution-free predictive
  inference for regression", *Journal of the American Statistical Association* 113(523),
  2018, §2.2, for the split-conformal rank that sets each interval's points. V. Vovk,
  A. Gammerman and G. Shafer, *Algorithmic Learning in a Random World*, Springer, 2005, ch. 2,
  for its origin.

### With the day's air given

This section covers the apogee height, the top speed and the mean descent rate corrected for the
day's air. `hpr analyze` prints them when you give the pad's temperature
([`--temperature`](../cli.md#the-days-air)). They are for a reading taken on a day far from
standard, where the readings' own intervals miss on one side. Their intervals are checked only on
synthetic flights, with the real air's error drawn from weather balloons' soundings
([ADR-409](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md), the decision that made them).
No real flight has checked one yet ([evidence row G42](../evidence.md#g42), what would check them).
`hpr analyze` says so after the corrected readings, as a warning naming
[#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782).

Three words here have a meaning of their own:

- A *band* is one of three ranges of the day's offset from standard. The bands meet at 10 K
  (18 °F) colder than standard and 10 K warmer. The offset is the pad's temperature less the
  standard atmosphere's at the pad's pressure altitude. Each band has intervals of its own.
- A *draw* is the real air's error that a synthetic flight takes at random from its band's
  soundings, to move its corrected readings.
- A *share* is a reading's error, the reading less the truth, over its bound. An interval's ends
  are set by the 5% and 95% points of the shares ([The 90% intervals](#the-90-intervals)). The
  *moisture's share* is something else: the part of a speed's error that the air's water makes.

**Its warnings.** Five known issues bear on the corrected readings. `hpr analyze` prints a warning
naming each where it applies, and its JSON holds them in `known_air.issues`
(`KnownAir::issues` in the library):

| Issue | What it says | When it warns |
|---|---|---|
| [#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782) | No real flight has checked the intervals | Any reading corrected |
| [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788) | The intervals allow a difference of up to 2 K between the temperature given and the pad's air, which may be too narrow for a weather station's temperature. A logger that takes its pad as sea level makes the corrected heights read high where the pad's pressure is below 1,013.25 hPa, the standard's at sea level, and low where it is above. The warning also names [#1942](https://github.com/nrdptel/fusionspace-eridanus/issues/1942), the latitude's part of the turn to geometric height (above): the corrected readings read low below about 45.5° latitude and high above | Any reading corrected |
| [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790) | The moisture's share comes from nine dry stations. On 12 humid and coastal stations' midday soundings, on days more than 10 K warmer than standard, a corrected speed 100 to 500 m (328 to 1,640 ft) above the pad reads 0.4 to 0.5% of the speed lower against the truth than on the dry stations', in the mean and at the 5th percentile. On a humid field the true top speed may lie above its interval more often than the interval allows. The warning also names [#1977](https://github.com/nrdptel/fusionspace-eridanus/issues/1977): with humid midday soundings drawn on the synthetic flights, the truth lay above the interval more often than 1 time in 20 on days within 10 K (18 °F) of standard | A corrected top speed |
| [#1805](https://github.com/nrdptel/fusionspace-eridanus/issues/1805) | The corrected heights take the air's moisture from the same nine dry stations, and how far a humid field pulls a corrected height low isn't sized, so the apogee and the descent rate may read low past their intervals. A temperature given more than 2 K off the pad's air can put a day colder than the intervals' coldest on the warm side of the #1888 line, with no cold-day warning | A corrected apogee or descent rate |
| [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888) | On days more than 15 K colder than standard, colder than any the intervals are fitted on, the soundings put a corrected height lower still: the truth may lie above the apogee's and the descent rate's intervals more often than 1 time in 20, so both may read low | A corrected apogee or descent rate, on a day more than 12.9 K under standard |

The cold day's line is 12.9 K under standard, where the coldest day the intervals are fitted on
is 15 K under it. A day given as up to 2.1 K warmer than that coldest day may truly lie past it.
That reach is the thermometer's 2 K difference and 0.1 K more for the pad's pressure altitude.
The intervals near a band's edge take the same 2.1 K reach (*Near a band's edge*, below). From
10 K to 12.9 K under standard a day doesn't get the #1888 warning. The cold band's upper
limit is set farther out (*Four upper limits set farther out*, below).

**The correction.** A logger turns pressure into height by the standard atmosphere. By the
hypsometric equation, the height between two pressures goes as the air's temperature between them
(U.S. Standard Atmosphere, 1976, eq. 33a). Take the day's air to cool 6.5 K a kilometer, as the
standard does, from the pad's temperature $T_\text{pad}$. Then a height $h$ the logger reads above
the pad is, exactly, below the tropopause,

$$z = k\,h, \qquad k = \frac{T_\text{pad}}{T_\text{std}(H_\text{pad})},$$

where $H_\text{pad}$ is the pad's pressure altitude and

$$
\begin{aligned}
T_\text{std}(H) &= 288.15\ \text{K} \\
&\quad - 6.5\ \text{K/km} \cdot H.
\end{aligned}
$$

The height is then turned from geopotential to geometric, which adds
about 0.1% at 3 km (1.9 mi) above a 1,500 m (4,921 ft) pad. The top speed and the mean descent rate
are corrected by the same factor, taken at their own heights. For the top speed, that height is the
one the log gives it at.

That turn to geometric height takes the standard's sea-level gravity, 9.80665 m/s², at every
latitude ([#1942](https://github.com/nrdptel/fusionspace-eridanus/issues/1942), the latitude's
part). Real gravity at the ground is lower than that below about 45.5° latitude, and there a
pressure step spans more height than the standard says. So the corrected heights and speeds read
low against their true height by $1 - \gamma(\varphi)/g_0$, where $\gamma(\varphi)$ is the WGS 84
normal gravity at the pad's latitude $\varphi$: 0.04% at 40.8° N, 0.12% at 31.9° N and 0.17% at
25° N, the flattering side for a waiver and a fin's margin. Above 45.5° they read high, about
0.03% at 49° N. The correction doesn't take the pad's latitude and the intervals don't draw this
part, so it has the same sign on every flight at one latitude. It is small beside the air's own
error, and the
[#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788) warning, on the thermometer
and the pad, names it.

**A worked example.** The synthetic Pnut log in the [guide](../cli.md#the-days-air) reads an apogee
of 390.1 m (1,280 ft). Given 27 °C (80.6 °F) at the pad and a pressure of 980 hPa, its pressure
altitude is 280.5 m (920 ft). The standard's temperature there is 286.3 kelvin. So
$k = 300.15 / 286.33 = 1.0483$, and the apogee is 409.0 m (1,342 ft). Its 90% interval runs from
398.0 to 412.3 m (1,306 to 1,353 ft). The log gives its top speed, 78.3 m/s (257 ft/s), at
71.9 m (236 ft) above the pad. Turning that height from geopotential to geometric adds too little
to show, so the corrected top speed is $k$ times the logged one, 82.1 m/s (269 ft/s).

**What the real air does.** The real air doesn't cool at 6.5 K a kilometer. A study of 79,753
weather-balloon soundings from NOAA's Integrated Global Radiosonde Archive, version 2 (Durre and
others, 2016, [doi:10.7289/V5X63K0Q](https://doi.org/10.7289/V5X63K0Q)) measured what this
correction leaves on a height. They come from nine western and plains US stations, 1995 to 2026
([the research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/known-air-height-error.md)).
At 3 km (1.9 mi) above the field on afternoons:

| The day's offset from standard | Corrected height's error, mean ± 1σ | Reads low |
|---|---:|---:|
| colder by more than 10 K (18 °F) | −2.39 ± 1.69% | 91% |
| within 10 K (18 °F) | +0.08 ± 1.24% | 42% |
| warmer by more than 10 K (18 °F) | +1.37 ± 0.75% | 6% |

On a cold day the air aloft is warmer than the standard's lapse makes it. The corrected height
then still reads low: the flattering side for a waiver. On a warm afternoon the lapse is steeper, and it
reads high. Late morning's height error is 0.3 to 1.1 points lower than the afternoon's.

**How the intervals are fitted.** Each synthetic flight's corrected apogee height and descent rate
are moved by that error at its apogee's height, drawn for the band of its day's air. The draw follows the soundings'
1st, 5th, 50th, 95th and 99th percentiles, afternoon and late morning equally. Its pad temperature
is off by up to 2 K (3.6 °F), evenly, an RMS of 1.15 kelvin. That holds a weather station at the
field, which reads the air to 0.5 K RMS. It holds one 16 km (10 mi) away, 1.05 K RMS. It doesn't hold
one 100 km (62 mi) away, 2.0 K RMS. Each band has its own
shares, fitted on the calibration set's 2,000 flights. So on a cold day the height's and the
descent rate's intervals reach well above their readings. So does a top speed's, to a limit set by
one flight (below). In the other two bands it reaches more than twice as far below its reading as above
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#with-the-days-air-given)).
Its error is drawn differently, next.

**How the top speed's error is drawn.** A synthetic flight's corrected top speed is moved by the air's
error at the height where the flight truly reached its top speed. The same soundings give that error
([the research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/known-air-speed-error.md)).
It is drawn at the same percentile as the flight's height error, and taken linearly between the heights
the note gives. A speed is the height's rate of change, so its error is the air's at that one height. A height's
error is the mean over the layer below. On afternoons warmer than +10 K the speed's error is +0.28 ± 0.45%
at 250 m (820 ft) above the field. A height's error at 3 km (1.9 mi) is +1.37%, about five times that. At the pad the speed's
error is the air's moisture alone, −0.37 ± 0.21% on those afternoons. It reads low there, the
flattering side for a fin's margin.

**Near a band's edge.** A thermometer good to 2 K (3.6 °F) can't say which side of an edge the day is on. A day given as 9 K cold may be 11 K cold,
where a corrected height reads lower. So a day given near an edge takes, on each side of the
reading, the limit farther from it of the two bands' intervals. The threshold for near is 2.1 K:
the thermometer's error of 2 K, and 0.1 K for what an error in the pad's pressure altitude adds.

For a height or a descent rate near −10 K, the upper limit is the cold band's and the lower one
the middle band's. Near +10 K the upper limit is the middle band's and the lower one the warm
band's. Either way the interval is wider than each band's own. A top speed near either edge takes the
farther upper limit of the two bands too, near −10 K the cold band's and near +10 K the middle band's. Its lower one is the
outer band's.

The day's own band is one of the two while the thermometer and the pad's pressure altitude err by
no more than that. The interval near an edge is then at least as wide as the day's own band's.

**Four upper limits set farther out.** The truth above an interval's upper limit means the corrected
reading was low. That is the flattering side for a waiver, for a fin's margin and for how gentle a
descent was. Four of those limits are set farther out than the rest: all three readings' on cold days,
and the top speed's on days within 10 K of standard.

Every other limit sits where 5% of its band's calibration flights erred past it. In the cold
band that is the 14th lowest of the 283 shares. That rank holds 5% only on average. Fitted on
another 283 flights, the limit would sit elsewhere, and some such fits leave more than 5% of
truths above it. When the rank was chosen, the limit stood there, and
the truth lay above the interval on 17 of test sets A's and B's 292 cold days. Issue
[#1786](https://github.com/nrdptel/fusionspace-eridanus/issues/1786) asked for no more than 1 in 20.
The upper limit is the 8th lowest instead (a low share is a reading below the truth). That is
the rank of a one-sided 95/95 bound. With
95% confidence over the 283 flights fitted, no more than 5% of truths lie above it. That holds
for synthetic cold days drawn as those flights' are
([ADR-416](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md) set the rank and its rule).
[`hpr mc`'s 95/95 line](../cli.md#hpr-mc) takes its rank the same way. With it, the truth
lies above on 12 of the 292. With today's logs it does on 11 for the apogee height, and on
13 (4.5%) for the descent rate.

The top speed's two limits follow the same rule. Within 10 K of standard, at the 19th lowest of 393 shares, the truth lay above
the interval on 19 of the two sets' 365 readings, one more than 1 in 20 lets through. On cold days, at the 4th lowest of 81, it lay above
on 5 of 85. At the lowest of the 81, the limit there now, it lies above on none. That limit rests on one flight, whose corrected top speed read 11 m/s (37 ft/s) low ([evidence row G42](../evidence.md#g42)).
Within 10 K of standard, at the 13th lowest, the truth lies above on 12.

Sets A and B prompted these changes, so their counts are not an independent test of them. These
bands are not special. The other limits may also leave more than 1 in 20 truths above
on a new set. The report's check holds each band's count of truths above the interval to 1 in
20 on the two sets.

The cold band's limit is fitted on days no colder than 15 K under standard, the coldest the synthetic flights
draw. The soundings say a corrected height reads lower still on colder days
([the research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/known-air-height-error.md)). There the truth
may lie above the interval more often
([#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888), which `hpr analyze`
warns of).

Each synthetic flight is placed in a band by its day's offset at the pad, taken from the pad's
true temperature. The soundings' bands are taken the same way. A flight's error is drawn from its band's soundings, and each band's intervals are
fitted on its own flights. The counts below are by that band.

**How well it held.** On sets A and B, 1,000 flights each, every corrected reading passed
[ADR-257's test of calibrated intervals][adr-257] in each band, and on the whole set but for one
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#with-the-days-air-given)). For the
apogee height on set A, the truth lay below the interval 26 times, inside 766 and above 28 of 820.
On days warmer than +10 K it lay above 2 times in 134. On days colder than −10 K it lay above 6
times in 132, and on set B 5 in 160. That is 11 of the two sets' 292 cold days, under 1 time
in 20. It is not an independent test (*Four upper limits set farther out*, above).
Without the day's air, the log's own interval left the truth above it on 43 of 137 warm days. That
count bands a day by the synthetic air's own offset, so it has three more warm days than the 134
above.

Each interval narrowed to 0.8 of its width, widened to 1.25 or shifted down a standard error must
fail the test. A and B give too few top speeds to catch an interval narrowed to 0.8 of its width. So a second
seed of each doubles the flights: 1,000 more of each model, fixed before any of these intervals
([two loggers and stages](synthetic-flights.md#two-loggers-and-stages)). On the four sets together
every one fails but one: the top speed's narrowed to 0.8 passes, with 983 of 1,112 truths inside where 967 is the fewest that may.
On cold days its upper limit reaches so far that 0.8 of the intervals still holds 88.4% of the truths over all days. So the interval errs on the safe side,
but on these flights the test can't show that it would see one 20% too narrow. It would see one that holds 85% nineteen times in twenty
([ADR-409's amendment](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md)).

The two new sets also show where an interval holds too much. On their 290 cold days the truth
lay inside the corrected apogee's interval 284 times, 98% and not 90%, and above it 5 times. The
descent rate's held 281. The corrected top speed's held 171 of 172 cold days' truths on the four sets, 99%. These intervals are made wider on purpose near a band's edge and at
four upper limits, so they err on the safe side. How much narrower they could be is left open.
Above the top speed's upper limit on cold days the truth lay, on the two new sets, on
none of 87. That is within 1 in 20, but so few flights can't show the limit holds there
([ADR-409's amendment](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md)).
The height's limit within 10 K of standard isn't set farther out either. There the truth lay above it on 52 of 1,103,
a little under 1 in 20.

A top speed is compared on fewer flights: 723 of set A's 1,000 and 724 of set B's were withheld.
On 707 of set A's flights and 709 of set B's the log's own top speed is withheld, before any correction. On
the tuning set, each flight logged by its own logger, it was withheld for two reasons only
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#readings-withheld)). A GNSS-only tracker's log is withheld as `receiver_lag`,
and a top speed of 227.7 m/s (747 ft/s) or more as `transonic` ([why](#each-reading)). One RRC3's file on set B, which starts past the climb's fastest, is withheld as `short_pad`. The
correction withholds 16 and 15 more, which it raises to 227.7 m/s (747 ft/s) or past.

On sets A and B a band has as few as 34 top speeds, set A's on days colder than −10 K. On set A the truth lay
below the top speed's interval 8 times, inside 263 and above 6 of 277. On set B it lay below 7
times, inside 263 and above 6 of 276. Where the truth lay above the interval, the reading was too
low: the flattering side for a fin's margin.

**What it leaves out.**

- The soundings stop at 6 km (3.7 mi) above the field. Past that, the error at that height is drawn.
- They sample two hours of the day, at nine stations, none coastal.
- The fit has three bands, with a jump at each edge. The soundings' mean error grows with the
  day's offset, by about 0.08 points a kelvin at 3 km (1.9 mi) above the field.
- The soundings' first level above the ground is about 68 m (223 ft) up at the median. Below it the
  air's temperature is taken as a straight line from the ground's. A shallow layer of hot air
  against the ground is spread over that gap, and a top speed reached that low takes the spread error.
  A little above that median, at 100 m (328 ft), the soundings' mean error on afternoons is within
  0.02% of zero in each band. On about a third of soundings the first level is itself above 100 m (328 ft), so the error there
  still comes from the straight line.
- A logger takes a speed over a span of heights. The top speed's draw takes the air's error at one
  height. How much that changes a top speed's error isn't measured.
- The nine stations are dry. On a humid field the air holds more water, so the moisture's share
  is larger than in the top speed's draw and a corrected top speed reads lower than its interval
  allows for: the flattering side for a fin's margin. Weather balloons at 12 humid and coastal US
  stations measured it, on the Gulf coast, in the Southeast and mid-Atlantic, and inland to
  Tennessee, Illinois and Kansas ([the soundings note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/humid-field-vapor-share-soundings.md)). On days more than 10 K (18 °F) warmer than standard,
  above about 25 °C (77 °F) at a sea-level field, the moisture's share at the pad near midday (15 to 21 UTC) is
  −0.97% of the speed, with a 1σ spread of 0.18 points over the soundings. The dry stations give
  −0.37 ± 0.21% in the afternoon and −0.56 ± 0.22% in the late morning.
- From 100 to 500 m (328 to 1,640 ft) above the pad, the humid stations' midday soundings put a
  corrected speed lower against the truth than the top speed's draw does, by 0.48 to 0.51% of the
  speed in the mean and by 0.41 to 0.49% at the 5th [percentile](../glossary.md#percentile)
  ([why midday soundings, §5](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/humid-midday-vs-evening-profile.md)). For a corrected top speed of 200 m/s (656 ft/s), 0.5% is
  1 m/s (3.3 ft/s). The midday soundings are mostly occasional ones, on days a little moister than
  usual, which errs toward a larger gap. At four Central-time stations two forecast models, HRRR
  and GFS, put a flight at 10 h CDT 0.2 to 0.3 points lower at 250 m (820 ft) than one at 17 UTC,
  before the gap levels off near midday. On milder days the gap above the pad is smaller (the
  soundings note's §3), and above 500 m (1,640 ft) it isn't sized. No committed report counts
  how often the truth then lies above the interval
  ([#1977](https://github.com/nrdptel/fusionspace-eridanus/issues/1977)). `hpr analyze` warns of
  it after every corrected top speed ([#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790)).
- The pad temperature's error is taken to be within 2 K (3.6 °F). That is a thermometer at the
  field, or a station about 16 km (10 mi) away or nearer.
- The synthetic days' pad temperatures lie within 15 K of standard; on a day further off, `hpr analyze` says its
  intervals are less sure than 90%.
- A climb past 11 km (6.8 mi) of pressure altitude isn't corrected. A corrected top speed of
  227.7 m/s (747 ft/s) or more is withheld, as the reading itself would be.
- A thermometer in the sun reads high. That raises the corrected readings, the safe side for a
  waiver, but the interval no longer holds 90%. Measure in the shade.
- A pressure reduced to sea level, given for a high field, makes the corrected heights read low. It puts the pad near sea level, where the standard is warmer. Where the log states a ground
  elevation and the pressure given is the one used, the two are compared. A pressure whose
  height in the standard atmosphere is more than 500 m (1,640 ft) from that elevation is
  refused, on either side, and nothing is corrected. That threshold is chosen, not measured.
- How a pressure read at the pad fares depends on what the stated elevation is. It may be the
  logger's own barometric height at the pad. The two heights then differ by the sensors' errors alone. Or it
  may be a surveyed height. Then they differ by the weather alone: by the standard height of the
  day's altimeter setting. That is the pressure a weather station reports for setting an
  altimeter, so that it reads the field's elevation on the ground there (Federal Meteorological
  Handbook No. 1, 2019, chapter 11). The difference stays within the threshold for a setting
  between 954.7 and 1,074.7 hPa (28.20 and 31.73 inHg).
- The check leaves three things. First, a sea-level pressure given for a low field passes.
  Against a barometric stated elevation, that is a field up to about the threshold above sea
  level. At the threshold its corrected heights read about 1.1% low. Against a surveyed one the line moves with the
  day's pressure. A 700 m (2,300 ft) field passes on a 985 hPa (29.1 inHg) day, and reads about
  1.6% low. Second, a log that states no ground elevation isn't checked. Third, a log whose
  stated elevation is wrong by more than the threshold can't be corrected from a pressure given.
- A corrected reading states no bound. For a waiver's ceiling, compare the log's own apogee plus
  the bound printed beside it, not the corrected apogee or its interval. That holds on a day
  within 15 K of standard. The range safety officer and the safety code decide.

### A day past 15 K

Each bound holds the day's air to 15 K from standard. This section covers what the readings do on
a day further off. It is a note beside the readings, not a correction of them, and it assumes the
offset measured at the pad holds up the whole climb. It is tested only on invented flights in air
offset from standard by the same amount at every height (`Ussa76::with_offset`), not on a real log.

Standard air is 15 °C at sea level, less 6.5 °C a kilometer of height. So a pad at the 15 K offset over standard has
these temperatures:

| Pad's height above sea level | Standard there | Standard plus 15 K |
|---|---:|---:|
| sea level | 15 °C (59 °F) | 30 °C (86 °F) |
| 1,000 m (3,281 ft) | 8.5 °C (47.3 °F) | 23.5 °C (74.3 °F) |
| 1,500 m (4,921 ft) | 5.25 °C (41.45 °F) | 20.25 °C (68.45 °F) |

Past that, the bound may not hold. A barometric height then can read low by more than the bound
allows for the day's air, and so can a speed or a rate of descent worked out from the heights. That is the
flattering side: an apogee too low for a waiver, a descent too slow. Where the log records the
pad's temperature and its height above sea level, the readings check the day against the 15 K
([#1259](https://github.com/nrdptel/fusionspace-eridanus/issues/1259)).

**What it compares.** The day's offset $\Delta T$ is the log's temperature at the pad less the
1976 standard atmosphere's at the pad's height above sea level. The standard's temperature falls
6.5 K a kilometer from 288.15 K at sea level, to 216.65 K at 11 km (6.8 mi), and holds that to
20 km (12.4 mi). The code holds it above 20 km (12.4 mi) too, where the standard warms again, which errs
toward a larger share:

$$
\Delta T = T_{\mathrm{log}} - T_{\mathrm{std}}(z_{\mathrm{pad}})
$$

$$
T_{\mathrm{std}}(z) = 288.15\,\mathrm{K} - 0.0065\,\mathrm{K/m} \cdot z
$$

$T_{\mathrm{log}}$ is the median of the log's temperature samples over the span the pad is read
from. The pad's height above sea level, $z_{\mathrm{pad}}$, is the first of three. A pressure
channel over the same span, turned into a height by the standard atmosphere, gives the pad's
pressure altitude, the height whose standard temperature the logger's conversion assumes. Next
comes an altitude channel above sea level, then the ground elevation the logger states.

**When it notes.** When $|\Delta T|$ is more than 15 K. `hpr analyze` then prints a line above the
readings with the log's temperature, the offset and where the pad's height came from. Below the
apogee, the top speed, landing's mean rate and each canopy's rate, it prints a note with the size.
With two or more logs, it says both under each log's name, once. `hpr compare` and `hpr fit` print
the same readings with the same bounds, so their notes say it too.
On a low flight a day just past 15 K can move the readings by less than the bound's own 6.92%,
as the size below shows. The note then says the day is past 15 K but within the bound's share at
this flight's height. Its JSON carries the comparison as `day_air` whenever the log has one, with
`offset_k`, `covered` and `share`.

**The size.** By the hypsometric equation, $\mathrm{d}z = -(R T/g)\,\mathrm{d}p/p$, the height
between two pressures goes as the air's mean temperature between them. So a height read by the
standard atmosphere is off by $\Delta T/\bar T$ of itself, where $\bar T$ is the standard's mean
over the layer ([the height formulas note][formulas]). The note takes the standard's temperature
at the apogee's height above sea level, $z_{\mathrm{top}}$, the pad's plus the apogee's reading:
the coldest air the climb spans. So its share is the largest the layer allows. Where the apogee
is only a floor, as when the log ends on the climb, the top may lie higher, so the note takes the
standard's coldest, 216.65 K, instead:

$$
s_{\mathrm{day}} = \frac{|\Delta T|}{T_{\mathrm{std}}(z_{\mathrm{top}})}
$$

On a hot day the true value may lie up to $s_{\mathrm{day}}$ of the reading above it; on a cold
day, below. The bound's own term is $s_T$, 15/216.65 = 6.924%. A speed or a rate is a height over
a time, so it takes the same share.

**A worked example,** with invented numbers. The pad's pressure altitude is 1,190 m (3,904 ft) and
the log reads 308.15 K (35 °C) there. The standard there is 288.15 − 0.0065 × 1,190 = 280.415 K,
so $\Delta T$ is 27.735 K, past the 15 K. The apogee reads 2,738 m (8,983 ft) above the pad, 3,928 m
(12,887 ft) above sea level, where the standard is 262.618 K. So $s_{\mathrm{day}}$ is
27.735/262.618 = 10.561%, 289.2 m (949 ft) of the reading. The bound allows 6.924% of it for the
day's air, 189.6 m (622 ft). The difference, 3.637% of the reading, is 99.6 m (327 ft): the day's air alone may put
the true apogee that far past the day's-air part of the bound.

**A note, not a wider bound.** A logger's temperature channel is often the board's or the sensor
chip's, in the electronics bay. The sun and the electronics warm it, so on a hot pad it can read
above the air. Widening every bound to it would move the bounds, and the 90% intervals calibrated
on the synthetic flights, by a figure that may be the bay's. So the bounds stay as they are, and
the note gives the size for the flyer to weigh against the field's own weather reading.

**Its limits.**

- A log with no temperature, or with no pressure, altitude above sea level or stated ground
  elevation, gets no check. Nothing then says whether the day was within 15 K.
- A temperature channel whose samples are all one value over the whole log, and that value a
  unit's zero read as kelvin within 0.01 K, isn't taken for the air: 0 K, 273.15 K (0 °C) or
  255.372 K (0 °F, $(0 - 32) \times 5/9 + 273.15$). A logger with no sensor writes zeros, and the
  readers turn them into kelvin first, so zeros in °C and °F read as plausible air. A channel of
  one other value is read: a logger quantized to a degree can read one value over a short log. A
  real sensor that reads exactly 0 °C or 0 °F throughout is refused too, and gets no check. A
  temperature outside −100 °C to 100 °C isn't taken for the air either.
- A stated ground elevation may be the field's surveyed height, not its pressure altitude. The
  two differ by up to a few hundred meters with the weather, a kelvin or two of $T_{\mathrm{std}}$.
  An altitude channel above sea level has the same catch. A logger may set it by an altimeter
  setting, the day's sea-level pressure, so it reads nearer the true height than the pressure
  altitude.
- The offset is taken at the pad and held up the climb. Where the true offset shrinks with height,
  the note overstates; where it grows, it understates. A hot afternoon's air often cools faster
  than the standard's 6.5 K/km. It tends toward the dry adiabatic lapse rate,
  $g/c_p \approx$ 9.8 K/km, found in any meteorology text ([References](#references)). So a hot
  pad's note leans high. Under a morning inversion, where the air near the ground is cooler than
  the air above it, a hot pad's offset grows with height and the note leans low. On a cold pad
  the two swap: an inversion makes the note lean high, and air cooling faster than standard makes
  it lean low.
- `hpr_flightdata::readings::day_air` pins it. On an invented flight from a 1,190 m (3,904 ft)
  field, in air 30 K over standard at every height, the note fires and its share matches the rule.
  The true apogee lies past the reading plus its bound, and within the reading plus the note's share.
  The same flight 30 K under standard notes the other way, and 10 K over is covered. An offset of
  exactly 15 K is covered, and 15.01 K isn't. A log ending on the climb takes its share at
  216.65 K. Columns of one value, zeros in kelvin, °C or °F, give no check.

### The altimeter's own temperature

A pressure sensor reads a little differently as its own temperature changes, and the apogee
leaves that term out. A research note on public logs backs leaving it out, and draws two lines
past which it asks for a note. So a log whose sensor moved past either line gets a note beside
its apogee. The note changes no reading and sizes no error. No real log has checked the rule,
only invented ones.

The sample is 86 public logs from commercial altimeters
([the altimeter's bay temperature](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-bay-temperature.md),
§2). On 76 of them the sensor's temperature at apogee was within 0.6 K of its pad value. High,
fast flights warmed it more: one rose 10.5 K in 8 s and read 6.7 K over its pad value at apogee.
The lines are that research note's own: a log whose sensor moves over 3 K before apogee, or
over 1 K/s, is worth a note (*What this suggests*, item 4;
[#871](https://github.com/nrdptel/fusionspace-eridanus/issues/871)). They are a choice from one
sample, not its edge: the sample's warmest log is itself past both.

The rule reads the log's temperature column, the one the [day's air](#a-day-past-15-k) is checked
from:

- **The pad value** is the median over the pad's last 5 s, as the research note takes it. On a
  log with no pad it is the sample nearest the log's start.
- **The move** is the temperature furthest from the pad value, from there to apogee, after a
  running median over 1 s. The median sets a short spike aside.
- **The rate** is the fastest change between a sample and the first one at least 1 s after it. A
  column written to a whole degree steps by 1 K between two samples, and a rate over less than a
  second would read that step as a fast change.

A move past 3 K or a rate past 1 K/s gets the note, each edge exclusive: exactly 3 K gets none.
A sample that isn't a number, or outside −100 to 100 °C, isn't a sensor's reading and is left
out. A log with no temperature gets no note, so no note doesn't show the sensor held its
temperature. Nor does a column at a unit's zero throughout, or a pad value outside that range.

`hpr analyze` prints the note in the row under the apogee's. `hpr compare` and `hpr fit` print
it with their notes, and hold the sentence in their `--json` notes. `hpr analyze --json` holds
the figures as `sensor_temperature`, with the sentence as its `note`. Take a temperature column
that holds 20 °C on the pad, is 5 °C warmer 2 s after liftoff at a steady rate, and stays there.
`hpr compare` and `hpr fit` then print:

```text
note: the log's temperature (`Temperature (C)`), taken as the altimeter's own, moved +5.00 K from its pad value before apogee, and changed by up to +2.50 K/s. That is past the 3 K or 1 K/s at which the research note behind leaving the sensor's temperature out of the apogee asks for a note. The apogee is as read; nothing sizes that term or its sign on a log like this one (https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-bay-temperature.md)
```

How large the term is on such a log isn't known. No maker states its sign, and at the stated
coefficients it is of either sign (the research note's §5 to §7).

### Before any reading

A log passes four checks before any reading is taken from it. Each keeps the readings inside the
range the bounds were checked over, or catches a track that isn't what it says:

- **It is sampled no slower than every 2 s and no faster than every 2 ms**, the slowest and
  fastest rates on the tuning set. Those are half a sample a second (`sampled_too_slowly`) and 500 a second
  (`sampled_too_fast`). A clock a part in a thousand faster than 500 a second still reads, as a
  logger's rounding of its own clock may make it. One sample log, a Raven's CSV at 800 samples a
  second, is withheld as too fast. The check is on the median interval, so a short burst of
  faster samples can still sit in a log that passes.
- **Its step is no coarser than 10 m (33 ft), or 100 Pa for a pressure** (`step_too_coarse`), the
  coarsest checked on the tuning set. The coarsest the readers meet are a MARSA's 8.8 m (29 ft)
  heights and an ARTS2's 92 Pa raw counts.
- **Its clock increases** (`clock_out_of_order`). A reader keeps a channel's clock as the file
  writes it. That clock can repeat or run back, as a GNSS receiver's fixes or a team's merged table do.
- **Its climb slows as a coast does.** A coast loses $g t^2/2$ in the last $t$ before its top, 78.5 m
  (257 ft) in 4 s, gravity slowing it and drag only adding. A track must lose more than twice its
  noise and step in the 4 s before its top, or it is withheld
  (`slower_than_free_coast`). The threshold is 6.6 m (22 ft) on a PerfectFlite. It isn't a coast's
  78.5 m (257 ft), since a flight whose motor burns into those 4 s loses less.

**A burst of samples.** The rate check above is on the median interval, so a hostile or damaged file
can hold a short burst of faster samples. Without a limit, a fit would walk the whole burst for each
sample in it, and the time would grow as the square of the burst. So each least-squares slope reads
at most twice its window's steps at 500 samples a second, plus one: 501 samples for the 0.5 s
top-speed fit, 1,001 for the descent rates' usual 1 s fit, and 10,001 at the descent fit's 10 s
limit. A window holding more is read at every n-th sample, n the smallest whole number that brings
the count within the cap. A log sampled no faster than 500 a second is read whole. The descent
rates' running median sizes its window from the descent's median interval, but never from one
shorter than the rate check allows. The landing's search moves forward only.

Tests pin each of these. They count the samples a burst's window is read at, and check the median's
window at a burst's interval. A descent with a burst in its main leg still reads its drogue's leg.
Landing over a burst of 600,000 samples that dips to the pad and rises past the landing ceiling is
held under 5 s; a walk over the burst for each sample took 47 s there once, on a fast desktop. The
fits read at every n-th sample weren't checked against the bounds, as the tuning set holds no log
with a burst.

**A disturbed top.** A top that isn't the coast's is withheld as `disturbed_top`, by any of
three checks. Which point is the apogee can't be told, so the apogee, the top speed and landing are
withheld; liftoff is still given.

- **A fall before the top.** A coast doesn't fall and rise again. Take a track that falls more than
  twice its noise and step below a peak in the 4 s before its top. If it then climbs to that top,
  it holds a top that a disturbance after apogee made. An example is a deployment's pressure bump
  that lasts longer than the 0.3 s median takes out. A top such a bump holds after apogee can put the
  apogee's time past its bound.
- **A spike at the top.** A coast slows into its top at gravity and drag. Near the top drag
  is smaller than gravity. So it climbs no more than $g \Delta^2$ in its last $\Delta$, as a body
  slowing at twice gravity would. And nothing falls from its top faster than gravity pulls it. A
  track holds a spike, such as a charge's, if two things happen near its
  top. Near means within a second either side, or two samples on a slower track. It climbs into the top by more than $g \Delta^2$ in its last $\Delta$. And it falls from
  it faster than a body at rest there can. Each exceeds its limit by more than twice the track's
  noise and step. The fall allows
  for the filtered top trailing the true one. That allowance is the speed a fall from rest gathers
  within the median's window and twice the noise and step. Then comes gravity's fall from there.
- **A top past the end of its coast, where the log slows down.** The median takes three samples at least. An
  Eggtimer writes 2 a second after apogee, so there three span a second. A disturbance of
  a second or two can come through it too slow for the first two checks. But the climb was sampled at 20 a second, and it says where the
  coast ends. Gravity and drag both slow a coast. So from a height $h$ and a climb at $v$ it ends within $v/g$, and no higher than
  $h + v^2/(2g)$. The check fits the speed over 1 s at each sample in the 4 s before the log slows, up to the first that no longer climbs. It takes both
  from each fit and keeps the least of each. For the height the speed is taken 5 m/s (16 ft/s) fast, for its noise. Where a top is higher than that by more than
  twice the track's noise and step, or later by more than the bound on its time, how far past it is goes in the apogee's bounds and intervals, with the speed as read. What a gap could hide goes in the same way.
  A top too high for the coast can also come before its end. Then the rocket's own may be as late as that end, and the time's bound reaches there.
  Where the top is off that end by more than the height's bound, or 4 s, it is withheld. A rate read from the top on, a canopy's or the whole descent's, has its bound widened alike.
  A canopy's is widened by how far the top is above the coast and by gravity's fall over the time between it and the coast's end, over the leg's time.
  Where that is more than its own bound, it is withheld.
  Where the leg from the top can't be read so, no main is either: that fall may be the disturbance's, and no drogue's.
  On any log, a sensor that stood still through the top and then falls fast for only a moment tells no drogue from a disturbance either. So both canopies are withheld as `track_gap`.
  A top speed read after the coast could have ended, or by where the log slows, is the disturbance's, and is withheld. A log samples slowly where 0.3 s of its climb's steps, three at least,
  take over half as long again. The 821 m (2,694 ft) swing seen on one public log is such a top.
  Since the running median is taken at the log's own rate past a slow top ([A log that slows before its top](#a-log-that-slows-before-its-top)), the first two checks see it. They withhold all 153 of the tuning flights'
  tops that carry it, on the Eggtimer-like logs too. So on those flights this check changes nothing. It is held by invented flights that swing where the first two can't see it.

  On real files a top this check finds needn't be a swing's. Some AltOS and Eggtimer files read such a top,
  and we don't know why. So the reading stands, and its bounds say how far off it may be.

  The check needs a log that slows as its coast ends: within 4 s of it, taking the coast's end as $v/g$ after the last fast samples. One that slows sooner, as when a radio loses rows, isn't
  held to it, as a second stage may still light. Drag ends a coast before $v/g$ and below $v^2/(2g)$. So the check drops out on a log that slows less than 4 s before its true top. One it does hold can have its
  bounds widened too little. On invented flights with drag, each with a swing after the top, all 586 apogees given held their bounds where the log slowed within 1 s of the top. Of those that slowed 1.5 or 2 s before it, 5 of 403 didn't.
  Of those 2.5 to 3.5 s before, 205 of 688 didn't ([#2276](https://github.com/nrdptel/fusionspace-eridanus/issues/2276)). So on a log that slows a second or more before its top, a swing after the charge can still be read as the
  apogee. The invented flights with drag
  were all 100 m (328 ft) or more: a shorter climb may be too short for the check's fits. A stage that lights
  within those 4 s, on a log already slow, looks the same as a swing. Its true apogee is withheld where it is that far past.

The ballistic coefficient is the mass over the drag coefficient times the frontal area. Drag's
upward share stays under gravity over a last second for any ballistic coefficient over 150 kg/m², even at
120 m/s (394 ft/s) across. A rocket 29 mm (1.1 in) across, of 0.3 kg, has about 800. That covers a 1 s span. On a slower track the span is two
samples, up to 4 s at half a sample a second. There the argument holds only over about 380 kg/m²
on a vertical coast, and about 700 kg/m² at 120 m/s (394 ft/s) across. Below that a coast can climb
into its top faster than the check allows. So a good top that a charge then drops fast may be
withheld. The check only withholds, so it never reads such a top wrong.

On a PerfectFlite logging 20 times a second, twice the noise and step is 6.6 m (22 ft). So a coast
climbs no more than 16.42 m (54 ft) in its last second. In the tests, a step 20 m (66 ft) above a coast's
top is 0.6 s wide. It falls 29.0 m (95 ft) from the filtered top in one sample. A body at rest
there falls at most 20.9 m (69 ft), so the track is withheld.

Either half of a spike alone is read, as a good top makes each. A parachute open before apogee
slows the climb into the top harder than a coast does, but not the fall from it. The tests' chute,
opened at 40 m/s (131 ft/s), climbs 20 m (66 ft) in its last second, then falls at gravity. A
charge that raises the bay's pressure at the top drops the track fast, but only after the coast's
own climb. That climb is 50 m (164 ft) for half a second in the tests. Both read their apogee within its bound.

Two public logs of a charge's transient show both outcomes
([#702](https://github.com/nrdptel/fusionspace-eridanus/issues/702), a transient read as the
peak; [Public logs of faulty flights][faulty]). A TeleMetrum log from a forum thread, whose raw
peak was one sample of a pressure spike after the charge, now reads the coast's peak. The median
takes the one sample out. An MIT-licensed Blue Raven log of a breakup is withheld by the spike
check. The tests rebuild both shapes with invented numbers.

Another check guards a height that is above the pad only by a word. A column mapping can call a
column an altitude above the ground, and a column's header can say so, but neither proves it. Such
a track must start no more than 19.9 m (65 ft) from its zero (`starts_off_the_pad`). A logger zeroes on the
pad, and its zero moves with the weather and the noise before launch. The 19.9 m (65 ft) is an
hour on the pad plus the 3 m (9.8 ft) noise. The hour's rate is the National Weather Service's for
*pressure rising rapidly* or *falling rapidly*, 0.06 inHg (203.2 Pa) an hour. At sea level's density,
1.225 kg/m³, an hour's 203.2 Pa is 16.9 m (55 ft) of height, and the noise makes up the rest. The
hour is HPR Sim's choice.

That check closes the first half of
[#646](https://github.com/nrdptel/fusionspace-eridanus/issues/646): an altitude above sea level
mapped as one above the ground. Its second half, a clock in milliseconds read as seconds, is caught
by the checks above. The samples come a thousand times too far apart, slower than every 2 s at any
logger rate below 500 a second. And a track on such a clock loses less than a tenth of a millimeter
in the 4 s before its top. A coast loses 78.5 m (257 ft) in the same time. A test holds both halves both ways: the wrong
unit withheld by name, the same flight in its right unit read.

### A gap in the heights

What a gap in the heights could move a reading by goes in its bound. A gap that could move it by
more than the bound withholds it, as `track_gap`. These rules were checked on invented flights, whose truth is known,
not on real logs with a gap. No synthetic set holds a log with a gap, so how often a 90% interval
beside one holds the truth isn't counted. A radio loses packets, a card stalls, a sensor's
cells go blank. A clock that jumps on looks the same. The rate check above sees only the median
interval, so a fast log with a hole in it passes.

A gap is an interval between two neighboring samples that hold a height. It is longer than 0.5 s,
the top speed's fit, and more than twice the interval the log samples at beside it. That interval
is the median of up to 25 on either side, the slower side's. So a logger that samples its pad every
5 s has no gap at liftoff. The log's first interval has none before it, so its second stands in.
Rows with a blank height are left out before anything is read, so they read exactly as lost rows. A gap is *long* past 2 s, the longest
sample interval the bounds were checked at.

A *hole* is an interval that long against the faster side alone. A log that samples its pad every few
seconds and its flight fast has one between the two. That is how the log samples, so a time read there isn't
withheld, and the interval is in its bound. But a boost or a top can hide in a hole as in a gap. So the top speed, the
apogee's height and the accelerometer's top treat it as one.

The running median doesn't reach across a long gap. Within half a window of one it has samples on
one side only, and would lag a climb. There the height is read off the line through that side's
samples within half a window's time, at least five, by [Theil and Sen's median slope](https://doi.org/10.1080/01621459.1968.10480934).
Where the log slows just past the gap, the line keeps to the samples near it. So one bad
sample beside a gap, such as a sensor's first after a restart, isn't read as the top. The line leaves
out any sample much further off than the rest, so a climb isn't carried back to the pad before it. A speed or
a canopy's rate needs samples over at least half its fit, and the pad's rest never runs across a gap.

- **Apogee.** A flight has one apogee. So a gap hides no higher one once the track has fallen from
  its top by more than twice its noise and step. That is 6.6 m (22 ft) on a PerfectFlite. A gap
  before that fall may hold the apogee. How high it could be is worked out below. The height
  by which that passes the track's top is added to the bound, and to the interval's upper end. So
  it is where the height is [corrected for the day's air](#with-the-days-air-given). How much faster
  the gaps let the mean descent rate be is added to that rate's upper end there too.
  What a stuck sensor or a log that slows at the top could hide counts the same way in both.
  If a gap could hide a height that passes the track's top by more than the bound, the apogee is
  withheld. So are landing, the canopies' descents, the flight time and the smoothed apogee. The reason states the highest
  height the log holds.
- **Top speed.** The speed also climbs to one peak. It is seen past that peak once a fit reads lower by
  more than 10 m/s (33 ft/s), the noise of two fits. If more than 0.5 s before that fall holds no fit clear of a gap,
  the top speed is withheld. So is burnout from its time. The climb starts and ends at rest, so a
  gap from the last clear fit to the top counts too. A second motor may burn in a gap further
  on. So the top speed is also withheld where the speed still rises as a gap on the climb opens and no longer does as
  it ends. It is withheld too where the track gains more height in one than a coast
  could: over $v t - g t^2/2$ above its start. Here $v$ is the speed into the gap and 5 m/s (16 ft/s)
  more, and $t$ the gap or $v/g$, the shorter.
- **Liftoff and landing.** Each is withheld where a long gap may hold it. The rocket may have left
  the pad or come down in it, and a clock that jumped there leaves the true time on its far side.
  For liftoff that is a gap within its bound, before it or after. For landing it is one after the
  track's last sample over 5.6 m (18 ft) on a PerfectFlite, up to the bound past the landing. A shorter
  gap goes in the bound. So does one that starts within half a median's window past the reading, as the median reaches
  across it. Their 90% intervals, and the flight time's and the main's opening's, are stretched by each gap in
  reach, whole.
- **Each canopy's rate.** The rate is worked out again in up to four ways, and what the furthest
  moves it by goes in the bound. If that is more than the bound, the rate is withheld. The first
  is the leg without its gaps: the clock may have jumped in one. The second, where the
  main opened in a gap, lets the drogue run on into it. It goes on at the speed it was settling to, until the gap's height
  or time is used up. If the rocket still gathered speed over the 2 s before that gap, or had fallen for
  less than 4 s, how fast it went on isn't known. The drogue's rate is then withheld. The main's opening may
  lie anywhere in the gap, so the gap goes in the opening's bound. The rates are seen through a fit and
  a running median, which can place the opening up to about 1.5 s after the gap's end. In a log
  that samples too slowly to hold a rate that soon, it can come later. So a gap that ends
  within that time before the opening counts too, and so do two gaps with less than that between them. Gaps may lie between the start found and the main's first known sample. Each may then hold the opening. So the main is rated
  from the first sample known to be under it, and the drogue runs on through them all. That sample's height is given
  as a [floor](../glossary.md#floor), which can read high ([bounds](#what-each-bound-holds)). A sample is known to be under it when
  its rate is slow. The median of the rates about it, on its own side of the gaps, must be slow too. It must also come after a fall
  from the top has had twice the time to pass the mark. The last two, where a gap holds the apogee, start the leg at either end of
  the gap. Where the rocket came down in a gap, or landing is read within half a median's window after one, the legs end at the
  last height before it. So they do where a logger slows so far that its last sample in the air comes a hole
  before the next. The rocket may have rested in between. Beside a gap the drogue is looked for
  before the gap too. In three cases a gap may have hidden a drogue's leg. Both rates are then
  withheld as `track_gap`, rather than read as one canopy. One is a fall into a gap,
  before the rocket is seen to slow, faster than the main's mark. Another is gaps that leave no rate for over 2 s
  before then, or for over twice the descent's fit where that is longer. The third is a gap that moves the one
  canopy's rate past its bound. [The reasons](#when-a-reading-is-withheld) give the mark, under `one_canopy`.
- **Flight time and the mean rate.** These need the clock to have run on through each gap. The height
  lost in the gap, at the slower of the speeds before and after it, says how long it took. What is
  left over is time the log doesn't bear out. In a slow log, under about 2.2 samples a second, the gap a clock's jump leaves holds an interval's flight too.
  Near the top a rocket's speed changes by much of itself in one, and the slower speed would explain any jump
  ([ADR-478][adr-478]). So there the mean of the two is taken. Where the fall slows it is the faster, as a canopy may have opened anywhere in the gap. A gap beside the top counts whole. A rocket hangs there, so the
  height it loses can't say how long the gap took. What is left over goes in the bound, and withholds the reading if it
  is more than the bound. The apogee's and burnout's times after liftoff are
  left out where that time is more than one interval between samples. That holds whether or not the apogee itself is given. A jump in the descent, under either
  canopy, that is longer than the landing's and apogee's time bounds together also withholds the landing: its
  time and the mean rate. The flight time needs the landing, so it goes too.
- **A log whose heights stop.** Rows with blank cells to the end of the log hold no more than rows
  that are gone. The log ends at its last height, and an apogee there is a floor.

**How high the apogee in a gap can be.** With no drag, a coast is a parabola that curves down at
$g$. Through heights $h_1$ and $h_2$ taken $G$ seconds apart, it tops out at

$$
h_{\mathrm{top}} = \frac{h_1 + h_2}{2} + \frac{g G^2}{8} + \frac{(h_1 - h_2)^2}{2 g G^2},
$$

or at the higher end where that top lies outside the gap. Between equal ends it is $g G^2/8$
higher: 4.9 m (16 ft) for a gap 2 s long, and 78 m (257 ft) for one 8 s long. A canopy's pull only flattens the curve, and
so lowers it.

Drag on the climb sharpens it, so a rocket with drag climbs into the gap faster than this coast
does. Its speed $v$ there is read over the last quarter second, from the track and from the samples
themselves, and the faster is taken. At a few samples a second the running median is seconds wide,
and can take the start of the boost for a bad sample. Say the top comes $\tau$
into the gap. Gravity alone slows the climb by $g$, and drag slows it more, so the top is no higher
than the first line below. Nothing falls faster than from rest at $g$, so it is no higher than the
second either:

$$
\begin{aligned}
&h_1 + v \tau - \tfrac{1}{2} g \tau^2, \\
&h_2 + \tfrac{1}{2} g (G - \tau)^2 .
\end{aligned}
$$

The first grows with $\tau$ up to $v/g$ and the second shrinks, so the most both allow is where they
meet. With no drag that is the parabola's own top. Take a rocket that would fall at 60 m/s
(197 ft/s), lost from 4 s before its top to 2 s after. It climbs into the gap at 46 m/s (151 ft/s).
The parabola's top is 1.8 m (6 ft) short of the true one. The two curves meet 16 m (54 ft) above the
parabola's top, 14.5 m (48 ft) above the true one.

In two cases that speed can't be used. In the first a motor burned, or may have. The track still speeds up into
the gap, or ends it higher than a coast could, as for the top speed above. The rocket may have reached
any speed in it, so only the fall binds: $g G^2/2$ above $h_2$. In the second the track
climbs in over 10 m/s (33 ft/s) faster than the parabola does. Its drag was large or its clock stood
still, so $G$ can't be used. Then the top may be as high as $v$ takes a body with no drag,
$v^2/(2g)$ above the gap's start.

**A worked example.** Take an invented flight to 1,465 m (4,806 ft), logged 20 times a second,
that falls at 20 m/s (66 ft/s) under a drogue. Lose its samples from 23 s to 43 s, across the top at
28.3 s. The highest height left is 1,327 m (4,353 ft). Smoothed to 1,319 m (4,326 ft) and read as the
apogee, it was given within 98 m (323 ft). The truth lay 146 m (480 ft) above it. A coast through the ends could have been over
400 m (1,312 ft) higher, so it is now withheld. Next, keep every sample and let the clock jump on by
30 s in the drogue's descent. The height over the log's time gives 13.7 m/s (45 ft/s). Without the
gap it gives 20 m/s (66 ft/s), further off than the bound's 1.1 m/s (3.6 ft/s), so the drogue's rate is
withheld, and so are the landing and the flight time. The main's leg holds no gap and still reads.

<a id="a-sensor-that-stays-at-one-height"></a>**A sensor that stays at one height.** A barometer has a lowest pressure it can read. Above that height the
log holds one value while the rocket climbs on. A logger whose sensor stops may also repeat its last good
value. Every sample is there, so the log has no gap, but it says no more of the top than one.

<a id="a-pad-that-drifts"></a>**A pad that drifts.** A barometer left for hours drifts with the weather. That drift is no stuck sensor. But its height can
pass the pad's allowance long before liftoff, and its rest there would then count as a stay in the climb. So the pad's level is followed ([ADR-478][adr-478]) from the log's start, as the median of each 10 s.

The level falls with the track at once. It rises by no more than a step and 1 m (3.3 ft) from one median to the next. A larger rise may be the climb, or a sensor that stuck in it, so the level stays below.
HPR Sim then also follows the track from the new height, apart from the level and by the same rule. After more than 20 minutes of that, the height followed counts as the pad's. HPR Sim takes no flight to last longer, so that stretch began on the pad.
Towards those 20 minutes, a gap in the log, or a jump of its clock, counts for 10 s at most.

So a pad that jumps up soon before liftoff can stand well above the level followed. So can one that falls and then jumps back up. Its rest there counts as a stay, and a sound flight can lose its apogee and its top speed.
Liftoff's time isn't read from the level followed, and [can read early](#what-it-leaves-out) on a pad that drifts.

**The stay.** HPR Sim asks how long the track stays within a step and 1 m (3.3 ft) of its top. The true heights then
lie within $d$, two steps and 1 m (3.3 ft). A coast climbs its last $d$ in no more than $\sqrt{2d/g}$, as drag only shortens it. A
canopy then takes the rocket down through $d$ within $d/v$, with $v$ no slower than 3 m/s (9.8 ft/s). The median's window,
0.3 s or two of the log's intervals, adds its own. The 1 m (3.3 ft) and the 3 m/s (9.8 ft/s) are HPR Sim's choices
([ADR-461][adr-461]). Where the step isn't known, the log is
read with the heights' smallest gap for it and with the step they share ([the step](#the-height-track)). Either tells it.

A longer stay is told as a sensor's. In steps of 0.3048 m (1 ft) that is one past 1.4 s. It is 2.1 s in
steps of 1 m (3.3 ft), and 9.4 s in steps of 10 m (33 ft). A log with fewer than 7 samples a second needs longer, as its
window is wider. At one a second in steps of 0.3048 m (1 ft) that is 3.1 s. Time in a gap isn't
counted, but a slower rate that lasts is no gap, so its time counts. A dip of less than twice the noise and a step doesn't end the stay, but only the time at the
top's height counts. So the noise of a sound log is seldom taken for a stay. The noise of a stuck sensor can hide one,
as few samples are then near the highest. So the time within twice the noise and a step of the top is asked the same,
with a longer $d$. In steps of 0.3048 m (1 ft) that is past 3.8 s.

In rising air a light rocket can hang under its canopy that long too, and the track can't tell the two
apart. So can one under a canopy slower than 3 m/s (9.8 ft/s) in still air. Its apogee then has a wider bound, or is withheld.

A logger can also repeat one height across the top, and then read right again at a higher one. The stay then lies before
the track's top. So every height the track climbs past is asked the same. No canopy holds a rocket at a height its track
then jumps up from. The rocket climbed through $d$ there, and at most fell through it again before a charge's jolt lifted the
track. So such a stay gets $2\sqrt{2d/g}$ where that is less: 1.1 s in steps of 0.3048 m (1 ft), at any rate. A charge that fires about a
second after the top, with a canopy already open, can then cost a sound log its apogee.

A small jump doesn't always shorten the limit. In a slow log the truth can then lie above the 90%
interval, though within the bound. Take a flight to 60.9 m (200 ft) logged every 0.5 s in steps of 1 m (3.3 ft). Its logger
holds 50 m (164 ft) for 2.5 s near the top. The interval then ends at 57.2 m (188 ft).

A stay before the top can also end in a fall of more than twice the noise plus a step. So HPR Sim asks the climb twice: once as a whole, and once starting over from the lower height after each such fall.
At the fall, such a stay gets the limits a stay at the top does. If the track later climbs past it, the first check asks it again, with the shorter limit above. Without the second check, a pad that had stood higher would hide a sensor that sticks below that height.

A stay longer than these limits counts as a gap. It starts at the last sample before the stay that is twice the noise and a step below it.
It ends at the first such after, or at the higher sample the track jumps to
([or later](#a-sensor-that-catches-up)). The two curves above say how
high the rocket could have been. The speed it climbs in at is used, except in two cases. In one a
motor still burned: the track still speeds up into the stay, or ends it higher than a coast could. In the other the speed is taken from
a sample still at the pad's level, as the motor may have lit since. How far that is above the track's top is added to the bound.

If it is more than half the bound, the apogee is withheld as `track_gap`, with all that needs it. The bound
that half is of leaves out most of what the log's first samples add for the pad: no more of it counts than half the rise, or a word's
zero's 19.9 m (65 ft). A pad that may stand elsewhere says nothing of a hidden climb. The check is
sooner than for a gap, because [the smoother](smoother.md) takes the level heights for the rocket's own. A sensor
that stays at one height to the log's end gives a floor instead: the rocket went at least that high.

A sensor held at the top's own height hides little of the climb, but it hides when the descent began. So a canopy's
rate from apogee is worked out again from either end of the stay, as for a gap. How far that moves it is added to its
bound. Where that is more than the bound was, the rate is withheld as `track_gap`.

<a id="a-sensor-that-catches-up"></a>A sensor that lets go in the climb still has to catch up. If it meets the rocket on its way down, the track's top is that
meeting, and the rocket was higher. Take an invented flight to 1,210 m (3,970 ft) whose sensor stuck at 121 m (397 ft) until 2 s before the top.
It read 1,110 m (3,642 ft) that way, low by more than its bound. A stay too short to be told does as much harm where the sensor
catches up slowly. Take an invented flight to 769 m (2,523 ft), logged 100 times a second. Its sensor sticks at 600 m (1,969 ft) for 1 s, until 4.9 s before the top, and catches up at 10 m/s (33 ft/s).
It read 695 m (2,280 ft), within 54 m (177 ft). HPR Sim now withholds that apogee. To tell such a sensor, it asks how the track comes into its top ([ADR-478][adr-478], [ADR-485][adr-485]).

**After a stay it has told,** HPR Sim asks whether the track climbs as a coast can. It asks at any time $t$ before the top since the stay. A coast is at least $g t^2/2$ under
its top then, and HPR Sim asks for 0.9 of that. It doesn't ask from where the track still speeds up, as a motor makes it. With the most drag, a coast is
$(v^2/g) \ln \sec(g t/v)$ under its top and no more. Here $v$ is the steady fall nose first, taken as 30 m/s (98 ft/s). Both leave room for twice the noise and a
step, and for half an interval. A track that climbs less than the first or more than the second counts as stuck to its top. A log that ends on the climb isn't asked: its apogee is a floor already.

**After any climb,** it looks for the two marks of a sensor that catches up at a steady speed:

- **It comes in straight.** Gravity bends a coast. Halfway through the last $T$ before its top, a coast stands at least $g T^2/8$ above the straight line
  between the two ends. Drag bends it more, and so does a canopy. HPR Sim asks for 0.9 of that, less twice the noise and a step. In fine steps that takes the
  last 2.3 s of the climb, and in steps of 1 m (3.3 ft) the last 2.7 s. It looks up to 1 s further back.
- **It turns a corner.** In the $t$ before its top and the $t$ after it, a coast climbs and falls $g t^2$ in all, and a little more with drag. A sensor that
  catches up at a speed $u$ climbs $u t$, and then falls as the rocket does. For a short $t$ that is more. HPR Sim allows the most drag above, half
  an interval, a step and 2 m (6.6 ft).

In the flight above, the track meets the rocket at 696 m (2,282 ft), 4.7 s after its true top. Over the last 2.4 s it climbs 24 m (79 ft) in a straight line, where a coast stands 7.1 m
(23 ft) above one. In the half second either side of its top it climbs 5.0 m (16 ft) and falls 9.9 m (32 ft). Gravity allows 2.5 m (8.2 ft) in all.

Neither mark is enough alone. A weak second motor that burns almost to the top makes a sound climb straight, but the rocket turns there as gravity turns it.
A canopy that opens in the climb stops the rocket at once, but bends its track. A track with both marks has its apogee withheld as `track_gap`, with its top speed
and landing, unless it was plainly coasting into the stretch. An ejection charge at a coast's top can lift the track by 5 to 15 m (16 to 49 ft) for a moment. That makes both
marks. So HPR Sim compares the climb speed over the two seconds before the stretch. If the track slowed at 0.5 to 2.5 g from one second to the next, it was a rocket's, and its apogee stands. Nor may it speed up again in those two seconds, as it does after a moment's stop: no half second may climb more than 4.9 m/s (16 ft/s) faster than the one before. A log with fewer than two samples a second may be too sparse for that check. After a stay HPR Sim has told, the two marks can still withhold the apogee, unless the track coasted into the last such stay. It may not have, if an earlier stay left it still catching up. In a log slower than 10 samples a second the running median takes only three samples, which cuts a corner off. There the corner is asked of the heights as logged.

The top speed is treated the same. A fit of it that reaches into the stay reads the sensor, not the rocket, so it is left
out. If no other fit shows the speed fall again before the stay, the rocket may have gone faster in it. The top
speed is then withheld. Take a sensor that stopped at a height of 150 m (492 ft), in a burn to a top speed of 160 m/s (525 ft/s).
Without this rule, the top speed read 98.9 m/s (324 ft/s), with a bound of 37.1 m/s (122 ft/s).

A sensor's own jump, or the pad's, can still look like the fastest climb. So where the second check finds a stay, or the pad's level was [followed](#a-pad-that-drifts) away from the one read, the top speed is read once more.
This time the fits near those stays are left out too, and the climb is taken from where the track leaves the level followed. If that reading is withheld, or is further from the first than its own bound, the top speed is withheld. Otherwise its bound grows to hold both.
And a sensor that only stops never reads a fall. So a fall beside a stay counts towards `noisy_speed` like any other. Both rules can withhold a sound top speed where a sensor did stick.

A logger that repeats the pad's own height as the rocket climbs shows no stay but the pad's. But its log then holds
none of the climb. From the pad's level, its next sample is within twice the noise and a step of the track's top. That
withholds the apogee as `track_gap` too, with the top speed and liftoff.

The same can happen from a height in the burn, or with samples lost as the sensor lets go. So the last interval before the
track's top is held to what a coast can do. Without drag a rocket is $d$ under its top for $\sqrt{2d/g}$ before it. With
drag it is $(v^2/g) \ln \sec(g t/v)$ under it $t$ before, where $v$ is its steady fall nose first. Let the track climb
$D$ in that interval. Its last sample may stand up to $s$ under the top, twice the noise and a step. The two heights'
noise and steps may have added as much to $D$. HPR Sim asks for at least

$$
0.6 \left( \sqrt{\frac{2 D}{g}} - \sqrt{\frac{2 s}{g}} \right)
$$

between the two, where $D$ is more than half of that same bound. A charge at the top can make a smaller jump. A larger one
costs a sound log its apogee. The factor of 0.6 is HPR Sim's choice, for the drag of a rocket whose $v$ is 30 m/s (98 ft/s) or more. A motor still burning would only have made the climb there slower. A track that
jumps to its top sooner has its apogee and top speed withheld. Its liftoff is too, if it jumps from the pad's level. Neither
question is asked of a log that ends on the climb, as its apogee is a floor already.

A logger that holds the pad's height for part of the climb alone still shows the top. But its track then leaves the pad in
one jump, faster than a rocket at 100 g could. The apogee still reads, and liftoff and the top speed are withheld. On the
logger's own zero a pad further than 19.9 m (65 ft) from it has every reading withheld (`short_pad`): the log may start in
the climb, with a sensor that [stuck there](#a-logs-first-samples). Take a height held until 1.5 s after a true liftoff. Without
this rule, it read a top speed of 58.4 m/s (192 ft/s) as 197.9 m/s (649 ft/s). Air that speeds up over the altimeter's port can hide
the climb too, on a fast flight. The climb there reads as if the pad's height were held.

From a slower jump liftoff still reads. Its bound then reaches back by the longest a rocket takes to climb that far. That is
$\sqrt{3 D/g}$, for a boost at 2 g and a coast that just reaches $D$. It does so where the boost alone would take longer than
the usual bound. Take a boost at 30 m/s² (98 ft/s²), logged 10 times a second, with its first 1.2 s held at 0. It reads liftoff
1.1 s late, within its bound. In a slow log, a pad's height held on can still read liftoff late
past its bound.



A sound log can look like these too. A canopy that opens while the rocket still climbs fast can stop it that soon.
So can a log that samples too slowly for a low flight. Those logs lose their apogee.

Take the flight to 1,465 m (4,806 ft) that the gaps above were cut from, and let the sensor's range end at 1,280 m (4,200 ft). The apogee read as that height, and the true top was 185 m (607 ft) higher.
It is now withheld.

<a id="a-sensor-that-stops-on-the-way-down"></a>**On the way down** a sensor can stop too, and read right again further down. HPR Sim 0.2.3 and earlier read its level heights as the
main's descent ([#2217](https://github.com/nrdptel/fusionspace-eridanus/issues/2217)). Take the same flight again. Its main opens at 150 m (492 ft) and
lets it down at 6.0 m/s (20 ft/s). Stop the sensor for 45 s from 2 s after apogee. The descent rate under the main
then read 16.0 m/s (52 ft/s), with a bound of 1.3 m/s (4.3 ft/s). Stop it instead for 30 s from 20 s before the main opened. The main then read as
opened 400 m (1,300 ft) too high.

So a stay there counts as a gap for the two canopies. It is told by the drop that ends it:

- **No fall makes that drop.** Nothing falls faster than gravity lets it. Say the track stood $h$ higher a time $T$ ago. Let $w$ be a step and 1 m (3.3 ft), for
  what a sound track may wander. The rocket now falls at no more than $(h + w)/T + g T/2$. So by the next height, $\Delta$ later, it is no more than
  $\Delta\,((h + w)/T + g T/2)$ lower for that speed, and $g \Delta^2/2$ more for the fall since. Each sample of the stay sets such a limit, and the least counts.
  HPR Sim allows $w$ more. A track that drops further fell on unseen: the sensor stopped, not the rocket. A rocket that hung in a tree starts down from rest. One that its main threw up falls back the same way. So neither makes such a drop.
- **It is more than noise.** The drop must be larger than $w$ and 3 m (9.8 ft) together, the noise the readings allow for. In steps of 0.3048 m (1 ft) that is
  4.3 m (14 ft). In a slow log the fall above is the larger: with $w$, 12.4 m (41 ft) at one sample a second. The ground
  cuts the last drop short. So a stop that lasts to the ground is let off this. It must then last longer than a canopy at 3 m/s (9.8 ft/s) takes through $w$: 0.4 s in the
  same steps. And it must last at least twice as long as each height does, as noise alone can bring two heights together.

**Loud noise** hides a stay from that test, as the samples must lie within $w$ of the last height before the drop. The running median takes that height from both sides of
the drop, so in noise it is the lowest of the stay's. So a large drop is asked again, against the median of the last 0.3 s. The samples may then stand $w$ and 3 m (9.8 ft)
from it. Two things must hold in return:

- **The drop is twice as large,** out of the noise on both sides: 8.6 m (28 ft) in steps of 0.3048 m (1 ft). In the last 2 s before landing 4.3 m (14 ft) is enough. The
  main's rate is read over those 2 s or more, so a stop there would read as the main.
- **The track is level.** A straight line through the stay falls at less than 3 m/s (9.8 ft/s), more slowly than any canopy. A sound track swings too. In a gust it falls
  behind and then catches up, which looks like a short stop.

Once a stay is told, it starts at the first sample within $w$ of its level. None between may be further off than $w$ and 3 m (9.8 ft). That level is the median of the whole
stay. What was left out would read as a slow canopy.

The stay must also last longer than the median's window, 0.3 s. And it must last longer than the heights beside it do, as some loggers write each height several times.

Where the log lost its samples as the stay ended, how the track came down can't be seen. A fall from rest makes any drop in time. There a stay must last longer than a canopy
could hold the rocket at one height. That is the longer of two times, plus the median's window. One is how long a canopy at 3 m/s (9.8 ft/s) takes through $d$, two
steps and 1 m (3.3 ft). The other is $2\sqrt{2d/g}$, for a main that throws the rocket up as it opens. In steps of 0.3048 m (1 ft) at 20 samples a second, the two are
0.5 s and 1.1 s. The longer, with the 0.3 s window, is 1.4 s. A stay that long needs no drop larger than $w$ and the fall.

The canopies are then read as if the log had lost the stay's samples, but for its clock. That ran on, so a canopy's rate is still the
height it lost over the time it took. With the first stop, the main now reads 6.0 m/s (20 ft/s), with a bound of 0.8 m/s (2.6 ft/s). Where the main
may have opened in the stay, its height is given as a floor: at least 90 m (295 ft) with the second stop. Where the stay hides too much of a
canopy's leg, that rate is withheld as `track_gap`, as the drogue's is with the second stop. So it is where the descent shows one canopy, and a stay in
it may hide another.

A stop of a second or two does as much harm ([#2234](https://github.com/nrdptel/fusionspace-eridanus/issues/2234)). Take a flight under a drogue at 30 m/s (98 ft/s), then a main at 6 m/s (20 ft/s)
from 100 m (328 ft). It is logged 5 times a second in steps of 0.83 m (2.7 ft). Stop its sensor for 2 s from just over 2 s before the main opens. The main then read as opened at
161 m (528 ft), with no word that it may be off. Its rate read 8.8 m/s (29 ft/s) within 1.1 m/s (3.6 ft/s). It now reads 100 m (328 ft), as a floor, and 6.0 m/s (20 ft/s). A stop of 1.5 s just before another flight's landing read
its main as opened 23 s late. Both its rates are now withheld, and the reason names the stop.

**A reading that comes too early.** A drogue's rate may be nearer the [mark that tells the two canopies apart](#the-canopies) than the main's rate is. The log's steps or noise can then make the drogue look like the main,
seconds too soon, and a stop just after that can hide the real opening.

Take a drogue at 13 m/s (43 ft/s), then a main at 8 m/s (26 ft/s) from 150 m (492 ft). The mark is about 12.8 m/s (42 ft/s). The log has 20 samples a second in steps of 0.3048 m (1 ft). With a stop of 1 s begun 2.5 s
before the main opened, the main read as opened at 195.7 m (642 ft), with nothing said. So beside a stop or lost samples, HPR Sim now takes such an opening no sooner than 2.5 s after the rates first turn slow, not
counting the stop. It gives the height as a floor: here, at least 148.4 m (487 ft). If the log lands before then, the opening stays as first read.

This isn't fully closed. The 2.5 s wait runs from the first slow rate, not from the stop. If the drogue's rates first pass for the main's more than 2.5 s before a stop begins, the wait is already over. The opening can then still read too high, with nothing said.
Take a drogue at 8.1 m/s (27 ft/s), barely past the mark of 8 m/s (26 ft/s), and a main at 5 m/s (16 ft/s), logged as above. Without a stop, this log reads as one canopy. With a stop of 1 s begun 0.25 s before the main opened at 150 m (492 ft), it reads as opened at 174 m (571 ft).

**On the sample logs**, no truth stands beside the readings. The rules here and for
[a log that slows](#a-log-that-slows-before-its-top) took the records with an apogee from 590 to 574 when they were added, and those with
a liftoff from 549 to 533. Later rules moved both ([the counts now](#checked-against)).
Some of those may be sound flights: a light rocket near its top, or a barometer jolted at ignition. 

**What it leaves out.** A sensor that stays at one height for less than the time above isn't told from a top. Coarser steps
and fewer samples make that time longer, so they hide more. On a low flight that can be more than the bound. A sensor whose
value drifts by more than a step and 1 m (3.3 ft) in the stay isn't told either. Two more aren't told on a track with no zero, in a log that starts in the air or
whose climb begins within its first three samples. One sticks by the log's third sample, the other before the track has climbed by the
rise. Such a height reads as the pad, and the apogee low by it. On a zero, the logger's own or a word's, that is told only where the level stands more than
19.9 m (65 ft) from it. On the logger's own the jump off it must also be as fast as above. Nor is one always told that sticks
in the climb of a log whose first samples are bad too, or that takes a sample a second or fewer. An apogee, a landing or a liftoff can then pass its bound. Nor is a sound flight whose second motor is weak always told from one. Its climb all but
stops, then goes on more slowly than a coast, and its apogee is withheld.

<a id="a-slow-catch-up"></a>**A slow catch-up.** A sensor that lets go and [catches up](#a-sensor-that-catches-up) can still pass for a coast. The apogee then reads low past its bound, with no note.
Take 21,693 invented flights whose sensor stuck for 0.4 to 12 s in the climb. It then caught up at a steady 10 to 100 m/s (33 to 328 ft/s). Before the straight climb and the corner were asked for ([ADR-485][adr-485]), 2,283 of them
read low that way, and 134 still do. Most were logged too slowly: 102 once a second, and 25 two to 2.5 times a second. In the other seven the
sensor stuck within 0.7 s of liftoff. Steady catch-ups slower than 10 m/s (33 ft/s) weren't in that count.

A catch-up that isn't steady passes more often. Of 7,237 flights whose sensor caught up ever more slowly, as a leaking port does, 379 read low, where 431 did. A sensor that sticks twice
or more can read low too.

The questions cost some sound readings. Of the 21,693, 8,750 gave an apogee within its bound before, and 3,569 of those are now withheld. A flight with no fault seldom
loses its apogee: 1 of 13,927 did, and none of 9,990 with a second motor. A charge near the top cost 10 of 10,472 theirs. A flight with both a weak second motor and a canopy that opens in the climb
can show both marks.

A sensor that catches up before the top leaves the apogee right, but [the smoothed track](smoother.md) can overshoot it.
It did by about 350 m (1,150 ft) on an invented flight to 1,210 m (3,970 ft) whose track caught up at a speed of 200 m/s (656 ft/s) ([#2264](https://github.com/nrdptel/fusionspace-eridanus/issues/2264)).
These counts come from one-off runs that aren't in the repository, so no test reproduces them. No real flight with a known truth has checked these rules.

Noise can still hide a stay, and lost samples make it worse. An apogee can then read low past its bound, with no note. The louder the
noise, the more often. A sensor stuck within about 6 m (20 ft) and two steps of the pad's level, as read or as followed, can't be told from the pad and its noise. Nor can one that sticks higher, then reads back down to within that distance of the pad before it lets go. The apogee can then read low past its bound, with no note, and the top speed
can be far off, high or low. If the pad's level falls in the last few seconds before liftoff, the level followed can still be the old one.

On the way down, a stop isn't told where the drop that ends it is under 4.3 m (14 ft), in steps of 0.3048 m (1 ft), unless it outlasts the limit above or ends on the ground. In coarser steps or a slow log that is more. What it hides is
as small, but for a stop that ends on the ground (below). A log that writes each height several times hides a stop of up to twice as long as each lasts. One that lost samples as the
stop ended hides a stop of up to the limit above. Three more can pass untold. One is a sensor that drifts back to the right height over many samples. Another is one that
comes back higher than it stuck. The last is a stop in a log so slow that a fall covers the drop by the next sample.

Noise hides some stops too. Take 20,478 invented flights with a stop of 1 to 4 s, in loud noise. Its standard deviation is 0.5 to 1 m (1.6 to 3.3 ft). Of those, 14 read a canopy past its bound, where 218 did
before this rule. Eight of the 14 read the main's opening 0.8 to 1.6 s off, all but one of them late. None read it more than 20 m (66 ft) too high, where 87 did. One kind is left by name: a stop that begins 5.5 to 7.3 m (18 to 24 ft) up and lasts to
the ground. In such noise it can still read as the main. On an invented flight of that kind the drogue then read 12.1 m/s (40 ft/s) within 1.0 m/s (3.3 ft/s), with nothing said. The truth was 24.2 m/s (79 ft/s).

A gust can look like a stop, often just above the ground, where a small drop is enough. The rule then moves a sound reading. Of 10,552 invented flights in gusts, 6 that read nothing wrong before now read a canopy past its
bound. The worst read the drogue at 7.8 m/s (26 ft/s) within 0.8 m/s (3 ft/s), of a true 11.8 m/s (39 ft/s). It read the main's opening at 9 m (29 ft), of a true 158 m (519 ft). Another read the opening 33 m (107 ft)
too high. Another 50 rates that held are withheld there, on 44 flights. In these gusts every drogue's rate past its bound read too slow, which makes the descent look gentler than it was. With this rule or without it, about 2 in 100 flights in such gusts read a canopy past its bound.
Both kinds near the ground are [#2282](https://github.com/nrdptel/fusionspace-eridanus/issues/2282).

The rule was made on invented flights. An opening given as a floor can itself stand too high on them. On the sweeps behind these counts, after a stop in a quiet log it did so by up to 2.2 m (7.2 ft), and in loud noise by 3.5 m (11.5 ft).
Where a charge jolted the barometer as the main opened, one stood 11.7 m (38.4 ft) too high. Under a drogue about 1.6 times as fast as the main, the tests hold it to 7 m (23 ft).

The counts on the way down, for stops, noise and gusts, also come from one-off runs that aren't in the repository, so no test reproduces them. [ADR-461][adr-461] records the main ones. No real flight with a known truth has checked this rule.

The rule can also take a sound log for a stopped sensor's. Noise of 3 m (9.8 ft) or more can make such a drop. After a charge's jolt the main's opening is then most often given as a floor.
After a gust it is less often. A jolt can also move a canopy's rate past its bound, with this rule or without it ([#2281](https://github.com/nrdptel/fusionspace-eridanus/issues/2281)). A rocket that hung in a tree, in a log that then lost samples, can lose its canopies' rates.

A short stay in the coast can read the top speed high, as a fit takes the jump that ends it for a fast climb. Its bound grows with such a
jump. A bound wider than the speed itself can be a sign of it. Burnout is told
from the top speed's time, so it can come late past its bound.

A jump in
a gap that also lost samples can hide in the difference between the speeds either side. The mean descent can then read
slow, past its bound. A second
motor that lights in a gap, or just before it, leaves no trace where the gap also hides the top and part of the
fall. The top speed is then the first motor's, and the apogee may read low. Where the heights start only a
moment before a gap that holds liftoff and the first of two burns, the top speed can be the second motor's. A clock
that stops while samples are lost, or a time column that only counts the rows, leaves a short gap
or none. The track then climbs or falls faster than it did, and no reading can say so. A gap in the
accelerometer's own samples makes the top acceleration a floor, and withholds its burnout, only where it meets
the thrust ([the accelerometer](#the-accelerometer)). One in the coast could hide a second motor's
whole burn. The top acceleration and burnout are then the first motor's, and nothing says so.

<a id="two-canopies-left-as-one"></a>A log that slows to a sample every second or two just before landing holds little of a main that opens in the last five seconds or so. The
descent can then still read as one canopy, with the main's rate too fast. And a main that hangs above the mark for most of a
short drogue's leg counts with the drogue. The drogue's rate then reads low and the opening late, both past their bounds
([how often](#slow-logs-checked)). And one canopy that slows toward the ground, as in rising air, can read as two. Its mark is taken from its last 2 s.

An accelerometer can miss a motor's peak with no gap at all. Under 100 samples a second its top
is a floor. At 100 and over a very short peak can still fall between two samples. Over 607 bundled motors flown with drag and logged 100 times a second,
about 1 log in 500 to 750 did so
([an accelerometer sampled too seldom](#an-accelerometer-sampled-too-seldom)).

### When a reading is withheld

A withheld reading has a code and a sentence with the log's own numbers. Only the readings that
need what is missing go. A log that starts in the air on the logger's own altitude loses its
liftoff, and with it the flight time. It usually keeps its apogee, top speed and landing. There are 31
reasons:

| code | when | readings withheld |
|---|---|---|
| `too_short` | the track has fewer than 3 samples, or its top stands within the median's reach of its first 3; or the accelerometer has fewer than 3 before apogee | all; or the top acceleration, and burnout from the accelerometer |
| `no_climb` | the filtered track never climbs twice the allowance and a step above its start, or 3 m (9.8 ft) above the pad, or the allowance and a step if that is higher, or does so only by the log's first 3 samples; or, for landing, falls too little past its step and noise to time the descent | all, or landing |
| `starts_off_the_pad` | a track above the pad only by a mapping's or a column's word starts more than 19.9 m (65 ft) from its zero | all |
| `short_pad` | the first samples can't rule out a rocket already more than 2 m (6.6 ft) up, only the first 3 are within the allowance, or, with no zero, leave the pad further off than the rest of the apogee's bound, or can't be told from a coast's; or the log may start in the climb, with [a sensor that then stuck](#a-logs-first-samples) | On a track with a zero, the logger's own or a word's: liftoff, and a top speed at the log's start. On an RRC3's CSV that starts in the climb: liftoff. On any other track: all. On any track: all in some cases ([a log's first samples](#a-logs-first-samples) gives them), such as where the sensor may have stuck in the climb, or where the log's first 3 samples hold the pad and stand more than 19.9 m (65 ft) from the logger's own zero; and the top speed alone, where it moves by more than its bound without the first 3 or its fit holds a dip in the pad |
| `ends_before_landing` | the log ends before the track is back within the pad's allowance and stays down for a second; or an RRC3's file doesn't end at rest within its pad's error | landing, the flight time and each canopy's descent |
| `faster_than_free_fall` | the track comes down to the landing sample sooner after apogee than a fall from rest in vacuum could lose that height, $\sqrt{2h/g}$, allowing a step in $h$ and a sample for the apogee's time | landing, the flight time and each canopy's descent |
| `implausible_speed` | the top speed is above 4,000 m/s (13,120 ft/s), Debrief's ceiling | the top speed, and burnout from its time |
| `noisy_speed` | from liftoff to apogee the speed swings below zero by more than 20% of its top | the top speed, and burnout from its time |
| `transonic` | the top speed reaches 227.7 m/s (747 ft/s) | the top speed, and burnout from its time |
| `sampled_too_slowly` | the samples come further apart than 2 s; or, for the top speed, than 0.125 s over the climb; or, for the canopies, too far apart for 5 samples in the descent's fit, every 0.25 s for a 1 s fit | all; or the top speed and burnout from its time; or both canopies' descents |
| `sampled_too_fast` | the samples come more often than every 2 ms, 500 a second, the fastest rate the bounds were checked at | all, where the heights come that fast; where the accelerometer does, the top acceleration and burnout from it |
| `step_too_coarse` | the step is coarser than 10 m (33 ft) or 100 Pa; or so coarse for the descent near the ground that a fit holding four steps would span more than 10 s | all; or both canopies' descents |
| `slower_than_free_coast` | the track loses no more than twice its noise and step in the 4 s before its top | all |
| `disturbed_top` | the track falls more than twice its noise and step below a peak in the 4 s before its top, then climbs to that top; or, within a second either side, it climbs into its top faster than a coast and falls from it faster than a body at rest; or, where the log slows down by the top, its top lies above where the coast its faster samples show could end by more than the apogee's bound, or over 4 s after. A top a little past costs only a top speed or a canopy's rate read off it, and the main's opening where that rate can't be read | apogee, the top speed, landing, and the readings that need them |
| `disturbed_pad` | the track falls before the climb and climbs without resting; or an RRC3's file breaks [its maker's rule](#before-the-first-sample) | the top speed; liftoff with no pad before the fall; all on a short pad with no zero; all on such an RRC3's file |
| `clock_out_of_order` | the height track's clock doesn't increase; or the accelerometer's runs back | all; or the top acceleration, and burnout from the accelerometer |
| `no_height_track` | the log holds no altitude, pressure or GNSS altitude | all |
| `unstated_sensor` | the log's only height doesn't say whether a barometer or a GNSS receiver measured it | all |
| `receiver_lag` | the only height is a GNSS receiver's, whose filter lags a climb and overshoots its top | apogee, the top speed, and burnout from its time |
| `receiver_dropout` | the only height is a GNSS receiver's, whose fix drops out or lags at liftoff | liftoff, and the flight time |
| `needs` | the reading needs another that was withheld, such as landing on a GNSS track | as the sentence says |
| `bad_record` | the record breaks what every reader guarantees: tracks as long as their clocks, on finite times that increase. No file reader produces one; only a record built by hand in code can | all |
| `no_accelerometer` | the log has no accelerometer | the top acceleration; burnout comes from the top speed's time |
| `axis_unstated` | the log's accelerometers don't say which lies along the rocket's axis, such as a board's three axes or a table's column read by its header | the top acceleration; burnout comes from the top speed's time |
| `gravity_unstated` | the axial accelerometer's readings may or may not hold gravity's 1 g, and neither its family, nor its pad, nor its coast to apogee settles which, or they disagree, or only a coast at −1 g says | the top acceleration; burnout comes from the top speed's time |
| `direction_unstated` | which way up the axial accelerometer reads isn't settled: of its pad (about 1 g nose up, about −1 g nose down), its coast to apogee (below 0 by at least 0.75 g nose up, above it by at least 0.75 g nose down) and its thrust (the first span past the 2 g threshold to hold there for 0.5 s, unless a span the other way comes first), none says or two disagree; or, turned as they settle and gravity put back, the trace never passes the 2 g threshold from liftoff's earliest time to apogee, so shows no thrust | the top acceleration and burnout from the accelerometer; burnout comes from the top speed's time |
| `one_canopy` | the descent shows no drogue's leg: at the ground's density, its rate in the 2 s before the main's leg never passes the main's mark, 1.6 times the rate near the ground or 3 m/s (9.8 ft/s) more if that is more, or the descent before that leg doesn't fall, on median, faster than 1.4 times that rate. A drogue no faster than the mark reads as one canopy, whatever its ratio to the main, and so does a rocket under one canopy or none. Looking further back, as for [a main that opens slowly](#a-main-that-opens-slowly), finds no drogue either | the drogue's descent; the main's is read from apogee, the whole descent's |
| `down_above_the_pad` | the track comes back within the pad's allowance later than its fall would have brought it there: it rested on ground above the pad first, or the barometer drifted ([landing](#the-method)) | landing, the flight time and each canopy's descent |
| `track_gap` | the heights hold a gap that could have moved the reading past its bound: beside the track's top or the speed's peak, at or beside liftoff or landing, or within the time a rate or the flight time is taken over; or [the sensor stays at one height](#a-sensor-that-stays-at-one-height), or the log holds none of the climb; or [read twice](#the-height-track) it gives two top speeds; or a motor may have burned in one elsewhere in the climb, or the main may have opened in one, or a drogue's leg be hidden in one; or the accelerometer's own samples hold a gap the motor may have burned in ([A gap in the heights](#a-gap-in-the-heights)) | the apogee and all that needs it; or the top speed, and burnout from its time; or liftoff or landing, and what needs them; or a canopy's descent, the flight time; or the top acceleration |
| `lands_faster` | the track's last seconds before landing, 2 s or more, fall faster than the leg's rate and bound together, or from apogee than the steady speed of a fall that far and that long, by more than the noise and a step at either end: [a canopy that fails](#a-canopy-that-fails) near the ground, or rising air that held the rocket up before | the main's descent |
| `short_leg` | a leg of the descent loses no more than 3 m (9.8 ft) or a tenth of its top's height; or the whole descent loses too little, or falls too slowly near the ground, to time a leg by | that leg's descent; or both |

"All" means liftoff, apogee, the top speed and landing, with the flight time, burnout and each
canopy's descent that need them. The top acceleration is searched for up to apogee, so a reason
that withholds the apogee withholds it too. The exception is a log with no axial accelerometer,
which is said first (`no_accelerometer` or `axis_unstated`). A burnout the accelerometer can't give falls
back to the top speed's time, and carries the top speed's reason where that is withheld too.

An apogee within half a window of the log's end is read, but marked `is_floor`: the log may have
stopped before the rocket did. So is one whose [sensor stays at one height](#a-sensor-that-stays-at-one-height) to
the log's end. The top speed and the smoothed apogee are then floors too, with no
interval. Only a test's cut flight has checked this: no synthetic log ends on the climb.

## Two logs on one timeline

Each logger counts from a zero of its own, so two logs of one flight need their clocks lined up
before they can be read together. Every board in a stack leaves the pad at the same instant, so each
log's liftoff reading is the same moment on its own clock, the method
[Debrief](https://github.com/nrdptel/fusionspace-debrief) used (MIT; [its reasoning and the rules it
measured and deleted](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/debrief-flight-readings.md#two-recordings-of-one-flight)). The
offset is the second's liftoff less the first's:

$$\Delta t = t_{2} - t_{1}, \qquad B_{\Delta t} = B_{1} + B_{2},$$

with $t_{i}$ each log's [liftoff](#the-method) and $B_{i}$ its bound. $B_{\Delta t}$ is the most the
two errors can add to. Take from it what each bound holds for its pad's noise and error, about 0.14 s a log or more, and call the rest $B'$. The
90% interval runs from $\Delta t - 0.0498\,B'$ to $\Delta t + 0.0532\,B'$, and holds each pad's error whole beside that. The two shares are the 5% and 95% points of the error over the bound on
two-logger flights of their own ([ADR-257, calibrated intervals,](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md)
§1, and [ADR-312, two logs on one timeline](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0312-two-logs-on-one-timeline.md)).
A [gap in the heights](#a-gap-in-the-heights), a pad that drifted or a log's first samples may put one log's liftoff further off one way than the
other. The interval then runs at least from the earliest to the latest offset that the two liftoffs' own 90% intervals allow.

**A worked example, RocketPy's Prometheus flight.** The TeleMetrum reads liftoff at 0.23 s and the TeleMega at
0.15 s, each within 0.82 s. So $\Delta t$ = 0.15 − 0.23 = −0.08 s, within 1.64 s. The interval takes its shares of
1.34 s of that, as 0.15 s in each bound is for the pad's noise and error. The TeleMetrum's pad stands 0.47 m
(1.5 ft) above its zero, which may put its liftoff 0.07 s off, and the interval holds that whole. So it runs from
−0.08 − 0.0498 × 1.34 − 0.07 = −0.22 s to −0.08 + 0.0532 × 1.34 + 0.07 = 0.06 s. The command rounds outward, and
prints −0.22 to 0.07 s. Each
receiver's UTC second, taken where it ticks in its log, puts the TeleMega's clock less the
TeleMetrum's at −0.13 s. Over all 238 paired ticks that scatters from −0.24 to −0.03 s, and over the
72 at 100 samples a second from −0.15 to −0.11 s. A fixed difference between the receivers' delays
can't be seen. So this offset is about 0.05 s away, inside the interval. Both logs start at the boost, so an offset of zero would
miss by 0.13 s, against this offset's 0.05 s: a weak check, and one flight can't show the interval's
coverage.

**Checked against.** On two-logger synthetic flights
([their sets](synthetic-flights.md#two-loggers-and-stages)), every one of the 1,139 offsets given
stayed within its bound, by 0.14 of it at most, the error's median 0.03 s and its largest 0.20 s. A
log that starts too close to liftoff shows none, so its flight gives no offset: 0 of the 2,000. On the
two-logger sets A and B the interval made of the shares alone held the truth 372 of 410 and 407 of 441 times, passing
[the coverage test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md), and narrowed to 0.8, widened to 1.25 and shifted down it fails. The other 287 intervals are wider by what a drifted pad, a gap or a log's first
samples may add, and held all but 4 truths. All 33 offsets the 200
staged flights gave stayed within their bounds; there the interval missed none, so it is wider than
it need be on those flights ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/two-logs.md)).

**What it leaves out.** One number per pair: a clock running fast or slow isn't corrected, by about
15 ms over a 300 s flight at a crystal's 50 ppm. A board that wakes late or a log cut before liftoff
has no liftoff to line up by. Nothing checks that the logs are of one flight. Two boards can agree and both be
off by the same day's air, so the spread says how far apart they lie and no more. On one real pair
only ([evidence row G35](../evidence.md#g35)), and on no real staged flight
([evidence row G36](../evidence.md#g36)).

## Validation and limits

### Checked against

**The synthetic flights' tuning set.** [The synthetic flights](synthetic-flights.md) are flights
HPR Sim simulated, each with its truth and the log a simulated logger would write. Of the tuning
set's 200 flights, 171 carry a barometer; the other 29, a GNSS tracker's, give no reading by rule.
`cargo xtask synthetic` reads each of the 171 as its own logger wrote it. It then reads each
again 36 ways in all. They cover every rate from 500 to half a sample a second. They cover every
step from none to 10 m (33 ft) or 1 to 100 Pa. Last, it reads each cut 6 ways, as
loggers that record from launch write them. Each is 20 samples a second, in feet or in 10 Pa
steps. Each starts 0.3 s before liftoff, 0.1 s after, or 0.5 s after with the zero first.
Each flight that fires a charge is read again with [three larger transients](synthetic-flights.md#a-charge) at its first.
The 71 flights whose logger has an accelerometer are the AltOS-like and the IMU profiles. They are read
again with it at 500, 100 and 20 samples a second. The 500 Hz IMU profile's 38 are read once more with
its part set to ±8 g ([The acceleration](synthetic-flights.md#the-acceleration)). Some
tops then clip at the part's range and the rest don't. Every reading given stayed within its bound,
and the check fails the build if one doesn't. A floor holds while it is no more than its bound
above the truth. The largest share of its bound any error took, from the
[report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#readings-within-their-bounds)
and its JSON:

| reading | largest share (of the bound) | on the log | its error, against its bound |
|---|---:|---|---|
| liftoff | 0.526 | 500 samples a second, heights in 10 m (33 ft) steps | 1.21 s within 2.31 s |
| apogee height | 0.711 | 20 samples a second, heights with no step | −150 m (−492 ft) within 211 m (693 ft) |
| apogee time | 0.673 | its accelerometer at 500 samples a second | −0.54 s within 0.803 s |
| top speed | 0.485 | 20 samples a second, pressure in 100 Pa steps | 9.09 m/s (29.8 ft/s) within 18.8 m/s (61.7 ft/s) |
| landing | 0.532 | 100 samples a second, pressure in 100 Pa steps | −4.36 s within 8.19 s |
| flight time | 0.484 | 100 samples a second, pressure in 100 Pa steps | −5.03 s within 10.4 s |
| descent rate | 0.607 | 20 samples a second, heights with no step | −1.2 m/s (−3.94 ft/s) within 1.98 m/s (6.50 ft/s) |
| top acceleration | 0.69 | its accelerometer at 100 samples a second | −11.1 m/s² within 16 m/s² |
| burnout, from the speed's peak | 0.713 | 20 samples a second, pressure in 100 Pa steps | 0.941 s within 1.32 s |
| burnout, from the accelerometer | 0.357 | its accelerometer at 500 samples a second | −0.0328 s within 0.092 s |
| drogue rate | 0.682 | 20 samples a second, heights with no step | −0.935 m/s (−3.07 ft/s) within 1.37 m/s (4.5 ft/s) |
| main opening | 0.643 | 1 sample a second, heights in 10 m (33 ft) steps | 4.08 s within 6.33 s |
| main rate | 0.686 | 500 samples a second, heights with no step | −1.17 m/s (−3.84 ft/s) within 1.71 m/s (5.61 ft/s) |

The report also gives each reading's errors over every tuning flight and every log together. It
gives them beside the mean bound the readings stated
([Errors on the tuning set](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#errors-on-the-tuning-set)).
An error is the reading less the truth. Each error is held to its own reading's bound. That bound
differs from flight to flight and log to log, so the least or the most may pass the mean bound. The mean is for scale. A canopy's rates are compared with the truth over the span the reader chose,
its leg's ends. So an opening read early or late shows in the opening's error, not in the rates'.
A floor is counted apart, as it may lie any amount below the truth. A floor is a burnout from the
top speed, a top speed on a log cut on the climb (none in these sets), or a top acceleration that clipped, was sampled too seldom or whose thrust has no end on the channel. The least, the most and
the mean bound are to three figures, nearest. A mean is given to the decimal place of its largest
error's third figure, the digits every platform shares:

| reading | given readings | mean error | least | most | mean bound |
|---|---:|---:|---:|---:|---:|
| flight time | 6,269 | −0.9 s | −5.03 s | 3.55 s | 6.2 s |
| top acceleration | 214 | 0.4 m/s² | −11.1 m/s² | 12.4 m/s² | 14.5 m/s² |
| top acceleration, a floor | 200 | −7.6 m/s² | −75.8 m/s² | 11.6 m/s² | 16.5 m/s² |
| burnout, from the accelerometer | 373 | −0.04 s | −0.33 s | 0.0433 s | 0.877 s |
| burnout, a floor | 1,322 | −0.27 s | −1.64 s | 0.941 s | 1.3 s |
| drogue rate | 2,899 | 0.03 m/s (0.1 ft/s) | −1.62 m/s (−5.31 ft/s) | 1.29 m/s (4.23 ft/s) | 1.82 m/s (5.97 ft/s) |
| main opening | 2,899 | 0.71 s | −0.512 s | 4.72 s | 2.12 s |
| main rate | 5,555 | 0.03 m/s (0.10 ft/s) | −5.71 m/s (−18.7 ft/s) | 4.84 m/s (15.9 ft/s) | 1.69 m/s (5.54 ft/s) |

Burnout from the accelerometer lands within 0.33 s of the truth, to three figures, against a mean
bound of 0.877 s. Without it, the top speed's time comes 0.27 s before burnout on average, as a
speed's peak should. It ranges from 1.64 s before it to 0.941 s after, within its bound. The floor, that time
less its bound, about 1.3 s on average, lies earlier still. The main's opening is read late on
average, by 0.71 s. Its bound holds the time a canopy takes to slow the fall and half the fit,
and where the split and the walk differ, the time between them.

No tuning flight's true top acceleration reaches the range its own part clips at: the nearest comes
to 0.492 of it, the report says. So the 500 Hz IMU profile's 38 flights are logged once more with
the part's range set to ±8 g. The BMX160 and the MPU-6000 offer that full scale. Of the 38 flights' true tops, 28 reach
that range, and 10 don't. Of the 200 tops read as floors, 28 are clipped at the range, all on that
log, each a floor that holds. They lie furthest below their truth, by up to 75.9 m/s², as a floor may by any amount.
Another 120 are the AltOS-like profile's, whose files start by liftoff. 21 of its 33 flights' own logs start in the thrust, too late to
show that nothing higher came before, so [the accelerometer holds the thrust only in part](#the-accelerometer). Another 47 are read at 20 samples a second, [too seldom to be sure
of the motor's peak](#an-accelerometer-sampled-too-seldom). The other 5 are held flat at their top, all on
that profile's ADXL375-class part read at 20 Hz. That is consistent with its noise there,
19.8 mg by the synthetic flights' noise model, being under half its 49 mg step. So it writes
most of a thrust's plateau as one value. But no test pins a quiet part that reads as flat
([ADR-283][adr-283]).

At every rate from 5 to 500 samples a second, the main's opening was found on 64 tuning flights with a barometer, each within
its bound. On no log was a main named on a flight that opened one canopy or none. Those are
counted as none to read. On logs sampled once a second or slower, the
canopies are read only where coarse steps widen the descent's fit enough to hold 5 samples.
Elsewhere they are withheld, most as `sampled_too_slowly`. On logs of pressure alone, up to 38 of the 171
are `short_pad` at one sample a second and up to 116 at half a sample a second. Some are
`ends_before_landing` (up to 16 at half a sample a second). None is withheld `step_too_coarse`.

The same report counts each reading withheld, by reason. On the whole logs at 20 samples a second and faster, the top
speed is withheld as `transonic` on 115 to 118 of the 171 flights. At 5 samples a second and
slower, it is withheld as
`sampled_too_slowly` on all of them but the flights withheld whole, as `short_pad` or `step_too_coarse`. At half a sample a second, up to 16 flights end before their
landing is seen. The logs written again are read as tables a column mapping states, so their
heights are above the pad only by the mapping's word. Of the cuts, heights from 0.1 s after liftoff
withhold liftoff as `short_pad` on 122 flights. Heights from 0.5 s after, the zero first, withhold it on all
171. Both give the apogee on all 171, within its bound with the zero's possible error in it, at up
to 0.648 of it. A pressure has no zero set on the pad. So a pressure cut 0.1 s after liftoff withholds every
reading on 153 of the 171, and one cut 0.5 s after on 170. A pressure cut from 0.3 s before liftoff does so on none.
Slow pressures lose the most to [the log's first samples](#a-logs-first-samples), as three of them are a long stretch of the pad.
Every reading is withheld as `short_pad` on 32 to 38 flights at one sample a second. At one every 2 s it is 111 to 116. A `disturbed_top` is
found only on the logs with a large transient: all 153 with the 821 m (2,694 ft) swing and 88 with the 2 Hz ring. No tuning flight is withheld as
`slower_than_free_coast`.

The tuning set shows the bounds hold on the flights they were tuned on. It doesn't show how often
they would hold on others, nor on real logs. The flights are HPR Sim's own, with a noise model
taken from datasheets and a few public logs ([Synthetic flights](synthetic-flights.md#in-short)).

**An invented flight.** The file
[`synthetic-pnut.pf2`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/synthetic-pnut.pf2)
holds a flight made up for the tests. It sits on the pad for half a second, then accelerates at
50 m/s² for 1.6 s and coasts with no drag. It falls from rest to 25 m/s (82 ft/s). It descends at 25 m/s (82 ft/s) to
150 m (492 ft) and at 6 m/s (20 ft/s) to the ground. It is written as a Pnut writes one, rounded to whole feet and
feet per second. It has an ejection pulse of the public log's shape a second after apogee. Every
reading is known in closed form. The
[tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-flightdata/src/synthetic.rs)
hold each within its stated bound, and within a tighter one worked out beside it for this log
([evidence row G10](../evidence.md#g10)):

| reading | true | HPR Sim reads off the log | its bound | the test's tighter bound |
|---|---|---|---:|---|
| liftoff | 0.50 s | 0.80 s | 0.96 s | from 0.50 s to 0.814 s, once the rocket has climbed 2 m (6.6 ft), a foot and the half foot that rounds it up |
| apogee | 390.31 m (1,280.5 ft) | 390.1 m (1,280 ft) | 31.9 m (105 ft) | 0.23 m (0.75 ft): half a foot of rounding and the median's 0.077 m (0.25 ft) |
| apogee time | 10.258 s | 10.275 s | 0.88 s | one sample, 0.05 s: the middle of the flat run at the top |
| top speed | 80.0 m/s (262 ft/s) at 2.10 s | 78.3 m/s (257 ft/s) at 2.20 s | 20.6 m/s (68 ft/s) | no higher than the truth, and no lower by more than the fit's cut across burnout, 3.7 m/s (12 ft/s), and half a foot a second |
| landing | 46.14 s, touchdown | 45.80 s | 2.11 s | up to 0.38 s early: 2 m (6.6 ft) at 6 m/s (20 ft/s) is 0.33 s, and a sample more |
| flight time | 45.64 s | 45.00 s | 3.06 s | follows from liftoff and landing |
| mean descent rate | 10.93 m/s (35.9 ft/s) over HPR Sim's span, 10.275 s to 45.80 s | 10.92 m/s (35.8 ft/s) | 2.1 m/s (6.9 ft/s) | the two heights' bounds over the span |
| burnout | 2.10 s | no sooner than 0.88 s: the top speed's time, 2.20 s, less its bound | 1.32 s | none tighter: a floor, no more than its bound after the truth |
| drogue rate | 21.74 m/s (71.3 ft/s) over HPR Sim's span, 10.275 s to 21.40 s, the fall from rest at apogee in it | 21.7 m/s (71 ft/s) | 2.2 m/s (7.2 ft/s) | the two heights' bounds over the span |
| main opening | 21.14 s, 150 m (492 ft) up | 21.40 s, 148.4 m (487 ft) up | 1.06 s | on this log, whose drogue falls far faster than the mark: no sooner than the truth, and no later by more than half the 1 s fit and a sample, 0.55 s |
| main rate | 6.0 m/s (20 ft/s) | 6.0 m/s (20 ft/s) | 0.8 m/s (2.6 ft/s) | the two heights' bounds over the span |

The middle of the flat run at the top falls between two samples here, so the apogee time is
10.275 s. [`hpr analyze`](../cli.md#hpr-analyze) prints times to two decimals, as 10.28 s and
9.47 s after liftoff. The first sample of the flat run at the top would read the apogee over 0.2 s
early. A test shows that too, so the rule of taking the run's middle is pinned. The log's highest
sample is the pulse's, 400.5 m (1,314 ft). The Hampel filter keeps it, and the median sets it
aside; a test holds both.

**A real flight.** Debrief ships a public PerfectFlite Pnut log, trimmed from a publicly shared
flight. Its terms upstream are unclear, so it isn't committed here, and CI doesn't have it. Where
it has been fetched (`cargo xtask refs fetch`), a
[test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/cli.rs) reads it. The test
holds the apogee above the altimeter's zero, the highest sample, the pad, and each reading with
its bound:

| | the altimeter states | HPR Sim reads |
|---|---|---|
| apogee | 1,009 ft above the pad | 1,010 ft (307.8 m) above the altimeter's zero, within 26.0 m (85 ft): the log holds too little of the pad to place it better |
| highest sample | | 1,028 ft above the zero, the ejection pulse, set aside |
| top speed | | 264 ft/s (80.4 m/s), within 29.7 m/s (98 ft/s), derived from the heights |
| liftoff | | 0.40 s, within 0.94 s |
| landing | | 72.75 s, within 2.84 s |

The altimeter's apogee comes from the same pressure trace. So the agreement shows that HPR Sim
reads the trace as the altimeter does, not that either is the true height. A Featherweight Raven
flew on the same flight, and Debrief reports it agreeing at about 1,009 ft.

**The sample logs.** `cargo xtask logs` takes the readings from every record the project's sample
logs hold. Those are other flyers' files kept outside the repository. The command counts each reading given or
withheld, by logger family and by reason
([the survey's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/log-import.md#readings)).
Of the 1,058 records, summed over the report's families, an apogee is given from 582, liftoff from
506 and the top speed from 319. Landing is given from 462, the flight time from 372 and burnout
from 399. The top acceleration is given from 155, the drogue's descent from 280 and the main's
from 426. Each of the 31
reasons has a case. For 26, the case is the first file the survey withholds a reading of for it, by an
anonymous id. For the five that none of
the sample logs triggers (`bad_record`, `faster_than_free_fall`, `implausible_speed`, `starts_off_the_pad` and
`step_too_coarse`), the case is an invented file under
[`validation/fixtures/logs/readings/`](https://github.com/nrdptel/fusionspace-eridanus/tree/main/validation/fixtures/logs/readings).
A test reads it to its reason. The invented fall, for one, drops at 15 m/s (49 ft/s) for 3 s
after apogee, then at 300 m/s (984 ft/s) to the ground. These counts show what each logger can give. They don't show how
right a reading is: none of the sample logs has a truth beside it.

Four reasons stand out. The top speed is withheld as `transonic` on 201 records: many of these
flights are fast. Liftoff is withheld as `short_pad` on 182, 86 of them from loggers whose files
start close to liftoff. Those are 50 of 51 RRC3 CSV records and 36 of 44 Eggtimer CSV records. And the
apogee, top speed and landing are withheld as `disturbed_top` on 77. The top speed is withheld as
`disturbed_pad` on 11, liftoff on 5. A gap, or [a sensor that stays at one height](#a-sensor-that-stays-at-one-height), withholds the apogee
of 16, liftoff of 16 and the top speed of 24. Landing on ground above the pad withholds
the landing of 2.

The new readings' reasons follow the loggers. The top acceleration is withheld as `no_accelerometer`
on 682 records, 17 of them the AltOS files above. It is withheld as
`axis_unstated` on 136, whose boards or tables don't say which accelerometer lies along the rocket.
It is withheld as `gravity_unstated` on 10, and as `direction_unstated` on 8. On one, the coast reads near +1 g, nose down, against a pad and a thrust that say nose up. On
the others the pad says nothing. Their thrust says nothing either, or speaks alone in a log whose liftoff is withheld. The drogue's descent is withheld
as `short_leg` on 12, and as `one_canopy` on 155, where the descent showed no drogue's leg. The main's is withheld
as `lands_faster` on 25. With no
truth beside the logs, that doesn't say how each rocket came down.

<a id="slow-logs-checked"></a>**Slow logs, slow openings and clock jumps.** These rules ([ADR-478][adr-478]) were set on invented flights. They were then counted on others kept apart, from seeds
and sizes written down first. Each flight has drag and one motor. Its noise is up to 0.3 m (1 ft), one standard deviation, and its steps up to 1 m (3.3 ft). The kept flights:

| invented logs, and what is counted | logs | logs before | logs now |
|---|---:|---:|---:|
| A logger that drops to between a half and a twentieth of its rate, 0.2 to 3 s after the top: read as one canopy | 6,836 | 582 | 0 |
| One that does so for 2 to 20 s anywhere in the descent: read as one canopy | 6,839 | 713 | 117 |
| A main that hangs at 0.9 to 1.6 times the mark for 1 to 8 s: the drogue's rate past its bound | 6,160 | 1,320 | 235 |
| The same: the opening's time past its bound | 6,160 | 5,783 | 3,756 |
| A main that swings about the mark for 2 to 8 s: read as one canopy | 6,295 | 256 | 10 |
| The same: the drogue's rate past its bound | 6,295 | 738 | 36 |
| The same: the opening's time past its bound | 6,295 | 5,304 | 2,628 |
| A clock that jumps by 0.3 to 60 s within 25 s of the top, at 0.5 to 20 samples a second: the time to the top past its bound | 8,920 | 6 | 0 |
| The same: the flight time past its bound | 8,920 | 22 | 0 |
| The same: the mean descent past its bound | 8,920 | 16 | 0 |
| A log that starts 0.5 to 9 s before the top, as a pressure, a height above sea level or above the ground, a `.pf2` or an AltOS telemetry CSV: an apogee past its bound | 11,015 | 0 | 0 |

No flight went from two canopies to one, and one that slows for a stretch went from two to a rate withheld. The 117 that still read as one did before too. Their mains open
[just before landing](#two-canopies-left-as-one), 4.0 to 5.3 s before it on all but one, with a sample every second or two there. The 10 swinging mains that still read as one did before too. They swing every 2.2 to 2.7 s. No reading changed by a digit in 7,127 flights at one rate throughout, whose mains open at once, nor in 7,444 whose drogues fall at 0.8 to 1.3 times the mark.

The opening's time is still past its bound on more than half of the mains that hang near the mark, and on 4 in 10 of those that swing. The bound mostly allows only for
[the time an open canopy takes to slow](#what-it-leaves-out), not for a main that opens over seconds. The clock's rule withholds 71 more of 6,704 times to the top, 75 more of 4,449 flight times and 64 more of
5,511 mean descents. Of the 11,015 logs that start near the top, 2,449 give an apogee, all on the logger's own zero. The rest show too little climb, start too far off the pad's level, are in steps too coarse, or have no zero.
No flight here has a drifting pad or a stuck sensor. Tests check those rules, on invented flights they were set on.
These counts come from one-off runs that aren't in the repository, so no test reproduces them. No real flight with a known truth has checked these rules.

### What it leaves out

- **The day's air.** A logger's height is its own conversion of the pressure, which assumes a
  standard atmosphere. On a warm day a barometric altimeter reads low, 6.5% on a day 20 K warmer
  than standard ([Atmosphere](atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads)).
  Unless you give the pad's temperature, HPR Sim doesn't correct it. It widens the bound by 6.92% of
  the height instead, which covers air up to 15 K from standard. On a day further off, a height can pass its bound. Where the log
  records the pad's temperature and its height above sea level (from its pressure, an altitude
  above sea level, or a stated ground elevation), `hpr analyze` notes such a day with its size,
  and leaves the bound as it is ([A day past 15 K](#a-day-past-15-k)).
- **Loggers unlike the tuning set's.** The bounds hold on the tuning set's
  [six simulated logger profiles](synthetic-flights.md#the-loggers), at their noise. A logger
  noisier than they are, or a rocket slower off the pad than 2 g, can be read outside its bound.
  Nor does the pad's error budget noise that sits to one side for most of a pad longer than $2x$
  ([above](#the-pad-and-the-climb)) and then swings by more than the allowance at liftoff.
- **More than two bad samples at a log's start,** or a bad one after its third. A dip that starts within the first three samples and lasts
  through liftoff can also read a wrong pad.
- **A log that starts below its pad.** A pressure pulse can hold a log's first second or more below the level it then rests
  at. At a slow rate it can hold a second or two soon after the start. The step up to the pad looks like a climb there, so the lower level is taken for the pad. The apogee then reads high by the step,
  and liftoff can read early. A pad that dips just after the start, then rests above where it began, reads liftoff early the same way.
- **A long wait on the pad under a falling pressure.** The height drifts up as the pressure falls, so liftoff can read minutes or
  hours early ([#2248](https://github.com/nrdptel/fusionspace-eridanus/issues/2248)). Its bound reaches the true liftoff where the
  drift is no faster than 0.015 m/s (0.05 ft/s). Past that rate it may not: 20 m (66 ft) in 5 minutes read liftoff 4 minutes early,
  with a bound of about one.
- **A log that starts between two motors' burns.** Its top speed is the second motor's, though the rocket may have gone faster
  on the first. Looking for a slowing before the peak would tell such a log, but it withheld the top speed of
  more of the sample logs.
- **A pad that moves within the log's first three samples** and stays there until liftoff. The first one or two then look like bad ones.
  Every height is then off by the move, which can be past its bound.
- **A barometer outside 0 to 50 °C (32 to 122 °F).** The gain in the bounds, 0.25% of the pressure's change from the
  pad, is twice what an MS5607's datasheet makes of that range. For −20 to 85 °C the datasheet makes it a quarter more than the bounds do. A bay
  that cold or hot could read a top 3 km (1.9 mi) up another 2.4 m (8 ft) off, against a bound of over 200 m (656 ft)
  there. With [the day's air given](#with-the-days-air-given) the bound is narrower, so the same 2.4 m (8 ft) takes a larger share of it.
- **Rockets slow off the pad.** The liftoff bound and the pad's error assume at least 2 g off the
  pad. A rocket slower than that is read later than its liftoff bound. It may already be further
  up, when a log starts, than its pad's error allows.
- **A noisy log that starts in the coast.** With 2 m (6.6 ft) of noise at 10 samples a second, noise alone can pass for a climb.
  A top speed can then read low, past its bound.
- **Fast flights' top speeds.** The top speed is withheld from 227.7 m/s (747 ft/s), and so is a
  burnout taken from its time where no accelerometer gives one. The heights
  aren't checked for the port's error near the speed of sound. The apogee, read near the top where
  the rocket is slow, stays within its bound on the tuning set, whose fastest flight reaches Mach
  1.11.
- **Noise of the whole allowance, at the pad and again at the top.** Take noise nearly 2 m (6.6 ft) high all along the pad
  and as low again over the top. On a day as warm as the bound allows for, it can read an apogee a little further below
  the true one than its bound reaches. Noise like that
  would have to last through both medians, one on the pad and one at the top.
- **A hop whose motor burns out inside the stay.** The pad's error takes the rocket to be still
  speeding up through the stay. A hop whose apogee is under about 25 m (82 ft) may already be coasting there. It is then further up than that error
  allows, so its apogee can read low, past its bound. That was reasoned, not measured.
- **A short stay on the pad.** The climb's first rise counts toward a rest, so a short stay on
  the pad after a carry down is read as a pulse from the higher level. After a 30 m (98 ft) carry
  and before a 4 g climb, that is up to 0.2 s from the stay's first sample to its last at 20
  samples a second (0.15 s on a pressure track), up to 0.35 s with the pad's noise 2.3 m
  (7.5 ft) either side, two samples at 5 and at 3.3 a second, and one at 2.5. The apogee then reads low by
  the drop, past its bound on a 98 m (322 ft) flight at 20 samples a second for a drop of more
  than about 10 m (33 ft).
- **Wide pulses.** A pulse wider than half the median's window passes it. The bounds were held on what
  [a charge](synthetic-flights.md#a-charge) does on the synthetic flights: a pulse shaped like the public Pnut
  log's and scaled by 0 to 2, and a dip of up to 3.4 kPa for 0.05 to 0.10 s. They were also held on the three largest transients seen on
  public logs. A wider or taller one isn't covered.
- **The deployments, the Mach number and dynamic pressure.** The main's opening is read from the
  descent's rate, not from a deployment the log records, and the drogue's leg is read from apogee.
  The Mach number and dynamic pressure aren't read: they need the speed and the air all along the
  climb, which the readings don't reconstruct.
- **A canopy's filling time.** The opening's bound holds the time an open canopy takes to slow the
  fall, not the time it takes to [fill](../glossary.md#inflation-and-filling-time). The synthetic
  flights open each canopy at once, so a main that fills slowly can be read later than its bound
  ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)). Only where its rate hangs [near the
  mark](#a-main-that-opens-slowly) for longer than a fit and a median blur does the bound reach back over that time.
- **A fall under no canopy.** A rocket that came down under no canopy mostly has its fall read as one
  canopy's `main_descent`: the rate alone doesn't tell a canopy from none. That rate is a mean, far under how fast the rocket
  lands. The tuning set's flights
  of Cavour, a design with no parachute, read that way too
  ([#780](https://github.com/nrdptel/fusionspace-eridanus/issues/780)).
- **A canopy that fails late, or by little.** A failure in the last 2 s or so before landing can pass. So can an earlier one in a
  log written less often than every 2 s near the ground. So can one the noise can hide.
  In steps of 0.3048 m (1 ft), over the last 5 s, that is a landing less than about 1.3 m/s (4.3 ft/s) past what the bound
  allows. Over the last 2 s it is 3.3 m/s (10.8 ft/s). The rate then given is the leg's mean, which reads slow, the flattering side.
- **A descent from far above the tropopause.** The scaling to the ground's density slows a rate read
  high up and never quickens it. The exception is about 1% in a surface inversion ([The
  canopies](#the-canopies)). This holds while the density from the pad up falls no faster than $\exp(-h/H)$.
  Through the troposphere it falls slower, as its scale height is at least 7,289 m (23,914 ft).
  Above it, about 11 km (36,000 ft) up, the scale height is about 6,340 m (20,800 ft). On a day 15 K
  cold it is 5,903 m (19,367 ft). From a pad at sea level, the 1976 standard atmosphere's density
  stays above $\exp(-h/H)$ to 34.6 km (113,500 ft) up. On a day 15 K cold it does so only to 21.3 km
  (69,900 ft). From a pad 1,500 m (4,921 ft) up, the limits are 28.3 km (92,800 ft) and 17.7 km
  (58,100 ft) above it, each rounded down. A canopy from higher could read faster than it falls near the ground,
  and one canopy as two. The heights are the standard's geopotential heights, a little less than a
  height measured straight up, which puts the limits low, not high. The tuning set's apogees reach
  4,310 m (14,140 ft), so it can't show this.
- **More than one burn.** An air start's or a sustainer's second burn is searched for the top. But
  the tuning set's ten designs each fly one motor in one stage, so its bound isn't checked on one.
  Burnout then comes from the speed's peak, a floor. A second burn that holds past 2 g for less
  than 0.5 s is taken for a shock. So its top is missed and burnout is the first burn's end. A shock
  that holds there longer reads as a burn. Where liftoff is withheld, a knock on the pad wider than
  the cleaning takes out joins the burn. The knock can be taken for the top
  ([#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789)). A part that reads above zero
  all through the coast, as a part that zeroed off its pad's level can, never ends its burn. So its
  top is searched to apogee and given as a floor, and its burnout comes from the speed's peak.
- **Noise that runs from sample to sample.** Averaging $n$ samples cuts the noise by $\sqrt n$ only
  where each sample's noise is its own. A part whose noise runs on, as its own low-pass
  filter or a slow drift makes it, keeps more of it through the average. So $N$ comes out too
  small and burnout's bound too narrow. The synthetic flights draw each sample's noise apart, so
  they can't show this ([#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787)).
- **Clipping at the high-g part's range.** Clipping at a part's range is held on the tuning set
  only on the low-g IMU part set to ±8 g, where 28 tops clip. No tuning flight's true top reaches
  its own part's range, ±32 g or ±180 g ([the loggers](synthetic-flights.md#the-loggers)). So a high-g part's top clipped at its
  range is held only by the unit tests. A clipped top is a floor either way.
- **The coast's witness.** It assumes the drag in the last second before apogee's earliest time is
  under 0.25 g. A rocket still fast at apogee, arcing over, reads its drag there. The witness then
  says nothing or, past 0.75 g, can disagree with a family's word and withhold the top
  acceleration ([ADR-283][adr-283]). Alone at −1 g it settles nothing
  ([#806](https://github.com/nrdptel/fusionspace-eridanus/issues/806)). Alone at 0 it settles gravity only where the
  trace stays near 0 to apogee ([#1131](https://github.com/nrdptel/fusionspace-eridanus/issues/1131)). Only a motor that pushes about as hard as gravity right up to
  the apogee's reading could still pass, and the top would then read 1 g low.
- **A board's three axes.** A log whose accelerometers don't say which lies along the rocket gives
  no top acceleration (`axis_unstated`), and its burnout comes from the top speed's time. The
  axes' magnitude could give a top acceleration, but not burnout, as it never falls below zero
  ([#781](https://github.com/nrdptel/fusionspace-eridanus/issues/781)).
- **Intervals.** A bound is a worst case held on the tuning set, not a 90% interval with a tested
  chance of holding the truth. Twelve readings state one too, a floor a lower end in its place
  ([The 90% intervals](#the-90-intervals)).
- **A GNSS track.** A log whose only height is a GNSS receiver's gives no reading. The
  receiver's lag and overshoot aren't modeled, so no bound can be stated for it.
- **Disturbed tops, both ways.** Some bumps come less than about a second after apogee, before the
  track has fallen past its noise and step. Such a bump can't be told from the top unless it is a
  spike. The bump's
  time may pass the apogee's time bound. A transient that only climbs in fast, or only falls out
  fast, is read as the top. That is because an early parachute and a charge make those shapes
  on a good top. A spike that climbs in no faster than a coast is read as the apogee, however high it stands. The other way, a brief dip in the coast in the last 4 s before the top
  withholds a good apogee. How many of the sample logs' tops withheld for a dip are good isn't measured
  ([#762](https://github.com/nrdptel/fusionspace-eridanus/issues/762)). Every
  transient the bounds are held on climbs in faster than that, so the limit is worked out, not measured. It is at most
  $g\,\Delta^2$ plus twice the noise and step in the spike's last second, 16.42 m (53.9 ft) at 20 Hz on a PerfectFlite.
  No public or sample log shows a slower one.

### Warnings that name an issue

Eight known issues bear on the readings off the height track, five on the accelerometer's top
acceleration and burnout, and three on the synthetic logs the intervals were judged on.
A log that meets one gets a warning naming it. They give seventeen warnings, because #774 gives
two: the top speed's and the apogee time's. A warning withdraws nothing. It says which reading to trust less, and which way
it may lean where the issue's evidence gives a side. A lean no issue records still goes unsaid.

`hpr analyze` prints them after the readings, each starting `warning: readings, issue`. `--json`
holds them as `reading_issues`, each with the readings it bears on as `bears_on`. `hpr compare`
and `hpr fit` print the ones that bear on the readings they show. The comparison's rows hold the
apogee's height and the top acceleration with their intervals, and burnout with neither an
interval nor a lower end; the fit's readings are liftoff and the apogee, with their bounds and no
interval. The library gives them as `Readings::issues`, and Python as
`FlightLog.readings()["issues"]`.

| Issue | What it says | When it warns | Bears on |
|---|---|---|---|
| [#701](https://github.com/nrdptel/fusionspace-eridanus/issues/701) | The heights are the altitude the log's record holds, and nothing checks it against the height a logged pressure gives. Public logs' height columns have read above their own pressure's height. A pad reading taken off inside the logger can carry a step | The track is the record's own altitude or an altitude channel, not a pressure turned into a height here | The apogee's height, the top speed, every descent rate, the main's opening |
| [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725) | The intervals and lower ends were fitted and judged on synthetic loggers whose noise was drawn from datasheets and a few public logs. No synthetic log has been compared as a whole with real logs of its family. A real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says | Every interval and lower end | Those intervals and lower ends |
| [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774) | The top speed's fit cuts a peak, by more the harder the boost and the drag, so the top reads low. The true top may have passed [the transonic cut](#each-reading) with the reading still given | A top speed within its bound of 227.7 m/s (747 ft/s), the speed from which the readings withhold one | The top speed |
| [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774) | The apogee time's bound counts the track's noise once, where the other bounds count it at both ends. It may be too narrow | Every apogee time | The apogee's time and its interval. The mean descent rate, whose bound carries the time's |
| [#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779) | The opening's bound takes the canopy as full the moment it opens. A real canopy takes time to stretch its lines and fill, so the main may have opened earlier than the bound allows, and higher | Every main opening | The main's opening |
| [#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787) | Burnout's bound takes the noise of the averaged trace as the samples' noise over the square root of the samples averaged. That holds only where each sample's noise is its own. Noise that runs from sample to sample, through a part's own filter or a slow drift, keeps more of itself through the average, so the bound may be too narrow | Burnout read off the accelerometer | Burnout and its interval |
| [#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789) | A burn is told from a shock by whether its acceleration holds past 2 g for 0.5 s in all, a line set on logs with no truth. A short second burn can be taken for a shock, its top missed and burnout read at the first burn's end. A long shock can read as a burn and be taken for the top | The accelerometer's trace rises past 2 g again before apogee after its running mean falls through zero (below) | The top acceleration and burnout, with their intervals and lower ends |
| [#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805) | A drogue no faster than [the mark](#the-canopies) reads as one canopy. The rate given is then the whole descent's, higher than the main's own, and its bound may not reach the main's true rate | A descent read as one canopy's | The main's descent rate |
| [#872](https://github.com/nrdptel/fusionspace-eridanus/issues/872) | The top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02. Flight logs show steady port errors several times that. On public flights with an accelerometer to check against, the barometer's top read high | Every top speed | The top speed |
| [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958) | The synthetic barometers draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz. The fast correlated term fitted to that is drawn on every synthetic logger, and how that moves the intervals isn't measured | Every interval and lower end of a reading off a barometric track: the logger's barometric altitude, a pressure turned into heights here, or an altitude channel | Those intervals and lower ends |
| [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052) | The 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone. No real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them. A real logger's port, noise or day's air may make them miss more often than they say. On synthetic days over 10 K warmer than standard, more than 1 true apogee height in 5 lay above, and more than 1 top speed and 1 mean descent rate in 5 ([the counts](#the-90-intervals)). Given the day's temperature that lean goes. Without it the bounds hold to 15 K | Each of those intervals | Those seven intervals |
| [#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056) | The apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger. On the synthetic Eggtimer and AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on others earlier | Every apogee time's interval | The apogee time's interval |
| [#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062) | The 90% intervals of liftoff, landing and the flight time lean by logger too. On some loggers an interval holds less than it says | Each of those intervals | Those three intervals |
| [#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070) | The top acceleration's 90% interval is fitted on the synthetic AltOS logs, whose accelerometer's scale is off by up to 10%, so on a closer part it is wider than it needs to be, and on a part further off it is too narrow ([the counts](#the-90-intervals)). Burnout's interval, a clipped top's lower end and a burnout floor's [lower end](#a-floors-lower-end) lean by logger or design, so on some each holds less than it says | Every interval and lower end of the top acceleration and burnout. A log with no accelerometer and a top speed read gets it once, on the lower end of burnout's floor from the speed's peak | Those intervals and lower ends |
| [#1281](https://github.com/nrdptel/fusionspace-eridanus/issues/1281) | A barometer's port error reads the top speed high and a vented bay's lag reads it low. Which of the two a log's climb shows isn't known. A logger that smooths its own heights reads it low too, past its bound with a lag of 1 s | Every top speed | The top speed |
| [#1829](https://github.com/nrdptel/fusionspace-eridanus/issues/1829) | The top acceleration's bound takes the part's scale error as a tenth of the reading, the ADXL375's ±10% sensitivity. That 10% is a share of the truth, so a part 10% low errs by 0.111 of its reading, and the term covers a part up to 9.1% low. By the issue's hand estimate, a quiet part 10% low under a true 50 g top reads 441.3 m/s² (1,448 ft/s²), and the reading plus its bound comes to about 488.6 m/s² (1,603 ft/s²), 0.35% under the truth: the flattering side for a load. The bound's other terms have covered it so far, and no flight has shown such a miss | Every top acceleration | The top acceleration |
| [#1936](https://github.com/nrdptel/fusionspace-eridanus/issues/1936) | With liftoff withheld, the accelerometer is searched from the log's first sample, and a trace that passes 2 g in one span alone before apogee has that span taken as the burn. On a log that starts in the coast it can be a charge's or a canopy's shock, read as the top and the burn's end. Which way they lean isn't known | Liftoff withheld and one span past 2 g (below) | The top acceleration and burnout, with their intervals and lower ends |

A warning bears on its own reading and on the readings built from it. The mean descent rate's
bound carries the apogee's bounds and the pad's error. A canopy's leg that starts at the apogee
is measured from the apogee's own sample. A height above the pad stands on the pad.

Ten of the seventeen warnings print on every reading of their kind, because no log can show
the condition is absent. A record doesn't say how fast its canopy filled, how its port reads, how its logger's
accelerometer leans or how far off its scale is, how its noise differs from the synthetic
loggers', or whether its readings would pass a truth taken apart from the log. The other seven
have a condition the log does show:

- **The record's own heights** ([#701](https://github.com/nrdptel/fusionspace-eridanus/issues/701)). A log read from its pressure channel is turned into
  heights here and gets no warning. A record can't say whether its altitude is the logger's own
  column or its reader's conversion of a pressure, so every record's own altitude warns.
- **Near the transonic cut** ([#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774)). The top speed plus its bound reaches 227.7 m/s
  (747 ft/s). Where the bound holds, a true top past the cut leaves the reading within its bound
  of the cut. The issue estimates how far the fit cuts a peak: for example, about 20 m/s
  (66 ft/s) on a 30 g boost with 13 g of drag.
- **One canopy** ([#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805)). The warning is on a descent the readings took as one canopy's
  (`one_canopy`). A descent read as two canopies' gets none.
- **Burnout off the accelerometer** ([#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787)).
  Burnout from the speed's peak, a floor, averages no accelerometer trace and gets none.
- **A barometer's readings** ([#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958)). A reading off a GNSS receiver's or an
  accelerometer's track gets none.
- **More than one span past 2 g** ([#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789)).
  A span starts where the accelerometer's trace, cleaned of spikes
  ([the accelerometer](#the-accelerometer)), passes 2 g. It ends where the trace's running mean
  next falls through zero. The warning prints when the trace holds more than one span from
  liftoff's earliest time to apogee. Only then do the readings have a burn to tell from a shock.
  A trace whose acceleration rises past 2 g once gets none, nor one whose other pulse the spike
  filter takes out, as it does a charge's 30 ms shock. The count is the accelerometer's `spans`
  in the library, and `method.accelerometer.spans` in `hpr analyze --json`.
- **One span past 2 g with liftoff withheld**
  ([#1936](https://github.com/nrdptel/fusionspace-eridanus/issues/1936)). A log that starts in
  the climb or the coast has no liftoff read, and the accelerometer is searched from its first
  sample. Where the trace then holds one span past 2 g, that span is taken as the burn, as it is
  on any log, but on a log that starts in the coast it can be a shock. A log whose liftoff is read
  gets none, nor one with more than one span, which warns of #789 instead.

The choices are recorded in
[the decision on the height track's warnings](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0417-m10-2b11-the-height-tracks-readings-warnings.md)
and [the accelerometer's](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0418-m10-2b12-in-three-and-the-accelerometers-warnings.md).
The sign each issue's evidence gives is in
[the flattering-side sort](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flattering-side-sort.md).

## Tests and references

### Tests

- `hpr_flightdata::readings`: a plain flight read within its bounds. The same flight read alike
  from a pressure channel, an altitude channel above sea level and the logger's own track. A
  GNSS altitude withheld by name. Each withheld code on a log built to trigger it, only the
  readings that need it going. The pad's rules, with a jitter in the first samples, noise up to the
  allowance and a slow noisy pad. Noise at both ends of the pad, up to the allowance, on stays
  from 0.1 s to 10 s. Liftoff is held or withheld there, where the bound before this rule missed. A word's
  zero with 3 m (9.8 ft) of noise in the first samples. A pad short by its samples and one read from the
  logger's zero.
  A vacuum fall rounded to feet landing at 10 to 100 samples a second and one at 1.3 g refused.
  [#646](https://github.com/nrdptel/fusionspace-eridanus/issues/646), a wrong unit or a wrong zero
  in a mapping, both ways. A mapped track's short pad read from its zero within the allowance, its
  apogee's bound grown by the distance, and withheld past it. A top held by a
  fall or a spike withheld, each by its own rule. A top with an early parachute or a later
  charge read. The shapes of the two public logs of
  [#702](https://github.com/nrdptel/fusionspace-eridanus/issues/702), with invented numbers. The
  step and the clock at their edges. The top speed's guards, each on its own.
  A property test of the median's peak bound for every $K$ from 1 to 6 and every place the
  peak can fall between samples.
- `crates/hpr-flightdata/tests/gaps.rs`: invented flights with a gap, its rows gone or blank. Samples
  lost across the top, in the boost, at liftoff, at landing and at the main's opening, each reading
  holding the truth or withheld for the gap. 1,248 gaps near a low flight's top, 480 from the boost
  past the top, and 1,680 about the canopies' ends. Clocks that jump on
  in the coast, in the descent, at liftoff and at touchdown, and one that stands still. A bad
  sample beside a gap, and heights that go blank for good on the climb. Landings on ground above
  the pad. A gap that moves nothing, and a pad
  sampled every 5 s, leaving the readings as they were. A fall faster than gravity refused across
  blank rows. Blank cells read bit for bit as lost rows, and a boost lost after a slow pad. Several gaps in a row
  about the main's opening, and 90% intervals beside a gap holding the truth. A sensor stuck from 2 m (6.6 ft)
  to 800 m (2,625 ft) below the top, the truth within the bound or the apogee withheld. The same with samples lost or noise in the stay, and with a stay to the
  log's end. So too one height repeated until after the top, the pad's or the burn's among them. One flight's sensor stopped for 2 to 45 s,
  begun every 2.3 s on the way down, at four loggers' settings: each canopy's rate and the main's opening within its bound or withheld. The same with samples lost as the stop
  ends, on lower flights, and with the clock jumping in the stop. Stops of 1 to 2 s begun every 1.1 s down three flights, in steps to 1 m (3.3 ft), and in noise of
  1.2 m (3.9 ft) about the main's opening. Stops of 1 to 2 s begun up to 3 s before the main opens, under a drogue about 1.6 times as fast, and samples lost there: each opening's time within its bound, its height within 25 m (82 ft) unless it is a floor, and no floor more than 7 m (23 ft) too high. Stops of a second at 6 to 30 m/s (20 to 98 ft/s), each told by its drop. A stop in noise, left out whole, and one that lasts to the
  ground, which hides no opening. Two heights that noise brings together above the ground, taken for no stop. A rocket that hangs in a tree, one thrown up as
  its main opens, and a logger that repeats each height for up to a second, not taken for one. A pad that drifts by up to 30 m (98 ft) before the flight, its apogee given. A sensor stuck as its
logger slows down, every apogee withheld. Stays just short of 1.4, 2.1 and 9.4 s, and just past each. Whole tops in steps to
  10 m (33 ft), noise to 3 m (9.8 ft) and at 0.5 to 100 samples a second, their bounds as they were. Logs that slow before
  the top, the truth within the bound, and one that slows as a charge fires, its jolt not read as the top. A sensor that
  sticks for 0.4 to 3 s in the climb and catches up at 10 to 100 m/s (33 to 328 ft/s): at 5 samples a second or more, no apogee low past its bound, and at 2.5 and 1 a second fewer than 1 in 50. None low either from the two sets tried of one that sticks twice, 1 to 2 s apart, one that leaks back after a long stay, and a stop broken by one dip in the pressure. Sound climbs that come in
  straight or turn sharply, and a coast with a charge at its top, their apogees kept. A log that ends on the climb after a stay, its floor kept. Logs that slow just off the
  pad. 432 low flights
  that hang in rising air, no apogee read low past its bound.
  A noisy drogue near the main's mark. A clock that jumps
  by the top, or below one that is withheld. A logger that slows for a stretch of the descent, or as the rocket lands. An opening
  a gap may hide under a fast drogue, its height a floor no more than 5 m (16 ft) above the true one. A liftoff read early on a
  slow pad with a sample lost.
- `hpr_flightdata::readings::gaps`: the parabola's top, and 3,600 gaps about a top with drag by its
  closed form, none higher than the gap allows. One bad sample beside a gap passed over. The speed a fall from rest settles to.
- `crates/hpr-flightdata/tests/slow_logs.rs`: invented flights whose loggers sample slowly or slow down. 60 logs that slow after the top and 221 that
  slow for a stretch, none read as one canopy. 110 mains that open slowly, near the mark or swinging about it. A late drogue, its rate held to the
  main's opening. 1,050 slow logs with a clock's jump near the top and 150 with none, at one sample a second and one every two, no time and no mean descent past its bound, and ten with the jump in the climb.
  Samples lost in a coast with drag, the times kept. Logs that start 0.5 to 9 s before the top, as pressures, as heights above sea level, as a `.pf2` and as an
  AltOS telemetry CSV, no apogee past its bound.
- `crates/hpr-flightdata/tests/log_start.rs`: five invented rockets logged at 20 to 0.5 samples
  a second, with one or two of the first three samples bad ([A log's first
  samples](#a-logs-first-samples)). Every reading holds its bound or is withheld with a reason,
  and the share still given is pinned. The same rockets on logs that start anywhere from liftoff to
  the top, with up to 0.5 m (1.6 ft) and 2 m (6.6 ft) of noise. No zero, coast or later speed is taken for
  one it isn't. Pads of 10 to 300 s that drift or step while the rocket sits on them, liftoff and
  its interval holding it. Pads that stand up to a second and a half into the climb, with every
  interval holding their error whole.
- `hpr_flightdata::readings::accelerometer`: a noisy axial trace's top and burnout read within
  their bounds, burnout within a sample of the thrust's end. A part mounted nose down, with
  gravity taken out, read alike. A dip, and a knock with its rebound first, on the pad not
  turning the trace over. A short burn before a heavy drag read nose up, gravity in and out, and
  nose down when mirrored. A pad that disagrees with the thrust withheld. A weak thrust on a log
  without gravity settled by its coast, or withheld where a heavy drag's span disagrees. A coast
  before the trace moves, or in a log that ends in the thrust, saying nothing. Three traces that
  show no thrust withheld, each by its own words. The thrust's witness and the pad's and the
  coast's levels, each way they say. A top held at the part's range marked clipped at the range, the truth
  above the reading less its bound, and a quiet plateau not. An accelerometer that ends in the
  thrust giving its top as a floor and no burnout. Gravity left unsettled withholding the
  top acceleration and sending burnout to the top speed's floor. The coast settling gravity where the log holds no pad, and
  not where a motor still pushes in its second ([#1131](https://github.com/nrdptel/fusionspace-eridanus/issues/1131)). A repeated time keeping its
  first sample, and one after a sample with no time left out. A peak between two samples within
  the top's bound. A trace that never falls below zero giving burnout as a floor from the top speed.
  The noise measured as the scatter about the curve, a straight line's as 0.
- `hpr_flightdata::readings::thrust_end`: flights flown straight up in steps of 1 ms, their burnout known. A
  thrust that holds as it tails off, one held just under the drag, and one whose last fall is lost in a gap, each
  held by the bound. So too brakes that open on a noisy trace, and a clock that speeds up just after burnout. A sweep of 520 holds, gaps
  and brakes. Plain coasts, level, eased as slowly as the rule allows and past Mach 1, leaving the bound alone. So do a
  charge's jolt forward, a clipped part, one with an offset, a log that starts in the thrust and a gap on a loud trace. Holds on a fast coast's gap, on a draggy
  rocket, near Mach 1 and in a log that starts late, each held. Samples that stop in a fast coast giving no burnout. A thrust that stops and burns
  again, and one that sustains past half the speed, pinned as outside.
- `crates/hpr-forensics/tests/burnout_on_every_motor.rs`: every bundled motor's curve flown on three invented rockets, with the
  count of burnouts outside their bounds pinned.
- `hpr_flightdata::readings::canopies`: a drogue to 150 m (492 ft) at 25 m/s (82 ft/s), then a
  main at 6 m/s (20 ft/s). Each leg's rate and the opening read within their bounds. The opening's
  bound holding the main's slowing time to its 9.6 m/s (31.5 ft/s) mark beside half the fit. One canopy withholding the drogue and reading the
  main from apogee. A drogue no faster than the main's mark read as one canopy. A drogue passing the mark for a moment, as a gust would make
  it, naming no main. One canopy from 8.6 km (28,215 ft) read as one at the ground's density. Samples
  bunched at landing leaving the median its window. A short drogue leg withheld.
  A canopy that fails on the way down withheld with its last seconds' rate. A steady
  canopy, a gust and a fall under no canopy still read, and so does a fall that turns nose down 9 s in, where one that turns 12 s in is withheld. A track too coarse for the main's fit withholding both.
- `hpr_flightdata::readings::day_air`: an invented flight in air 30 K over standard, its note,
  its share against the rule and the truth within it; 30 K under, the other way; 10 K over,
  covered. The edge, exactly 15 K, covered both ways and 15.01 K not. A log ending on the climb,
  its share at 216.65 K. No note with no height above sea level, no temperature, or one that
  can't be the air: out of range, or one value throughout (zeros in kelvin, °C or °F). The
  standard's temperature against its table. `hpr analyze`'s own tests: each note below each
  reading, in full, on a hot pad and a cold one; a day just past 15 K within the bound's share;
  none at 70 °F; the pad's pressure altitude named as such; and the drogue's line calling its
  rate the mean from apogee.
- `hpr_flightdata::readings::issues`: a plain flight's list of issues, and none where nothing is
  read. The record's own heights warning and a pressure's not. A top speed on each side of the cut.
  One canopy and two. Each issue's readings pinned whole. Each interval's
  issue only where the interval is given. The accelerometer's three, in
  `hpr_flightdata::readings::accelerometer`'s tests: burnout off the accelerometer and off the
  speed's peak; one span, a spike the filter takes out, a canopy's shock and a sustainer's burn;
  an interval and a lower end given and not. `crates/hpr-cli/tests/cli.rs` pins the lines
  `hpr analyze`, `hpr compare` and `hpr fit` print.
- `hpr_flightdata::readings::sensor_temperature`: on invented logs, a move just past 3 K noted
  and one just inside it not; the same at 1 K/s; a cooling column; a spike set aside; a column
  written to whole degrees; and no note with no temperature column.
- `hpr_flightdata::synthetic`: the invented flight, its readings against the truth (burnout, the
  main's opening and both legs among them). The Hampel filter keeping the pulse the median
  removes.
- `hpr_flightdata::filter`: a pulse removed, a ramp untouched, the Hampel filter at zero equal to
  the median. Property tests that every output lies within its window and that the sliding
  median equals each window's own, bit for bit.
- `cargo xtask synthetic --check`: every reading on the tuning set within its bound, at every rate,
  step and cut. That includes each accelerometer at 500, 100 and 20 samples a second, and the IMU's
  part set to ±8 g. A floor is no more than its bound above the truth. The report is reproduced on every platform.
- `cargo xtask logs` and its tests: each invented sample read to its reason. And, where the sample
  logs are fetched, every record's readings counted and the report reproduced.
- `crates/hpr-cli/tests/cli.rs`: `hpr analyze` on a log alone in a folder, its JSON checked against
  the published schema; the public Pnut log, where fetched. `crates/hpr-py/tests/test_logs.py`:
  Python's `FlightLog.readings()` equal to what `hpr analyze` prints, on each invented log.

### References

- J. Lei, M. G'Sell, A. Rinaldo, R. J. Tibshirani and L. Wasserman, "Distribution-free predictive
  inference for regression", *Journal of the American Statistical Association* 113(523),
  2018, §2.2, for the split-conformal rank that sets each interval's points. V. Vovk,
  A. Gammerman and G. Shafer, *Algorithmic Learning in a Random World*, Springer, 2005, ch. 2,
  for its origin.
- R. K. Pearson, Y. Neuvo, J. Astola and M. Gabbouj, *The Class of Generalized Hampel Filters*.
  23rd European Signal Processing Conference (EUSIPCO), 2015, §2, eqs. 1 and 2. Pinned as
  `pearson-2015-generalized-hampel` in the
  [reference lock file](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/refs.lock.toml).
- Debrief, `lib/analyze/index.ts` and `lib/parsers/perfectflite.ts` (MIT, the project owner's
  own), for the landing's thresholds, the least climb, the speed's refusals and the format. The
  same files are the source for the flat top of a clipped accelerometer and the fall through zero
  it takes as burnout. They are also the source for the
  main's opening found back from landing, the drogue's ratio and a leg's least drop.
  `lib/flight/build.ts` is for the first sample kept at a repeated time. Notes are in
  [the readings note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/debrief-flight-readings.md).
- The accelerometer's scale and bias: the ADXL375 datasheet's ±10% sensitivity (p. 3), and the
  bias the synthetic flights assume, which no source states. Both are in [the sensor noise note][noise]
  and [Synthetic flights](synthetic-flights.md#the-acceleration).
- A canopy's slowing after the opening: vertical motion under quadratic drag,
  $\dot v = -g(v^2/v_m^2 - 1)$, J. R. Taylor, *Classical Mechanics*, University Science Books,
  2005, §2.4. $\tau$ is its integral from any speed down to $v_1$, HPR Sim's step.
- A canopy's rate: drag balancing the weight, $v = \sqrt{2mg/(\rho C_D S)}$, so the rate goes as
  the density to the −½ ([Recovery](recovery.md#the-descent)).
- The day's air past 15 K: the hypsometric equation, $\mathrm{d}z = -(R T/g)\,\mathrm{d}p/p$, and
  the temperatures of *U.S. Standard Atmosphere, 1976*, `NOAA-S/T 76-1562`, as
  [the height formulas note][formulas] lays them out. The range a logged temperature must fall in
  sits beyond the coldest and hottest air on record, −89.2 °C at Vostok and 56.7 °C at Death
  Valley, from the WMO's archive of weather and climate extremes.
  The dry adiabatic lapse rate a hot afternoon's air tends toward, $g/c_p \approx$ 9.8 K/km:
  J. M. Wallace and P. V. Hobbs, *Atmospheric Science*, 2nd ed., Academic Press, 2006.
- The density scale height: *U.S. Standard Atmosphere, 1976*, `NOAA-S/T 76-1562`, its
  troposphere's lapse of 6.5 K/km and its tropopause's 216.65 K
  ([Atmosphere](atmosphere.md)). The formula $H = RT/(g - RL)$ follows from its pressure and temperature.
- The noise model and the range of air: [ADR-280, the synthetic flights first][adr-280] §2–3, and
  [Synthetic flights](synthetic-flights.md#the-noise-term-by-term).
- The port's error: [the Mach error note][mach] §1–2, from a wind-tunnel test of the static
  pressure along an ogive-cylinder through Mach 1.
- How loggers turn pressure into height: [the height formulas note][formulas].
- The least acceleration off the pad: the NAR's high-power safety code. Its limit is a liftoff weight
  no more than a third of the motor's certified average thrust. Tripoli's is the other (below 3:1 only with
  an active stability system). The most a rail stands from vertical, 20°: the same codes.
- The rate of the day's pressure change: the National Weather Service's glossary, *pressure rising
  (falling) rapidly*. That is 0.06 inHg an hour or more, the threshold of METAR's `PRESRR` and `PRESFR`
  remarks.

[adr-108]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0108-a-flight-log-read-alone-perfectflites-pf2-first.md
[adr-280]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0280-m7-2-in-seven-the-synthetic-flights-first.md
[adr-281]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0281-readings-on-every-logger.md
[adr-283]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0283-the-rest-of-the-readings.md
[adr-473]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0473-a-logs-start-read-without-its-first-samples.md
[adr-366]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0366-the-mains-opening-at-the-likeliest-split.md
[adr-461]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0461-a-stopped-sensor-and-a-slowing-log.md
[adr-476]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0476-safety-numbers-that-leaned-to-the-flattering-side-unsaid.md
[adr-478]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0478-each-descent-rate-counts-for-its-time.md
[adr-485]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0485-a-sensor-that-falls-behind-in-the-climb.md
[adr-374]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
[adr-493]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0493-the-mains-opening-bound-takes-the-faster-of-two-rates.md
[adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-308]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0308-m7-2e-in-four-the-intervals-by-reading-then-the-surfaces.md
[noise]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-sensor-noise.md
[mach]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-mach-error.md
[formulas]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-height-formulas.md
[faulty]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/anomalous-public-flights.md
