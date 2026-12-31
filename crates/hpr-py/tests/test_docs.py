"""The docs' Python, run: each block in order, each printing what its page says it prints.

`docs/python.md` shows each ```python block's output in the ```text block after it. Other pages
mark theirs: a ```python block and the ```text block of its output between
`<!-- python: example -->` and `<!-- python: end -->`, and every marked block on every page under
`docs/` is run here. The blocks of a page run in one namespace, from the repository's root as the
pages' paths assume, and each output is held to the page's text, so no page can go stale.

With `HPR_WRITE_DOCS=1` in the environment the tests write each output into its page instead of
failing on it (`HPR_WRITE_DOCS=1 scripts/python-tests.sh 3.13`); read the diff before committing
it. The guides check (`cargo xtask guides`) lets a number stand in a marked block for this reason.
"""

import contextlib
import io
import math
import os
import platform
import re
import sys

from fusionspace import hpr

BLOCK = re.compile(r"```(python|text)(?:,wrap)?\n(.*?)```", re.DOTALL)
PYTHON_EXAMPLE = "<!-- python: example -->"
PYTHON_END = "<!-- python: end -->"
# A marker is a line of its own, as the guides check reads it (`xtask/src/guides.rs`).
MARKED = re.compile(
    "^" + re.escape(PYTHON_EXAMPLE) + r"\n(.*?)^" + re.escape(PYTHON_END) + "$", re.DOTALL | re.MULTILINE
)
WRITE = os.environ.get("HPR_WRITE_DOCS") == "1"
# The pages whose examples run the least-squares fit. Its last digits differ from one platform to
# another, likely with the platform's math library: of one run, Linux printed a wind of 0.100 m/s
# where macOS printed 0.101. Their outputs are held exactly on the platform that writes them,
# macOS on Apple silicon, and by their words on the others, as `cargo xtask cli` holds the same
# pages' command-line examples.
FITTED = {"docs/fitting-a-flight.md", "docs/analyzer-tour.md"}
WRITING_PLATFORM = sys.platform == "darwin" and platform.machine() == "arm64"
NUMBER = re.compile(r"(?:(?<=[ (])[-−])?[0-9]+(?:[.,][0-9]+)*")


def words(text):
    """`text` without what a fit's last digits can move: each number a `#`, with the minus sign
    before it if a space or a bracket comes before that, and each run of spaces one space. So a
    number's sign is held on the writing platform only."""
    return re.sub(r" +", " ", NUMBER.sub("#", text))

TOUR = "docs/simulator-tour.md"
ANALYZER_TOUR = "docs/analyzer-tour.md"


def unmarked_blocks(page):
    """Each python block of `page` with the span of the text block after it, if one follows."""
    found = list(BLOCK.finditer(page))
    pairs = []
    for index, block in enumerate(found):
        if block.group(1) == "python":
            after = found[index + 1] if index + 1 < len(found) else None
            pairs.append((block.group(2), after.span(2) if after and after.group(1) == "text" else None))
    return pairs


def marked_blocks(name, page):
    """Each marked python block of `page` with the span of its output's text block. A marker
    that doesn't pair, or a marked region holding anything but one python block and one text
    block, fails: the guides check trusts every number between the markers to be run here."""
    pairs = []
    for region in MARKED.finditer(page):
        inside = list(BLOCK.finditer(page, region.start(1), region.end(1)))
        kinds = [block.group(1) for block in inside]
        assert kinds == ["python", "text"], f"{name}: a marked region holds {kinds}"
        assert page.count("```", region.start(1), region.end(1)) == 4, f"{name}: a stray fence"
        assert page.count("~~~", region.start(1), region.end(1)) == 0, f"{name}: a stray fence"
        pairs.append((inside[0].group(2), inside[1].span(2)))
    assert page.count(PYTHON_EXAMPLE) == page.count(PYTHON_END) == len(pairs), (
        f"{name}: a python marker without its pair"
    )
    return pairs


