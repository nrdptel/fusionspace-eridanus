#!/usr/bin/env python3
"""Count how the collection's design files override their mass, from the files alone.

ADR-428 and issue #479 split the collection's apogee bias by whether a design file was weighed.
OpenRocket's guides advise a stage-level override to match a weighed rocket, so a file that
overrides a whole stage's mass may mark a weighing; whether it did is what the split asks.
This script reads each design file the collection's manifest names (an OpenRocket `.ork`,
zipped or plain XML), finds every component with a mass override, and sorts the file by the
widest one:

- a stage whose override covers its subcomponents;
- an assembly (a pod, a body tube with parts inside) whose override covers its subcomponents;
- parts only;
- nothing.

Whether an override covers the subcomponents is read as OpenRocket 24.12 reads it and as
`hpr-io`'s reader does (ADR-095): the per-quantity flag `overridesubcomponentsmass`, or the
single older flag `overridesubcomponents` that files before schema 1.9 write for all three
quantities, the tag written later winning where a component writes both.

It prints counts only, overall and for the flights the collection's report doesn't exclude,
with each kind's file formats where three files or more share it, never a design's name, size
or mass: the files are other people's data (the private collection under the gitignored `refs/`
and `corpus/`), and only aggregates of them may be published. It reads no apogee, log or error,
so a split by it can be fixed before the errors it splits are read. It checks its own reading
on small made-up designs before it reads the collection.

Usage, from the repository's root, with the collection checked out:

    python3 -I scripts/collection-mass-overrides.py [corpus/hpr-sim-fixtures/manifest.json]
"""

import collections
import json
import sys
import xml.etree.ElementTree as ET
import zipfile
import zlib

KINDS = (
    "a stage, its subcomponents covered",
    "an assembly, its subcomponents covered",
    "parts only",
    "nothing",
)

#: Above this many bytes a design file's XML is refused rather than read.
MAX_XML_BYTES = 64 * 1024 * 1024


class Unreadable(Exception):
    """A design file that can't be read as an OpenRocket design."""


def root_of(path):
    """The design file's XML root, zipped (its `.ork` member, else its first file) or plain."""
    try:
        with zipfile.ZipFile(path) as archive:
            names = [n for n in archive.namelist() if not n.endswith("/")]
            if not names:
                raise Unreadable("an empty archive")
            name = next((n for n in names if n.lower().endswith(".ork")), names[0])
            if archive.getinfo(name).file_size > MAX_XML_BYTES:
                raise Unreadable("too large")
            data = archive.read(name)
    except zipfile.BadZipFile:
        with open(path, "rb") as plain:
            data = plain.read(MAX_XML_BYTES + 1)
        if len(data) > MAX_XML_BYTES:
            raise Unreadable("too large") from None
    except (RuntimeError, NotImplementedError, zlib.error) as err:
        raise Unreadable(str(err)) from err
    try:
        root = ET.fromstring(data)
    except ET.ParseError as err:
        raise Unreadable(str(err)) from err
    if root.find("rocket") is None:
        raise Unreadable("no rocket")
    return root


def covers(element):
    """Whether a component's mass override covers its subcomponents: the later-written of
    `overridesubcomponentsmass` and the older `overridesubcomponents` that is `true`."""
    said = None
    for child in element:
        if child.tag in ("overridesubcomponentsmass", "overridesubcomponents"):
            said = (child.text or "").strip() == "true"
    return bool(said)


def kind(root):
    """The widest mass override in the design: one of `KINDS`."""
    found = set()
    for element in root.find("rocket").iter():
        if element.find("overridemass") is None:
            continue
        if element.tag == "stage" and covers(element):
            found.add(0)
        elif covers(element):
            found.add(1)
        else:
            found.add(2)
    return KINDS[min(found)] if found else KINDS[3]


def check_the_reading():
    """The rules above on made-up designs, so a wrong reading fails before any count prints."""
    def design(stage):
        rocket = f"<rocket><subcomponents>{stage}</subcomponents></rocket>"
        return ET.fromstring(f"<openrocket>{rocket}</openrocket>")

    mass = "<overridemass>1</overridemass>"
    each_true = "<overridesubcomponentsmass>true</overridesubcomponentsmass>"
    each_false = "<overridesubcomponentsmass>false</overridesubcomponentsmass>"
    all_true = "<overridesubcomponents>true</overridesubcomponents>"
    cases = [
        (f"<stage>{mass}{each_true}</stage>", 0),
        (f"<stage>{mass}{all_true}</stage>", 0),
        (f"<stage>{mass}{all_true}{each_false}</stage>", 2),
        (f"<stage>{mass}{each_false}{all_true}</stage>", 0),
        (f"<stage><bodytube>{mass}{all_true}</bodytube></stage>", 1),
        (f"<stage><bodytube>{mass}</bodytube></stage>", 2),
        ("<stage><bodytube/></stage>", 3),
    ]
    for stage, expected in cases:
        got = kind(design(stage))
        if got != KINDS[expected]:
            want = KINDS[expected]
            raise SystemExit(f"the reading is wrong: {stage} read as {got!r}, not {want!r}")


def version_order(version):
    """A file format's version, `1.10`, as numbers, so that 1.10 sorts after 1.9."""
    return [int(part) for part in version.split(".") if part.isdigit()]


def main():
    check_the_reading()
    manifest = sys.argv[1] if len(sys.argv) > 1 else "corpus/hpr-sim-fixtures/manifest.json"
    with open(manifest, encoding="utf-8") as text:
        flights = json.load(text)
    counts = collections.Counter()
    kept = collections.Counter()
    by_format = collections.defaultdict(set)
    unreadable = 0
    for flight in flights:
        try:
            root = root_of(flight["design"])
        except (OSError, Unreadable):
            unreadable += 1
            continue
        found = kind(root)
        counts[found] += 1
        kept[found] += 0 if flight.get("excluded") else 1
        by_format[found].add(root.get("version", "?"))
    print(f"{len(flights)} flights' design files in {manifest}, {unreadable} unreadable")
    print("| the widest mass override | files | of flights not excluded | formats |")
    print("|---|---:|---:|---|")
    for found in KINDS:
        formats = ", ".join(sorted(by_format[found], key=version_order))
        shown = formats if counts[found] >= 3 else "-"
        print(f"| {found} | {counts[found]} | {kept[found]} | {shown} |")


if __name__ == "__main__":
    main()
