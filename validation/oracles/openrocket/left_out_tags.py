"""What OpenRocket reads for a size or a count a `.ork` file leaves out, and a second child list.

A design another program or a person wrote can hold a part without one of the tags OpenRocket
always writes: a fin set with no `<tipchord>`, a parachute with no `<linecount>`. It can also hold
a part's children in two `<subcomponents>` instead of one. No document says what OpenRocket makes
of either. This script measures it: it runs OpenRocket 24.12 as an external oracle on small designs
written here, each once whole and once with one tag taken out, and reads back the value the program
holds. For the child lists it reads back the parts the program finds in the tube.

OpenRocket is run, never read: its source is GPL, and nothing here comes from it. The class and
method names used are the public API that `javap` prints for the jar.

OpenRocket 24.12 needs Java 17 exactly, found as `automatic_radius.py` finds it. Run from the
repository root:

    refs/venv/bin/python validation/oracles/openrocket/left_out_tags.py \\
        validation/fixtures/ork/openrocket-left-out-tags.json

The fixture is written to the path given, not to standard output, which OpenRocket logs to.
"""

import hashlib
import json
import re
import sys
import tempfile
from pathlib import Path

import jpype

from automatic_radius import JAR, load, start

MATERIAL = '<material type="bulk" density="680.0">Cardboard</material>'
PLACE = '<axialoffset method="top">0.1</axialoffset>'
PACKED = "<packedlength>0.05</packedlength><packedradius>0.01</packedradius>"
POD = (
    f"<subcomponents><bodytube><name>Pod</name>{MATERIAL}<length>0.1</length>"
    "<thickness>0.001</thickness><radius>0.01</radius></bodytube></subcomponents>"
)
RING = '<radiusoffset method="relative">0.02</radiusoffset><angleoffset method="relative">0.0</angleoffset>'

# Each part, named by its tag, with everything a reader needs, and the tags to take out of it: the
# getter that gives what the program holds for each. No value here is the program's own default.
PARTS = {
    "trapezoidfinset": (
        f"<instancecount>4</instancecount>{PLACE}{MATERIAL}<thickness>0.004</thickness>"
        "<rootchord>0.09</rootchord><tipchord>0.06</tipchord><sweeplength>0.02</sweeplength>"
        "<height>0.04</height><tabheight>0.01</tabheight><tablength>0.03</tablength>"
        '<tabposition relativeto="front">0.02</tabposition>',
        {
            "tipchord": "getTipChord",
            "sweeplength": "getSweep",
            "instancecount": "getFinCount",
            "tabheight": "getTabHeight",
            "tablength": "getTabLength",
        },
    ),
    "tubefinset": (
        f"<instancecount>5</instancecount>{PLACE}{MATERIAL}<length>0.08</length>"
        "<radius>0.012</radius><thickness>0.001</thickness>",
        {"instancecount": "getFinCount"},
    ),
    "podset": (
        f"<instancecount>3</instancecount>{RING}{PLACE}{POD}",
        {"instancecount": "getInstanceCount"},
    ),
    "parallelstage": (
        f"<instancecount>3</instancecount>{RING}{PLACE}{POD}",
        {"instancecount": "getInstanceCount"},
    ),
    "launchlug": (
        f"<instancecount>2</instancecount><instanceseparation>0.2</instanceseparation>{PLACE}"
        f"{MATERIAL}<length>0.03</length><radius>0.003</radius><thickness>0.0005</thickness>",
        {"instancecount": "getInstanceCount", "instanceseparation": "getInstanceSeparation"},
    ),
    "railbutton": (
        f"<instancecount>2</instancecount><instanceseparation>0.2</instanceseparation>{PLACE}"
        f"{MATERIAL}<outerdiameter>0.01</outerdiameter><innerdiameter>0.006</innerdiameter>"
        "<height>0.008</height><baseheight>0.001</baseheight><flangeheight>0.001</flangeheight>",
        {
            "instancecount": "getInstanceCount",
            "instanceseparation": "getInstanceSeparation",
            "baseheight": "getBaseHeight",
            "flangeheight": "getFlangeHeight",
        },
    ),
    "parachute": (
        f"{PLACE}{PACKED}<diameter>0.6</diameter><linecount>8</linecount>"
        "<linelength>0.7</linelength>",
        {"diameter": "getDiameter", "linecount": "getLineCount", "linelength": "getLineLength"},
    ),
    "streamer": (
        f"{PLACE}{PACKED}<striplength>0.9</striplength><stripwidth>0.08</stripwidth>",
        {"striplength": "getStripLength", "stripwidth": "getStripWidth"},
    ),
    "shockcord": (
        f"{PLACE}{PACKED}<cordlength>1.5</cordlength>",
        {"cordlength": "getCordLength"},
    ),
    "innertube": (
        f"{PLACE}{MATERIAL}<length>0.2</length><outerradius>0.012</outerradius>"
        "<thickness>0.0005</thickness><motormount><ignitionevent>automatic</ignitionevent>"
        "<ignitiondelay>0.0</ignitiondelay><overhang>0.01</overhang></motormount>",
        {"overhang": "getMotorOverhang"},
    ),
}