def run_page(repo, monkeypatch, name, pairs):
    """Runs a page's blocks in one namespace and holds each output to the page, or with
    `HPR_WRITE_DOCS=1` writes it there. Returns the namespace."""
    path = repo / name
    page = path.read_text(encoding="utf-8")
    monkeypatch.chdir(repo)
    namespace = {}
    outputs = []
    for code, span in pairs:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            exec(compile(code, name, "exec"), namespace)
        assert span is not None, f"{name}: a python block with no output shown:\n{code}"
        outputs.append((span, out.getvalue()))
    written = page
    for (start, end), output in reversed(outputs):
        written = written[:start] + output + written[end:]
    if WRITE:
        if written != page:
            with open(path, "w", encoding="utf-8", newline="\n") as file:
                file.write(written)
    else:
        for (start, end), output in outputs:
            shown = page[start:end]
            if name in FITTED and not WRITING_PLATFORM:
                shown, output = words(shown), words(output)
            assert shown == output, f"{name}: stale output (HPR_WRITE_DOCS=1 rewrites it)"
    return namespace


def test_the_python_page_prints_what_it_says(repo, monkeypatch):
    page = (repo / "docs/python.md").read_text(encoding="utf-8")
    pairs = unmarked_blocks(page)
    assert len(pairs) == 7, "the page's python blocks"
    run_page(repo, monkeypatch, "docs/python.md", pairs)


def test_every_marked_example_prints_what_its_page_says(repo, monkeypatch):
    pages = sorted(path for path in (repo / "docs").rglob("*.md") if PYTHON_EXAMPLE in path.read_text(encoding="utf-8"))
    names = [path.relative_to(repo).as_posix() for path in pages]
    assert TOUR in names, "the tour's python"
    assert ANALYZER_TOUR in names, "the analyzer tour's python"
    for name in names:
        pairs = marked_blocks(name, (repo / name).read_text(encoding="utf-8"))
        run_page(repo, monkeypatch, name, pairs)


def cli_block(page, command):
    """The text block `cargo xtask cli` regenerates for `command` on `page`."""
    marker = f"<!-- cli: example `{command}` -->"
    assert page.count(marker) == 1, f"the page's example of `{command}`"
    block = BLOCK.search(page, page.index(marker))
    assert block and block.group(1) == "text"
    return block.group(2)


def summary_line(block, label, holding=""):
    """The one line of `block` that starts with `label` and then two spaces, as `hpr sim` aligns
    its summary, and holds `holding`: the table of events has an apogee line too."""
    lines = block.splitlines()
    (line,) = [line for line in lines if re.match(re.escape(label) + r"  ", line) and holding in line]
    return line


def test_the_tours_python_flies_what_its_command_line_printed(repo, monkeypatch):
    """The tour says its Python's numbers are the ones `hpr sim` printed above them: the same
    rocket, the same launch, the same code. This holds each to the command's regenerated block."""
    page = (repo / TOUR).read_text(encoding="utf-8")
    namespace = run_page(repo, monkeypatch, TOUR, marked_blocks(TOUR, page))
    rocket, flight = namespace["rocket"], namespace["flight"]
    printed = cli_block(page, "hpr sim validation/fixtures/ork/guides/level-1.ork")
    assert printed.splitlines()[1].startswith(f"{rocket.name} (level-1.ork)")
    apogee = summary_line(printed, "apogee", "above the site")
    assert f" {flight.apogee_m:.1f} m (" in apogee
    assert apogee.endswith(f" at {flight.apogee_time_s:.2f} s")
    assert f" {flight.rail_exit_speed_m_s:.1f} m/s (" in summary_line(printed, "rail exit speed")
    assert f" {flight.max_speed_m_s:.1f} m/s (" in summary_line(printed, "top speed")
    mach = math.ceil(flight.max_mach * 1e3) / 1e3
    assert summary_line(printed, "top Mach number").endswith(f" {mach:.3f}")
    landing = summary_line(printed, "landing")
    assert f" {flight.landing['distance_m']:.1f} m (" in landing
    assert f" at {flight.landing['time_s']:.2f} s," in landing
    warned = re.findall(r"^warning: (\w+), issue #(\d+):", printed, re.MULTILINE)
    assert warned == [(w["kind"], str(w["issue"])) for w in flight.issue_warnings]
    assert len(warned) > 0


