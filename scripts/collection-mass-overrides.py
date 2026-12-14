#!/usr/bin/env python3
"""Count how the collection's design files override their mass, from the files alone.

ADR-428 and issue #479 split the collection's apogee bias by whether a design file was weighed.
A file that overrides a whole stage's mass is the usual mark of a weighing; a file that
overrides only some parts, or nothing, is the usual mark of a design flown as drawn. This script
reads each design file the collection's manifest names (an OpenRocket `.ork`, zipped or plain
XML), finds every component with a mass override, and sorts the file by the widest one:

- a stage whose override includes its subcomponents (`overridesubcomponentsmass` true);
- a stage in a file older than that flag (OpenRocket formats before 1.8 don't write it);
- an assembly (a pod, a body tube with parts inside) whose override includes its subcomponents;
- parts only;
- nothing.

It prints counts only, overall, by the catalog's proposed tier (ADR-238) and by file format,
never a design's name, size or mass: the files are other people's data (the private collection
under the gitignored `refs/` and `corpus/`), and only aggregates of them may be published. It
reads no apogee, log or error, so the split can be fixed before the errors it splits are read.

Usage, from the repository's root, with the collection checked out:

    python3 -I scripts/collection-mass-overrides.py [corpus/hpr-sim-fixtures/manifest.json]
"""

import collections
import json
import sys
import xml.etree.ElementTree as ET
import zipfile

KINDS = (
    "a stage, its subcomponents included",
    "a stage, in a format older than the subcomponents flag",
    "an assembly, its subcomponents included",
    "parts only",
    "nothing",
)


def root_of(path):
    """The design file's XML root, zipped or plain."""
    try:
        with zipfile.ZipFile(path) as archive:
            names = [n for n in archive.namelist() if not n.endswith("/")]
            data = archive.read(names[0])
    except zipfile.BadZipFile:
        with open(path, "rb") as plain:
            data = plain.read()
    return ET.fromstring(data)


def kind(root):
    """The widest mass override in the design: one of `KINDS`."""
    found = set()
    rocket = root.find("rocket")
    for element in rocket.iter() if rocket is not None else ():
        if element.find("overridemass") is None:
            continue
        flag = element.find("overridesubcomponentsmass")
        covers = flag is not None and flag.text is not None and flag.text.strip() == "true"
        if element.tag == "stage" and covers:
            found.add(0)
        elif element.tag == "stage" and flag is None:
            found.add(1)
        elif covers:
            found.add(2)
        else:
            found.add(3)
    return KINDS[min(found)] if found else KINDS[4]


def version_order(version):
    """A file format's version, `1.10`, as numbers, so that 1.10 sorts after 1.9."""
    return [int(part) for part in version.split(".") if part.isdigit()]


def main():
    manifest = sys.argv[1] if len(sys.argv) > 1 else "corpus/hpr-sim-fixtures/manifest.json"
    with open(manifest, encoding="utf-8") as text:
        flights = json.load(text)
    counts = collections.Counter()
    by_tier = collections.Counter()
    by_format = collections.defaultdict(set)
    unreadable = 0
    for flight in flights:
        try:
            root = root_of(flight["design"])
        except (OSError, ET.ParseError, KeyError, IndexError):
            unreadable += 1
            continue
        found = kind(root)
        counts[found] += 1
        by_tier[(found, flight.get("catalog_tier", "?"))] += 1
        by_format[found].add(root.get("version", "?"))
    tiers = sorted({tier for _, tier in by_tier})
    print(f"{len(flights)} design files in {manifest}, {unreadable} unreadable")
    columns = " | ".join(f"catalog tier {tier}" for tier in tiers)
    print(f"| the widest override | files | {columns} | formats |")
    print("|---|---:|" + "---:|" * len(tiers) + "---|")
    for found in KINDS:
        cells = " | ".join(str(by_tier[(found, t)]) for t in tiers)
        formats = ", ".join(sorted(by_format[found], key=version_order))
        print(f"| {found} | {counts[found]} | {cells} | {formats or '-'} |")


if __name__ == "__main__":
    main()
