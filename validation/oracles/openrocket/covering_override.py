"""Where OpenRocket 24.12 puts the center of a tube whose mass override covers the parts inside it.

A flier weighs a built booster and types the figure on its body tube, with "override for all
subcomponents" ticked and no center of gravity stated. `conventions.py` found, on a tube holding one
light part, that OpenRocket then puts the center at the tube's own and leaves out where the parts
inside sit, while hpr keeps the center its parts lay out (ADR-061, 3.7 mm apart). This script asks
how much that comes to on a rocket (#1486), and whether a motor aboard changes the answer.

The rocket is invented: a nose with ballast, and one 1 m tube of 30 mm radius that holds three
fins, a motor mount with an AeroTech H128W (`pod_probes.py`'s) and one more mass:

- `contents aft`: 0.25 kg at the tube's bottom, as a retainer, epoxy and rail hardware put it;
- `contents forward`: 0.4 kg near the tube's top, as an electronics bay puts it.

Each is asked with the tube's mass override

- not there;
- at what the tube and its parts weigh as drawn, so that the override changes no mass;
- 20% above that, as a built rocket often weighs more than its drawing;

and the record holds OpenRocket's mass, center of mass and inertias three ways: the structure alone,
at launch with the motor full, and at burnout with the motor spent. The mass as drawn is the sum of
OpenRocket's own figures for the tube and each part in it, from the design with no override.

hpr's test `hpr_validate::openrocket::tests` reads the record. With no override the two programs'
centers agree. An override that changes no mass doesn't move hpr's center; it moves OpenRocket's.

OpenRocket is run, never read: its source is GPL, and nothing here comes from it. The class and
method names used are the public API that `javap` prints for the jar. OpenRocket 24.12 needs Java
17 exactly; see `automatic_radius.py`. Run from the repository root:

    refs/venv/bin/python validation/oracles/openrocket/covering_override.py \\
        validation/fixtures/ork/openrocket-covering-override.json

The fixture is written to the path given, not to standard output, which OpenRocket logs to.
"""

import hashlib
import json
import logging
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import automatic_radius  # noqa: E402 - the jar's path, the loader and the settling save
import conventions  # noqa: E402 - the override tags, the fixed ids and the probe material
import events  # noqa: E402 - the JVM start with the motor database, which a motor needs
import mass  # noqa: E402 - OpenRocket's own figure for each part
import pod_probes  # noqa: E402 - the fins, the mount and its motor
import stage_added_mass  # noqa: E402 - the masses with the motor full and spent

# Provenance written into the fixture (docs/VALIDATION.md). Update when regenerating.
GENERATED = "2026-12-24"

uid = conventions.uid

#: The tube's id, and the ids of the parts it holds.
TUBE, FINS, MOUNT, CONTENTS = 2, 3, 4, 6
#: What the tube holds besides its fins and mount: where, from which end (m), and how much (kg).
CONTENTS_AT = {
    "contents aft": ("bottom", "-0.01", "0.25"),
    "contents forward": ("top", "0.05", "0.4"),
}
#: How much heavier than drawn the built tube weighs, in the last of each design's cases.
HEAVIER = 1.2


def packed(n, name, where, at, mass_kg):
    """A mass 0.06 m long and 0.01 m in radius, `at` metres from its part's `where` end."""
    return (
        f"<masscomponent><name>{name}</name><id>{uid(n)}</id>"
        f'<axialoffset method="{where}">{at}</axialoffset><position type="{where}">{at}</position>'
        "<packedlength>0.06</packedlength><packedradius>0.01</packedradius>"
        f"<mass>{mass_kg}</mass></masscomponent>"
    )