def test_the_analyzer_tours_python_reads_what_its_command_line_printed(repo, monkeypatch):
    """The analyzer's tour says its Python reads the log `hpr analyze` read above it: the same
    file, the same mapping, the same readings. This holds the apogee, its bound and the withheld
    top speed to the command's regenerated block."""
    page = (repo / ANALYZER_TOUR).read_text(encoding="utf-8")
    namespace = run_page(repo, monkeypatch, ANALYZER_TOUR, marked_blocks(ANALYZER_TOUR, page))
    readings = namespace["readings"]
    printed = cli_block(
        page,
        "hpr analyze validation/fixtures/logs/compare/level-1-flown.csv "
        "--mapping validation/fixtures/logs/compare/level-1.mapping.json",
    )
    apogee = summary_line(printed, "apogee")
    assert apogee.split()[1] == f"{readings['apogee']['height_m']:.1f}"
    # The command rounds a bound outward, to the tenth above, letting a part in 10⁹ go as
    # `rounded_up` in `crates/hpr-cli/src/units.rs` does; the example rounds to the nearest tenth.
    tenths = readings["apogee"]["bound_m"] * 10
    assert f" within {math.ceil(tenths - abs(tenths) * 1e-9) / 10:.1f} m (" in apogee
    assert readings["max_speed"]["status"] == "withheld"
    assert summary_line(printed, "top speed").split()[2] == "withheld:"
    fitted = namespace["fitted"]
    assert [row["parameter"] for row in fitted["parameters"]][0] == "drag_scale"
    assert fitted["converged"]


def test_the_package_readme_runs(repo):
    readme = (repo / "crates/hpr-py/README.md").read_text(encoding="utf-8")
    (code,) = [code for kind, code in BLOCK.findall(readme) if kind == "python"]
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(compile(code, "crates/hpr-py/README.md", "exec"), {})
    apogee_m, highest_m = (float(value) for value in out.getvalue().split())
    assert 0.0 < highest_m <= apogee_m


def test_words_keep_all_but_numbers_and_widths():
    one = "drag_scale: 1.038, 0.985 to 1.086\nwind_east_m_s: -0.101, height_alone\n6 known issues met\n"
    other = "drag_scale: 0.99, 0.9 to 12.25\nwind_east_m_s:  0.100, height_alone\n3 known issues met\n"
    assert words(one) == "drag_scale: #, # to #\nwind_east_m_s: #, height_alone\n# known issues met\n"
    assert words(one) == words(other)
    assert words(one.replace("height_alone", "not_asked")) != words(one)
    assert words(one.replace("6 known issues met\n", "")) != words(one)
    # A point, a comma or a hyphen that isn't part of a number stays, as `cargo xtask cli` keeps it.
    assert words("H170M-10, 3.\n") == "H#M-#, #.\n"
    assert words("leaves 50.\n") != words("leaves 50\n")
    assert words("1, 2\n") != words("1 2\n")
    assert words("wind (−3 ft/s) -0.1\n") == "wind (# ft/s) #\n"


def test_the_python_pages_table_names_every_class_and_method(repo):
    """The page's *Every class and method* holds what it says: each public name, by reading the
    package itself, and each class's members in that class's own rows."""
    page = (repo / "docs" / "python.md").read_text(encoding="utf-8")
    section = page.split("\n### Every class and method\n", 1)[1].split("\n#", 1)[0]
    public = {name for name in vars(hpr) if not name.startswith("_")}
    classes = {name for name in public if isinstance(getattr(hpr, name), type)}
    assert {"Rocket", "Flight", "MonteCarlo", "FlightLog"} <= classes
    # A row that starts with a class's name opens its rows; those after it are its methods'.
    named = {}
    of = None
    for row in section.splitlines():
        if not row.startswith("| `"):
            continue
        first = re.match(r"\| `(\w+)", row)[1]
        of = first if first in public else of
        code = " ".join(re.findall(r"`([^`]*)`", row))
        named.setdefault(of, set()).update(re.findall(r"\w+", code))
    members = {
        f"{name}.{member}"
        for name in classes
        if not issubclass(getattr(hpr, name), BaseException)
        for member in vars(getattr(hpr, name))
        if not member.startswith("_")
    }
    missing = sorted(public - named.keys())
    missing += [
        name
        for name in sorted(members)
        if name.split(".")[1] not in named.get(name.split(".")[0], set())
    ]
    assert missing == []
