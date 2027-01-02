"""Two other calculators' flutter speeds for the fins HPR Sim's is held to.

Reads the fins from `validation/fixtures/flutter/measured-onsets.toml` and writes
`validation/fixtures/flutter/calculators.json`, which `hpr_validate::flutter` compares with HPR
Sim's readings. From the repository root:

    refs/venv/bin/python validation/oracles/flutter/calculators.py [the calculator's folder]

**Bennett's calculator** (John K. Bennett, BSD 2-Clause) is
https://github.com/jkb-git/Fin-Flutter-Velocity-Calculator at commit BENNETT, cloned to
`refs/sources/bennett-fin-flutter`. Its `src/Fin_Area_and_Cx_and_Input.py` runs unedited, from a
scratch folder that holds the input file it imports and the vertex file it reads. It asks for two
packages this script stands in for:

- `triangle`, which cuts the outline into triangles: here a fan from the first vertex. The program
  sums each triangle's signed area and moment, so any cut of a simple outline gives one area and
  one centroid.
- `matplotlib.pyplot`, which draws the cut: here it does nothing.

The numbers are its variables after the run, not its rounded printout.

**RocketPy** (MIT) is the release `validation/oracles/uv.lock` pins. Its
`rocketpy.utilities._flutter_mach_number` gets each fin's thickness, modulus, root chord, aspect
ratio and taper ratio, as `fin_flutter_analysis` works them out for a trapezoidal fin set, and a
flight whose pressure is 101,325 Pa throughout.

The effective shear modulus of a wing with a measured stiffness is worked out here again (NACA TN
4197, eq. 12), apart from HPR Sim's.
"""

import contextlib
import importlib.metadata
import io
import json
import math
import os
import runpy
import subprocess
import sys
import tempfile
import tomllib
import types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FINS = ROOT / "validation/fixtures/flutter/measured-onsets.toml"
OUT = ROOT / "validation/fixtures/flutter/calculators.json"
CALCULATOR = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "refs/sources/bennett-fin-flutter")
CALCULATOR = CALCULATOR.resolve()
BENNETT = "ef5e50a"

LENGTH_M = {"mm": 1e-3, "in": 0.0254, "ft": 0.3048}
MODULUS_PA = {"GPa": 1e9, "MPa": 1e6, "Msi": 1e6 * 6894.757293}
LB_FT_NM = 1.355818
SEA_LEVEL_PA = 101325.0
# What Bennett's program works in when `Units = "Imperial"`.
PSI_PA = 6894.757293


def fan(problem, _flags):
    """`triangle.triangulate` for a simple outline: a fan from its first vertex.

    The package gives its triangles counterclockwise, so a clockwise outline is cut backwards. In a
    notched outline some of a fan's triangles then count as negative, which is what makes the sums
    come out right.
    """
    corners = [(float(x), float(y)) for x, y in problem["vertices"]]
    twice = sum(
        x * after - next_x * y
        for (x, y), (next_x, after) in zip(corners, corners[1:] + corners[:1])
    )

    class Triangles(list):
        def tolist(self):
            return list(self)

    cut = [[0, i, i + 1] if twice > 0 else [0, i + 1, i] for i in range(1, len(corners) - 1)]
    return {"triangles": Triangles(cut)}