def document(contents, override_kg=None):
    """The rocket with its tube holding `contents`, under a covering mass override if one is given."""
    tags = "" if override_kg is None else conventions.overrides(repr(override_kg), None, "true")
    where, at, mass_kg = CONTENTS_AT[contents]
    parts = (
        pod_probes.fins(FINS, "Fins", 3, "0.1", "0.05", "0.04", "0.06")
        + pod_probes.mount(MOUNT, "Mount")
        + packed(CONTENTS, "Contents", where, at, mass_kg)
    )
    return (
        "<?xml version='1.0' encoding='utf-8'?>\n"
        '<openrocket version="1.10" creator="hpr-sim covering override probe"><rocket>'
        f"<name>Probe</name><id>{uid(98)}</id><motorconfiguration configid="
        f'"{pod_probes.CONFIGURATION}" default="true"/><referencetype>maximum</referencetype>'
        f"<subcomponents><stage><name>Stage</name><id>{uid(99)}</id><subcomponents>"
        f"<nosecone><name>Nose</name><id>{uid(1)}</id><length>0.2</length>"
        "<thickness>0.002</thickness><shape>conical</shape><aftradius>0.03</aftradius>"
        f"{pod_probes.SURFACE}<subcomponents>{packed(5, 'Ballast', 'top', '0.1', '0.2')}"
        "</subcomponents></nosecone>"
        f"<bodytube><name>Tube</name><id>{uid(TUBE)}</id><length>1.0</length>"
        f"<thickness>0.001</thickness><radius>0.03</radius>{tags}{pod_probes.SURFACE}"
        f"<subcomponents>{parts}</subcomponents></bodytube>"
        "</subcomponents></stage></subcomponents></rocket></openrocket>\n"
    )


def drawn_kg(text, scratch, name):
    """What OpenRocket gives the tube and the parts in it, added up, with no override."""
    path = Path(scratch) / f"{name}.ork"
    path.write_text(text, encoding="utf-8")
    opened = automatic_radius.load(path)
    automatic_radius.saved_radii(opened)
    parts, skipped = mass.parts(opened)
    inside = {uid(n) for n in (TUBE, FINS, MOUNT, CONTENTS)}
    counted = [part["mass_kg"] for part in parts if part["id"] in inside]
    # The one entry of OpenRocket's breakdown that is no component is the motor in the mount.
    if skipped != 1 or len(counted) != len(inside):
        sys.exit(f"{name}: {len(counted)} parts of the tube weighed, {skipped} left out")
    return sum(counted)


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: covering_override.py OUTPUT.json")
    output = Path(sys.argv[1])
    logging.disable(logging.CRITICAL)
    events.start()
    import jpype
    from info.openrocket.core.util import BuildProperties
    from java.lang import System

    probes = {}
    with tempfile.TemporaryDirectory() as scratch:
        for k, contents in enumerate(CONTENTS_AT):
            drawn = drawn_kg(document(contents), scratch, f"drawn-{k}")
            for j, (question, override_kg) in enumerate(
                {
                    "no override": None,
                    "a covering override at the drawn mass": drawn,
                    "a covering override 20% over the drawn mass": HEAVIER * drawn,
                }.items()
            ):
                probes[f"{contents}, {question}"] = {
                    "override_kg": override_kg,
                    **stage_added_mass.measure(
                        document(contents, override_kg), scratch, f"probe-{k}-{j}"
                    ),
                }

    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        json.dumps(
            {
                "source": "validation/oracles/openrocket/covering_override.py",
                "command": " ".join(
                    ["refs/venv/bin/python", "validation/oracles/openrocket/covering_override.py"]
                    + sys.argv[1:]
                ),
                "generated": GENERATED,
                "inputs_sha256": {
                    name: hashlib.sha256(Path(module.__file__).read_bytes()).hexdigest()
                    for name, module in [
                        ("covering_override.py", sys.modules[__name__]),
                        ("stage_added_mass.py", stage_added_mass),
                        ("pod_probes.py", pod_probes),
                        ("mass.py", mass),
                        ("conventions.py", conventions),
                        ("events.py", events),
                        ("automatic_radius.py", automatic_radius),
                    ]
                },
                "openrocket": str(BuildProperties.getVersion()),
                "jar_sha256": hashlib.sha256(automatic_radius.JAR.read_bytes()).hexdigest(),
                "java": str(System.getProperty("java.version")),
                "jpype": jpype.__version__,
                "probes": probes,
            },
            indent=1,
            sort_keys=True,
        )
        + "\n",
        encoding="utf-8",
    )


if __name__ == "__main__":
    main()