def mass(name):
    return f"<masscomponent><name>{name}</name>{PLACE}{PACKED}<mass>0.1</mass></masscomponent>"


# The children of the tube, as the file lists them.
CHILD_LISTS = {
    "one list": f"<subcomponents>{mass('A')}{mass('B')}{mass('C')}</subcomponents>",
    "a second list": (
        f"<subcomponents>{mass('A')}{mass('B')}</subcomponents>"
        f"<subcomponents>{mass('C')}</subcomponents>"
    ),
}


# The outer radii of the body the parts sit in: the values read must not depend on it.
BODY_RADII_M = (0.03, 0.06)


def document(children, radius_m=BODY_RADII_M[0]):
    return (
        "<?xml version='1.0' encoding='utf-8'?>\n"
        '<openrocket version="1.10" creator="hpr-sim left-out-tags probe">'
        "<rocket><name>Probe</name><subcomponents><stage><name>Stage</name><subcomponents>"
        f"<nosecone><name>Nose</name>{MATERIAL}<length>0.2</length><thickness>0.002</thickness>"
        f"<shape>ogive</shape><aftradius>{radius_m}</aftradius></nosecone>"
        f"<bodytube><name>Tube</name>{MATERIAL}<length>0.5</length>"
        f"<thickness>0.001</thickness><radius>{radius_m}</radius>{children}</bodytube>"
        "</subcomponents></stage></subcomponents></rocket></openrocket>\n"
    )


def without(text, tag):
    """`text` with the first `tag` and what is in it taken out."""
    shorter, count = re.subn(rf"<{tag}(?: [^>]*)?>[^<]*</{tag}>", "", text, count=1)
    assert count == 1, f"no <{tag}> in {text}"
    return shorter


def tube_children(text):
    """The parts the program finds in the design's body tube, once it has read `text`."""
    with tempfile.TemporaryDirectory() as scratch:
        path = Path(scratch) / "probe.ork"
        path.write_text(text, encoding="utf-8")
        rocket = load(path).getRocket()
        tube = rocket.getChild(0).getChild(1)
        assert str(tube.getName()) == "Tube"
        return list(tube.getChildren())


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: left_out_tags.py OUTPUT.json")
    start()
    from info.openrocket.core.util import BuildProperties
    from java.lang import System

    tags = []
    for kind, (inside, getters) in PARTS.items():
        part = f"<subcomponents><{kind}><name>Part</name>{inside}</{kind}></subcomponents>"
        for tag, getter in getters.items():
            held = set()
            for radius_m in BODY_RADII_M:
                whole = document(part, radius_m)
                pair = (whole, without(whole, tag))
                held.add(tuple(float(getattr(tube_children(d)[0], getter)()) for d in pair))
            assert len(held) == 1, f"<{tag}> of <{kind}> depends on the body: {held}"
            [(stated, read)] = held
            whole = document(part)
            tags.append(
                {
                    "part": kind,
                    "tag": tag,
                    "whole": whole,
                    "left_out": without(whole, tag),
                    "stated": stated,
                    "read": read,
                }
            )
    lists = [
        {
            "name": name,
            "document": document(children),
            "parts": [str(part.getName()) for part in tube_children(document(children))],
        }
        for name, children in CHILD_LISTS.items()
    ]
    fixture = {
        "source": "validation/oracles/openrocket/left_out_tags.py",
        "command": "left_out_tags.py",
        "openrocket": str(BuildProperties.getVersion()),
        "jar_sha256": hashlib.sha256(JAR.read_bytes()).hexdigest(),
        "java": str(System.getProperty("java.version")),
        "jpype": jpype.__version__,
        "body_radii_m": BODY_RADII_M,
        "tags": tags,
        "child_lists": lists,
    }
    text = json.dumps(fixture, indent=2, ensure_ascii=False) + "\n"
    Path(sys.argv[1]).write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
