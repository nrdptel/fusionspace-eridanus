"""OpenRocket 24.12's predictions file for the open benchmark (M2.6).

`cargo xtask benchmark --cases` writes `corpus-out/benchmark/openrocket-inputs.json`: for each case
its `.ork`, the launch, the case's own air and wind as OpenRocket can take them, and the motor's
table. This script flies each case in OpenRocket 24.12 and writes
`validation/benchmark/predictions/openrocket.json`, which `cargo xtask benchmark` scores by the rule
every simulator is scored by. No log is read here, and no logged apogee is in the inputs.

A case whose `.ork` was made from RocketPy's example (`airframe`) is flown with:

- the motor's thrust, mass and center of mass, point by point, through OpenRocket's own
  `ThrustCurveMotor.Builder`, since the curve is not this repository's to put in a `.ork`;
- the site, the rail, and the weather as `fixture_flights.py` sets it: the standard atmosphere
  through the pad's temperature and pressure, which is the only air OpenRocket offers, and the
  day's wind in its multi-level model, a level every 50 m, with no turbulence.

A case whose `.ork` is the rocket's own file (`stored`) is flown as the stored simulation the case
names, with its motor and its launch, except that the wind is steady: the stored turbulence is
random, and the case gives none.

In both, no recovery device opens before the top, and OpenRocket flies its own drag. The apogee is
the largest of OpenRocket's altitudes, which start at 0 on the pad. What the rocket weighs and where
it balances, at liftoff and once the motor is spent, are recorded beside it and held to the case's by
`cargo xtask benchmark`, so that a design read as another rocket can't be scored. Nothing else of the
flight is recorded.

OpenRocket is run, never read: its source is GPL, and nothing here comes from it. The class and
method names used are the public API that `javap` prints for the jar. OpenRocket 24.12 needs Java 17
exactly; see `automatic_radius.py`. Run from the repository root:

    refs/venv/bin/python validation/oracles/openrocket/benchmark.py
"""

import json
import logging
import math
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "rocketserializer"))

import automatic_radius  # noqa: E402 - the jar's path
import events  # noqa: E402 - the JVM start with the motor database loaded
import fixture_flights  # noqa: E402 - the launch, the weather and the recovery, as it sets them
import geometry  # noqa: E402 - the same file reading and comment retry as the cross-check

INPUTS = Path("corpus-out/benchmark/openrocket-inputs.json")
PREDICTIONS = Path("validation/benchmark/predictions/openrocket.json")


def the_motor(table):
    """The case's motor, built from its table."""
    from info.openrocket.core.motor import Manufacturer, Motor, ThrustCurveMotor
    from info.openrocket.core.util import Coordinate
    from jpype import JArray, JDouble

    points = [
        Coordinate(x, 0.0, 0.0, mass)
        for x, mass in zip(table["cg_from_front_m"], table["masses_kg"])
    ]
    builder = ThrustCurveMotor.Builder()
    builder.setManufacturer(Manufacturer.getManufacturer("Unknown"))
    builder.setMotorType(Motor.Type.UNKNOWN)
    builder.setDesignation(table["designation"])
    builder.setCommonName(table["designation"])
    builder.setDescription("")
    builder.setDigest("benchmark")
    builder.setDiameter(table["diameter_m"])
    builder.setLength(table["length_m"])
    builder.setInitialMass(table["masses_kg"][0])
    builder.setStandardDelays(JArray(JDouble)([]))
    builder.setTimePoints(JArray(JDouble)(table["times_s"]))
    builder.setThrustPoints(JArray(JDouble)(table["thrusts_n"]))
    builder.setCGPoints(JArray(Coordinate)(points))
    return builder.build()


def with_motor(document, table):
    """A configuration of `document`, which has none, that flies the case's motor in its mount."""
    from info.openrocket.core.motor import IgnitionEvent, MotorConfiguration
    from info.openrocket.core.rocketcomponent import FlightConfigurationId, MotorMount

    rocket = document.getRocket()
    mounts = [m for m in events.components(rocket, MotorMount) if m.isMotorMount()]
    if len(mounts) != 1:
        raise RuntimeError(f"the design has {len(mounts)} motor mounts, not one")
    configuration = FlightConfigurationId()
    rocket.createFlightConfiguration(configuration)
    motor = MotorConfiguration(mounts[0], configuration)
    motor.setMotor(the_motor(table))
    motor.setIgnitionEvent(IgnitionEvent.LAUNCH)
    motor.setIgnitionDelay(0.0)
    mounts[0].setMotorConfig(motor, configuration)
    rocket.setSelectedConfiguration(configuration)
    return configuration


def steady(options):
    """The stored simulation's average wind, without its turbulence."""
    from info.openrocket.core.models.wind import WindModelType

    if options.getWindModelType() != WindModelType.AVERAGE:
        raise RuntimeError("the stored simulation's wind is not OpenRocket's average model")
    speed = float(options.getWindSpeedAverage())
    options.setWindSpeedDeviation(0.0)
    options.setWindTurbulenceIntensity(0.0)
    if float(options.getWindSpeedAverage()) != speed:
        raise RuntimeError("the steady wind has another speed")
    options.setRandomSeed(fixture_flights.SEED)


