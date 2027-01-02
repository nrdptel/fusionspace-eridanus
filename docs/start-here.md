# Start here

What FusionSpace HPR and its flight simulator, FusionSpace HPR · Sim, do today, and how to read
this site.

**FusionSpace HPR is a suite of open-source tools I'm building for hobby and high-power rockets.
Its first product, FusionSpace HPR · Sim (HPR Sim for short), is a flight simulator. The first
release is out, but HPR Sim isn't ready to rely on yet.** A flight analyzer and a competition kit are planned
([Decisions and the roadmap](decisions-and-roadmap.md)). The first piece of an app is here to build
([The app](app.md)); its own code is source-available, not open source. This site explains what the simulator
models, where each model comes from, and how well each one has been checked. I wrote it for a
rocketeer who knows some physics and some code, but not this project.

> **How far to trust it.** Every number HPR Sim produces is an estimate from a model, not a
> measurement, and never a go/no-go verdict. Against 60 logged flights of fliers' own designs, its
> apogee missed the logged one by 10.9% on average, either way. That's the mean absolute miss,
> outside the 5% target ([the register's row on these misses](evidence.md#g24)). With signs kept, it
> averaged 6.2% above the logged one. It was within 10% on 31 and read low on 16, by at
> most 20%
> ([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md)),
> and [Accuracy so far](#accuracy-so-far) gives the rest. Your motor's printed data, your
> altimeter and your range safety officer have the final word.

## What the simulator is

HPR Sim (called hpr-sim before release 0.1) simulates a rocket's flight from the launch rail to
landing. It's a [6-DOF](glossary.md#6-dof-six-degrees-of-freedom) simulator: it follows all six
degrees of freedom, the rocket's position along three axes and its rotation about three.
Meanwhile the motor burns, and the rocket's mass, [center of gravity](glossary.md#center-of-gravity-cg)
and inertia (how hard it is to turn) change.

I made it a Rust library first, meant to be built into other programs, as
[RocketPy](glossary.md#rocketpy) is. RocketPy is an open-source rocket flight simulator, written in
Python and used as a Python library. HPR Sim has a Python package too ([Python](python.md)), a C
interface and a WebAssembly package ([C and the browser](c-and-the-browser.md)). The first piece of
[an app](app.md) is here too, and you build it yourself. It reads OpenRocket `.ork` design files today.

The command-line tool, `hpr`, flies a `.ork` or a rocket's JSON. It looks up and converts motor
files, and searches vendors' motor stock and prices. It also reads an altimeter's flight log and
fetches a launch day's weather. `hpr compare` sets a log beside a simulation of its flight, and
`hpr fit` fits that simulation to the log ([The command line](cli.md)). It doesn't re-run the
validation. To fly the validation's cases again and check the committed report, clone the
repository and run `cargo xtask validate --check` ([what it checks](accuracy.md#the-census)).
[HPR Sim](the-simulator.md) is the simulator's guide. [A tour of HPR Sim](simulator-tour.md) shows
it working on a small rocket and a public flight, and
[Compared with other simulators](simulator-compared.md) sets it beside OpenRocket, RocketPy and
RASAero II. [FusionSpace HPR · Analyzer](the-analyzer.md) is the analyzer's guide, and
[A tour of the analyzer](analyzer-tour.md) reads a log and a public team's flight.

I built it to be checked, too. Every model cites a published source, and tests pin every model.
The simulator is compared with RocketPy, [OpenRocket](https://openrocket.info/),
[MAPLEAF](accuracy.md#three-flights-against-mapleaf) and the logs of real flights, and the results are committed
to the repository.

For now it covers only commercial off-the-shelf solid rocket motors
([COTS motors](glossary.md#cots-motor)), the kind you buy from a manufacturer. That stays true
until the first app.

Release 0.2.3 is the latest. It is release 0.2.0, which came out on December 21, 2026, with
[fixes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md). `hpr sim` now also
prints the slower speed [with one rail guide left](stability-for-certification.md#rail-exit-speed).
`hpr analyze` no longer reads across
[a gap in a log's heights](physics/log-readings.md#a-gap-in-the-heights) as if nothing were missing.
Nor does it take a charge's jolt just before the top for burnout, though an earlier one can still be read so. And
neither a landing well above the pad nor a logger that slows as it lands now makes the descent read slow. It
counts [a long stay at one height](physics/log-readings.md#a-sensor-that-stays-at-one-height) as a gap, though a
short or noisy one can still make an apogee read low. It reads
[a logger that slows down before the top](physics/log-readings.md#a-log-that-slows-before-its-top) at its rate
there, and places the pad below the first row of [an RRC3's CSV file](physics/log-readings.md#before-the-first-sample). And a motor
named with its delay in seconds no longer flies another motor. Install a
release's files as [Install a release](getting-started.md#install-a-release) says, or build it from
source. [How a release is built](releasing.md) says what a release holds and how each of its files
is checked. [The changelog](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md)
says what each release does, how far to trust it, and its known gaps. Among them are the open
issues that make a number look safer than it is.

Releases come at product boundaries, and I don't promise dates
([Phase 8, releases](decisions-and-roadmap.md#m10-1)). [Plan](plan.md) gives
[estimates](plan.md#when-each-release-may-come), padded for work running long, and says what each
one holds and how likely each goal is:

- Release 0.1, the simulator: the library, the command line and the Python package, with Monte Carlo
  dispersion from the command line and Python. It waited on
  [the logged flights' apogees](decisions-and-roadmap.md#m2-3c1) and named fixes
  ([release 0.1](decisions-and-roadmap.md#m10-1)). It shipped with its known limits listed. Among
  them is drag that reads high above Mach 0.8, so the apogee there reads low.
- Release 0.2, the flight analyzer, out as 0.2.0: it reads the common altimeters' logs on their own, with no design
  file. Then it compares a log with its simulation and draws the two together, and fits the
  simulation to the log from the command line and Python. Those work today
  ([Fitting a simulation to a flight](fitting-a-flight.md)). Two of the fit's intervals each fail a
  synthetic test, the drag's and the one on the wind toward the east ([how well it holds](physics/flight-fit.md#how-well-it-holds)). Three written
  flyers did the analyzer guide's tasks from the release's files alone
  ([the flyers' pass](analyzer-flyers-pass.md)).
- Release 0.3, accuracy, diagnosis and the competition kit: the simulator measured against logged
  flights and improved, and a flight's likely faults ranked from its log. It adds a second,
  [Bayesian interval](physics/flight-fit.md#the-bayesian-option) on the fitted drag, rules presets
  for Student Launch, IREC and others, the numbers a submission asks for, ejection-charge sizing,
  and RASAero and RocketPy files.
- Release 1.0, the app on the desktop, with its design editor. Open a design or a log, fly it and
  replay it in 3D, with the simulated flight drawn as a "ghost" beside the real one. A beta
  download comes about two months before it.
- Release 1.1, the competition season: airbrakes, the design assistant, the catalog's parachutes
  and motor hardware, and the field kit.

After release 1.1, new product lines come one at a time, in an order that may still change. First comes
designing your own solid motors, then parachutes. Then a pad-day mode on your phone: the day's
forecast, the best launch hour, drift on the field and a flight card. Then flight computers and
trackers. Hybrids and liquids come last
([the second-pass plan](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0163-the-second-pass-products-and-priorities.md)).

## What works today

These parts are built and tested. Each page gives its sources, and most say what they leave out.

The pages, the program's messages and the library's names use US spelling for the words
[the style guide](writing.md) checks. Some saved forms held a British-spelled key: a landing
ellipse, a design-check finding, a laid-out rocket and a few more. They still read the old key but
write the new one, so an older build may not read what this one saves. Design files never held one
and are unchanged ([US names](decisions-and-roadmap.md#m0-6e)).

### Earth

Gravity follows [WGS 84](glossary.md#wgs-84), the model of the Earth's shape and gravity that GPS
uses, and varies with latitude and height. The Earth's rotation is in the flight too. HPR Sim works
with launch-site coordinates and gives the distance and bearing between two places. A site's
elevation is looked up online or read from a GeoTIFF file. The detail is in
[Frames](physics/frames.md), [Geodesy](physics/geodesy.md), [Gravity](physics/gravity.md) and
[A launch site's elevation](elevation.md).

### Air

The air is the 1976 US [Standard Atmosphere](glossary.md#standard-atmosphere) up to 86 km
(282,152 ft), with temperature offsets and humidity. `hpr sim --temperature` shifts it to the
pad's air on the day ([a hot or cold day](cli.md#a-hot-or-cold-day)). Or it's a
[sounding](glossary.md#sounding), a
measured or forecast profile of pressure, temperature and wind against height. A sounding can be a
real day's weather from an [ERA5](glossary.md#era5) file, an Open-Meteo forecast, a weather
balloon, or NOAA's GFS and RAP forecasts. The detail is in [Atmosphere](physics/atmosphere.md),
[ERA5 weather files](format/era5.md), [Launch-day weather](weather.md),
[Weather-balloon soundings](soundings.md) and [NOAA forecasts: GFS and RAP](nomads.md).

### Wind

Wind profiles can be constant, layered, power-law or logarithmic.
[Turbulence](glossary.md#turbulence-dryden), random gusts, comes from a random-number generator
started from a [seed](glossary.md#seed), a number you choose. The same seed gives exactly the same
gusts every time on the same platform (operating system and processor). The library also reads
the wind back from a log's GPS track of the descent under a parachute. Over six public flights
its speed differed from ERA5's by 3.49 m/s (7.8 mph) RMS, a figure that includes the canopy's own
glide as well as ERA5's miss ([Wind from a GPS-tracked descent](physics/wind.md#wind-from-a-gps-tracked-descent)). The detail
is in [Wind](physics/wind.md) and [Turbulence](physics/turbulence.md).

### Motors

HPR Sim reads `.eng` and `.rse` [thrust curves](glossary.md#thrust-curve), and follows a motor's
thrust, mass, center of gravity and inertia through the burn.
It carries a copy of ThrustCurve.org's whole catalog of solid motors, taken October 28, 2026: 1,004
motors and 1,701 of their 1,706 files ([the whole catalog](physics/motor.md#the-whole-catalog)
says why five are left out). By name it flies the 924 motors with a file that reads, offline, each
file checked against ThrustCurve.org's figures, and the 412 that pass held to ThrustCurve.org's own statistics code
([how](physics/motor.md#validation)). One it lacks is fetched from there by name and cached, so it flies offline after that
([motors on demand](decisions-and-roadmap.md#m4-5b)). `hpr motors update` caches the motors and
files ThrustCurve.org's records show as added since the copy was taken
([newer motors](cli.md#newer-motors-and-the-bundles-date) gives its limits). Stock and prices come from
motor.fusionspace.co. The detail is in [Solid motors](physics/motor.md),
[`.eng` files](format/eng.md), [`.rse` files](format/rse.md) and
[Motor stock and prices](motor-stock.md).

### The rocket

A rocket is built from nose cones, body tubes, transitions (tapered sections between tubes of
different diameters), fins and other parts, each with its material. HPR Sim works out the whole
rocket's mass properties and checks the design. Everyday fits warn, and only what can't be built is
refused ([design checks that match reality](decisions-and-roadmap.md#m4-5c)). A packed part drawn
wider than its bore warns. So does a part that fits a cone's wide end but meets its wall where
it narrows. The detail is in [Design tree](physics/design.md), [Shapes](physics/shapes.md) and
[Mass properties](physics/mass.md).

### Aerodynamics

HPR Sim finds the [center of pressure](glossary.md#center-of-pressure-cp), where the aerodynamic
force acts. Its distance behind the center of gravity is the
[stability margin](glossary.md#stability-margin). HPR Sim also finds drag and the
[normal force](glossary.md#normal-force). That's the sideways force when the rocket flies at an
angle to the airflow, its [angle of attack](glossary.md#angle-of-attack). For small angles of attack, both
run from [Mach](glossary.md#mach-number) 0 to 5. Both are checked against a wind tunnel from Mach
0.6 to 4.63, and the drag reads high at every speed measured. A part's own drag coefficient, stated in a
`.ork` file, flies as OpenRocket flies it
([A part's stated drag coefficient](physics/aero.md#a-parts-stated-drag-coefficient)). OpenRocket's
*Base drag hack* example relies on that. With recovery in both programs, it flies inside the 5%
bar on OpenRocket's apogee on all three of its motors
([the table](format/ork.md#the-simulators-flights-against-openrockets)). The detail is in
[Aerodynamics](physics/aero.md).

### Flight

A flight runs from the launch rail through powered flight and the coast to apogee. It takes an
[adaptive time step](glossary.md#adaptive-time-step) and marks [events](glossary.md#event) such as
burnout and apogee. The detail is in [Rigid-body flight](physics/flight.md) and
[Time integration](physics/integration.md). To size a difference from another program, a flight
in the Rust library can also take that program's thrust, and its mass and center of mass, as
numbers against time in place of its own. Only a validation test uses it so far; no command
takes it ([Thrust and mass from another program](physics/flight.md#thrust-and-mass-from-another-program)).

A body with only a mass and an inertia, no design and no motor, flies eight of NASA's check
cases against the histories other flight codes published: a sphere dropped with and without
drag, in still air and in wind, a sphere shot from sea level, and a tumbling brick with and
without damping. HPR Sim differs from those codes by more than they differ from each other in
six: by 19.51 mm (0.77 in) of altitude after 30 s, because its gravity model holds terms theirs
drops; by as much as 0.01633 deg/s of turn rate, because its rotational equations leave the
Earth's rotation out; and by as much as 105.0 mm (4.1 in) of a dragged sphere's position,
against one code whose air is denser than the standard atmosphere. Each named difference, sized
on its own, brings its
difference inside the codes' spread at each code's largest difference; for that one code it does
so without explaining the gap. The two shots come out inside the spread as flown
([A free body against NASA's check cases](physics/flight.md#a-free-body-against-nasas-check-cases)).

### Recovery

Parachutes, [streamers](glossary.md#streamer) and [tumbling](glossary.md#tumble-recovery) bring a
rocket down, and HPR Sim gives the [drift](glossary.md#drift) they carry it downwind. A rocket can
[separate](glossary.md#separation) into bodies that each descend on their own. A `.ork` file's
parachutes and streamers fly as OpenRocket flies them, in `hpr sim` too. HPR Sim's landing speed is
within 0.03% of OpenRocket's on 50 of its 53 example flights, and within 0.2% on all 53
([Recovery](physics/recovery.md#from-an-openrocket-file)). `hpr sim` also flies a `.ork`'s powered
separations, one or several, though a dropped booster's landing is rough
([powered separation in `hpr sim`](decisions-and-roadmap.md#m4-5g1)). Staged flights and a
payload's drop are [below](#staging-two-stage-rockets-clusters-and-air-starts).

### Design files

HPR Sim opens an OpenRocket `.ork` file, zipped, gzipped or plain XML, and reads the whole design.
That's the stages, the parts on and inside them, the motor configurations, when parachutes open,
and the simulations OpenRocket stored. The airframe's shape is cross-checked against
OpenRocket and against RocketSerializer, a second program that reads `.ork` files. The parts'
positions are checked against OpenRocket alone ([`.ork` design files](format/ork.md)). Its mass and center of gravity are checked against
OpenRocket 24.12 ([Mass properties](physics/mass.md#checked-against-openrocket)). Pods and fins on a
nose cone are read, weighed and flown ([Pods](physics/aero.md#pods)). So are parallel stages on a
rocket of one stage on the axis ([Parallel stages](physics/design.md#parallel-stages)). Three results on OpenRocket's examples with these parts stand apart. A pod
example's unstable sustainer reads 53.82% above OpenRocket's apogee; it turns over in OpenRocket and
climbs in HPR Sim, and no logged flight checks either. OpenRocket aborts its own flight of that
example's first configuration, so that one is compared only up to the abort. And on two pod examples the stability margin reads about 0.07
calibers high, the flattering side. A part HPR Sim can't shape honestly is left out with a
warning. A file from OpenRocket's development line flies its motors' nozzle exits
([the nozzle exit](format/ork.md#where-the-thrust-curve-comes-from)). One whose stored simulation
flies on aerodynamic tables is refused, with a message naming them and how to remove them
([which configurations fly](format/ork.md#which-configurations-the-rocket-flies)). A stage whose
override has its *override for all subcomponents* box ticked and states its mass or center draws
a warning. Its inertia is unmeasured, and once a motor or another stage moves the rocket's center
off the stage's, it can differ from OpenRocket's
([inertia beside a stage's override](physics/design.md#inertia-beside-a-stages-override)).

`hpr sim` flies 116 of the 170 motor configurations in the reference library and OpenRocket's
examples as saved, 49 of OpenRocket's 56 among them. It flies 45 more with
`--accept-design-errors`, and the other 9 are refused: 3 for a hybrid motor, 3 for a motor with
no curve, and 3 for other reasons
([How many configurations `hpr sim` flies](format/ork.md#how-many-configurations-hpr-sim-flies)).
A design [writes back out as a `.ork`](format/ork.md#writing-a-ork-back-out) that reads back as the same design. It can also be kept as a
`.hpr` file in [the HPR design format](format/hpr.md), which TypeScript and Python programs read
with generated types. OpenRocket's parts catalog is built in: 16 `.orc` files with 3,449 makers'
parts. The builder makes a rocket of its parts
([Parts from a catalog](the-builder.md#parts-from-a-catalog), [`.orc` parts catalogs](format/orc.md)).
The detail is in [`.ork` design files](format/ork.md).

### Flight logs

`hpr analyze`, Python and the library read a flight log on its own, with no design file
([Reading a flight log](reading-a-flight-log.md)). From any logger's barometric altitude or
pressure, they take liftoff, apogee, the top speed, landing, the flight time and the descent under
each canopy. An accelerometer along the rocket's axis adds the top acceleration and burnout.
Without one, burnout is a [floor](glossary.md#floor), the top speed's time less its bound. Each
reading is within a bound held on the synthetic flights' tuning set, or withheld with the reason
the log can't support it ([Flight-log readings](physics/log-readings.md)). The synthetic flights'
census holds 2,200 simulated flights, each with its logger's log and its known truth ([Synthetic
flights](physics/synthetic-flights.md)). In the library, twelve readings also state a 90% interval:
liftoff, the apogee's height and time, the top speed, landing, the flight time, the mean descent rate,
the top acceleration, burnout, each canopy's rate and the main's opening. Each passes a two-sided test
on synthetic flights held apart from the 2,000 its points were fitted on; the top speed only below
227.7 m/s (747 ft/s), on 285 and 286 readings, where the height's have 820 and 845. A floor, whose truth
may lie any amount above it, states a lower end in its place, tested on that test's lower tail. A
clipped top, a top acceleration at the accelerometer's range or held flat at its top, is a floor
too. So is one sampled less than about 100 times a second, which states no lower end ([floor](glossary.md#floor)). A clipped top's lower end is tested on tops written near a clip imposed on
the log. The misses of the height, the top speed and the rates of descent fall on the coldest and
warmest days, a warm day reading
low; the times lean by logger, and the top acceleration's is fitted on the worse of its two parts. So a waiver goes by the apogee plus its
bound, a fin's margin by the top speed plus its bound, and a load by the top acceleration plus its
bound, unless the reading is a floor, which has no upper figure ([The
90% intervals](physics/log-readings.md#the-90-intervals); not yet checked on a real flight,
[evidence row G34](evidence.md#g34)). The library's smoother fuses a log's barometer, accelerometer
and GNSS receiver into the height and vertical speed at every sample, each with a 90% interval. At
four moments of each synthetic flight with a barometer, the three sets' intervals hold between 95.7%
and 100% of the truths, and no logger's fewer than 91.7%. Those sets
were seen while its rules were set. It isn't yet checked against a real flight's ([The
smoother](physics/smoother.md)).

`hpr compare` sets a log against a simulation of it: how far the logged height and speed lie from the
simulated, phase by phase. It sets each reading beside the simulation's, read the same way
([Comparing a flight with its simulation](comparing-a-flight.md)). With `--plot` it draws the log beside
the simulation as designed and, where you give the day's conditions, under them. Those come from
Open-Meteo's archive at the log's own site and time, or from values you enter
([Draw it](comparing-a-flight.md#draw-it)). It reports the gap and fits nothing. It prints the warning of each
[known issue](VALIDATION.md#operating-envelope) the simulated flight meets, as `hpr sim` does.
`hpr fit` goes further, and so does `FlightLog.fit` in Python ([Fitting a simulation to a flight](fitting-a-flight.md)).
Their [least-squares fit](physics/flight-fit.md) fits the drag, the impulse, a constant wind and the mass to a log. Each has a 90% interval tested on the synthetic
flights (the wind's on logs with a track), on sets seen while its model was chosen. All pass but two. One is the wind toward the east's, on the set flown with the simulator's own model: its lower end reads too high, so the real wind can be further toward the west. The other is the drag's. On the set flown with a model unlike the simulator's own, the true drag falls below its interval too often. There the fitted drag reads high, and a flight predicted with it would come out low ([how well it holds](physics/flight-fit.md#how-well-it-holds)). The command prints each caveat with its interval. No real flight has checked its intervals.
A [Bayesian option](physics/flight-fit.md#the-bayesian-option) gives a second kind of interval from the same fit; it doesn't pass its test yet, so use the least-squares ones.
The library also [predicts apogee from a log cut after burnout](physics/flight-fit.md#apogee-from-the-boost), on a barometer's log whose climb stays under 227.7 m/s (747 ft/s). It is run on 7 of the 12 public flights, those compared along their climb. It predicts 2 of the 7, too few to say whether it beats the forward simulation: Bella Lui at +0.9% (forward +0.4%) and NDRT 2020 at −3.4% (forward +9.4%), both cut after the burn. The other 5 reach that speed before a cut ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md)). In the private collection it predicts the 21 flights it can cut and fit, the slower ones: 38 others reach that speed before a cut. It reads each log up to the cut, which the forward simulation doesn't. Its mean absolute apogee error is 3.1% against the forward simulation's 7.7% on the 12 flights of the calibration half. On the 9 held out from later model choices (but not blind), its mean is 3.3% against 15.0%. Without the flights that deployed something before apogee, its mean is 2.8% against 8.3% on the calibration half's 8 and 3.5% against 8.6% on the held-out half's 3, too few for an interval ([the errors](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md)). The [scoreboard](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md) lists it as `accuracy.from-boost`.

Open issues bear on these numbers. The [public flights' report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md) and the [collection's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md) list each with the flights it covers. Bad readings that run past ignition, and a barometer that stalls in the coast, can move the cut early or late. On logs built to test it, the moved cut shifts the predicted apogee by 3% at most. The fit reads the bad readings too, though the cut's rules pass over them ([#2059](https://github.com/nrdptel/fusionspace-eridanus/issues/2059)): the runs shift it from 12.0% low to 13.1% high and the stalls from 27.5% low to 6.5% high, and some of the logs get no prediction ([#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774), [what a moved cut does](physics/flight-fit.md#what-a-moved-cut-does)). No flight is held out from every choice of model, and which way that moves the errors isn't measured ([#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676)). Bella Lui's altimeter is taken as barometric without evidence of how it made its height ([#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674)).

The library reads each format into one record, every column kept on its own clock. The formats
come from PerfectFlite ([`.pf2` files](format/pf2.md)), AltOS, Featherweight's Raven and Blue Raven, Missile Works' RRC3 and RTx,
and Eggtimer. Others come from AltimeterCloud, Entacore AIM, AerospaceNU, Silicdyne, the ARTS2,
the R-DAS, AltiMAX and MARSA. A phone app's log, GPS tracks, a course's Teensy logger and one
team's radio telemetry packets are read too. So are zip archives and Excel workbooks. A table no reader knows is read by the
units its header states, or by a column mapping you write. Binary records are read by a layout
you write ([Reading your own logger](your-own-logger.md)). That's shown so far on one invented
flight's files ([evidence row G11, your own logger](evidence.md#g11)). [Flight logs](format/flight-logs.md)
covers each layout and how it was checked, and
[the notes below](#outputs-and-ways-to-use-it) give some readers' checks.

### Monte Carlo

A Monte Carlo run flies one rocket many times, with its mass, drag, motor, wind, rail and recovery
delays scattered. It can scatter [small build errors](physics/asymmetries.md) too: a crooked motor,
a center of gravity off the axis, crooked fins. It's seeded, so a run repeats exactly. It gives the spread of the apogee, the
landing or any number a flight reports, with failed flights counted. It runs from Rust or
[`hpr mc`](cli.md#hpr-mc), staged flights included, and exports every flight as CSV. For a design
without staging, Python gets the flights as NumPy arrays. Python's numbers are the library's to the
bit on one platform, with both built in release mode ([Monte Carlo dispersion](monte-carlo.md)).

### Optimization

Three optimizers search for the design that makes a result best.
[CMA-ES](glossary.md#cma-es) tunes a design's numbers, such as a ballast mass or a body length. It
also picks from choices such as a motor or a catalog nose cone, within limits such as a minimum
stability margin. [NSGA-II](glossary.md#nsga-ii) weighs two goals against each other, such as
apogee against stability. [EGO](optimization.md#few-evaluations-ego), efficient global
optimization, is for models so slow that only tens of evaluations can be afforded. Each is held to
test functions whose answers are known, and CMA-ES and NSGA-II also to outside implementations. On
a rocket, an answer is only as good as HPR Sim's flight models. They run from Rust only, and
competition rule files aren't built yet ([Optimization](optimization.md)).

### Python

The `hpr` package builds the rocket, motor, site and flight from Python, returns the recording as
NumPy arrays, and reads a design from a file. It runs Monte Carlo too, its flights as NumPy arrays.
Install it with `pip install fusionspace-hpr` from PyPI, or build it from source. It has no
staging. A design read from a file flies its stored parachutes with `recovery=True`, but most `.ork`
configurations are refused, as they don't fly as written ([Python](python.md)). Reading a file
raises every entry of `rocket.notes`, the design checks' warnings among them, as a `UserWarning`.

### C and JavaScript

A C interface and a WebAssembly package fly one flight from a JSON request. They give back its
report and its recording ([C and the browser](c-and-the-browser.md)). On every change, CI flies
RocketPy's Calisto with both, from C on Linux, macOS and Windows and from JavaScript with Node.
All sixteen numbers the suite scores on that flight are inside its bounds of RocketPy's. The C
example and the Node test check eight of them again, but not the two drifts. Both simulators fly the same drag there, so that says nothing of HPR Sim's own. They fly the standard
atmosphere and a constant wind, with no staging. Neither is published, so you build them from this
repository, and CI doesn't run the package in a browser.

### Evidence

[What backs each claim](evidence.md) is a register of the gaps these pages state in what backs a
file reader, a model or a check. Each row gives the kind of evidence behind a claim, the kind that
would settle it, and the open issue waiting for a real sample. The build fails a gap stated in one
of its listed phrases with no row, though a gap worded otherwise passes
([the evidence register](decisions-and-roadmap.md#m2-10)).

## What doesn't work yet

These are the gaps you're most likely to meet. Each model page lists what its own model leaves
out, and [What backs each claim](evidence.md) lists the gaps the pages state, with the issue that
waits for each one's evidence.

### Speed and angle of attack

Drag near and past Mach 1 is lightly checked. Since
[the drag buildup through Mach 1](decisions-and-roadmap.md#m1-8b1) was built, a flight on HPR
Sim's own drag flies from Mach 0 to 5. One that reaches Mach 5, the top of the models, stops with
an error.

Near and above the speed of sound, the
[transonic and supersonic](glossary.md#transonic-and-supersonic) speeds, the drag is mostly Niskanen's
2009 method. It's semi-empirical: formulas fitted to measurements. From Mach 1.2 a cone's or an
ogive's nose, and an airfoil fin, take other published methods, and the noses are held to
[24 measurements](physics/aero.md#a-noses-drag-against-measured-ones). Against NASA's wind-tunnel tests
of the Arcas Robin sounding rocket, from Mach 0.6 to 4.63, it reads high at every speed measured. With its fins
on it's 12% to 32% high from Mach 1.5
([Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel)). So for a rocket
of that shape that goes past Mach 1, HPR Sim's apogee would read low, and the real one could climb higher. Against other references the
drag reads low faster than sound, so for your rocket expect neither side
([the other comparisons](drag-through-mach-1.md#what-this-guide-leaves-out)).

Its base drag, on the flat aft end, is held to measured bases with nothing behind them. It is fitted
to one of them to Mach 0.82. On the others it reads up to 0.054 high to Mach 0.95. That is about a third
of the base's drag, so an apogee reads low.
From Mach 0.82 to 1.05 its shape is taken from a body NACA flew, so that body is no test of it there. From Mach 1.5 to 2 it reads 5% to 17% low against a
published fit to many measured bases. While a motor burns
it keeps the same drag. Tests with a jet near the outside air's pressure put that within 0.08 from Mach 0.6 to 0.9. Faster, to Mach 2.4, they
put it from 0.13 low to 0.12 high. A jet at a higher pressure can leave far less drag. None is a hobby motor's, and slower
than Mach 0.6, where most of those burn, nothing has been checked ([The flat base](physics/aero.md#the-flat-base);
[issue 68, the base drag's error](https://github.com/nrdptel/fusionspace-eridanus/issues/68)).

It's also been compared with [RASAero II](glossary.md#rasaero-ii)'s drag near Mach 1, and that
comparison isn't within the 10% target everywhere. [Accuracy](accuracy.md) has the cases and
errors. A drag table from another tool can replace HPR Sim's own drag
([Aerodynamics](physics/aero.md#drag)).

The normal force still has gaps near Mach 1 and on some supersonic bodies. The current body and
Arcas Robin comparisons, with their measured error ranges, are in
[Aerodynamics](physics/aero.md) and [Accuracy](accuracy.md).

HPR Sim is checked most at small angles of attack: its accuracy work assumes 15° or less
([the operating envelope](VALIDATION.md#operating-envelope)). Below about Mach 1.2, the fins' force follows a
published curve at every angle. It takes them through their [stall](glossary.md#stall), the loss of lift at a large
angle of attack.
It is checked in wind tunnels to 28° at Mach 0.8 and slower, and against no real flight
([Fins at large angles](physics/aero.md#fins-at-large-angles)). So results near rail exit in a strong
crosswind, and near apogee, are the least trustworthy.

So is a fall with nothing open. HPR Sim can glide the rocket down tail first. The speed it lands at, or the
speed when a late main opens, can then read far too slow. The level 1 guide rocket hits at 16.4 m/s
(54 ft/s) so. The model before this one had it fall nose first and hit at 70.8 m/s (232 ft/s). Never read it as a safe speed
([Broadside and tail first](physics/aero.md#validity-and-open-questions)).

### Staging, two-stage rockets, clusters and air starts

Staging is new, and it's checked against OpenRocket on OpenRocket's own examples. Each motor
lights at its own time, an [air start](glossary.md#air-start) included. A
[sustainer](glossary.md#sustainer) flies on after dropping its [booster](glossary.md#booster),
which lands on its own ([Staging](physics/staging.md)). Tests check the bookkeeping. OpenRocket's
two-stage, three-stage, cluster and air-start examples make 15 flights in all. Every one is within 5%
of OpenRocket's largest speed, and 14 are within 5% of its apogee. *Three stage low power rocket* on
C6-7, C6-0, C6-0 isn't: its apogee reads 5.39% low, the flattering side for a waiver's ceiling. HPR
Sim's base drag, set on measured bases, is higher than OpenRocket's at low speed
([the flight past the tolerance](physics/staging.md#past-the-tolerance)). In OpenRocket's flights of five of them, three of the
cluster's and two of the three-stage example's, the parachute opened before apogee. Those five
apogees are compared with OpenRocket's flight with no parachute
([a two-stage and a cluster design against OpenRocket](decisions-and-roadmap.md#m1-9c);
[several separations](decisions-and-roadmap.md#m4-5g2);
[results](format/ork.md#staged-clustered-and-air-start-flights)).

A `.ork` file's ignition settings and every powered separation are read, from the tail forward
([several separations](decisions-and-roadmap.md#m4-5g2)). A powered separation has a time known
before the flight. At that time a motor ahead of it is still burning or yet to light, and none
behind it is. A separation at its own stage's first burnout may drop that stage's other motors
while they still burn, if they lit strictly before the split. OpenRocket does the same
([a stage's first burnout](decisions-and-roadmap.md#m4-5n)).

The ignitions come with the rocket. Your program passes the separation to the flight, with a
recovery device on each part, since HPR Sim refuses the flight without them. `hpr sim` does the
same for you ([Separation](cli.md#separation)). The example
[`ork_two_stage.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/ork_two_stage.rs)
does both. A lone separation with nothing ahead of it left to burn, such as a payload's, is read
too. `hpr sim` flies it when the payload's own device opens at the split
([a payload's split](decisions-and-roadmap.md#m4-5g3)). One beside another separation, or at or
after apogee beside another, isn't flown
([which configurations fly](format/ork.md#which-configurations-the-rocket-flies)).

A [cluster](glossary.md#cluster), several motors burning side by side, flies, whether they share
one mount of several tubes or each has its own. HPR Sim adds up their thrust and mass, and a motor
off the rocket's center line adds a turning moment. You can set a motor that fails to light, and
the rocket then turns as a hand calculation says ([Clusters](physics/design.md#clusters)). A
`.ork` file's cluster flies with a motor in every tube.

A rocket can [separate](glossary.md#separation) into parts for recovery once the aft part's
motors have burnt out.

### Effects left out

These are left out of a flight, or approximated:

- [tip-off](glossary.md#tip-off), the rocket pitching as it leaves the rail, is approximated. A
  design with two or more rail guides at different stations flies
  [a tip-off phase](physics/flight.md#tip-off) by default. The phase is held to RocketPy's in
  still air, and not yet in a crosswind on HPR Sim's own normal force; no flight checks it. On
  the real flights it moves each apogee by under 1%. It moves each set's mean error by a tenth of
  a point or less ([what it moves](physics/flight.md#the-tip-off-phase-on-the-real-flights)). The
  landing point can move more. No real flight's landing point is compared yet, but on RocketPy's
  thirteen example designs, leaving the phase out moves it by up to 4% of the apogee
  ([what leaving it out costs](physics/flight.md#what-leaving-tip-off-out-costs)). `--no-tip-off` on
  the command line and `tip_off=False` in Python fly without it;
- small build errors, unless you give them. A motor can push slightly off the rocket's axis. A center
  of gravity can sit to one side, and a fin can be glued on a little crooked. `hpr sim` flies the rocket
  as drawn, so it shows none of the spread these cause. A typical build's center of gravity is assumed
  to sit 0.5 mm (0.020 in) to 0.75 mm (0.030 in) off the axis, what the design draws included
  ([a note's estimate](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/lateral-cg-offset.md),
  not a measurement; [evidence row G15](evidence.md#g15)). On two invented rockets off a vertical rail in calm air, that moves the apogee 14 m (46 ft) to 76 m (249 ft) to the side. `hpr mc`
  can scatter all of them ([A rocket built a little off](physics/asymmetries.md));
- turbulence: the model exists, but a flight doesn't use it
  ([issue #39](https://github.com/nrdptel/fusionspace-eridanus/issues/39);
  [M1.14f3](decisions-and-roadmap.md#m1-14f3) plans it);
- the canopy's overshoot of its steady drag as it opens, so the opening shock it gives is no
  bound to size hardware from
  ([Recovery](physics/recovery.md));
- the [internal momentum](glossary.md#internal-momentum) of the burning propellant, counted twice,
  as RocketPy counts it. A thrust curve measured on a test stand already includes its effect, and
  the equations of motion add it again. On Valetudo, the rocket that
  [Getting started](getting-started.md) flies, it adds 21 N to the push at liftoff. It changes the
  burnout speed by at most 0.05 m/s (0.2 ft/s)
  ([Rigid-body flight](physics/flight.md#equations-of-motion)).

### Outputs and ways to use it

- **Output files.** [Exporting a flight](exporting-a-flight.md) writes a recording as CSV, JSON or
  Parquet ([Parquet recordings](decisions-and-roadmap.md#m1-10c2)), and the flight path with its
  landings as GeoJSON or KML for a map. [Flight metrics](physics/metrics.md) gives a flight's
  peaks and its stability margin from the rail exit to apogee. For a rocket with a fin set of one
  or two fins, that's the weakest direction's margin
  ([issue 329, one- and two-fin sets](https://github.com/nrdptel/fusionspace-eridanus/issues/329)). It also gives the optimum
  ejection delay and the landing's latitude and longitude. [Fin flutter](physics/flutter.md) gives
  the fins' flutter speed and margin. On 92 published fins and wings that fluttered, that speed is
  76% below to 81% above the one they fluttered at, and above is the unsafe side.
- **Where an export comes from.** A CSV's header gives each column's unit in brackets
  (`time [s]`). `hpr sim`'s JSON recording carries the motor catalog's as-of date and how far to
  trust the numbers. So does the small file `hpr sim` and `hpr mc` write beside a CSV
  ([provenance on the exports](decisions-and-roadmap.md#m0-9c5)). So do GeoJSON, KML, Parquet and
  the `--plot` figure ([provenance on every export](decisions-and-roadmap.md#m0-9c8)). A catalog
  motor that `hpr convert` writes says the catalog's date. A weather profile that
  `hpr weather --output` saves says whether it's measured, a forecast or a reanalysis, and how far
  to trust it ([provenance on the other files](decisions-and-roadmap.md#m0-9c14)).
- **It reads what you type, and says what to do when it can't.** It reads numbers as you'd write
  them by hand: `--elevation 1,280` is 1,280 m (4,199 ft). A comma it can't read as a thousands
  separator, such as `3,9`, is asked about. A refused option is named with its value, its unit and
  an example. For a file that isn't there, it names the closest file in the same folder
  ([typing numbers](cli.md#typing-numbers-and-what-a-refusal-says);
  [errors and typed numbers](decisions-and-roadmap.md#m0-9c6)). Every refusal ends with a `help:`
  line that says what to do. A fetch that waits on the network says on the terminal what it's
  waiting for ([next steps and waits](decisions-and-roadmap.md#m0-9c15)).
- **`hpr sim` flies a design and plots its flight.** It flies a `.ork` file or an HPR
  design file and exports its recording ([The command line](cli.md#hpr-sim)). With `--plot` it
  draws the flight's altitude, speed and acceleration against time, as an SVG in the FusionSpace
  chart style. Events are marked and listed in a table, and a title block closes it. The panels'
  heights are chosen so their slopes run near 45° ([banked](cli.md#plotting-the-flight)). The
  numbers it draws go in a CSV beside it
  ([Plotting the flight](cli.md#plotting-the-flight); [plots](decisions-and-roadmap.md#m4-5e);
  [their style](decisions-and-roadmap.md#m0-6c);
  [balloons, banking, title block and data](decisions-and-roadmap.md#m0-9c12)).
- **The app opens a design in a window.** It draws the rocket from the side, with its CG and CP, and
  in 3D, and flies it on the same engine as `hpr sim`: the apogee with its two ranges, the static
  margin, the rail exit speed and the cautions. It is a first piece, built from this repository.
  It doesn't edit, plot or save yet, and every flight starts from one simple launch
  ([The app](app.md); [the first window](decisions-and-roadmap.md#m9-1a)).
- **`hpr sim` reads by name.** Its readout leads with the static margin, and the center of
  gravity and center of pressure it came from. Then come the apogee with its two ranges, the
  rail exit speed, the ejection delay and the descent speed under open parachutes. Each height and speed is in SI, with
  feet or feet per second in parentheses ([units](cli.md#units)). A design with no rail
  buttons or lugs draws a warning that its rail exit speed reads high
  ([the rail's warning](VALIDATION.md#the-rail-warnings)). Three more
  warnings concern the flight's path: a motor lit after the apogee, a sustainer unstable after the
  split and a steep angle from [tip-off](glossary.md#tip-off) to a second off the rail
  ([the flight's path](VALIDATION.md#the-late-split-and-off-rail-warnings)). Three concern a
  weather profile: it gives no humidity, its wind is a table near the ground, or nothing
  checks its time ([the weather's](VALIDATION.md#the-weather-warnings)). Three concern how
  the rocket turns: two on canted fins, one on the Earth's rate
  ([roll and the Earth's rate](VALIDATION.md#the-roll-and-earth-rate-warnings)). It ends with how far to trust
  it, from 60 logged flights ([how far to trust a result](decisions-and-roadmap.md#m0-9c3)). It
  calls configurations and parts by name, such as `[C6-5]` for a configuration the file leaves
  unnamed ([readable output](decisions-and-roadmap.md#m4-5d)). It flies a `.ork` file's
  parachutes and streamers, and its powered separations, one or several
  ([powered separation in `hpr sim`](decisions-and-roadmap.md#m4-5g1);
  [several separations](decisions-and-roadmap.md#m4-5g2)). It also flies a payload dropped with
  nothing left to burn, when its own parachute opens at the split
  ([a payload's split](decisions-and-roadmap.md#m4-5g3)). A rocket's `.json` carries no
  parachute. A Rust program flies separations and parachutes.
  [Getting started](getting-started.md) flies a first rocket, and [The builder](the-builder.md)
  builds and flies one of your own in a few calls. A Python program flies the parachutes of a
  rocket it builds part by part, or a design file's with `recovery=True`, but no staging
  ([Python](python.md)).
- **Not every `.ork` file's motors fly offline.** HPR Sim reads a `.ork` file
  ([`.ork` design files](format/ork.md)), but a file rarely carries its motors' curves. On the
  file's curves and the bundled catalog, 154 of the 170 motor configurations of the reference
  library and OpenRocket's examples fly, before `hpr sim`'s design checks
  ([the counts](format/ork.md#motors-in-the-reference-library)). `hpr sim` looks for a missing curve
  on ThrustCurve.org and keeps what it finds. After that one fetch, 116 of the 170 fly as saved,
  45 more with `--accept-design-errors`, and 9 are refused
  ([how many fly](format/ork.md#how-many-configurations-hpr-sim-flies)). Its parachutes and streamers fly as OpenRocket
  flies them ([Recovery](physics/recovery.md#from-an-openrocket-file)). `hpr sim --motor` flies
  one with a motor you give ([The command line](cli.md#hpr-sim)).
- **Monte Carlo runs give the apogee's spread and landing ellipses, from Rust, the command line or
  Python.** A [Monte Carlo](glossary.md#monte-carlo) run flies a rocket many times with its mass,
  drag, motor, wind and rail scattered. It's seeded and reproducible
  ([Monte Carlo dispersion](monte-carlo.md)), and it draws the ellipse its landings fall in
  ([Landing ellipses](monte-carlo.md#landing-ellipses)). On 60 logged flights, with wide spreads
  from published figures, a run's 90% apogee range held the log on 51. Its 50% range held it on 23. Most misses were flights that ended below the range
  ([how often the ranges hold](accuracy.md#how-often-the-apogee-ranges-hold-the-logs)).
  `hpr sim` prints both ranges under its apogee, each with that count, and draws them as a band
  on its plot ([the apogee's ranges](cli.md#the-apogees-ranges)).
  [`hpr mc`](cli.md#hpr-mc) runs one on
  any design `hpr sim` flies, and exports every flight as CSV. For a design without staging,
  `hpr.MonteCarlo` returns the same flights to Python as NumPy arrays, but not the ellipses
  ([Python](python.md#monte-carlo)). Morris screening and Sobol' indices rank which inputs matter
  most ([Sensitivity analysis](sensitivity.md)). CMA-ES finds the values of a design's numbers
  that hit a target. For example, it finds the ballast and body length for an apogee target of
  3,048 m (10,000 ft) with a chosen margin. CMA-ES also chooses a motor and a nose cone within a competition's
  limits, and NSGA-II weighs apogee against stability ([Optimization](optimization.md)). Their
  answers are only as good as HPR Sim's flight models. Competition rule files aren't built yet.
  The [app](app.md) opens and flies a design; it doesn't plot, edit or optimize one yet.
- **A damaged file gets an error, or a value from what was left, on the damage the tests try.** Each
  reader is tried on cut, changed and arbitrary bytes, for a crash or a hang ([Damaged files](format/damaged-files.md)).
- **The flight-log analyzer gives readings within bounds; twelve state intervals, and the smoother gives a health card.** `hpr analyze` and
  the Python package read a flight log on its own, with no design file and no simulation. They use
  its format's reader, or the column mapping or record layout you write for your own logger
  ([Reading your own logger](your-own-logger.md)). They give liftoff, apogee, the top speed,
  landing, the flight time and the descent under each canopy. From an accelerometer along the
  rocket's axis they also give the top acceleration and burnout. Burnout and each leg of the
  descent came with [the rest of the readings](decisions-and-roadmap.md#m7-2c). Each reading comes
  within a stated bound, or is withheld with the reason the log can't support it
  ([Reading a flight log](reading-a-flight-log.md)). A GPS track gives no reading, and a board's
  three axes give no top acceleration. Two logs of one flight, or one logger to a stage, go on one
  timeline by a shared liftoff and read side by side, never averaged
  ([two logs of one flight](reading-a-flight-log.md#two-logs-of-one-flight)). `--ghost` writes the
  logs' paths for a viewer, as JSON, CZML or glTF. With `--design` it lays the design's simulated flight
  beside them ([ghost files](format/ghost-files.md)).
  `--temperature`, the pad's air on the day, also corrects the apogee, the top speed and the
  descent rate. Their intervals are checked on synthetic flights only
  ([the day's air](cli.md#the-days-air)). Like `hpr weather` and
  `hpr motors show`, it ends with how far to trust its figures
  ([units and trust notes on every readout](decisions-and-roadmap.md#m0-9c4)).

  Here are notes on some of the readers. Most say what the reader was checked against:

  - AltOS's raw downloads, the `.eeprom` files of the board's own log, match AltosUI's exports on
    every value converted to SI, in all 9 samples that have one. One export's acceleration, zeroed
    at +1 g, is counted apart ([AltOS raw downloads](decisions-and-roadmap.md#m7-1c10),
    [the layout](format/flight-logs.md#altoss-eeprom)).
  - The ARTS2's `.odf` is in units from its own calibration, and holds the same records as its raw
    CSV. It agrees with DataAnalyzer's export in all 3 samples: the acceleration within half a
    count, the barometric altitude in order only
    ([ARTS2 raw data](decisions-and-roadmap.md#m7-1c11),
    [the layout](format/flight-logs.md#the-arts2s-raw-data)).
  - The words of Missile Works' RTx GPS tracker's `.rtx` file are decoded from the files. They
    agree with mDACS's CSV and text exports on every fix but the last, which the exports leave out,
    in all 5 samples. Every field agrees in 4, and positions and altitudes in the fifth
    ([Missile Works' RTx](decisions-and-roadmap.md#m7-1c12),
    [the layout](format/flight-logs.md#missile-works-rtx)).
  - A table from a logger no other reader knows is read only as far as its header states its
    units, each unit held to the column's name and values. Of the 31 sample tables, 224 columns
    are read in a stated unit, and the rest kept as written
    ([tables read by their headers](decisions-and-roadmap.md#m7-1c13),
    [the layout](format/flight-logs.md#tables-read-by-their-headers)).
  - GPX 1.0 and 1.1 files: each value of three invented files equals an independent reader's
    ([GPX tracks](decisions-and-roadmap.md#m7-1d1), [the layout](format/flight-logs.md#gpx),
    [the register's row on GPX](evidence.md#g1)).
  - A zip archive of a flight's files is unpacked to read each one
    ([archives and two readers' variants](decisions-and-roadmap.md#m7-1c7)).
  - An Excel workbook's sheets are each read as a file. Every cell of the 16 sample workbooks
    agrees with an independent reader's ([Excel workbooks](decisions-and-roadmap.md#m7-1c14),
    [the layout](format/flight-logs.md#excel-workbooks)).
  - Eggtimer and RRC3 exports saved by a European locale's spreadsheet are read, with decimal
    commas tested on invented files. In the survey, six team tables are read by the column mapping
    RocketPy states for them
    ([mappings a publisher states](decisions-and-roadmap.md#m7-1c15),
    [the mappings](format/flight-logs.md#mappings-a-publisher-states)).
  - A team flight computer's binary records, from a raw file or a console capture's base64, are
    read by a layout the caller states. Every field of the 5 sample files matches the team's own
    decoded table ([binary records by a stated layout](decisions-and-roadmap.md#m7-1c16),
    [the layout](format/flight-logs.md#binary-records-by-a-stated-layout)).
  - A Blue Raven's USB download keeps only the records whose CRC checks, each held to its stated
    length, and reads the fields its manual lists. Every value of the 2 sample files matches the
    survey's own decoding
    ([the Blue Raven's USB download](decisions-and-roadmap.md#m7-1c17),
    [the layout](format/flight-logs.md#the-blue-ravens-usb-download)).
  - Every value of the 8 sample files from a course's Teensy data logger matches the survey's own
    decoding ([a course's Teensy data logger](decisions-and-roadmap.md#m7-1c18),
    [the layout](format/flight-logs.md#a-courses-teensy-data-logger)). Each unit no line states is
    held to the flight's physics: the barometer's altitude to its pressure by the BMP180's
    formula, 1 g at rest, the time to apogee.
  - A team's radio telemetry packets are read as its flight computer logged them, as a receiver
    heard them, and inside an RTF document. Every packet a receiver or an export holds that the
    onboard log also holds matches the log's, field for field
    ([radio packets](decisions-and-roadmap.md#m7-1c19),
    [the layout](format/flight-logs.md#one-teams-radio-telemetry-packets)).
  - A Raven FIP export pasted into a workbook with its header missing is read under a stated
    header ([workbooks with a reading beside](decisions-and-roadmap.md#m7-1c20),
    [the layouts](format/flight-logs.md#a-fip-export-pasted-below-no-header)). The two sample
    sheets match the `.FIPa` of the same flight, sample by sample. Every cell of the sample
    AltiMAX `.xls` export is checked by an outside reader, and each of its heights follows its
    pressure by the standard atmosphere's formula.
  - A MARSA altimeter's download is read in feet and g. Its units are held to an AltOS board's in
    the same flight, the apogee 0.981 and 0.986 times its. AltOS's radio telemetry decoded to a
    table is read by its header, and a table cut from an AltOS export by AltOS's state numbers. An
    AltOS export a spreadsheet re-saved keeps each formula as text
    ([altimeters' other text](decisions-and-roadmap.md#m7-1c21),
    [the layouts](format/flight-logs.md#a-marsa-download)).
  - A table whose header states too little, or that has none, is read by a column mapping. The
    sample tables' mappings each hold every unit to a physical check
    ([tables by mapping](decisions-and-roadmap.md#m7-1c22),
    [the layout](format/flight-logs.md#tables-a-mapping-holds-to-physics)).

  [The layouts read](format/flight-logs.md) covers each format. The first readers came with
  [the record, a survey and three families](decisions-and-roadmap.md#m7-1a) and
  [RRC3, Eggtimer and Blue Raven CSV](decisions-and-roadmap.md#m7-1b).
  [GPS tracks](decisions-and-roadmap.md#m7-1c1), [text loggers](decisions-and-roadmap.md#m7-1c2)
  and [club layouts](decisions-and-roadmap.md#m7-1c3) followed. Every sample log in a layout HPR
  Sim knows is read. The formats with no sample, such as CATS's, are
  [listed as needing samples](format/flight-logs.md#formats-that-need-samples)
  ([the register's row on these formats](evidence.md#g9)). `hpr compare` sets a log against a simulation of it.
  `hpr fit` fits the drag, impulse, wind and mass to a log, from the command line and Python
  ([the fit on the command line](decisions-and-roadmap.md#m7-3f)).

<a id="how-far-to-trust-it"></a>

## Accuracy so far

[Accuracy](accuracy.md) gathers every result so far, gaps included. The accuracy work aims first
at the flights most rocketeers make, the core band: up to Mach 2.5. It assumes angles of attack of
15° or less. The wider envelope runs to Mach 3.5, at any angle
([the operating envelope](VALIDATION.md#operating-envelope)). So far, whole flights are checked
mostly below about Mach 1.15.

Faster flights still fly, and they say so. A flight carries a flag when it goes beyond the
validated range, at a high angle of attack, outside the core band or beyond the envelope
([the envelope flags](decisions-and-roadmap.md#m1-14a1)). A flight that meets a known error in
HPR Sim's drag, its stability or the flight's path warns by its issue number
([the lists](VALIDATION.md#operating-envelope)). The warnings came in steps:
[drag](decisions-and-roadmap.md#m1-14a2), [stability](decisions-and-roadmap.md#m1-14a3),
[four more and a flight unstable under power](decisions-and-roadmap.md#m10-1d2), and
[the flight's path](decisions-and-roadmap.md#m10-1d6). A flight whose static margin falls below
zero while a motor burns says its apogee isn't a prediction. The results so far:

- **Whole flights match RocketPy's in height, speed and time when both codes fly the same drag.**
  Six of RocketPy's example rockets agree within 3% on apogee, speeds, burnout and flight time
  ([the whole-flight cases](decisions-and-roadmap.md#m2-1b2)). So does where they go, except for
  two rockets that leave the rail slowly in a wind. There, four things move HPR Sim's drift. Two
  RocketPy leaves out: its [body lift](glossary.md#body-lift) and its fins' force at a steep angle.
  The others are its later release from the rail and, for one rocket, its simpler fin model. They put the
  apogee's drift −5.048% and −16.417% from RocketPy's, and the landing's −11.204% and +15.710%
  ([report][report]; [Accuracy](accuracy.md#whole-flights-against-rocketpy)). With HPR Sim's own drag, against
  RocketPy flying the drag its examples ship, HPR Sim's heights differ from RocketPy's by
  −11.371% to +9.381% ([report][report]). The larger gaps are where the two drags differ most. HPR Sim's
  drag is well below the example's for two rockets. It's above it at high speed for Prometheus
  2022, which flies through Mach 1
  ([Accuracy](accuracy.md#whole-flights-with-each-codes-own-drag)).
- **Against 12 public real flights, HPR Sim's apogees miss by 9.4% on average,** outside the 5%
  target ([the register's row on these misses](evidence.md#g24)). One by one they miss by
  −29.68% to +9.36%. HPR Sim's
  height is read the way each log's barometric altimeter reads the air. Seven of the 12
  altimeters are assumed to be barometric. Four are from the seven flights compared first
  ([the register's row on those altimeters](evidence.md#g21)), and three from EuRoC 2022
  ([the register's row on those three](evidence.md#g39)). Drift
  isn't compared yet. Speed is, for six of the seven compared first, and on five of them along the descent too
  ([that report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md);
  [real flights](accuracy.md#real-flights),
  [report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md)).
- **OpenRocket's apogees miss the same 12 flights by 9.3% on average.** That's too close to HPR
  Sim's for 12 flights to say which is better. OpenRocket's average is the smaller, by 0.1 points.
  HPR Sim was also developed with these flights in view, which favors it. Their designs and
  weather are published, with links to their logs. Any simulator can be scored on them by the same
  rule ([The open benchmark](benchmark.md)).
- **Against 60 more real flights, from a private collection, HPR Sim and OpenRocket both
  over-predict the logged apogee.** HPR Sim reads 6.2% above the logs on average and OpenRocket 6.7%,
  and they agree with each other within 5% on all 60. HPR Sim's average miss is the smaller, 10.9%
  against 11.3%. Neither meets the 5% target. Each flight was
  rechecked against the collection's own catalog of its sources
  ([the collection rechecked](decisions-and-roadmap.md#m2-3c5)). On the 68 flights both fly, the
  gap between the two codes is split by cause, and drag is the largest part on 62
  ([the split](accuracy.md#the-gap-between-the-two-codes-by-cause)). By Mach number, the
  largest share of that drag difference, in mean absolute value, is below Mach 0.8
  ([the bands](accuracy.md#the-drag-part-by-mach-band)). The largest term in that share is the
  base drag ([by term](accuracy.md#the-slowest-band-by-term)).
  On a NACA missile model's measured flight below Mach 0.8, HPR Sim's base drag reads high behind its
  long boattail. It is 1.2 to 1.8 times the measured under power, and 2.7 to 4.3 times coasting. Too much
  drag, so an apogee that reads low. Behind a boattail it keeps $d_B/d_1$ of the flat-base value, on
  Stoney's rule. Here $d_B$ is the base's diameter and $d_1$ the boattail's fore diameter
  ([the base under power](accuracy.md#the-base-under-power-against-a-measured-flight)).
  On the 3 that only just pass Mach 1 (1.08 on average) with a tangent-ogive nose, flying OpenRocket's
  nose pressure drag in HPR Sim lifts its apogee by 1.32% of OpenRocket's on average. That sizes a
  difference between the codes, not which is right
  ([the nose's line](accuracy.md#the-tangent-ogive-noses-line)). The flights' owners allow only
  aggregate numbers
  ([private collection](accuracy.md#real-flights-of-the-private-collection),
  [report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md)).
- **The scoreboard sets HPR Sim beside OpenRocket and RocketPy, axis by axis,** each number read
  from these reports. It opens with how many of its cells are measured. Where HPR Sim and another
  tool both are, it says which is ahead, and each cell nothing measures yet names the milestone
  that will. CI fails when one of HPR Sim's numbers there gets worse, unless a decision record
  accepts it ([the scoreboard's milestone](decisions-and-roadmap.md#m0-10);
  [Accuracy](accuracy.md#the-scoreboard);
  [scoreboard](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md)).
- **The scoreboard counts the steps to a first answer:** opening a design's `.ork` file, flying it
  and getting its landing spread. HPR Sim takes 2 commands or 10 lines of Python, from files a
  test runs. Neither OpenRocket nor RocketPy does all three from the `.ork` file. OpenRocket 24.12
  opens and flies one in 7 clicks but has no Monte Carlo, and RocketPy reads no `.ork` file
  ([steps to a first answer](decisions-and-roadmap.md#m0-11);
  [Accuracy](accuracy.md#the-scoreboard)).
- **The descent under a parachute matches RocketPy's.** The comparison flies the descents of five
  of RocketPy's [example rockets](glossary.md#example-rockets) in both codes:
  - Each starts from the same state near apogee, with the first parachute opening at once.
  - Both codes get the same [drag areas](glossary.md#drag-area) and wind.
  - RocketPy's parachutes can add random noise, which would make each run differ; it's switched
    off.
  - HPR Sim uses RocketPy's formula for gravity. It also uses RocketPy's way of interpolating the
    wind, that is, of working out the wind between the heights it's given.

  Six numbers are compared for each rocket. They're the descent time, the mean descent rate, the
  descent rate at landing, and the [drift](glossary.md#drift) in total, to the east and to the
  north. All 30 agree with RocketPy's within 3%; the largest difference is +2.865%. That shows the
  two codes agree on the descent physics, not that either matches a real flight. The committed
  [validation report][report] has every number, and [Recovery](physics/recovery.md) explains the
  comparison.
- **Each model is tested on its own**: against exact answers, and against its source's tables or
  worked examples where it prints them. Several parts are also tested against RocketPy. Each test
  states its [tolerance](glossary.md#tolerance). The largest known gaps:
  - The drag was checked at Mach 0.3 against other programs' curves (below), and from Mach 0.6 to
    4.63 against NASA's Arcas Robin wind tunnel. There it reads high at every speed measured, 12% to 32%
    from Mach 1.5 with its fins on. Only 3 of 44 measurements are within the 10% target set before measuring
    ([Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel)). The normal force
    and center of pressure were checked at Mach 0 against Barrowman's worked examples. From Mach
    0.6 to 4.63, against the same wind tunnel, they miss at Mach 0.8, 0.9, 0.95 and 1.2 on the
    short model, and at 0.9, 1.0, 1.2, 1.8 and 2.3 on the long one. Where the center of pressure
    misses up to Mach 1.2, it reads 0.67 to 2.42 calibers aft of the tunnel's, the flattering side
    for the margin; the short model's miss at Mach 1.2 is on lift alone. At Mach 1.8 and 2.3 the long model's
    center of pressure reads 0.52 to 0.53 calibers forward, the cautious side. From Mach 2.96 up,
    both are within target.
    [Aerodynamics](physics/aero.md#normal-force-through-mach-1) reports the current comparison and
    its measured range.
  - The drag was compared with drag curves that come with RocketPy's example rockets, labeled as
    [RASAero II](glossary.md#rasaero-ii)'s (another rocket aerodynamics program). The curves don't
    record the fins' edges or the surface finish, so HPR Sim's copies of the designs follow a
    declared guess. HPR Sim is within 10% in five of the seven cases.
  - HPR Sim's drag is 19% low for Cavour, another of RocketPy's examples, near Mach 0.85. The cause isn't known yet.
  - HPR Sim's drag is 45% below Valetudo's example curve at Mach 0.3. Valetudo is the rocket that
    [Getting started](getting-started.md) flies. Its references disagree with each other, though.
    At Mach 0.3 the example curve gives a [drag coefficient](glossary.md#drag-coefficient) of
    1.05, 1.44 times the 0.73 in an [OpenRocket](glossary.md#openrocket) file of the same rocket.
    With that file's own surface finish, launch lugs and shape, HPR Sim's drag coefficient is 0.78,
    about 7% over the file's 0.73 ([`drag_what_if.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/drag_what_if.rs) prints it;
    [Aerodynamics](physics/aero.md#drag-verification)).
  - The Recruiter is a six-fin model rocket that J. S. Barrowman works through in his 1970 report
    Centuri TIR-33. HPR Sim follows his [method](glossary.md#barrowmans-method) for the normal
    force. For the Recruiter, HPR Sim's [normal-force slope](glossary.md#normal-force-slope), how
    fast the sideways force grows with angle of attack, is 2.87% above his printed value. On the
    fins alone it's 3.42% above. Most of that comes from a different rule for six fins
    ([Aerodynamics](physics/aero.md#verification)).
  - [Tumbling](glossary.md#tumble-recovery) drag is −10 to +19% off its source's own drop tests.
    A part that separates falls with no drag until its parachute opens, except a dropped booster or
    middle stage, which tumbles from the split. So the speed its parachute opens at can read high
    after a long fall. It can also read low for a light part split off while still climbing. A
    booster's can too, as its tumble slows it more than a real one slows
    ([Recovery](physics/recovery.md)).
- **You can check it yourself.** [Getting started](getting-started.md#checking-it-yourself) shows
  how. Run a program that shows how much the drag moves the apogee, or trace any number with
  [Checking a claim](checking-a-claim.md). Or compare HPR Sim's apogee by hand with your own
  altimeter's or another simulator's.

## Reading these pages

New here? [Getting started](getting-started.md) builds HPR Sim and flies a first rocket.
[How a flight is simulated](how-a-flight-is-simulated.md) follows a flight from the pad to the
ground, linking the page for each model on the way.

Have an OpenRocket design? Three how-to guides take it through `hpr` on the command line:
[Fly your .ork](fly-your-ork.md), [Pick a motor](pick-a-motor.md) and
[Check stability for a certification flight](stability-for-certification.md).

Want the physics behind a number? *Rocketry explained* holds guides that explain it, each figure
drawn from HPR Sim's own results:

- [Trusting a simulation](trusting-a-simulation.md): how far a simulated apogee has been from
  real flights, and which way it errs.
- [Stability in flight](stability-in-flight.md): how the center of pressure moves with speed and
  angle, against a wind tunnel.
- [When fins flutter](when-fins-flutter.md): what a flutter speed means, and which errors flatter
  it.
- [Drag through the speed of sound](drag-through-mach-1.md): how drag climbs near Mach 1, what the
  finish adds, and which way HPR Sim's drag errs against a wind tunnel.

Each model page opens with *In short*: what it models, its sources, how well it is validated and
what it leaves out. Below that, it names the code that implements the model, the sources it follows
and the tests that pin it.

Sources are cited by a short key in square brackets, such as **[N09]** for Niskanen's 2009 thesis
on model rocket simulation. The full reference is near the top of the page.

Equations are typeset as a textbook sets them, here and on GitHub. The code's documentation writes
them in plain text. For example, once its drag balances its weight, a rocket under a parachute
falls at the steady speed

$$
v_e = \sqrt{\frac{2 m g}{\rho\, C_D S}}
$$

where $m$ is its mass, $g$ gravity, $\rho$ the air's density and
$C_D S$ the parachute's [drag area](glossary.md#drag-area)
([Recovery](physics/recovery.md#the-descent)).

Terms are defined in the [Glossary](glossary.md). [Checking a claim](checking-a-claim.md) shows
how to trace any number to its source, its test and its validation.

The code itself is documented in [the API reference](api.md), which Rust's documentation tool
generates from the source. It lists every public type and function. Each crate's front page links
back to the pages here that explain its models.

Three kinds of label link to the project's records on GitHub, which
[Decisions and the roadmap](decisions-and-roadmap.md) introduces:

- A *milestone*, such as [M1.8](decisions-and-roadmap.md#m1-8), is a step of the
  [roadmap][roadmap], the ordered plan of work.
- A *decision record*, such as [ADR-011][adr-011], explains a significant choice and the
  alternatives that were considered. All of them are in the [decision log][decisions].
- A *Loft lesson*, such as [Loft lesson L15](decisions-and-roadmap.md#l15), is a mistake found in
  Loft, the project that came before HPR Sim. A test here guards against it, or will once its
  milestone ships. They're listed in [Lessons from Loft][lessons].

Every page's source is a Markdown file in the repository's
[`docs/` folder](https://github.com/nrdptel/fusionspace-eridanus/tree/main/docs). The pencil icon
at the top of a page opens its source in GitHub's editor, where you can propose a fix.

Under each page's title, one sentence in larger gray type says what the page covers. Each of its
two to six sections starts under a thick rule in the text's color.

### Taking part

[Getting involved](getting-involved.md) helps you find a club, a youth program or a mentor, and
lists the ways to take part in this project. The [code of conduct][conduct] holds for everyone who
does, and says [how to reach the maintainer in private][report-conduct]. If something here is hard for you to use,
with a screen reader, a keyboard, large text or any other way, [report a barrier to
access][barrier]. It's answered like a bug.

### The header and the theme switch

The theme switch, Auto, Light, Dark and Field, sits in the header before the print and edit
buttons on a window 960 px wide or wider. On a narrower one it's at the top of the table of
contents, and on a phone it's behind the menu button. Auto follows your system's light or dark
setting. Field is the design system's theme for reading outdoors, at the pad. It differs from
Light in three ways: a white page instead of a gray one, darker secondary text, and stronger
rules ([Field in the switch](decisions-and-roadmap.md#m0-17b1)). It prints the same as Light. A choice you make is kept in your
browser, for this site only. Each button's tooltip says what its theme looks like, or what it's for.

With the keyboard, Tab reaches every button in the header. On a phone, Enter or Space on the menu
button, the three-line icon named *Toggle Table of Contents*, opens the table of contents and moves
to its first control, the theme switch.

### The footer

Each page but the print page (the whole guide on one page, below) ends with one line: the
FusionSpace mark and the name FusionSpace HPR, *Version* and the last release's number, *Issued*
and the date of the commit the site is built from, a chip with the site's status, and *About HPR
Sim*, a link back to this page. The version and the date can be weeks apart. The chip reads *In
preparation* before the version is out, and *Released* once it is. Either way, the pages describe
the `main` branch, which may hold work after the last release. The [title block](#title-block) at the end of this page is the
site's about box: it says what each entry means, and writes the status in capitals, as a
drawing's title block does.

### Printing

A page prints in the light theme's colors, whichever theme you read it in, without the table of
contents or the buttons. Each link's address follows it in parentheses. For another site that's
the whole address, and for a page of this one it's the path from the page, such as
`cli.html#units`. The line with the version and date closes the page, without the footer's link
to this page. The printer icon at the top,
*Print the guide*, opens a cover with a *Print the guide* button, which prints every chapter one
after another, then the whole [title block](glossary.md#title-block). That runs long, since it
holds every chapter and its links' addresses. Printed to a PDF file, the guide reads offline.

## Title block

The table below is the site's title block. It's the box in an engineering drawing's corner that
says what a document is, who issued it, when, and which sources it rests on. Its fields follow ISO
7200, the standard for drawings' title blocks. Its entries describe the whole site and this
version of HPR Sim. The line at the foot of every page but the print page takes the version, the date and the status
from it. The printed guide ends with the whole block, its own title added as "Page" after the
site's. `FS-ACHERNAR · SW · TOOL 001` is HPR Sim's number in the register of FusionSpace, the
family of tools it belongs to: Achernar, the simulator's internal name, then software tool 1.

<div class="title-block">

| Field | Entry |
|---|---|
| Owner | FusionSpace |
| Title | FusionSpace HPR · Sim: a flight simulator for hobby and high-power rockets, and its documentation |
| Designation | `FS-ACHERNAR · SW · TOOL 001` |
| Version | 0.2.3, released 2026-12-26; release 0.2.2 came out 2026-12-23, 0.2.1 2026-12-22, 0.2.0 2026-12-21 and 0.1.0 2026-10-08 ([what each holds](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md)); the site is built from the repository's `main` branch |
| Date of issue | <span id="issue-date">the date of the commit the site is built from</span> |
| Status | RELEASED: these pages describe the `main` branch, so a page may describe what was added after release 0.2.3; how far to trust each result is in [Accuracy so far](#accuracy-so-far) |
| Units | SI (meters, kilograms, seconds) first. Every command's text adds US units in parentheses: feet after heights and distances, feet per second after speeds, miles per hour after the wind, °F after the air's temperature, g after an acceleration and inches after stations along the rocket and a motor's size; `hpr motors show` adds ounces or pounds. The plot gives a second scale in feet, feet per second and g. This site's pages, unlike the program's output, keep a motor's nominal size in millimeters alone, as motors are named (`a 54 mm motor`); every other height, distance, size and speed on them gives its US units in brackets, checked as conversions ([house style](writing.md)). JSON and exported files stay SI ([units](cli.md#units)) |
| Data | Thrust curves: ThrustCurve.org's solid motors, catalog captured 2026-10-28. `hpr` writes that date in words in a sentence (`as of October 28, 2026`); a JSON field that holds the date and the files it exports keep `2026-10-28`. Atmosphere: U.S. Standard Atmosphere 1976, or a sounding or forecast you supply or fetch ([weather](weather.md)). Magnetic field: WMM2025. Accuracy: the committed [validation report][report]. Every source and its terms: [third-party notices][notices]. |
| Fonts | Archivo and Cascadia Mono, SIL Open Font License 1.1, served from this site; no page asks another server for anything |

</div>

[barrier]: https://github.com/nrdptel/fusionspace-eridanus/issues/new?template=a-barrier-to-access.md
[report-conduct]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/CODE_OF_CONDUCT.md#reporting-an-issue
[conduct]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/CODE_OF_CONDUCT.md
[adr-011]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0011-rigid-body-flight-equations-of-motion.md
[decisions]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md
[lessons]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/loft-lessons.md
[notices]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/THIRD-PARTY-NOTICES.md
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md
[roadmap]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ROADMAP.md