def run_bennett(inputs, vertices):
    """Runs Bennett's program on `inputs` (its variables) and `vertices`, and returns its variables."""
    quiet = types.ModuleType("matplotlib.pyplot")
    quiet.show = lambda *a, **k: None
    package = types.ModuleType("matplotlib")
    package.pyplot = quiet
    cutter = types.ModuleType("triangle")
    cutter.triangulate = fan
    cutter.compare = lambda *a, **k: None
    here = os.getcwd()
    held = {k: sys.modules.get(k) for k in ("matplotlib", "matplotlib.pyplot", "triangle")}
    with tempfile.TemporaryDirectory() as scratch:
        try:
            sys.modules.update({"matplotlib": package, "matplotlib.pyplot": quiet, "triangle": cutter})
            sys.modules.pop("peregrine_rocket", None)
            os.chdir(scratch)
            sys.path.insert(0, scratch)
            sys.dont_write_bytecode = True
            text = "\n".join(f"{name} = {value!r}" for name, value in inputs.items())
            # The one name the program looks for its inputs under.
            Path("peregrine_rocket.py").write_text(text + "\n", encoding="utf-8")
            rows = "".join(f"{x!r}, {y!r},\n" for x, y in vertices)
            Path(inputs["Fin_Vertex_File_Name"]).write_text("X, Y,\n" + rows, encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                return runpy.run_path(str(CALCULATOR / "src/Fin_Area_and_Cx_and_Input.py"))
        finally:
            os.chdir(here)
            sys.path.remove(scratch)
            for name, module in held.items():
                if module is None:
                    sys.modules.pop(name, None)
                else:
                    sys.modules[name] = module


def answers(ran):
    """The numbers of a run, in SI."""
    imperial = ran["Units"] == "Imperial"
    speed = 0.3048 if imperial else 1.0
    pressure = PSI_PA if imperial else 1e3
    return {
        "epsilon": float(ran["Fin_Eps"]),
        "pressure_pa": float(ran["airP"]) * pressure,
        "sound_speed_m_s": float(ran["Spd_of_Sound"]) * speed,
        "flutter_speed_m_s": float(ran["Vf"]) * speed,
    }


def fourth_power(root, tip, span, arm, steps=2000):
    """The integral of dy/c⁴ from the root out to `arm`, by Simpson's rule: c is linear."""
    chord = lambda y: root + (tip - root) * y / span
    weights = [1, *[4, 2] * (steps // 2 - 1), 4, 1]
    ends = (weight / chord(arm * i / steps) ** 4 for i, weight in enumerate(weights))
    return arm / steps / 3 * sum(ends)


def fins(data):
    """Every scored fin and reading: id, reading, root, tip, span, sweep, thickness (m), G (Pa)."""
    for fin in data["fin"]:
        yield from ((fin["id"], *each) for each in stated(fin))
    for group in data["wing_set"]:
        plan = group["planform"]
        m = LENGTH_M[plan["unit"]]
        chord, tip, span = plan["root"] * m, plan["tip"] * m, plan["span"] * m
        thickness = plan["thickness_ratio"] * chord
        sweep = math.radians(plan["le_sweep_deg"])
        for wing in group["wing"]:
            name = f"{group['id']}-{wing['model']}"
            shape = (chord, tip, span, span * math.tan(sweep), thickness)
            arm = group["stiffness_arm"] * span
            torque = 6 * wing["stiffness_lb_ft"] * LB_FT_NM / plan["thickness_ratio"] ** 3
            line = torque * fourth_power(chord, tip, span, arm)
            yield (name, "stiffness in the line of flight", *shape, line)
            normal = wing.get("stiffness_normal_lb_ft")
            if normal is not None:
                if tip != chord:
                    raise SystemExit(f"{name}: a tapered wing with a stiffness square to the sweep")
                # The beam is longer by 1/cos of the sweep and its chord shorter by the cosine.
                across = 6 * arm * normal * LB_FT_NM / (chord * thickness**3) / math.cos(sweep) ** 2
                yield (name, "stiffness square to the sweep", *shape, across)


def stated(fin):
    plan = fin["planform"]
    m = LENGTH_M[plan["unit"]]
    root, tip, span = plan["root"] * m, plan["tip"] * m, plan["span"] * m
    thickness = plan["thickness"] * m if "thickness" in plan else plan["thickness_ratio"] * root
    sweep = span * math.tan(math.radians(plan["le_sweep_deg"]))
    for modulus in fin["modulus"]:
        pa = modulus["value"] * MODULUS_PA[modulus["unit"]]
        yield modulus["reading"], root, tip, span, sweep, thickness, pa


def bennett_fin(root, tip, span, sweep, thickness, modulus_pa):
    """Its answer at sea level in its standard air, in its SI units: cm, kPa, m/s."""
    cm = 100.0
    # Its inputs run clockwise from the root's leading edge, as its examples do; a pointed tip is
    # one vertex, not two.
    outline = [(0.0, 0.0), (sweep * cm, span * cm)]
    if tip > 0:
        outline.append(((sweep + tip) * cm, span * cm))
    outline.append((root * cm, 0.0))
    # The trapezoid's centroid behind the root's leading edge, by the usual formula.
    third = (root + 2 * tip) / (3 * (root + tip))
    centroid = sweep * third + (root**2 + root * tip + tip**2) / (3 * (root + tip))
    epsilon = centroid / root - 0.25
    inputs = {
        "VERBOSE": 0,
        "Units": "SI",
        "MaxV": 1.0,
        "AMaxV": 0.0,
        "LSA": 0.0,
        "TLS": 15.0,
        "DEF": "DST",
        "Thickness": thickness * cm,
        "TC": tip * cm,
        "RC": root * cm,
        "Height": span * cm,
        "GE": modulus_pa / 1e3,
        "T2T": "NO",
        "Fin_Vertex_File_Name": "fin.csv",
    }
    if epsilon < 0:
        # A fin swept forward so far that its centroid sits ahead of the quarter chord: its speed is
        # the root of a negative number, and the program stops there.
        try:
            run_bennett(inputs, outline)
        except ValueError:
            return {
                "epsilon": epsilon,
                "pressure_pa": SEA_LEVEL_PA,
                "sound_speed_m_s": None,
                "flutter_speed_m_s": None,
            }
        raise SystemExit(f"an answer on a negative epsilon, {epsilon}")
    ran = run_bennett(inputs, outline)
    if abs(ran["Fin_Eps"] / epsilon - 1) > 1e-6:
        raise SystemExit(f"its epsilon is {ran['Fin_Eps']}, the trapezoid's {epsilon}")
    return answers(ran)


def examples():
    """Its own worked examples, each input file run as it is."""
    for path in sorted((CALCULATOR / "Examples").glob("*_rocket*.py")):
        inputs = {
            name: value
            for name, value in runpy.run_path(str(path)).items()
            if not name.startswith("__")
        }
        lines = (path.parent / inputs["Fin_Vertex_File_Name"]).read_text(encoding="utf-8-sig")
        vertices = [
            tuple(float(x) for x in line.split(",")[:2])
            for line in lines.splitlines()[1:]
            if line.strip()
        ]
        ran = run_bennett(inputs, vertices)
        imperial = inputs["Units"] == "Imperial"
        m = 0.0254 if imperial else 0.01
        modulus = PSI_PA if imperial else 1e3
        flat = [v for v in vertices if v[1] == inputs["Height"]]
        trapezoid = None
        if len(vertices) in (3, 4) and flat and len(flat) + 2 == len(vertices):
            # The chords it is given. Its aspect ratio is its vertices', which one example rounds to
            # a millimeter.
            trapezoid = [
                x * m
                for x in (
                    inputs["RC"], inputs["TC"], inputs["Height"], flat[0][0], inputs["Thickness"]
                )
            ]
        yield {
            "file": path.name,
            "trapezoid_m": trapezoid,
            "aspect_ratio": float(ran["AspectRatio"]),
            "shear_modulus_pa": float(ran["GE"]) * modulus,
            **answers(ran),
        }


def rocketpy_mach(root, tip, span, _sweep, thickness, modulus_pa):
    from rocketpy import Function
    from rocketpy.utilities import _flutter_mach_number

    area = (tip + root) * span / 2
    flight = types.SimpleNamespace(pressure=Function(SEA_LEVEL_PA))
    mach = _flutter_mach_number(thickness, modulus_pa, flight, root, span * span / area, tip / root)
    return float(mach(0.0))


def main():
    head = subprocess.run(
        ["git", "-C", str(CALCULATOR), "rev-parse", "HEAD"], check=True, capture_output=True, text=True
    ).stdout.strip()
    if not head.startswith(BENNETT):
        sys.exit(f"{CALCULATOR} is at {head}, not {BENNETT}")
    data = tomllib.loads(FINS.read_text(encoding="utf-8"))
    every = list(fins(data))
    out = {
        "generated_by": "validation/oracles/flutter/calculators.py",
        "rocketpy": {
            "version": importlib.metadata.version("rocketpy"),
            "license": "MIT",
            "pressure_pa": SEA_LEVEL_PA,
            "fins": [
                {
                    "id": name,
                    "reading": reading,
                    "shear_modulus_pa": shape[-1],
                    "flutter_mach": rocketpy_mach(*shape),
                }
                for name, reading, *shape in every
            ],
        },
        "bennett": {
            "commit": head,
            "license": "BSD-2-Clause",
            "fins": [
                {"id": name, "reading": reading, **bennett_fin(*shape)}
                for name, reading, *shape in every
            ],
            "examples": list(examples()),
        },
    }
    OUT.write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)}: {len(every)} readings")


if __name__ == "__main__":
    main()