def stored_simulation(document, name):
    """The document's one stored simulation called `name`."""
    found = [s for s in document.getSimulations() if str(s.getName()) == name]
    if len(found) != 1:
        raise RuntimeError(f"the design stores {len(found)} simulations called {name}")
    return found[0]


class NotFlown(Exception):
    """OpenRocket ran the case and gave no apogee: an answer, not a fault of this script."""


def flown(simulation):
    """The largest altitude, and the mass and balance at both ends of the burn, of a flight."""
    import jpype
    from info.openrocket.core.simulation import FlightDataType

    try:
        simulation.simulate()
    except jpype.JException as error:
        raise NotFlown(f"OpenRocket stopped the flight: {geometry.first_line(error)}") from error
    branch = simulation.getSimulatedData().getBranch(0)
    happened = {events.name_of(event.getType()) for event in branch.getEvents()}
    if "APOGEE" not in happened:
        raise NotFlown("OpenRocket's flight has no apogee")

    def column(kind):
        return [float(x) for x in branch.get(kind)]

    altitude = [a for a in column(FlightDataType.TYPE_ALTITUDE) if math.isfinite(a)]
    mass = column(FlightDataType.TYPE_MASS)
    balance = column(FlightDataType.TYPE_CG_LOCATION)
    top = altitude.index(max(altitude))
    return max(altitude), {
        "liftoff_kg": round(mass[0], 4),
        "liftoff_cg_aft_m": round(balance[0], 4),
        "burnout_kg": round(mass[top], 4),
        "burnout_cg_aft_m": round(balance[top], 4),
    }


def predict(case, scratch):
    """The case's greatest height, m, and what the rocket weighed."""
    from info.openrocket.core.document import Simulation

    if fixture_flights.sha256(case["ork"]) != case["ork_sha256"]:
        raise RuntimeError(f"{case['ork']} is not the file the case names")
    document, _ = geometry.opened(geometry.document_text(case["ork"]), scratch)
    if "stored" in case:
        named = stored_simulation(document, case["stored"])
        configuration = named.getFlightConfigurationId()
        simulation = Simulation(document, document.getRocket())
        simulation.copySimulationOptionsFrom(named.getOptions())
        simulation.setFlightConfigurationId(configuration)
        steady(simulation.getOptions())
    else:
        configuration = with_motor(document, case["airframe"]["motor"])
        simulation = Simulation(document, document.getRocket())
        simulation.setFlightConfigurationId(configuration)
        fixture_flights.set_conditions(simulation.getOptions(), case["airframe"])
    fixture_flights.never_deploy(document, configuration)
    return flown(simulation)


def main():
    logging.disable(logging.CRITICAL)
    inputs = json.loads(INPUTS.read_text(encoding="utf-8"))
    events.start()
    import jpype
    from info.openrocket.core.util import BuildProperties
    from java.lang import System

    probe = fixture_flights.wind_probe()
    predictions, weighed = [], {}
    with tempfile.TemporaryDirectory() as scratch:
        for case in inputs["cases"]:
            try:
                height, mass = predict(case, scratch)
            except NotFlown as refusal:
                predictions.append({"case": case["id"], "not_flown": str(refusal)})
                continue
            predictions.append({"case": case["id"], "apogee_m": round(height, 3)})
            weighed[case["id"]] = mass

    scripts = (sys.modules[__name__], automatic_radius, events, fixture_flights, geometry)
    body = {
        "format": inputs["predictions_format"],
        "cases_version": inputs["cases_version"],
        "simulator": "OpenRocket",
        "simulator_version": str(BuildProperties.getVersion()),
        "how": "`validation/oracles/openrocket/benchmark.py`: each flight on the case's design, "
        "motor, launch and wind, in OpenRocket's standard atmosphere set through the pad's "
        "temperature and pressure. Its settings are its defaults on the WGS 84 ellipsoid, or, for "
        "Macie XL, the ones stored in the rocket's own file. This project flew it, and used no log "
        "to set it up. What OpenRocket's developers used isn't known here.",
        "drag": "its own, from the design",
        "logs_used": [],
        "predictions": predictions,
        "record": {
            "scripts_sha256": {
                fixture_flights.relative(module.__file__): fixture_flights.sha256(module.__file__)
                for module in scripts
            },
            "inputs_sha256": fixture_flights.sha256(INPUTS),
            "jar_sha256": fixture_flights.sha256(automatic_radius.JAR),
            "java": str(System.getProperty("java.version")),
            "jpype": jpype.__version__,
            "seed": fixture_flights.SEED,
            "wind_probe": probe,
            "flown_sha256": {case["id"]: case["flown_sha256"] for case in inputs["cases"]},
            "weighed": weighed,
        },
    }
    PREDICTIONS.parent.mkdir(parents=True, exist_ok=True)
    PREDICTIONS.write_text(json.dumps(body, indent=2) + "\n", encoding="utf-8")
    refused = sum(1 for p in predictions if "not_flown" in p)
    print(f"{len(predictions)} cases, {refused} not flown", file=sys.stderr)


if __name__ == "__main__":
    main()
