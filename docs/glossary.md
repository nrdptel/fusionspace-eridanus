# Glossary

Look up any term these pages use, with a short definition and a link to the page that models or uses
it most.

Terms are listed alphabetically in six groups by first letter. Each term has its own heading, so
any page can link straight to one; a site search jumps to it. Headings show as written,
in each name's own spelling. Where HPR Sim uses a term in a particular way (a
sign, a frame, a reference point), the entry says so.

> **How far to trust it.** These are definitions, not results: each of the 207 terms follows the
> model page it links. The site's build checks that every link here, and every link other pages
> make to a term's heading, leads somewhere. The spelling check reads every entry. If this page
> and a model page ever disagree, the model page is the authority.

## Digits and A to C

### 6-DOF (six degrees of freedom)

A simulation that follows all six ways a rigid body can move: its position along three axes and its
rotation about three. HPR Sim flies a rocket in 6-DOF from rail exit on. On the rail it has one
degree of freedom, along the rail. Under an open parachute it is a point mass whose attitude is
frozen. See [Rigid-body flight](physics/flight.md#phases).

### 90% interval

A range meant to hold the true value nine times in ten. The nine in ten is a claim about a set of
flights like those it was checked on, not about every flight. How often it really holds is its
[coverage](#coverage). HPR Sim's are checked on [synthetic flights](physics/synthetic-flights.md),
whose truth is known. No real flight has checked them yet. A reading's 90% interval is narrower
than its [bound](physics/log-readings.md#what-each-bound-holds), the size every error stayed
within on the tuning set. It need not hold its own reading: liftoff is read late, so its
interval lies before it. `hpr analyze` gives one for twelve readings, the
[smoother](physics/smoother.md) one for each estimate, and `hpr fit` one for most of what it fits.
See [Flight-log readings](physics/log-readings.md#the-90-intervals).

### Accuracy census

The count of the numbers the validation reports hold HPR Sim to, one row each, kept as it was last
accepted. CI fails when a row moves by more than its *slack*, a small share of the bound it is
judged by. It fails too when a row changes its *standing* (pass, within target, not flown and so
on), or comes or goes. CI fails until the change is accepted with a written reason. It
holds a number to where it was, not to the truth. See [Accuracy: the census](accuracy.md#the-census).

### Adaptive time step

A time step the integrator (the part that steps the equations forward in time) chooses for itself.
It estimates each step's error, and shrinks or grows the next step to keep that error within a
[tolerance](#tolerance). HPR Sim's default method, Dormand-Prince 5(4) at `rtol = atol = 1e-8`, puts
Valetudo's apogee (one of RocketPy's example rockets) within 2e-6 m of a far tighter run. See
[Time integration and events](physics/integration.md#methods).

### Added mass

The air a canopy pushes along as it speeds up or slows down relative to the air, counted as extra
mass with no weight. In steady descent it changes nothing.
RocketPy includes it in its parachute descent and HPR Sim doesn't. For NDRT 2020's main, one of the
[example rockets](#example-rockets), RocketPy's added mass is 15.9 kg against the rocket's 20.8 kg.
That makes it the likely cause of the largest difference between the two codes' descents. See
[Recovery](physics/recovery.md#against-rocketpy). A stage's added mass, next, is something else.

### Added mass (a stage's)

Mass a stage carries beyond what its parts weigh, such as glue and paint weighed on the finished
rocket. HPR Sim adds it to the stage's parts as a point: at the parts' center, or at a
[station](#station) the design gives. It is how an OpenRocket stage's mass override is read when
its *override for all subcomponents* box is unticked. Boosters strapped beside the core
(a [parallel stage](#parallel-stage)) carry one for the set, not one each. Not the air a canopy
pushes along, above.
See [A stage's added mass](physics/design.md#a-stages-added-mass).

### AGL (above ground level)

Height above the launch site. A recovery device's altitude trigger is a height above the launch
site. A flight ends when the center of mass comes back down to the site's height. See
[Recovery](physics/recovery.md#triggers-lag-and-release) and
[Rigid-body flight](physics/flight.md#events-and-termination).

### Air start

A motor lit in flight, some time after launch, rather than on the pad. It can be in the same stage as a motor lit at launch. OpenRocket's *Airstart timing* example has a K550W lit at launch beside a 3-ring of I211W motors. They light 1, 2, 4 or 6 s after launch, or in one configuration at launch. In HPR Sim each motor has an ignition. It lights at launch, at a time, a delay after another motor's burnout, or a delay after its stage separates. A `.ork` file's ignitions are read into these ([`.ork` design files](format/ork.md#delays-and-ignition)). Each flight of OpenRocket's air-start example is within 5% of OpenRocket's apogee and largest speed ([M1.9c](decisions-and-roadmap.md#m1-9c), a two-stage and a cluster design against OpenRocket). See [Staging](physics/staging.md#when-a-motor-lights).

### Angle of attack

The angle between the rocket's axis and the airflow it meets. In HPR Sim it is the total angle $\alpha$
between the body axis, pointing to the nose, and the rocket's velocity relative to the air. It runs
from 0 to $\pi$ (180°). The simulator's aerodynamics are small-angle models, so results at large
angles, off the rail in a strong crosswind and near apogee, are the least trustworthy. See
[Frames](physics/frames.md#aerodynamic-angles) and
[Aerodynamics](physics/aero.md#validity-and-open-questions).

### API reference

The documentation of FusionSpace HPR's code: every public type, function and constant, generated
from the source by rustdoc, Rust's documentation tool. It is part of this site, and on GitHub it has
to be built; see [The API reference](api.md).

### Apogee

The highest point of a flight, where the rocket stops climbing. HPR Sim finds it as the moment the
center of mass's rate of climb above the [WGS 84](#wgs-84) ellipsoid falls through zero. It does
not use the launch frame's up axis, whose flat plane rises above the curved Earth with
distance. The rise is 7.8 m (26 ft) at 10 km (6.2 mi). From a [flight log](#flight-log),
`hpr analyze` reads it by another rule. It takes the filtered height track's highest value, at
the middle of the run of samples that hold it. See [Rigid-body flight](physics/flight.md#events-and-termination)
and [Flight-log readings](physics/log-readings.md#each-reading).

### Average thrust

A motor's [total impulse](#total-impulse) divided by its [burn time](#burn-time), in newtons (N), as
ThrustCurve.org defines it. It is the number in a [motor designation](#motor-designation). See
[Solid motors](physics/motor.md#thrust-curve).

### Barometric altimeter

A flight computer that finds its height from the air pressure it measures. It converts the
pressure to an altitude with the [standard atmosphere](#standard-atmosphere) and subtracts the
pad's. The air of the day is rarely standard. On a hot day a column of air is taller and pressure
falls more slowly with height. The altimeter then reads less than the height climbed, 6.5% on a
day 20 K warmer than the standard
([worked example](physics/atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads)). On
a cold day it reads more. HPR Sim reads its own flight the same way when it compares with a log; see
[Accuracy: real flights](accuracy.md#real-flights).

### Barrowman's method

J. S. Barrowman's 1966–67 method for the [normal-force slope](#normal-force-slope) and
[center of pressure](#center-of-pressure-cp) of a slender finned rocket. It works out each nose,
transition and fin set on its own and sums the results. HPR Sim follows it, with extensions
from Niskanen's 2009 thesis. Four of Barrowman's five printed examples agree within 1%, and the
six-fin Recruiter's slope is 2.87% high. See [Aerodynamics](physics/aero.md#verification).

### Base drag

The drag on a rocket's flat aft end, its base. HPR Sim works it out on the base's area, with a coefficient of $0.12 + 0.13\,M^2$ below Mach 1 and $0.25/M$ above it ($M$ the [Mach number](#mach-number)). While a motor burns, the simulator subtracts the burning motors' cross-section from that area ([power-on drag](#power-on-and-power-off-drag)). This follows Niskanen, who takes from Fleeman that a base the size of the motor has no base drag. OpenRocket 24.12 keeps the whole base's drag, and HPR Sim can fly that rule for a comparison. OpenRocket's development line takes out the nozzle exit only when an exit diameter is entered. On a NACA missile model's measured flight below Mach 0.8, whose motor case is wider than its base, HPR Sim's rule leaves no base drag under power and reads low, so the apogee reads high ([which error flatters](drag-through-mach-1.md#which-error-flatters)); the whole base reads high, and the jet more than doubled the base drag, which neither rule does ([the base under power, against a measured flight](accuracy.md#the-base-under-power-against-a-measured-flight)). Two NACA RM-10 models measured a push on the base from Mach 0.8 to 1.8, so against those HPR Sim's rule reads high ([#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667)). On one private design's supersonic flight, `C06/1`, the choice moves HPR Sim's apogee difference from OpenRocket's by about 31 percentage points. That is more than any other known cause ([#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633)). Behind a [boattail](#boattail) the base's pressure is higher and the simulator lowers the base drag to match: below Mach 0.8 the base keeps the base's diameter over the boattail's fore diameter of the flat-base value, from a wind-tunnel rule held to one measured flight ([the base under power, against a measured flight](accuracy.md#the-base-under-power-against-a-measured-flight)); faster than sound by the supersonic rule ([Boattails faster than sound](physics/aero.md#boattails-faster-than-sound)). See [Aerodynamics](physics/aero.md#drag).

### Baseline

A logger's reading of a sensor at rest on the pad, which it takes as zero for later readings.
Ozark Aerospace's ARTS2 altimeter keeps two: its barometer's, the "Zero Altitude baseline", and its
accelerometer's, the "Zero G baseline". HPR Sim reads both from the flight's `.odf` file. See
[Flight logs](format/flight-logs.md#the-arts2s-raw-data).

### BATES grain

A cylindrical propellant grain with a hole along its axis (the bore), which burns on the bore and,
unless inhibited, on both ends. HPR Sim can place a motor's propellant as a stack of identical BATES
grains. That sets how the motor's center of mass and inertia change as it burns. See
[Solid motors](physics/motor.md#where-the-propellant-is).

### Bearing

A direction on the ground, measured clockwise from true north: 0° is north, 90° east, 180° south
and 270° west. [Getting started](getting-started.md#what-it-printed) gives the landing point as a
distance and a bearing from the pad. A [wind direction](#wind-direction) is a bearing too: the one
the wind blows from. A compass gives a magnetic bearing; add the
[declination](#declination-magnetic) to make it true.

### Bias

The mean of an error with its sign kept, over a set of flights: a steady lean one way. On the
[scoreboard](#scoreboard) it is the mean apogee error over a set of logged flights, as a
percentage of the logged apogee. Above zero, the simulated apogee comes out higher than the log
on average. Misses either side cancel in the mean, so a bias near zero can hide large ones. The
mean absolute error drops the signs and shows their size. A [residual](#residual)'s mean shows a
lean too, over one phase of one flight. Its sign is the other way round: logged less simulated. See
[Accuracy: the scoreboard](accuracy.md#the-scoreboard) and the scoreboard's
[bias table][scoreboard-bias].

### Boattail

A transition at the tail that narrows toward the aft end. Its normal-force slope is negative, so it moves the [center of pressure](#center-of-pressure-cp) forward. Below Mach 0.8 HPR Sim counts its pressure drag as a share of the base drag on the area it removes. The share is all of it for a short, steep boattail and none for a long, gentle one. Faster than sound a boattail has its own [wave drag](#wave-drag), which the simulator takes from a handbook chart. The chart matches measured boattails of 3° to 10° within about a quarter, and reads high for steeper ones. See [Boattails faster than sound](physics/aero.md#boattails-faster-than-sound).

### Body frame

The axes fixed to the rocket. The origin is the nose tip, on the axis. $z_B$ points along the axis
toward the nose, so every part lies at $z_B \le 0$. $x_B$ is the design's zero direction around the
body (the one fins and rail buttons are placed from), and $y_B$ completes a right-handed set.
See [Frames](physics/frames.md#body-frame-b).

### Body lift

A sideways force on the body itself, not the fins, when the rocket flies at an angle to the
airflow. It grows with the square of the sine of the [angle of attack](#angle-of-attack). So it is
nothing at small angles and large at steep ones, such as a slow rocket leaving the rail into a
crosswind. HPR Sim sizes it by Jorgensen's crossflow drag, which depends on the body's length over
its diameter and on how fast the air crosses it. Before [M1.8e6](decisions-and-roadmap.md#m1-8e6)
it used Galejs's constant. RocketPy leaves it out. See [Aerodynamics](physics/aero.md#body-lift).

### Booster

The aft part of a staged rocket: the stages behind the separation, whose motor lights first and
which are dropped when the stack separates. After a powered separation HPR Sim flies it as a point
mass under its own recovery devices. One of them must be open from the separation: `hpr sim`
tumbles it from the split until its own parachute opens. Its motors must have burned out by then. See [Staging](physics/staging.md).
Boosters can also be strapped beside the core instead of behind it, a
[parallel stage](#parallel-stage).

### Boundary layer

The thin layer of air next to the rocket's skin, slowed by friction with it. It grows thicker
toward the tail: on a model rocket a meter long it can be a centimeter or more thick at the base.
Skin friction comes from it, and where it is thick it softens what the outer flow does, such as the
expansion around a [boattail](#boattail). HPR Sim takes it as turbulent everywhere. See
[Aerodynamics](physics/aero.md#drag).

### Burn time

How long a motor burns, in seconds, by the NFPA 1125 rule that ThrustCurve.org uses. It runs from
the moment the thrust first reaches 5% of its peak to the moment it last falls to 5% of its peak.
It is not the time of the thrust curve's last point, which is [burnout](#burnout). See
[Solid motors](physics/motor.md#thrust-curve).

### Burnout

The moment a motor stops producing thrust. In HPR Sim it is the time of the thrust curve's last
point. From then on the thrust, the propellant flow and the propellant left are all zero. A flight
records a burnout event and steps exactly to it, because the equations change there. From a
[flight log](#flight-log), `hpr analyze` reads it from the accelerometer. It is where the reading
is least after it falls through zero, the end of the thrust's fall. A log with no accelerometer
gives only a [floor](#floor), the top speed's time less its bound. See
[Solid motors](physics/motor.md#thrust-curve) and
[Flight-log readings](physics/log-readings.md#each-reading).

### Caliber

A length measured in body diameters. A nose cone three calibers long is three times as long as its
base diameter. A [stability margin](#stability-margin) is usually quoted in calibers, and there the
caliber is the rocket's [reference diameter](#reference-area). That is the widest body by default,
or the first nose cone's base or a given diameter if the design says so. After a powered
separation the margins are the sustainer's, in its own diameter. See
[Shapes](physics/shapes.md#solids-of-revolution) and
[Flight metrics](physics/metrics.md#stability-margins).

### Canard

A fin set near the nose, ahead of the main fins. Its normal force acts well forward, so it moves the [center of pressure](#center-of-pressure-cp) forward, and as speed rises its slope grows too. See [Aerodynamics](physics/aero.md#your-rockets-center-of-pressure).

### Cant

The small angle at which fins are set to the rocket's axis, turning each about its own span. The
air then pushes each sideways and the rocket spins. HPR Sim measures it in radians, positive
turning fin 0's leading edge toward $-y_B$ ([Body frame](#body-frame)). Fin 0 is the one along
$+x_B$. A positive cant spins the rocket clockwise seen from ahead of the nose, looking aft. See
[Roll: forcing and damping](physics/aero.md#roll-forcing-and-damping).

### Center of dry mass

The center of mass of the rocket with its motor's propellant gone: the empty rocket, motor casing
included. It does not move during the flight, so RocketPy follows this point, and the comparisons
with RocketPy measure speeds and drifts there. The [center of gravity](#center-of-gravity-cg) of
the loaded rocket lies aft of it while the motor burns. See
[Accuracy](accuracy.md#whole-flights-against-rocketpy).

### Center of gravity (CG)

The point where the rocket's mass balances. The model pages call it the center of mass, which in
uniform gravity is the same point. It moves as the propellant burns, and HPR Sim recomputes it at
every instant from the parts and the motors. See
[The design tree](physics/design.md#motors-and-configurations) and
[Mass properties](physics/mass.md).

### Center of pressure (CP)

The point along the rocket where the [normal force](#normal-force) acts, given as a
[station](#station) aft of the nose tip. HPR Sim finds it by averaging each component's own center
of pressure, weighted by its [normal-force slope](#normal-force-slope), at small angles of attack. A
rocket is statically stable when its CP is behind its [center of gravity](#center-of-gravity-cg).
See [Aerodynamics](physics/aero.md#conventions).

### Choke

Air through a tube chokes when it reaches the speed of sound inside it: no more air can pass.
Friction along the wall speeds the air up as it goes, so a longer tube chokes at a lower speed at
its inlet. A tube's length is often given in bores, its length over its inner diameter, so a tube
three bores long is three times as long as it is wide inside. The air's speed at a tube's inlet
isn't known to be the rocket's, and no source found relates the two. HPR Sim's
[tube fin](#tube-fin) model takes each tube's air as unchoked while the rocket flies below Mach
0.8, whatever the tube's length;
[#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767) tracks where that may fail.
See [Aerodynamics](physics/aero.md#tube-fins).

### CIPM-2007

The formula for moist air's density, from its temperature, pressure and humidity, that the International Committee for Weights and Measures (CIPM) adopted in 2007. HPR Sim's humid-air density is checked against it, within 0.047% over 15 to 27 °C. See [Atmosphere](physics/atmosphere.md).

### Clopper-Pearson bound

A bound on a share that was counted on a sample: 50 flights of 60 is one sample's share, and the share over all such flights could be higher or lower. The Clopper-Pearson interval gives the shares the count could have come from, at a stated confidence, with no assumption beyond each flight counting or not (C. J. Clopper and E. S. Pearson, *Biometrika* 26(4), 404–413, 1934). It is never narrower than its confidence claims, so it errs wide. How often a range holds what it claims to hold is its [coverage](#coverage); a bound like this one says how well a count of flights pins that down. [Monte Carlo](monte-carlo.md#failed-flights-are-counted) uses its one-sided form for the share of flights that reach a height, and [Accuracy](accuracy.md#how-often-the-apogee-ranges-hold-the-logs) its two-sided form for how often a run's apogee ranges hold real flights.

### Closed form

An answer written as an exact formula, such as the parabola a body follows in a vacuum, rather than one computed step by step. HPR Sim's analytic tests compare the code with closed forms, the first of the [four kinds of evidence](accuracy.md#four-kinds-of-evidence) on Accuracy.

### Cluster

Several motors in one rocket, burning side by side. They share one mount of several like tubes (an OpenRocket `3-ring`, say), or each has its own mount. HPR Sim lights each motor at its own ignition (at launch unless told otherwise). It sums their thrusts and masses. It adds the turning moment of any motor set off the axis, as when one motor of a cluster fails to light (a "motor out"). Tests check this against hand calculations. OpenRocket's cluster example, read from its `.ork` file with a motor in every tube, flies within 5% of OpenRocket's apogee and largest speed. Three of its apogees are compared with OpenRocket's flight with no parachute, since its parachute opened before apogee. See [M1.9c](decisions-and-roadmap.md#m1-9c), a two-stage and a cluster design against OpenRocket, and [Clusters](physics/design.md#clusters).

### CMA-ES

The covariance matrix adaptation evolution strategy, N. Hansen's [optimization](#optimization) method. It samples designs from a cloud (a normal distribution) and moves the cloud toward the better ones. From them it learns which way and how far to step next. It needs only the order of the results, not their slopes. See [Optimization](optimization.md).

### Code-to-code comparison

Flying the same rocket or the same part of a flight in HPR Sim and another simulator, from the same
inputs, and comparing the numbers. It is the third of four [kinds of evidence][levels], and it
shows that two codes agree, not that either matches a real flight. HPR Sim's parachute descents
agree with RocketPy's within 3% on all 30 numbers compared. Whole flights are in
[Accuracy](accuracy.md#whole-flights-against-rocketpy). See
[Recovery](physics/recovery.md#against-rocketpy).

### Configuration

One choice of motors for a rocket design, at most one in each motor mount, named by an id such as `h54`. A design can hold several, such as the same rocket on different motors, and a flight names the one it flies. Each motor lights at launch unless its ignition says otherwise ([Staging](physics/staging.md#when-a-motor-lights)). See [Your own rocket](your-own-rocket.md#the-program-step-by-step) and [The design tree](physics/design.md#motors-and-configurations).

### Coriolis acceleration

The sideways acceleration that anything moving over the rotating Earth appears to have, $-2\boldsymbol{\Omega} \times \mathbf{v}$.
Here $\boldsymbol{\Omega}$ is the Earth's rotation (7.292115e-5 rad/s) and $\mathbf{v}$ the velocity in the Earth-fixed launch
frame. It is the only rotating-Earth term HPR Sim adds, since the centrifugal part is already inside
[normal gravity](#normal-gravity), and it is on by default. It is small: in one test it moves a
3 km (9,843 ft) parachute descent's landing point 0.37 m (1.2 ft) east. See
[Gravity](physics/gravity.md#what-normal-gravity-is).

### COTS motor

A commercial off-the-shelf motor: a solid rocket motor bought from a manufacturer, single-use or as
a reload for a reusable case. HPR Sim covers only these for now. It carries ThrustCurve.org's whole
catalog of them, and flies each with a curve file by name ([The bundled motors](physics/motor.md#the-bundled-motors)). See [Solid motors](physics/motor.md) and [Start here](start-here.md#what-the-simulator-is).

### Covariance

How two quantities vary together. It is positive when both tend to be high together and negative when one tends to be high while the other is low. It is zero when neither says anything about the other. For distances on the ground it is in square meters (m²). A spread of points on the ground has three numbers: the variance east (the square of the [standard deviation](#standard-deviation)), the variance north, and their covariance. Together they give the shape and the turn of a [landing ellipse](#landing-ellipse). See [Monte Carlo dispersion](monte-carlo.md#landing-ellipses).

### Coverage

How often a range holds the true value, as a share of the cases checked. A
[90% interval](#90-interval) with the coverage it claims holds the truth on nine flights in ten.
Coverage holds over a set, not on each flight or each design. A count on a sample pins it down
only so far, and a [Clopper-Pearson bound](#clopper-pearson-bound) says how far. HPR Sim measures
it on synthetic flights for its 90% intervals, and on logged flights for a
[Monte Carlo](#monte-carlo) run's apogee ranges. See
[Accuracy](accuracy.md#how-often-the-apogee-ranges-hold-the-logs).

### Crate

A Rust package: the unit that Rust code is built, versioned and shared in. FusionSpace HPR is split
into crates, so a program takes only the ones it needs. Two are `hpr_core`, for the maths and the
Earth, and `hpr_sim`, for the flight. Their published names add a `fusionspace-` prefix
(`fusionspace-hpr-core`); code keeps the short name. See [The API reference](api.md#the-crates).

### CRS (coordinate reference system)

The definition that turns a file's coordinates into places on Earth. It holds an ellipsoid and its
datum (where the ellipsoid sits), and either latitude and longitude or a map projection such as UTM.
Most have an [EPSG code](#epsg-code). HPR Sim's elevation-file reader takes latitude and longitude
on a datum within a few meters of [WGS 84](#wgs-84). See
[A launch site's elevation](elevation.md#what-it-reads).

## D to F

### DATCOM

The *USAF Stability and Control DATCOM* (Data Compendium), the U.S. Air Force's handbook of methods and
charts for estimating an aircraft's or missile's forces from its shape, and a U.S. Government work. HPR Sim
takes two drag rules from it past Mach 1: a tangent ogive nose's and an airfoil fin's. See
[Aerodynamics](physics/aero.md#drag-through-mach-1).

### Decision record (ADR)

A short record of a significant choice, the alternatives considered and why one was picked,
labeled like [ADR-011][adr-011] (the rigid-body flight decision). All of them are in the
[decision log][decisions]. See [Decisions and the roadmap](decisions-and-roadmap.md).

### Declination (magnetic)

The angle from true north to the north a compass shows, positive when magnetic north lies east of
true north. A compass bearing becomes a true one by adding it: at Spaceport America in 2026 it is
about +7.75°. HPR Sim computes it from the [World Magnetic Model](#world-magnetic-model-wmm). See
[The magnetic field](physics/magnetic.md#what-declination-is).

### DEM (digital elevation model)

A grid of ground heights, one per cell. An example is the US Geological Survey's (USGS) 1-arc-second map of the United States,
whose cells are about 30 m (98 ft) across. Most DEMs are published as [GeoTIFF](#geotiff) files. See
[A launch site's elevation](elevation.md#from-an-elevation-file-of-your-own).

### Deployment

The moment a recovery device, such as a parachute, comes out to its full line length (line stretch)
and starts to fill. In HPR Sim it follows the device's trigger (apogee, a height above the ground, a
time, or a motor's [ejection delay](#ejection-delay)) after a set lag. The flight's first deployment
switches the rocket to the descent, as a point mass. See
[Recovery](physics/recovery.md#triggers-lag-and-release).

### Descent rate

How fast a rocket falls under its recovery device, in m/s. Once drag balances weight it settles at
the equilibrium descent speed

$$
v_e = \sqrt{\frac{2 m g}{\rho C_D S}},
$$

with $m$ the mass, $g$ gravity, $\rho$ the
air density and $C_D S$ the [drag area](#drag-area). Take a 1.1 kg rocket under a 1 m (39 in) flat
canopy with $C_D$ 0.8, in air of 1.225 kg/m³. It falls at 5.294 m/s (17.37 ft/s). See
[Recovery](physics/recovery.md#the-descent).

### Design file

A rocket design saved as text, so it can be kept, shared and read back. HPR Sim's own is the [HPR design format](format/hpr.md), in a `.hpr` file. That is one JSON document with a versioned header, the rocket, its motor configurations, recovery and stored simulations. A `.hprz` is the same document in a zip archive, with other files beside it, such as flight logs. `hpr sim` flies both, and `hpr convert` writes them from a `.ork`. The `rocket` inside it is the JSON of the simulator's `Rocket` type, which `hpr sim` also reads on its own. Each key is a Rust field's name, with its unit in the name (`length_m`). A mounted motor is written out in full, thrust curve included. The format is version 0.2, and while its major number is 0 it can still change ([versions](format/hpr.md#versions)). An older document is migrated when it is read, but keep the source file too. See [Your own rocket](your-own-rocket.md#as-a-design-file).

### Digest

OpenRocket's fingerprint (a hash) of a motor's thrust-curve data. A `.ork` file records it for each
motor, and OpenRocket uses it to find that curve in the motor database it ships. HPR Sim uses it to
find a curve the file embeds, one a caller supplies, or the bundled file holding that curve
([the motor a design file names](physics/motor.md#the-motor-a-design-file-names)). Two different motors can, rarely, share a
digest. See [the `.ork` format](format/ork.md#motors-in-the-reference-library).

### Dispersion

The uncertainty given to one input of a [Monte Carlo](#monte-carlo) run, as a [standard deviation](#standard-deviation). It says how far the rocket's mass, its motor's impulse or the wind's speed may differ from the plan from one flight to the next. See [Monte Carlo dispersion](monte-carlo.md#what-each-dispersion-does).

### Dormand-Prince and RK4

Two ways of stepping the equations of motion through time. Dormand-Prince 5(4), also called
`DOPRI5`, makes two estimates on each step and shrinks or grows the step to keep their difference
under a [tolerance](#tolerance). It is HPR Sim's default. RK4, the classic fourth-order Runge-Kutta
method, takes steps of a fixed size. See [Time integration](physics/integration.md#methods).

### Downwash

The air a lifting surface turns downward as it lifts. A fin set behind another flies in the air the
front set has turned, so it meets the flow at a smaller [angle of attack](#angle-of-attack) and
lifts less than it would alone. HPR Sim leaves this out: it takes each fin set's normal force as if
it flew alone, so with one set behind another the margin may read high
([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). See
[Fins](physics/aero.md#fins).

### Drag area

A recovery device's drag coefficient times the area that coefficient is measured on, $C_D S$, in m².
The drag force is the [dynamic pressure](#dynamic-pressure) times it. HPR Sim takes it directly
(RocketPy's `cd_s`) or from a canopy's diameter and its coefficient on the
[nominal area](#nominal-area). HPR Sim adds up the drag areas of every open device. See
[Recovery](physics/recovery.md#drag-area).

### Drag coefficient

Drag divided by [dynamic pressure](#dynamic-pressure) and an area: a number without units that says
how draggy a shape is. For the rocket, $C_{D0}$ is the coefficient at zero
[angle of attack](#angle-of-attack) on the [reference area](#reference-area). It is built up from skin
friction, pressure, base and fin terms, or read from a table instead. For a parachute, Knacke's
$C_{D0}$ is on the canopy's [nominal area](#nominal-area), a different convention. See
[Aerodynamics](physics/aero.md#drag) and [Recovery](physics/recovery.md#drag-area), and
[Drag through the speed of sound](drag-through-mach-1.md) for how it changes with speed.

### Drag crisis

A sudden fall in a blunt body's drag coefficient over a narrow range of [Reynolds number](#reynolds-number). It comes as the flow along its surface turns turbulent and stays attached further round. For a cylinder lying across the flow it comes at a Reynolds number of a few hundred thousand. For streamers, Carruthers and Filippone report a sudden drop near 7.2e5, which they put down to a change in how the streamer oscillates. HPR Sim's recovery models include none. See [Recovery](physics/recovery.md#tumble).

### Drift

How far a rocket ends up sideways from where it started, in meters: a horizontal distance, with
an east and a north part. The whole-flight reports measure it from the pad, from where the
[center of dry mass](#center-of-dry-mass) starts on the rail. Their apogee drift
(`apogee_drift_m`) runs from there to apogee, and their landing drift (`landing_drift_m`) to the
landing point. The recovery comparison with RocketPy flies the descent alone, so there it runs
from the shared start near apogee to the landing point. In still air a small drift remains from
the [Coriolis acceleration](#coriolis-acceleration): 0.19 m (0.6 ft) for Valetudo's descent. See
[Accuracy](accuracy.md#whole-flights-against-rocketpy) and
[Recovery](physics/recovery.md#against-rocketpy).

### Drogue and main

The two parachutes of a dual-deployment recovery. The small drogue opens at or near apogee, so the
rocket falls fast but steadily. The large main opens lower down for a slow landing. In HPR Sim
it can release (cut away) the drogue once it is fully open. RocketPy's Calisto example flies a
drogue of 1.0 m² [drag area](#drag-area) and a 10 m² main that opens at 800 m (2,625 ft). See
[Recovery](physics/recovery.md#triggers-lag-and-release).

### Dynamic pressure

The pressure of the oncoming air due to its motion, $q = \tfrac12 \rho V^2$, with $\rho$ the air density and $V$
the airspeed, in pascals (Pa). Every aerodynamic force is $q$ times a reference area times a
coefficient, so forces grow with the square of airspeed. Near apogee, where the rocket is slow, $q$
is small. See [Frames](physics/frames.md#aerodynamic-angles) and
[Rigid-body flight](physics/flight.md#aerodynamics-in-flight).

### ECEF (Earth-centered, Earth-fixed)

The $x$, $y$, $z$ frame that turns with the Earth. Its origin is the Earth's center of mass. $+Z$
points along the rotation axis to the north pole, $+X$ through the prime meridian at the equator,
and $+Y$ to 90° east. HPR Sim converts between it and latitude, longitude and height on the [WGS 84](#wgs-84)
ellipsoid. See [Frames](physics/frames.md#earth-centered-earth-fixed-ecef) and
[Geodesy](physics/geodesy.md).

### Effective exhaust velocity

A motor's thrust divided by its propellant mass flow, $c = F/\dot{m}$, in m/s. HPR Sim holds it constant
through the burn, $c = I/m_p$ (total impulse over propellant mass), so propellant burns in
proportion to the impulse delivered. It also refuses a motor whose $c$ lies outside the range of 200
to 5,000 m/s (656 to 16,404 ft/s). That catches a propellant mass given in the wrong unit, such as grams for
kilograms. ThrustCurve.org's catalog has a median of 1,866 m/s (6,122 ft/s). See
[Solid motors](physics/motor.md#propellant-consumption).

### Ejection

A piece of the airframe leaving the rest on a trigger, at a joint you choose rather than only at a
stage boundary. It can be a nose cone pushed off its airframe, a body section, or a payload carried inside.
Each piece then comes down on its own under its own recovery device. Pieces tied together by a
shock cord fly as one, so they are not an ejection. Compare [separation](#separation), which parts
the rocket at a stage boundary. In hobby use "ejection" often means the charge firing. In HPR Sim
that is a recovery device's trigger (see [ejection delay](#ejection-delay)). The charge's push
on the pieces can be given to the ejection as an impulse in newton-seconds. See
[Recovery: ejected pieces](physics/recovery.md#ejected-pieces).

### Ejection delay

The time from the end of a motor's [burn time](#burn-time) to its ejection charge, in seconds. It
starts where the thrust falls to 5% of its peak, as the motors' certifiers time it
([NFPA 1125](#nfpa-1125), §7.8.4). That is a little before [burnout](#burnout). Motor files list
the delays available, and `P` means plugged, with no ejection charge. HPR Sim reads a `0` as "zero
or plugged" rather than as ejection at burnout, because most files mean plugged. A `.ork` design
says `none` for plugged, so its `0` is a charge at burnout
([`.ork` files](format/ork.md#delays-and-ignition)). A recovery device can use a motor's delay as
its trigger. See [Solid motors](physics/motor.md#delays) and
[Recovery](physics/recovery.md#triggers-lag-and-release).

### Elementary effect

In [Morris's screening](#sensitivity-analysis), the change in a result when one input steps part of its range, the others held, scaled to the input's whole range. The mean of their sizes, $\mu^*$, ranks the inputs. See [Sensitivity analysis](sensitivity.md#morris-screening).

### Ellipsoidal height

Height above the [WGS 84](#wgs-84) ellipsoid, measured along the ellipsoid's normal, in meters. It
is HPR Sim's internal height, and it is not
[height above sea level](#height-above-sea-level-msl): the two differ by up to about 100 m (328 ft). See
[Frames](physics/frames.md#earth-centered-earth-fixed-ecef).

### EPSG code

A number naming a [CRS](#crs-coordinate-reference-system), a datum or a unit in the EPSG Geodetic
Parameter Dataset, which most mapping software shares. Code 4326 is latitude and longitude on
[WGS 84](#wgs-84), code 4269 on NAD83, code 5703 heights above NAVD88 in meters, code 9001 the meter. See
[A launch site's elevation](elevation.md#what-it-reads).

### ERA5

The European Centre for Medium-Range Weather Forecasts' [reanalysis](#reanalysis) of the whole
Earth's weather, every hour since 1940, on a quarter-degree grid. It comes from the
Copernicus Climate Data Store. Its pressure-level files give the temperature, wind and
[geopotential height](#geopotential-height) at each pressure level. See
[ERA5 weather files](format/era5.md).

### Evidence register

The list of the gaps these pages state in what backs a file reader, a model or a check, one row
each. A row gives the kind of evidence behind it (a real file, another program's answer, a
published layout, an argument). It also gives the kind that would settle it, and the open issue
that waits for it. A page that states a gap links its row. The build fails a gap stated in one of
the check's phrases with no row; a gap worded otherwise isn't caught. See [What backs each claim](evidence.md).

### Event

A moment the simulator locates exactly and records, such as liftoff, rail exit, burnout, apogee and
ground hit. In recovery it can be a trigger, a deployment, a release or a separation. The integrator finds
each as the zero of a function of the state, adding at most about 2e-12 s of error to the
solution's own. It stops there so the flight can change phase. See
[Time integration and events](physics/integration.md#events) and
[Rigid-body flight](physics/flight.md#events-and-termination).

### Example rockets

The rockets HPR Sim is compared on. Calisto, Valetudo, NDRT 2020, Prometheus, Juno III, Cavour and
Bella Lui come from RocketPy's own examples. Their designs, as the simulator reads them, are in the
repository's [`validation/designs/`][designs] folder. The Recruiter and Barrowman's other rockets
are worked examples from his papers, with their printed values in
[`barrowman-worked-examples.json`][barrowman]. See [Accuracy](accuracy.md).

### Fillet

A fin fillet: the rounded glue joint along a fin's root, filling the corner between the fin and the
body tube on each side. Its face is a circle of the fillet's radius. HPR Sim weighs fillets as
OpenRocket does, as a prism of that corner's section along the root chord, in their own material.
The aerodynamics leaves them out. See [Mass properties](physics/mass.md#fin-fillets).

### Fin-body carryover

The lift a fin set puts on the body tube beside its root: the fins turn the flow, and the body
between them carries some of the push. NACA Report 1307 gives it as a share of the fins' lift,
acting from the root's leading edge to about halfway back along it. On a fin with no taper, or whose
leading edge isn't swept, it sits at the front on long, low strakes and near Mach 1. HPR Sim, like
Barrowman's 1966 method and OpenRocket 24.12, counts the body's effect on the fins' own lift but
leaves the carryover out. That usually reads the margin low, the safe side.
Lift added ahead of the [center of pressure](#center-of-pressure-cp) moves it forward, which cuts
the margin. So where the center of pressure sits aft of where a set's carryover acts, a flight
warns of [#1020, the fins' carryover](https://github.com/nrdptel/fusionspace-eridanus/issues/1020).
See [Stability for certification](stability-for-certification.md#accuracy-of-the-margin).

### Fineness ratio

A nose cone's length divided by its base diameter. A 3:1 tangent ogive has a fineness ratio of 3,
which the pages also write as "fineness 3". For a shoulder, a transition that widens toward the
tail, the drag pages use its length over its rise in diameter. So a conical shoulder has the
fineness of the cone with the same surface angle. See
[Aerodynamics](physics/aero.md#bodies-of-revolution).

### Flare

A transition that widens toward the aft end, the opposite of a [boattail](#boattail). It can be a
conical skirt at the tail, or the step up onto a wider aft section. Its normal-force slope is positive, so
it moves the [center of pressure](#center-of-pressure-cp) aft, which is why one is sometimes added
for stability. Faster than sound, HPR Sim marches a conical flare through the shock-expansion method
while the shock at its corner stays attached. It reads a steeper one as a flare of the same radii
drawn out to that angle. What that is worth against the one measured flare in the sources is
[What a marched flare is worth](physics/aero.md#what-a-marched-flare-is-worth). How the model
works is [A flare through the method](physics/aero.md#a-flare-through-the-method). Where the march itself
stops, which is not where that shock detaches, is in
[Where a flare's march stops](physics/aero.md#where-a-flares-march-stops). A flare shallow enough
that its element is *reduced* is read by the older generalized method instead:
[A near-flat flare](physics/aero.md#a-near-flat-flare).

### Flattering side

The side of an error that makes a rocket look safer, or a plan surer, than it is. Which side that
is depends on the number and the plan. A flutter speed or a stability margin that reads high
flatters, and so does a load that reads low. A drift that reads short flatters a field's size. An
apogee that reads low flatters a waiver or a field's ceiling. For a contest's lowest altitude, or
a motor picked to reach a height, the high side flatters instead. See
[Trusting a simulation](trusting-a-simulation.md#which-miss-flatters) and
[Stability in flight](stability-in-flight.md#which-error-flatters).

### Flow separation

Air leaving a surface it can't follow, such as the aft end of a steep [boattail](#boattail), and
leaving a slow, recirculating region behind it. There the pressure is about the base's, not what
the attached flow would give. HPR Sim blends a boattail's drag toward that value between 16° and
30°, the band where measured boattails separate. Not the same as a [separation](#separation) of stages or
recovery bodies. See [Boattails faster than sound](physics/aero.md#boattails-faster-than-sound).

### Flight log

The record an [altimeter](#barometric-altimeter) or flight computer writes during a flight. It has a
row per sample, each with its time and what the logger measured then, such as its altitude. Its
format is the logger maker's. `hpr analyze` reads one and prints what it says, with no design file
([Reading a flight log](reading-a-flight-log.md)).

### Floor

A reading that holds one way only. It has up to three numbers: the reading, where the rule lands; the
floor itself, that reading less its bound; and, for a burnout or a clipped top acceleration, a
tighter **lower end**, the figure the truth stayed above in about 19 of 20 synthetic flights
(`lower_end_s`, `lower_end_m_s2`). The truth is at or above the floor (or, for a time, at
or after it), and may lie beyond it by any amount. Take burnout from the top speed on the
invented PerfectFlite flight. The reading is the top speed's time, 2.20 s, which the JSON gives as
`time_s`. The floor is 2.20 s less its 1.32 s bound, 0.88 s, which `hpr analyze` prints as
`no sooner than 0.88 s`. The errors the tuning set reports for a floor are the reading's, not the
floor's. `hpr analyze` gives a floor where the log can't show the other side:

- a top acceleration clipped at the part's range or held flat at its top, one whose thrust the
  accelerometer shows no end to, or one [sampled too seldom](physics/log-readings.md#an-accelerometer-sampled-too-seldom);
- an apogee close to the log's end; that log's top speed and smoothed apogee are floors too, and none of the three gives a lower end;
- burnout taken from the top speed;
- the height of a main's opening that a gap in the log may hide, or that HPR Sim sees was slow. It states no bound and can itself read high. The JSON marks
  it `height_is_floor`.

The JSON marks the others `is_floor`. See [Flight-log readings](physics/log-readings.md#each-reading).

### Flutter

A fin shaking itself apart. Above a certain speed, the air's push twists the fin and the twist
changes the push. The fin's bending and twisting then feed each other instead of dying out. How fast that
happens depends on the fin's outline and thickness, its [shear modulus](#shear-modulus) and the
air. HPR Sim screens for it with NACA TN 4197's criterion. See [Fin flutter](physics/flutter.md),
and [When fins flutter](when-fins-flutter.md) for what its speed means.

### Forebody

Everything of a rocket but its flat aft end, the base: the nose, the body tube, the fins and any
boattail. A wind-tunnel model sits on a [sting](#sting) that disturbs the air behind its base. So
tunnel reports often give the forebody's drag alone, as NASA's Arcas Robin reports do. HPR Sim
is compared with them on its drag without the base drag. See
[Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel).

### Forecast run (cycle)

One start of a weather model: it begins from the weather observed at one hour, the run's *cycle*,
and steps forward. Each *forecast hour* is the forecast for that many hours after the cycle. NOAA's
GFS starts a run every 6 hours and its RAP every hour. See
[NOAA forecasts: GFS and RAP](nomads.md#what-the-simulator-asks-for).

## G to L

### Gate and target

Two ways a validation result is held to a bound. A **gate** fails the test suite when a number
falls outside it, so a change that breaks agreement cannot merge. A **target** is the same kind of
bound, but a miss is only reported, with its explanation in the case file. A target never fails
the suite, and is used where neither side of the comparison is known to be right. That is the case for
HPR Sim's own drag against the drag RocketPy's examples ship. Either way the report is committed, so any number
that moves shows up in review. See [Accuracy](accuracy.md#whole-flights-with-each-codes-own-drag).
Separately from both, the [accuracy census](#accuracy-census) fails CI when any number it counts
moves, whether or not it is inside its gate or target.

### Geodesic

The shortest path between two places on the [WGS 84](#wgs-84) ellipsoid: the true distance
between them over ground that curves. Its length is the distance, and its direction where it
leaves is the [bearing](#bearing) to the second place. HPR Sim's flight output still measures the
landing on a flat map round the pad. See
[Geodesy](physics/geodesy.md#distance-and-bearing-geodesics).

### Geodetic latitude

Latitude as maps and GPS give it: the angle between the equator's plane and the
[WGS 84](#wgs-84) ellipsoid's normal through the point, positive north. Gravity depends on it: at
the surface it runs from 9.780 m/s² at the equator to 9.832 m/s² at the poles. See
[Frames](physics/frames.md#earth-centered-earth-fixed-ecef) and
[Gravity](physics/gravity.md#formulas).

### Geopotential height

A height measured by the work done lifting a unit of mass against gravity, divided by standard
gravity $g_0 = 9.80665\,\mathrm{m/s^2}$, in geopotential meters. Weather data give heights this way. Where
gravity is stronger than $g_0$, a geopotential meter is a little shorter than a meter. HPR Sim turns
it into height above sea level with the site's own gravity. See
[Atmosphere](physics/atmosphere.md#sounding-and-forecast-profiles) and
[ERA5 weather files](format/era5.md#how-the-simulator-reads-it).

### GeoTIFF

A TIFF image whose tags say where on Earth its pixels lie (version 1.1 of the OGC GeoTIFF Standard). In a
[DEM](#dem-digital-elevation-model) each pixel is a height. See
[A launch site's elevation](elevation.md#from-an-elevation-file-of-your-own).

### GRIB2

GRIdded Binary, edition 2: the World Meteorological Organization's binary format for weather on a
grid (WMO-No. 306, code FM 92). A file is a run of *messages*, each holding one variable on one
level over the grid. The values are packed as whole numbers, with a formula to turn them back. See
[NOAA forecasts: GFS and RAP](nomads.md).

### Grid point

A place where a weather model gives its values. Between grid points HPR Sim blends the four around a
site, weighting each more as the site nears it (bilinear interpolation). See
[NOAA forecasts: GFS and RAP](nomads.md#how-the-answer-becomes-a-sounding).

### Haack series

A family of nose and transition shapes drawn from the bodies of least [wave drag](#wave-drag) that
Sears and Haack worked out, set by one parameter, $C$: $C = 0$ is the von Kármán (least drag for
a given length and diameter) and $C = 1/3$ the LV-Haack (for a given length and volume). Its
profile is perpendicular to the axis at the tip, so the tip is blunt though it looks pointed, and
faster than sound HPR Sim flies it on a [Newtonian cap](#newtonian-cap). See [Shapes](physics/shapes.md#profiles).

### Height above sea level (MSL)

Height above mean sea level, as field elevations and soundings give it. HPR Sim queries the
atmosphere and the wind with it. HPR Sim gets it from [ellipsoidal height](#ellipsoidal-height) by
subtracting the geoid undulation $N$. That is the height of sea level above the ellipsoid, up to about
100 m (328 ft). The simulator has no geoid model, so a flight takes $N$ at the site as an input. See
[Atmosphere](physics/atmosphere.md#height-datum) and
[Frames](physics/frames.md#earth-centered-earth-fixed-ecef).

### Hypsometric equation

How thick a layer of air is between two pressures: the [geopotential](#geopotential-height)
thickness is

$$
\frac{R_d \bar{T}_v}{g_0} \ln\frac{p_{\mathrm{bottom}}}{p_{\mathrm{top}}},
$$

with $p_{\mathrm{bottom}}$ and $p_{\mathrm{top}}$ the pressures
at its bottom and top, and $R_d$ dry air's gas constant (287.05 J/(kg·K)). $g_0$ is standard gravity and
$\bar{T}_v$ the layer's mean [virtual temperature](#virtual-temperature) (WMO-No. 8, the *Guide to
Instruments and Methods of Observation*, eqs. 12.17 and 12.18). Warm air makes a thicker layer.
HPR Sim checks each row of a weather-balloon sounding against it; see
[Weather-balloon soundings](soundings.md#how-the-answer-becomes-a-sounding).

### Impulse class

The letter that ranks a motor by its [total impulse](#total-impulse), also called its motor class.
Class C covers 5.01 to 10.0 N·s, each letter after it doubles the top of the range, and the upper
limits are inclusive. See [Solid motors](physics/motor.md#thrust-curve).

### Inflation and filling time

How a parachute opens: from [deployment](#deployment), its drag area grows over the filling time
$t_f$ to its full value. HPR Sim can open it at once (RocketPy's model), over a fixed time, or on
Knacke's fill constant $n$. Then it is full after $n D_0$ through the air or his $t_f = n D_0/v$, whichever
comes first, with $D_0$ its nominal diameter and $v$ the airspeed as it opens. The simulator leaves out the drag's overshoot as a canopy fills. Opening at once, it
ignores how a light rocket slows while the canopy fills. So the opening load it reports is no safe
bound either way. See [Recovery](physics/recovery.md#inflation).

### Internal momentum

The momentum of the propellant and gas moving inside a burning motor. A thrust curve measured on a test stand already includes its effect. HPR Sim's equations of motion, like RocketPy's, add it again, so it is counted twice. HPR Sim keeps it that way so the two codes can be compared like for like. On Valetudo it adds 21 N to the push at liftoff and changes the burnout speed by at most 0.05 m/s (0.2 ft/s). See [Rigid-body flight](physics/flight.md#equations-of-motion).

### Inversion

A layer of air that warms with height, where air usually cools. These pages mean a morning's,
near the ground: the air at the pad cooler than the air a few hundred meters up. The standard
atmosphere, and the standard shifted to a pad's air with `--temperature`, cool with height to
11 km (6.8 mi) above sea level. So under an inversion the air aloft is warmer and thinner than the
air flown, and the rocket can climb higher than the simulated apogee. See
[a hot or cold day](cli.md#a-hot-or-cold-day).

### Jet damping

The damping of a rocket's turning by its own exhaust: gas leaving the nozzle carries away some of the rocket's rotation. HPR Sim includes it through RocketPy's equations of motion, so it acts only while a motor burns. See [Rigid-body flight](physics/flight.md#equations-of-motion).

### Lambert conformal projection

A map made by wrapping a cone around the Earth, touching it along one latitude, and unrolling it
flat. It keeps shapes true locally, so weather models over the mid-latitudes use it for their
grids. Its "up" points true north along one line of longitude only, so winds given along the map
must be turned to east and north. See
[NOAA forecasts: GFS and RAP](nomads.md#how-the-answer-becomes-a-sounding).

### Landing ellipse

An ellipse on the ground drawn around the landings of a [Monte Carlo](#monte-carlo) run so that it holds a chosen share of them, its *level*. Choose 95%, and the ellipse holds about 19 landings in 20. It is centered on their mean, and its axes lie along the directions the landings spread most and least. Its size comes from the [normal distribution](#normal-distribution). It is used to judge how likely a rocket is to come down inside a field. For a rocket that comes apart, the landings are those of the part that keeps the nose. See [Monte Carlo dispersion](monte-carlo.md#landing-ellipses).

### Launch frame (ENU)

The frame fixed at the launch pad, which the flight's position and velocity are kept in. Its axes
are $x_L$ east, $y_L$ north and $z_L$ up along the ellipsoid's normal at the pad, hence East-North-Up (ENU).
It turns with the Earth, so the equations add the
[Coriolis acceleration](#coriolis-acceleration). It is a flat plane, so $z_L$ is not altitude. At
10 km (6.2 mi) east of the pad the plane is 7.8 m (26 ft) higher above the ellipsoid than the pad. See
[Frames](physics/frames.md#launch-frame-l-east-north-up).

### Lay out

To turn a design's parts into a rocket: check how they fit together, fill in the
[automatic dimensions](physics/design.md#automatic-dimensions), place every part, and weigh each
stage with its overrides. A design that can't be laid out is refused, and the message says where
and why. See [Building the tree](physics/design.md#building-the-tree).

### Liftoff

The moment the rocket starts to move up the rail. It is when the push up the rail, mostly the
thrust, first beats the weight's pull down it and the rail's friction. The motor ignites a
little earlier, at time zero. If the motors burn out first, the flight ends on the pad. See
[Rigid-body flight](physics/flight.md#phases).

### Loft lesson

A mistake found in Loft, the project that came before FusionSpace HPR. An example is
[Loft lesson L15](decisions-and-roadmap.md#l15) (a shoulder's drag as its length goes to zero). A test here guards
against each one, or will once its milestone ships. See
[Start here](start-here.md#reading-these-pages) and [Lessons from Loft][lessons].

### Lip

A short flare at the very base of a rocket, rising from the end of a
[boattail](#boattail) or a step down. The Arcas Robin wind-tunnel models end in one, and a motor
retainer ring is another. Sitting in the wake of what narrows ahead of it, a lip sees slow, turned
air. So HPR Sim takes its drag away there and gives it no normal force faster than sound. See
[Aerodynamics](physics/aero.md#a-lip-in-a-boattails-wake).

## M to P

### Mach cone

Faster than sound, a disturbance such as a fin's tip can only affect the air downstream of it
inside a cone. The cone opens backward at the Mach angle, $\arctan\left(1/\sqrt{M^2 - 1}\right)$: 30° at Mach 2. HPR Sim
halves the fin's lift inside the cone from each tip. See
[Aerodynamics](physics/aero.md#fins-through-mach-1).

### Mach number

Airspeed divided by the local speed of sound, which the atmosphere gives from the air's
temperature. HPR Sim's normal force and drag both cover Mach 0 to 5, and a flight that reaches Mach
5 stops with an error. Both were checked against a wind tunnel from Mach 0.6 to 4.63. The tunnel
measured the forebody alone, and every drag reading there is high. Past Mach 1.6 the drag reads low instead
against three other references: [RASAero II](#rasaero-ii), [MIL-HDBK-762](#mil-hdbk-762)'s worked
example and the Basic Finner's free flights. The drag was also checked at Mach 0.3 against other
programs' curves. See
[Aerodynamics](physics/aero.md#fins-through-mach-1) and
[Aerodynamics](physics/aero.md#drag-through-mach-1).

### Mean aerodynamic chord (MAC)

An average of a fin's chords (its lengths along the airflow, root to tip), weighted so that the long chords count more. It is $\bar{c} = (1/A)\int c^2\,\mathrm{d}y$ over the span, $A$ being one fin's area. HPR Sim puts each fin set's [center of pressure](#center-of-pressure-cp) a quarter of the way back along it up to Mach 0.8. From there it moves aft, to the center of the load supersonic linear theory gives. See [Aerodynamics](physics/aero.md#fins-through-mach-1).

### Metric

One number a [validation case](#validation-case) compares between HPR Sim and its reference, such as
the descent time or the drift to the north. Each metric has its own [tolerance](#tolerance), also
called its gate. See [Accuracy](accuracy.md#the-descent-under-a-parachute-against-rocketpy).

### MIL-HDBK-762

*Design of Aerodynamically Stabilized Free Rockets*, a 1990 U.S. Army handbook for designing
unguided rockets, and a U.S. Government work. HPR Sim takes its fin-count factor from it. The
simulator's drag is compared with the handbook's worked example, a rocket whose drag it calculates term by term
from Mach 0.5 to 3.2. That is a calculation by the handbook's methods, not a measurement. See
[Aerodynamics](physics/aero.md#drag-against-mil-hdbk-762s-sample-calculation).

### Milestone

A step of the [roadmap][roadmap], the ordered plan of work, labeled like [M1.8](decisions-and-roadmap.md#m1-8)
(transonic and supersonic aerodynamics). The pages link a milestone where they say what it will
add. See [Decisions and the roadmap](decisions-and-roadmap.md).

### Monte Carlo

Flying the same rocket many times, its uncertain inputs drawn at random each time, to see how far the results spread: the apogee, the landing. Named after the casino, for the random draws. See [Monte Carlo dispersion](monte-carlo.md).

### Motor designation

A motor's name, such as `F32` or `L1150R`: the [impulse class](#impulse-class) letter, then the
[average thrust](#average-thrust) in newtons. Makers add their own codes around it, such as a
propellant letter (the `R` of `L1150R`). Others are the total impulse in N·s in front (`411I175`) or a delay
after a dash. A RASP `.eng` file's name field is meant to hold only the class and average thrust,
but often holds the full designation. See [RASP `.eng` files](format/eng.md#header-fields-r-header).

### netCDF

A file format for gridded data, such as weather over a map at several heights and times, from
Unidata. HPR Sim reads its two classic kinds; the newer netCDF-4 kind is HDF5 inside and is
converted first. See [ERA5 weather files](format/era5.md#the-netcdf-reader).

### Newtonian cap

The small blunt end of a nose tip that HPR Sim flies by [Newtonian theory](#newtonian-theory)
faster than sound, because the shock-expansion method, which marches the flow along the body, can't
start where the profile is perpendicular to the axis. Behind the cap, where the body's slope falls
to a set angle, that method takes over. It is checked on one sphere-cone only. A flight that uses
it warns of [#681, a blunt tip faster than sound](https://github.com/nrdptel/fusionspace-eridanus/issues/681). See
[Aerodynamics](physics/aero.md#blunt-tips).

### Newtonian theory

A simple rule for the pressure on the front of a body in fast flow. The air hits the surface and
loses the speed it had toward it. So the pressure rises with the square of the sine of the angle
between the surface and the wind, $C_p = C_{p,\max} \sin^2\delta$. $C_{p,\max}$ is the pressure coefficient
at the nose's stagnation point, where the air comes to rest behind a normal shock. It suits the steep, blunt front of a body
better than its shallow sides. HPR Sim uses it on the cap of a blunt or vertical nose tip faster
than sound, ahead of the shock-expansion method. See
[Aerodynamics](physics/aero.md#blunt-tips).

### NFPA 1125

The US National Fire Protection Association's code for making model and high-power rocket motors. ThrustCurve.org measures a motor's [burn time](#burn-time) by its rule, and HPR Sim does the same. See [Solid motors](physics/motor.md#thrust-curve).

### Nominal area

A parachute canopy's reference area, $S_0 = \pi D_0^2/4$, from its nominal diameter $D_0$; it includes
the vent and every other opening. Knacke's canopy drag coefficients, which HPR Sim uses, are on this
area. For a flat circular canopy they run 0.75 to 0.80, and the middle, 0.775, is HPR Sim's default. RocketPy's
default parachute coefficient of 1.4 is on a different area, so the two can't be compared directly.
See [Recovery](physics/recovery.md#drag-area).

### Normal distribution

The bell-shaped spread of a quantity that is the sum of many small, independent effects, described by its mean and its [standard deviation](#standard-deviation). A standard normal number has mean 0 and standard deviation 1. HPR Sim's [Monte Carlo](#monte-carlo) runs scatter each uncertain input by a standard deviation times such a number. Not to be confused with the [normal force](#normal-force). See [Monte Carlo dispersion](monte-carlo.md#what-each-dispersion-does).

### Normal force

The sideways aerodynamic force on a rocket flying at an [angle of attack](#angle-of-attack), square
to its axis and in the plane of the airflow. It acts at the
[center of pressure](#center-of-pressure-cp), and its coefficient $C_N$ is positive in the
direction the crossing air pushes the body. It is what makes a stable rocket
[weathercock](#weathercocking). See [Aerodynamics](physics/aero.md#conventions) and
[Frames](physics/frames.md#aerodynamic-angles).

### Normal gravity

The gravity of a smooth, spinning model Earth: the pull of the [WGS 84](#wgs-84) ellipsoid plus the
centrifugal effect of the Earth's rotation. It changes with latitude and height. By default
HPR Sim applies the full normal-gravity vector at the rocket's position, leaving out the real
Earth's local anomalies, typically within ±1e-4 of it. The standard gravity 9.80665 m/s² is a unit
convention, not a model of local gravity. See [Gravity](physics/gravity.md#what-normal-gravity-is).

### Normal-force slope

How fast the [normal force](#normal-force) coefficient grows with
[angle of attack](#angle-of-attack) at small angles, $C_{N\alpha}$, per radian. Each nose, transition and
fin set has its own, and the rocket's is their sum; a pointed nose cone's is 2. The
[center of pressure](#center-of-pressure-cp) is the components' positions averaged with these
slopes as weights. See [Aerodynamics](physics/aero.md#conventions).

### NSGA-II

The non-dominated sorting genetic algorithm II, K. Deb and co-authors' [optimization](#optimization) method for several goals at once. It breeds a population of designs and sorts parents and children into fronts by which designs beat which. It keeps the best half, spread out along the front. It finds a [Pareto front](#pareto-front) rather than one design. See [Trade-offs](optimization.md#trade-offs-a-pareto-front).

### Octave band

A range of frequencies, or of wavelengths, whose top is twice its bottom. The turbulence test splits the gust spectrum into octave bands and checks each against the Dryden formula. See [Turbulence](physics/turbulence.md#tests-that-pin-this).

### Opening load

The peak force a parachute puts on the rocket as it opens. Knacke writes it as $F = (C_D S)\, q\, C_x X_1$: the steady drag at the [dynamic pressure](#dynamic-pressure) $q$ at line stretch, times two factors. $C_x$ is for the canopy's overshoot when the load doesn't slow (1.7 for a flat circular canopy). $X_1$ is for how much the rocket slows while the canopy fills. HPR Sim leaves out the overshoot. With a filling time it already includes the slowing, so $X_1$ must not be applied on top; a canopy that opens at once has none. So the opening load it reports is no safe bound either way: don't size recovery hardware from it. HPR Sim reports the peak as the *opening shock*, an acceleration in m/s² (`max_descent_acceleration_m_s2`). It is the load over the mass of the part hanging from the canopy, without gravity. `hpr mc` prints it in m/s² and in g. See [Recovery](physics/recovery.md#the-opening-load).

### OpenRocket

A widely used open-source rocket design and simulation program. FusionSpace HPR may run it as an
external program to compare results. It never reads or copies its source code, whose license (GPL)
is incompatible with FusionSpace HPR's. The comparison with it is
[M2.2](decisions-and-roadmap.md#m2-2), the OpenRocket milestone. Its mass comparison
([M2.2a](decisions-and-roadmap.md#m2-2a)) and its flights
([M2.2d](decisions-and-roadmap.md#m2-2d)) are done.

### Optimization

Searching for the design that makes a chosen number as small (or as large) as it can be. An example is the squared miss from a target apogee. HPR Sim's optimizer is [CMA-ES](#cma-es). See [Optimization](optimization.md).

### Oracle

An independent program run to produce [reference values](#reference-value-and-fixture) for HPR Sim's
tests. Usually it is another simulator: RocketPy 1.13.0, OpenRocket 24.12 and MAPLEAF 0.8.16. OpenRocket serves so far for mass,
flights, and the reading of `.ork` design files and `.orc` parts catalogs. MAPLEAF flies three
subsonic flights straight up in calm air ([Three flights against MAPLEAF](accuracy.md#three-flights-against-mapleaf)). Other oracles are scripts that
evaluate a published formula in high precision, ThrustCurve.org's own statistics code, and GDAL
(through rasterio) for elevation files. All the oracles live under `validation/oracles/`. See
[Recovery](physics/recovery.md#against-rocketpy) and the [list of simulator oracles][oracles].

### Override

A measured mass, center of mass or inertia that replaces the value HPR Sim computes. It can be for one part, a part with everything attached to it, or a whole stage. Motors are never covered by one. See [The design tree](physics/design.md#overrides).

A part or a stage can also state its own drag coefficient, in place of the drag its shape gives,
as OpenRocket's *Override* tab does. See
[A part's stated drag coefficient](physics/aero.md#a-parts-stated-drag-coefficient).

Aerodynamic override tables are separate: another program's drag, or its normal force and center
of pressure, flown in place of HPR Sim's own. See
[Aerodynamics](physics/aero.md#the-normal-force-from-rasaero-ii).

### Parallel stage

A stage strapped beside the rocket instead of stacked behind it, such as a set of boosters around
a sustainer. The stage's copies are placed around a body tube, like [pods](#pod). The copies burn with
the core and drop at a separation of their own. OpenRocket calls it a *parallel stage* or *booster set*. See
[The design tree: Parallel stages](physics/design.md#parallel-stages) and
[Staging: Boosters beside the core](physics/staging.md#boosters-beside-the-core).

### Parallel-axis theorem

The rule for moving a moment of inertia from an axis through a part's own center of mass to a
parallel axis. Add the part's mass times the square of the perpendicular distance between the two
axes. A part on the rocket's center line adds nothing to the roll inertia this way, only to pitch
and yaw. HPR Sim uses its tensor form to add up the inertias of a rocket's parts. See
[Mass properties](physics/mass.md#frames-and-conventions).

### Pareto front

The designs that trade two or more goals off against each other. No design on the front can improve one goal without giving up some of another. A design *dominates* another when it is no worse in any goal and better in at least one. The front is the designs nothing dominates. Higher apogee against a larger stability margin is one such trade-off. See [Trade-offs](optimization.md#trade-offs-a-pareto-front).

### Parquet data page

A Parquet file stores a table column by column, and each column in pieces called data pages. Each
has a small header saying how many values it holds and how they are stored. A reader decodes a
page at a time. HPR Sim's pages hold up to 1,024 numbers of 8 bytes each: 8 KiB, the page size the
format's specification recommends. See [Exporting a flight](exporting-a-flight.md).

### Percentile

The value below which a given share of a sample falls. The 5th percentile of 200 apogees is the height that about 10 of them didn't reach. The 50th is the median. HPR Sim computes them by linear interpolation between the sorted values (Hyndman and Fan's definition 7, as R and NumPy do). See [Monte Carlo dispersion](monte-carlo.md#a-run-of-200-flights).

### Pod

A body mounted beside the airframe rather than on its axis: a side pod, or an outboard pod that holds a motor. HPR Sim repeats one pod, and everything in it, evenly around the axis. It turns each copy with its pod as a fin set's fins turn. It weighs each copy where it sits, so the pods' inertia is mostly the [parallel-axis](#parallel-axis-theorem) term. Each pod's parts fly with their own normal force and drag, once per pod ([aerodynamics: Pods](physics/aero.md#pods)). That leaves out the pods' and the body's effect on each other's flow. See [Pods](physics/design.md#pods).

### Power-on and power-off drag

Drag while a motor burns, and while the rocket coasts. Under power, HPR Sim subtracts the burning
motors' cross-section from the base area, as Niskanen does. On one missile model's
measured flight the rule reads low, so the apogee reads high. Two other models, from Mach 0.8 to 1.8,
put it high instead (see [base drag](#base-drag)). A drag table can carry separate power-on and power-off curves. A flight uses
power-on drag while any motor burns. OpenRocket 24.12 keeps the whole base under power;
`with_full_base_drag_under_power` flies its rule, for comparisons with OpenRocket. See [Aerodynamics](physics/aero.md#drag).

### Prandtl-Meyer expansion

What happens to a flow faster than sound when its path turns away from itself, as around the
shoulder of a [boattail](#boattail). It speeds up and its pressure falls, by an amount that depends
only on the Mach number and the angle turned (the Prandtl-Meyer function). HPR Sim uses the pressure
after such a turn as the upper limit of a boattail's [wave drag](#wave-drag). See
[Boattails faster than sound](physics/aero.md#boattails-faster-than-sound).

### Probe design

A small design made only to ask an [oracle](#oracle) one question, such as "what radius does
OpenRocket give four tubes written `auto`?". It is usually a single body tube carrying the one part
being asked about. A probe can be a small file of another kind too: the
[parts catalog](format/orc.md#checked-against-openrocket) probes are small `.orc` files, most
with one part. The project's probe designs for OpenRocket are written by scripts under
`validation/oracles/openrocket/`. OpenRocket's answers are committed under
`validation/fixtures/ork/`, where tests hold HPR Sim to them. See
[`.ork` design files](format/ork.md#tube-fins-sized-from-the-body) for one set of them.

### Product of inertia

An off-diagonal term of the inertia tensor, such as $I_{yz} = -\int y z\,\mathrm{d}m$. It is zero when the mass is balanced about the axes, as in a rocket that is symmetric about its center line. It is not zero when mass sits off the axis on one side, like a single side pod. Its sign follows the positive convention in [Mass properties](physics/mass.md). A rocket with products of inertia turns a little about one axis when pushed about another.

### Property test

A test that checks a rule on many randomly generated inputs rather than a few chosen ones. One such rule is that every interpolation table passes exactly through its own points. The project writes them with the `proptest` library. See [Interpolation tables](physics/interpolation.md).

## Q to S

### QUADPACK

A library of routines for computing integrals numerically, published by Piessens and others in 1983 and in the public domain. HPR Sim's adaptive quadrature uses its 15-point Gauss-Kronrod rule, without its extrapolation. See [Adaptive quadrature](physics/quadrature.md).

### Rail button, launch lug and guide

A rail button is a small flanged knob on the airframe that slides in the launch rail's slot. A
launch lug is a short tube that slides along a launch rod. Both are guides: the parts that
hold the rocket on its rod or rail until it leaves. The flight page says *guide* for either, and
*button* where it follows RocketPy, which models buttons. The flight page calls a flight *guided*
when [tip-off](#tip-off) is turned off and the rocket is held straight until its last guide leaves
the rail. See
[Rigid-body flight](physics/flight.md#tip-off).

### Rail exit and rail-exit velocity

Rail exit is the moment the rocket leaves the launch rail and starts to fly free; the rail-exit
velocity is its speed then. HPR Sim holds the rocket to the rail until the aft edge of its aft-most rail
button or launch lug passes the top of the rail, and prints its speed then. RocketPy stops guiding it at the forward button. A rocket
with two or more guides at different stations leaves turning slightly, since it pivots on its last guide once the other has left
([tip-off](#tip-off)). The rocket is slower where tip-off begins, so `hpr sim` prints that speed
too, as `with one guide left`: the instant that the International Rocket Engineering Competition's minimum speed counts. On
[Getting started](getting-started.md)'s rocket and rail it prints 16.2 m/s (53 ft/s) as the last
button leaves, and 12.5 m/s (41 ft/s) as the forward one does
([Flight metrics](physics/metrics.md#heights)). With one guide, or with tip-off turned off, it
leaves with no rotation.
Against RocketPy's tip-off phase, leaving tip-off
out moves the landing point by as much as 3.765% of the apogee
([what leaving tip-off out costs](physics/flight.md#what-leaving-tip-off-out-costs)). The slower the exit in a
crosswind, the larger the [angle of attack](#angle-of-attack) just after it, where HPR Sim's models
are least trustworthy. See [Rigid-body flight](physics/flight.md#phases).

### Radiosonde

The instrument package a weather balloon carries. It measures pressure, temperature and humidity
on the way up, and its drift, tracked by GPS, gives the wind. About 800 stations release one at
00 and 12 UTC each day. What it records is a [sounding](#sounding). See
[Weather-balloon soundings](soundings.md).

### RASAero II

A rocket aerodynamics and flight program. Several of RocketPy's [example rockets](#example-rockets)
carry drag curves labeled as RASAero's, though only Calisto's traces to an export. HPR Sim's drag
is compared with those curves from Mach 0.1 to 2.0. The fin shapes and surface finish are guessed,
because the curves don't record them. See
[Aerodynamics](physics/aero.md#drag-against-rasaero-ii-through-mach-2). HPR Sim can also fly the
normal force and center of pressure from RASAero II's exported table
([The normal force from RASAero II](physics/aero.md#the-normal-force-from-rasaero-ii)).

### RASP and RockSim files

The two thrust-curve file formats [ThrustCurve.org](#thrustcurveorg) serves. A RASP `.eng` file is plain text, named after RASP, the rocket simulation program it comes from. A RockSim `.rse` file is XML, from the RockSim simulator. HPR Sim reads and writes both, and converts one to the other with [`hpr convert`](cli.md#hpr-convert). See [Solid motors](physics/motor.md#a-motor-from-a-file).

### Reanalysis

A record of past weather made by running a weather model over the past, held at each step to the
observations of the time. They come from weather balloons, aircraft, satellites and ground stations. It gives the
weather everywhere, not just where it was measured. [ERA5](#era5) is one. See
[ERA5 weather files](format/era5.md).

### Reference area

The area every aerodynamic coefficient of the rocket is divided by, $A_{\mathrm{ref}} = \pi d^2/4$. By default
$d$ is the largest body diameter. It can be set to the nose's base diameter or to a given value.
A drag table with its own reference diameter is rescaled to the rocket's. A drag model of your
own is not ([Models of your own](custom-models.md)). Coefficients from two programs compare only on
the same reference area. See
[The design tree](physics/design.md#reference-diameter).

### Reference value and fixture

A reference value is a number HPR Sim's result is checked against. It can be a value printed in a source, a
worked example, a closed-form answer or an [oracle](#oracle)'s output. A fixture is a committed
file under `validation/fixtures/` holding reference values and where they came from. It is written by a
generator under `validation/oracles/` or transcribed from print. Tests read fixtures and never
write them: a reference changes only when its generator runs again. See
[the validation harness][harness].

### Relative and absolute difference

Two ways to say how far a result is from its reference. An absolute difference carries a unit, such as 2e-8 m. A relative difference is the gap as a fraction of the reference value. So 2e-14 relative means two parts in a hundred million million. A percentage is a relative difference in hundredths. These pages mark relative differences with the word *relative* or a percent sign. See [Accuracy](accuracy.md#how-to-read-the-numbers).

### Residual

The logged value less the simulated one, at one moment of a flight. A positive height residual
means the log read higher than the simulation did. A positive speed residual means the log read
faster upward, so in the descent it means a slower fall. A descent rate is a size, so there a
positive residual means the log fell faster. `hpr compare` gives them by phase, cut at
the log's own burnout and apogee. Each phase has a mean with its sign, a root mean square (RMS)
and a largest. See
[Comparing a flight with its simulation](comparing-a-flight.md#what-a-residual-is).

### Reynolds number

The ratio of the air's inertia to its viscosity over a length, $R = VL/\nu$ (often written $\mathrm{Re}$),
without units. Here $V$ is the airspeed, $L$ a length and $\nu$ the air's kinematic viscosity. For skin
friction HPR Sim takes $L$ as the whole rocket, nose tip to the aft end of the last body component.
It treats the flow as fully turbulent. See [Aerodynamics](physics/aero.md#drag).

### RocketPy

An open-source (MIT) rocket flight simulator written in Python, and HPR Sim's main partner for
[code-to-code comparisons](#code-to-code-comparison). The project runs RocketPy 1.13.0, pinned to
one commit, to produce its reference values. See [Checking a claim](checking-a-claim.md).

### Roll damping and roll forcing

Roll forcing is the twist that [canted](#cant) fins put on a rocket about its own axis: each fin
pushes sideways off the axis. Roll damping is the air's resistance to the spin: a rolling fin moves
sideways through the air and is pushed back. They balance at a steady roll rate that grows with the
airspeed. See [Roll: forcing and damping](physics/aero.md#roll-forcing-and-damping).

### Roughness length

The height above the ground at which the logarithmic wind law's wind falls to zero, written $z_0$. Rougher ground has a larger one: 0.03 m (1.2 in) for open flat terrain with grass, and 0.001–0.01 m (0.04–0.39 in) for mown grass. HPR Sim's `LogLawWind` takes it as `roughness_length_m`. See [Wind](physics/wind.md#models).

### Running median

A filter that replaces each sample of a series with the median of the samples around it: the
middle value once they are sorted. A short spike, fewer samples wide than half the window, is
outvoted by its neighbors and disappears. A steady climb or fall passes through unchanged.
HPR Sim reads a flight log's altitude after a 0.3 s running median, which removes the pressure pulse
of an ejection charge ([Flight-log readings](physics/log-readings.md#the-running-median)).

### Same-drag and predicted mode

Two ways of comparing HPR Sim's whole flights with another simulator's. In **same-drag** mode both
codes fly one drag coefficient that the comparison declares. A difference then comes from the
equations of motion, the motor or the air, not the drag. In **predicted** mode HPR Sim works out its
own aerodynamics from the rocket's shape. The other code flies the drag its example ships
(from RASAero, OpenRocket or the team). A difference is then mostly the two drags. Neither drag is
known to be right, so those results are held to a [target, not a gate](#gate-and-target). See
[Accuracy](accuracy.md#whole-flights-against-rocketpy) and
[Accuracy](accuracy.md#whole-flights-with-each-codes-own-drag).

### Scientific notation

Writing a very small or very large number as a power of ten, the way programs print it. The number after the `e` says how many places the decimal point moves, to the left when it is negative. So `1e-12` is a millionth of a millionth, and `1e6` is a million. $2^{20}$ is 2 multiplied by itself 20 times, about a million. See [Accuracy](accuracy.md#how-to-read-the-numbers).

### Scoreboard

A report that sets HPR Sim beside OpenRocket and RocketPy, one table for each axis the project
judges itself by. Its axes are accuracy against logged flights, [bias](#bias), whether predicted ranges hold
real flights, speed, design-file round trips, features and steps to a first answer.
`cargo xtask scoreboard` writes it from the committed reports. It is a check too. CI fails when
one of HPR Sim's numbers gets worse than main's, counts fewer flights, or stops being measured.
The exception is a cell a decision record accepts. The other tools' numbers, and HPR Sim's on
held-out flights, are shown, not held. See [Accuracy: the scoreboard](accuracy.md#the-scoreboard).

### Seed

A number that starts a random-number generator. The same seed gives the same sequence of numbers. So a run that uses random numbers, such as [turbulence](#turbulence-dryden) or a [Monte Carlo](#monte-carlo) run, repeats exactly on the same platform (operating system and processor). The program that runs it chooses the seed. On another platform each random draw can differ in its last binary digit, and over a whole flight such differences can grow. See [Turbulence](physics/turbulence.md#generator).

### Sensitivity analysis

Finding which uncertain inputs move a result most, so you know which to measure carefully and which don't matter. HPR Sim has Morris's screening, which ranks inputs from a few runs each through their [elementary effects](#elementary-effect). It also has [Sobol' indices](#sobol-index), which share out the result's variance. See [Sensitivity analysis](sensitivity.md).

### Separation

A stack coming apart for recovery. At its trigger HPR Sim splits the rocket into bodies (body
0 keeps the nose). Each descends on its own under its own recovery devices, which it must have.
It adds no impulse, and the aft part's motors must have burned out. When the forward part still has
a motor to burn, it flies on as a [sustainer](#sustainer) and only the aft part descends. A part
leaving at any other joint is an [ejection](#ejection). See
[Recovery](physics/recovery.md#separation) and [Staging](physics/staging.md#powered-separation).

### Shear modulus

How hard a material resists being twisted or sheared, $G$, in pascals (Pa): the shear stress over
the shear strain it causes. Aluminum's is about 26 GPa, birch plywood's 0.75 GPa. A fin twists in
its own plane, so its flutter speed needs the shear modulus in that plane. See
[Fin flutter](physics/flutter.md#shear-moduli).

### Shoulder

The sleeve at the end of a nose cone or transition that slides into the next body tube. It counts toward the rocket's mass, but it is inside the body, so it adds no aerodynamic force. The drag buildup also uses the word for a transition that widens toward the tail, whose pressure drag is counted like a nose's. See [Aerodynamics](physics/aero.md#bodies-of-revolution).

### SI units

The International System of Units: meters, kilograms and seconds, and units built from them, such as newtons for force and pascals for pressure. HPR Sim works in SI throughout, with angles in radians. Degrees appear only where values come in or go out, as in `Geodetic::from_degrees`. In the code, a quantity's name ends in its unit, such as `mass_kg` or `vertical_speed_m_s`. See [Frames](physics/frames.md#units-and-angles).

### Slender-body theory

A way to work out the air's forces on a long, thin body from how fast its cross-section grows
along its length. At any Mach number, it gives a nose as wide as the reference a normal-force slope of 2 per
radian, whatever its shape. A transition gets $2\Delta A/A_{\mathrm{ref}}$ and a plain tube nothing, at any Mach number too. Barrowman's method uses it
for every body part. HPR Sim uses it below Mach 1.2, and at every speed for a body the shock-expansion
method doesn't fly: one that starts with a transition or a tube, or has a part that lifts behind a gap. Past Mach 1.2
it also gives the share of a step up in radius, of a flare that isn't conical or has a part that lifts behind it, and of
a lip out of its boattail's wake. NASA's wind tunnel
shows a real body lifting more past Mach 3. See
[Aerodynamics](physics/aero.md#bodies-of-revolution).

### Sobol' index

The share of a result's [variance](#variance) that one uncertain input causes: alone (its first-order index), or alone and together with the others (its total index). Named after I. M. Sobol', who defined them. See [Sensitivity analysis](sensitivity.md#sobol-indices).

### Sounding

A measured or forecast profile of the air against height: pressure, temperature and wind, and
sometimes humidity. A sounding comes from a weather balloon (a [radiosonde](#radiosonde)) or a forecast service. HPR Sim can fly one in place of
the [standard atmosphere](#standard-atmosphere), which carries on above its top level. Flights
above a few kilometers need one, because an offset to the standard for field conditions holds all
the way up. See [Atmosphere](physics/atmosphere.md#sounding-and-forecast-profiles).

### Specific force

What an accelerometer reads: every force on the rocket but gravity, over its mass, in m/s² or g.
Standing on the pad it reads +1 g, the pad's push against gravity. In the climb it reads the thrust
less the drag over the mass; coasting, the drag's pull back, below zero; falling in vacuum, 0. Less 1 g,
the specific force along the axis of a rocket climbing straight up is its own acceleration.
`hpr analyze`'s top acceleration is a specific force, with the 1 g in; `hpr sim`'s
`max_acceleration_m_s2` is the rocket's own acceleration, and its opening shock,
`max_descent_acceleration_m_s2`, a specific force. See
[Flight-log readings](physics/log-readings.md#the-accelerometer).

### Specific impulse

Impulse per unit weight of propellant, $I_{\mathrm{sp}} = I/(m_p g_0)$, in seconds, with $g_0 = 9.80665\,\mathrm{m/s^2}$:
the [effective exhaust velocity](#effective-exhaust-velocity) divided by $g_0$. RockSim `.rse` files
carry it as `Isp`; HPR Sim works with the exhaust velocity instead. See
[Solid motors](physics/motor.md#propellant-consumption) and
[RockSim `.rse` files](format/rse.md#engine-attributes).

### Stability margin

How far the [center of pressure](#center-of-pressure-cp) lies behind the
[center of gravity](#center-of-gravity-cg), usually in [calibers](#caliber). A positive
margin turns the rocket's nose back into the oncoming air when it is disturbed. In a
crosswind that direction is not quite its flight path ([weathercocking](#weathercocking)). It changes through a
flight as propellant burns and speed changes. HPR Sim gives it on the pad, with every motor
loaded, and from the rail exit to apogee or the first [deployment](#deployment), with the air along
the axis. It gives two, at Mach 0 (the static margin) and at
the flight's Mach number (the flight margin). Where the parts' normal forces all
but cancel, it gives none. A rocket with a fin set of one or two fins has a different margin for each direction
the air crosses it. The simulator gives the least. See [Flight metrics](physics/metrics.md#stability-margins).

### Stage

A section of a rocket's stack in the design tree, listed forward to aft. A [separation](#separation) splits the rocket at the boundary between two stages, so a rocket that stays in one piece needs only one stage. Each motor lights at its own time, so stages can fire in sequence. See [The design tree](physics/design.md#the-tree) and [Staging](physics/staging.md).

### Stall

The pages use the word in two ways. In aerodynamics it is the loss of lift at a large
[angle of attack](#angle-of-attack). HPR Sim models none, so against wind-tunnel tests of finned
bodies its normal force reads mostly high past the fins' break. The break is the angle past which
the fins' own force stops growing. Below it the normal force reads low
([the flight page's limits](physics/flight.md#aerodynamics-in-flight);
[the small-angle models](physics/aero.md#validity-and-open-questions)).

In the flight engine it is the rocket's speed along the rail falling to zero. After burnout, that
ends a flight as `StalledOnRail` ([Rigid-body flight](physics/flight.md#events-and-termination)).

### Standard atmosphere

An agreed model of the air's temperature, pressure and density against height. HPR Sim uses the 1976
U.S. Standard Atmosphere from −5 km (−16,404 ft) to 86 km (282,152 ft). At sea level it has 288.15 K
and 101,325 Pa. It can be offset to match conditions at the field, or replaced by a
[sounding](#sounding). See [Atmosphere](physics/atmosphere.md#the-1976-standard-5-km-31-mi-to-86-km-53-mi).

### Standard deviation

How widely a set of numbers spreads about its mean: the square root of the mean squared difference from the mean. For a sample, it divides by one less than the count. For a normal distribution about two values in three lie within one standard deviation of the mean, and 95% within two. See [Monte Carlo dispersion](monte-carlo.md#what-each-dispersion-does).

### Standard error

The scatter expected by chance in an average taken from a random sample; it shrinks as the sample grows. HPR Sim's turbulence test requires each band's average to lie within 4 standard errors of the Dryden formula. See [Turbulence](physics/turbulence.md#tests-that-pin-this).

### Station

A position along the rocket, in meters aft of the nose tip, the way design files give positions.
Station $s$ is $z_B = -s$ in the [body frame](#body-frame). See
[The design tree](physics/design.md#stations-and-the-body-origin).

### Sting

The rod that holds a wind-tunnel model from behind, entering its base. It changes the air
pressure on the base, so a tunnel can't measure a free-flying rocket's base drag, only the
[forebody](#forebody)'s. See
[Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel).

### Stiff problem

A problem with some motion so fast, and so strongly damped, that a method such as
[Dormand-Prince](#dormand-prince-and-rk4) must take tiny steps to stay stable. HPR Sim doesn't
detect stiffness: the run stops with an error when its steps get too small or too many. See
[Time integration](physics/integration.md#defaults-and-limits).

### Stop time

A time the integrator steps to exactly rather than across, because the equations change there.
Stop times include thrust-curve points, burnouts, deployments and the end of a canopy's filling. A Runge-Kutta step
across such a jump loses most of its accuracy. See
[Time integration and events](physics/integration.md#stop-times-and-discontinuities).

### Streamer

A long strip of fabric used instead of a parachute to slow a rocket's fall. Its drag is taken on
its one-side area, length times width. HPR Sim's default model reads 9% fast on the one flat
streamer in Kidwell's drop tests. It models no pleats, so it predicts a faster descent for a
pleated one. See [Recovery](physics/recovery.md#streamers).

### Supersonic linear theory

The small-angle theory of thin surfaces faster than sound. A flat plate at an angle $\alpha$ feels a
pressure proportional to $\alpha/\sqrt{M^2 - 1}$, the same all along its chord. HPR Sim uses it for fins from
the speed where it holds (about Mach 1.2 or later, set by each fin's sweep and shape). See
[Aerodynamics](physics/aero.md#fins-through-mach-1).

### Surface layer

The air nearest the ground, where friction with the ground sets how fast the wind grows with height. HPR Sim's power-law and log-law winds describe it, but keep growing above it, so winds aloft should come from a table of levels. See [Wind](physics/wind.md#models).

### Sustainer

The forward part of a staged rocket, with the nose, that flies on after the booster is dropped and
lights its own motor. In HPR Sim a separation whose forward part still has a motor to burn makes it
a sustainer. It is flown in six degrees of freedom with its own shape and mass. See
[Staging](physics/staging.md#powered-separation).

## T to W

### Tangent cone

The cone that touches a body along one short element of it: the same half-angle, with its apex on
the axis. HPR Sim's supersonic body method works element by element. Each element's pressure
relaxes toward the pressure on its own tangent cone, looked up in tables that stop at 30°, or at 47.5° for a pointed tip. A
cylinder's tangent cone is the free stream. See
[Bodies faster than sound](physics/aero.md#bodies-faster-than-sound).

### Tangent ogive

A nose cone whose sides are a circular arc that meets the body tube without a kink: its slope is zero at the base. A 3:1 tangent ogive is three times as long as its base is wide, a [fineness ratio](#fineness-ratio) of 3. HPR Sim models it as the secant ogive whose arc radius equals the tangent radius. See [Shapes](physics/shapes.md#profiles).

### Thrust curve

A motor's thrust against time since ignition: (time, thrust) points joined by straight lines, read
from a RASP `.eng` or RockSim `.rse` file. HPR Sim starts it from zero thrust at ignition and takes the
thrust as zero from the last point on. It treats two points at the same time as a sudden step. See
[Solid motors](physics/motor.md#thrust-curve).

### ThrustCurve.org

A public database of motor thrust curves and data. HPR Sim carries a copy of its whole solid catalog
([the whole catalog](physics/motor.md#the-whole-catalog)), flies its motors by name,
and runs its statistics code to check its own. A file downloaded from it can be read and flown
([A motor from a file](physics/motor.md#a-motor-from-a-file)). The library can search it and
download a motor's files itself
([matching motors](motor-stock.md#matching-motors-to-thrustcurves-records)).
`hpr sim` and `hpr motors fetch` fetch a motor the bundled catalog lacks into the simulator's cache
([the command line](cli.md#motors-from-thrustcurveorg)). See
[Solid motors](physics/motor.md).

### Tip-off

The unwanted turn a rocket picks up as it is let go. Leaving a launch rail, it pivots about its last
guide, the aft-most rail button or launch lug. The recovery page uses the word for a separation too. HPR Sim
models the first by default, for a rocket with two or more guides at different stations, and not the second: a separated body
starts with no spin of its own. RocketPy's
tip-off phase puts the cost of leaving the first out at as much as 3.765% of the apogee in the
landing point. That is one code against another, and no flight checks it
([what leaving tip-off out costs](physics/flight.md#what-leaving-tip-off-out-costs)). HPR Sim's
[tip-off phase](physics/flight.md#tip-off) is held to RocketPy's in still air, and in a
crosswind on RocketPy's normal force only. No milestone plans a separation's tip-off yet. See [Rigid-body flight](physics/flight.md#phases) and
[Recovery](physics/recovery.md#separation).

### Title block

The box in an engineering drawing's corner that says what the drawing is, who issued it,
when, in which units and from which sources. ISO 7200 is the standard that lists its fields.
This site's is on [Start here](start-here.md#title-block), and the printed guide ends with it,
with the guide's own title added after the site's. Every other page ends with one line taken from it: the
version, the date and the status. A `hpr sim --plot` figure ends with a title block too.

### Tolerance

How far a result may be from its reference and still pass, such as the 0.1% a landing speed is held
to. Each test and each [validation case](#validation-case) states its own, next to
the reason for its size. The integrator's `rtol` and `atol` are tolerances in a second sense: how
much error each [adaptive time step](#adaptive-time-step) may make. See the
[validation report][report] and [Time integration and events](physics/integration.md#methods).

### Total impulse

A motor's total push, the area under its [thrust curve](#thrust-curve), $I = \int F\,\mathrm{d}t$, in
newton-seconds (N·s). It sets the [impulse class](#impulse-class). HPR Sim integrates the
straight-line curve exactly. See [Solid motors](physics/motor.md#thrust-curve).

### Transonic and supersonic

Flight near the speed of sound (transonic) and above it (supersonic), where shock waves change
the drag and the lift. Since [M1.8a](decisions-and-roadmap.md#m1-8a) HPR Sim carries the normal
force and center of pressure through both, to Mach 5. For the fins it uses supersonic linear theory, joined
to the subsonic method between Mach 0.8 and the speed where that theory holds. Since
[M1.8b1](decisions-and-roadmap.md#m1-8b1) (drag through Mach 1) its drag goes to Mach 5 too.
It is Niskanen's semi-empirical method, with the [wave drag](#wave-drag) of noses and shoulders from
closed forms and from Stoney's 1961 NASA measurements. See
[Aerodynamics](physics/aero.md#fins-through-mach-1) and
[Aerodynamics](physics/aero.md#drag-through-mach-1).

### Tube fin

A short open tube glued along the airframe in place of a flat fin. A *tube fin set* is a ring of
them around the body. HPR Sim weighs each tube as a hollow cylinder beside the body. A `.ork` file
can leave the tubes' radius to OpenRocket. With three tubes or more, OpenRocket makes them just wide
enough to touch the body and each other; one or two take the body's radius. HPR Sim reads that
radius as OpenRocket does. The aerodynamics flies each tube as a ring wing, below Mach 0.8
([M2.2e9](decisions-and-roadmap.md#m2-2e9)); see [Choke](#choke) for the flow through it. See
[`.ork` design files](format/ork.md#tube-fins-sized-from-the-body),
[Mass properties](physics/mass.md#tube-fins) and [Aerodynamics](physics/aero.md#tube-fins).

### Tumble recovery

Recovery with nothing deployed: the body falls broadside, tumbling, and its own drag slows it.
HPR Sim takes its drag area from the OpenRocket technical documentation's fit to the fin and
side-profile areas. The fit comes out −10% to +19% off that source's own drop tests. The simulator
doesn't decide by itself when a body tumbles: you give the tumble a trigger. See
[Recovery](physics/recovery.md#tumble).

### Turbulence (Dryden)

Random gusts on top of the steady wind. HPR Sim models them with the Dryden spectra of MIL-F-8785C,
a military aircraft specification. They come from a seeded generator that repeats bit for bit for the same
seed on one platform. No flight uses turbulence yet, none is planned
([issue #39](https://github.com/nrdptel/fusionspace-eridanus/issues/39)), and Dryden is unvalidated for
rockets ([evidence row G12](evidence.md#g12)). See [Turbulence](physics/turbulence.md).

### Validation case

One comparison the validation suite runs: what to fly, which numbers (metrics) to compare, each
with its own [tolerance](#tolerance), and against which
[reference values](#reference-value-and-fixture). `cargo xtask validate` runs every case and writes
the committed [validation report][report], with every number and its verdict. See
[the validation harness][harness].

### Verification and validation

Verification checks that the code does what its model says, against closed-form answers, printed
tables and worked examples. Validation checks that the model matches the real world. This project
ranks its evidence in [four kinds][levels], named as on Accuracy. They are *analytic* (exact answers),
*published source* (printed tables and worked examples), *another code*
([code-to-code comparison](#code-to-code-comparison)), and *real flights*. See
[Accuracy](accuracy.md).

### Variance

The square of the [standard deviation](#standard-deviation): the mean squared distance of a quantity from its mean. Unlike standard deviations, the variances that independent causes contribute add up, which is why [Sobol' indices](#sobol-index) share out the variance. See [Sensitivity analysis](sensitivity.md#sobol-indices).

### Vertical datum

The surface heights are measured from. NAVD88, the North American Vertical Datum of 1988, is
within a meter or two of the geoid. EGM2008, a worldwide model of the geoid, is too. So HPR Sim
takes heights above them as [heights above sea level](#height-above-sea-level-msl). NAVD88, set
by leveling, is about half a meter off the geoid and tilted about a meter coast to coast
([NGS](https://geodesy.noaa.gov/datums/newdatums/index.shtml)). An
[ellipsoidal height](#ellipsoidal-height) is measured from the ellipsoid instead. See
[A launch site's elevation](elevation.md#what-the-height-means).

### Virtual temperature

The temperature dry air would need to have the density of a humid parcel at the same pressure:

$$
T_v = \frac{T}{1 - (e/p)(1 - M_v/M_0)},
$$

with $e$ the water vapor's pressure and $M_v/M_0 \approx 0.622$
the ratio of the molar masses of water and dry air (WMO-No. 8, eq. 12.18). Water vapor is
lighter than air, so $T_v$ is a little above $T$: about 1.6% at 30 °C, saturation and sea-level
pressure. See
[Atmosphere](physics/atmosphere.md).

### Wave drag

The drag from the shock waves that form on a rocket at and above the speed of sound. Air meeting a
nose, a shoulder that widens or a fin's leading edge passes through a shock. That raises the
pressure pushing back on the surface. Behind a [boattail](#boattail) the opposite happens: the air
expands around it, its pressure falls, and that pulls back on the boattail. It is much of the
steep rise in drag near Mach 1. HPR Sim has no separate term for it. It is part of the pressure drag
of each nose, shoulder and step, which Niskanen's 2009 method carries through Mach 1. It is also part of each
boattail's pressure drag ([Boattails faster than sound](physics/aero.md#boattails-faster-than-sound)). For
square and rounded fins, the simulator uses a blunt leading edge's formula, which reads far high for thin, sharp fins
([Drag limits](physics/aero.md#drag-limits)). See
[Aerodynamics](physics/aero.md#drag-through-mach-1).

### Weathercocking

A stable rocket turning into the wind it feels. Off the rail in a crosswind, the airflow meets the
rocket partly from the side. The [normal force](#normal-force), acting behind the center of
gravity, swings the nose toward it, so the rocket climbs upwind. In HPR Sim's test, a 5 m/s (11 mph)
wind from the west puts Valetudo's apogee 70.5 m (231 ft) upwind. See
[Rigid-body flight](physics/flight.md#verification).

### WGS 84

The World Geodetic System 1984: the model of the Earth's shape and gravity that GPS uses. Its
ellipsoid has an equatorial radius $a = 6378137.0\,\mathrm{m}$ and a flattening $1/f = 298.257223563$.
HPR Sim's latitudes, heights and [normal gravity](#normal-gravity) are all on it. See
[Geodesy](physics/geodesy.md#wgs-84-ellipsoid).

### Wind direction

HPR Sim gives the wind's direction the meteorological way: where it blows *from*, clockwise from
true north. So a wind from the west ($3\pi/2\,\mathrm{rad}$, 270°) blows toward the east. RocketPy's wind heading
is where it blows *toward*, 180° from this. The wind itself is the air's velocity in the
[launch frame](#launch-frame-enu)'s east and north axes. See [Wind](physics/wind.md#conventions).

### World Magnetic Model (WMM)

The model of the Earth's main magnetic field that NOAA and the British Geological Survey publish
every five years. GPS receivers and phones use it to give compass headings. HPR Sim bundles
WMM2025, valid from the start of 2025 to the start of 2030, and gives the field's strength, dip and
[declination](#declination-magnetic) anywhere in that time. See
[The magnetic field](physics/magnetic.md).

[adr-011]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0011-rigid-body-flight-equations-of-motion.md
[decisions]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md
[harness]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/VALIDATION.md#the-validation-harness
[barrowman]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/barrowman-worked-examples.json
[designs]: https://github.com/nrdptel/fusionspace-eridanus/tree/main/validation/designs
[lessons]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/loft-lessons.md
[levels]: accuracy.md#four-kinds-of-evidence
[oracles]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/VALIDATION.md#reference-simulators-oracles
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md
[roadmap]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ROADMAP.md
[scoreboard-bias]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md#bias
