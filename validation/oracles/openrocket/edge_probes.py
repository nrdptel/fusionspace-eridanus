"""OpenRocket 26.xx against HPR Sim on what only its development line writes (M10.2b26, ADR-435).

OpenRocket's development line can save two things OpenRocket 24.12 can't: a motor's nozzle exit
diameter (#1353), and whole-rocket aerodynamic tables a simulation flies on in place of the parts'
aerodynamics (#879). This script runs the edge build on its own example design, "A simple model
rocket", which it loads from inside the jar, and records:

1. **The nozzle exit.** It gives the first simulation's configuration (an A8) a 12.3 mm exit and
   saves the design to OUT_DIR as `nozzle-exit.ork`, then with no exit as `nozzle-none.ork`. It
   flies that simulation in OpenRocket with the exit and without it, from sea level and from
   1,400 m as the launch altitude, its random seed fixed so each run gives the same flights. It
   flies each saved file with HPR Sim, `hpr sim FILE --config 1 --elevation <m> --json`.
2. **The tables.** It gives the first simulation a drag table and a stability table, saves the
   design as `tables.ork`, and records the tags the saved simulation's `<conditions>` holds, and
   what `hpr sim` says of the file, with and without `--motor`.

It writes the record to OUTPUT, which `hpr_validate::openrocket`'s tests read. The jar is the
universal one of the edge snap's revision 1773, `26.xx-SNAPSHOT-44feea394`
(`docs/research/openrocket-edge-snap-oracle.md` says how to fetch it and take the jar out); its
SHA-256 goes in the record. It starts without the graphical module, as that note found it must,
and needs Java 17. Run from the repository root, after `cargo build -p fusionspace-hpr-cli`:

    refs/venv/bin/python validation/oracles/openrocket/edge_probes.py \\
        JAR OUT_DIR target/debug/hpr validation/fixtures/ork/openrocket-edge-probes.json

OpenRocket is GPL: it is run here as an external program through its public API, never read.
"""

import datetime
import hashlib
import json
import re
import subprocess
import sys
import time
import zipfile
from pathlib import Path

import jpype
import jpype.imports

sys.path.insert(0, str(Path(__file__).resolve().parent))
import automatic_radius  # noqa: E402

EXAMPLE = "datafiles/examples/A simple model rocket.ork"
EXIT_M = 0.0123
SITES_M = [0.0, 1400.0]
SEED = 1
DRAG_CSV = "Mach,CD\n0.0,0.40\n0.5,0.42\n0.9,0.55\n1.2,0.70\n2.0,0.50\n"
STABILITY_CSV = "Mach,CN,Cm,CP\n0.0,10.0,-1.0,0.25\n1.0,12.0,-1.2,0.26\n2.0,9.0,-0.9,0.24\n"
MOTOR = "Estes C6"


def start(jar):
    home = automatic_radius.java_home()
    for lib in ["lib/server/libjvm.dylib", "lib/server/libjvm.so", "bin/server/jvm.dll"]:
        if (home / lib).exists():
            jvm = str(home / lib)
            break
    else:
        sys.exit(f"no JVM library under {home}")
    jpype.startJVM(jvm, "-Djava.awt.headless=true", "-Duser.language=en", "-Duser.country=US",
                   classpath=[str(jar)])
    from com.google.inject import Guice
    from info.openrocket.core.database import (ComponentPresetDao, ComponentPresetDatabase,
                                               MotorDatabaseLoader)
    from info.openrocket.core.database.motor import MotorDatabase, ThrustCurveMotorSetDatabase
    from info.openrocket.core.plugin import PluginModule
    from info.openrocket.core.startup import Application
    from info.openrocket.core.util import BuildProperties
    from info.openrocket.swing.utils import CoreServicesModule

    def bound(database):
        @jpype.JImplements("com.google.inject.Module")
        class Databases:
            @jpype.JOverride
            def configure(self, binder):
                binder.bind(MotorDatabase).toInstance(database)
                binder.bind(ComponentPresetDao).toInstance(ComponentPresetDatabase())

        return Databases()

    Application.setInjector(Guice.createInjector(
        CoreServicesModule(), PluginModule(), bound(ThrustCurveMotorSetDatabase())))
    Application.getPreferences()
    loader = MotorDatabaseLoader()
    loader.startLoading()
    for _ in range(240):
        if loader.isLoaded():
            break
        time.sleep(0.25)
    else:
        sys.exit("OpenRocket's motor database did not load")
    Application.setInjector(Guice.createInjector(
        CoreServicesModule(), PluginModule(), bound(loader.getDatabase())))
    return str(BuildProperties.getVersion())


def motor_mounts(component):
    from info.openrocket.core.rocketcomponent import MotorMount

    found = [component] if isinstance(component, MotorMount) and component.isMotorMount() else []
    for child in component.getChildren():
        found += motor_mounts(child)
    return found


def load_example(jar, out):
    from info.openrocket.core.file import GeneralRocketLoader
    from java.io import File

    example = out / "example.ork"
    with zipfile.ZipFile(jar) as archive:
        example.write_bytes(archive.read(EXAMPLE))
    return GeneralRocketLoader(File(str(example))).load()


def save(document_, path):
    from info.openrocket.core.document import StorageOptions
    from info.openrocket.core.file import GeneralRocketSaver
    from java.io import File

    options = StorageOptions()
    options.setFileType(StorageOptions.FileType.OPENROCKET)
    options.setSaveSimulationData(False)
    options.setExplicitlySet(True)
    GeneralRocketSaver().save(File(str(path)), document_, options)
    raw = path.read_bytes()
    return zipfile.ZipFile(path).read("rocket.ork").decode("utf-8") if raw[:2] == b"PK" else raw.decode("utf-8")


def hpr_apogee(hpr, path, site_m):
    done = subprocess.run(
        [hpr, "sim", str(path), "--config", "1", "--elevation", str(site_m), "--json"],
        capture_output=True, text=True, check=True)
    return json.loads(done.stdout)["summary"]["apogee"]["height_above_ground_m"]


def hpr_refusal(hpr, path, *extra):
    done = subprocess.run([hpr, "sim", str(path), *extra], capture_output=True, text=True)
    first = next((line for line in done.stderr.splitlines() if line.startswith("error:")), "")
    return {"exit_code": done.returncode, "error": first}


def nozzle_exit(jar, out, hpr):
    document_ = load_example(jar, out)
    simulation = document_.getSimulation(0)
    options = simulation.getOptions()
    options.setRandomSeed(SEED)
    options.setRandomSeedFixed(True)
    mount = motor_mounts(document_.getRocket())[0]
    motor_config = mount.getMotorConfig(simulation.getFlightConfigurationId())
    record = {
        "motor": str(motor_config.getMotor().getDesignation()),
        "exit_m": EXIT_M,
        "seed": SEED,
        "flights": [],
    }
    files = {}
    for exit_m, name in [(EXIT_M, "nozzle-exit.ork"), (0.0, "nozzle-none.ork")]:
        motor_config.setNozzleExitDiameter(exit_m)
        files[exit_m] = out / name
        saved = save(document_, files[exit_m])
        if exit_m > 0.0:
            record["saved_exit_tags"] = re.findall(r"<nozzleexitdiameter>[^<]*</nozzleexitdiameter>", saved)
    for site_m in SITES_M:
        for exit_m in [EXIT_M, 0.0]:
            motor_config.setNozzleExitDiameter(exit_m)
            options.setLaunchAltitude(site_m)
            simulation.simulate()
            record["flights"].append({
                "site_m": site_m,
                "exit_m": exit_m,
                "openrocket_apogee_m": float(simulation.getSimulatedData().getMaxAltitude()),
                "hpr_apogee_m": hpr_apogee(hpr, files[exit_m], site_m),
            })
    return record


def tables(jar, out, hpr):
    from info.openrocket.core.aerodynamics.lookup import CsvMachAoALookup
    from java.nio.file import Paths
    from java.util import ArrayList

    document_ = load_example(jar, out)
    simulation = document_.getSimulation(0)
    options = simulation.getOptions()
    for name, text, columns, setter in [
        ("drag.csv", DRAG_CSV, ["CD"], options.setDragLookup),
        ("stability.csv", STABILITY_CSV, ["CN", "Cm", "CP"], options.setStabilityLookup),
    ]:
        path = out / name
        path.write_text(text)
        table = CsvMachAoALookup.fromCsv(Paths.get(str(path)), ArrayList(columns))
        setter(Paths.get(str(path)), table, ArrayList(text.splitlines()))
    saved = save(document_, out / "tables.ork")
    conditions = re.search(r"<conditions>(.*?)</conditions>", saved, re.S).group(1)
    found = {}
    for tag in ["draglookup", "stabilitylookup"]:
        element = re.search(rf"<{tag}([^>]*)>(.*?)</{tag}>", conditions, re.S)
        # The attributes it writes, a path kept to its file name: the folder is this machine's.
        found[tag] = None if element is None else {
            "attributes": {
                name: Path(value).name if name == "file" else value
                for name, value in re.findall(r'(\w+)="([^"]*)"', element.group(1))
            },
            "rows": len(re.findall(r"<row>", element.group(2))),
        }
    calculator = re.search(r"<calculator>([^<]*)</calculator>", saved)
    return {
        "simulation": str(simulation.getName()),
        "conditions": found,
        "calculator": calculator.group(1) if calculator else None,
        "hpr_sim": hpr_refusal(hpr, out / "tables.ork"),
        "hpr_sim_with_motor": hpr_refusal(hpr, out / "tables.ork", "--motor", MOTOR),
    }


def main():
    if len(sys.argv) != 5:
        sys.exit("usage: edge_probes.py JAR OUT_DIR HPR OUTPUT.json")
    jar, out, hpr, output = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4])
    out.mkdir(parents=True, exist_ok=True)
    version = start(jar)
    record = {
        "source": "validation/oracles/openrocket/edge_probes.py",
        "generated": datetime.date.today().isoformat(),
        "openrocket": version,
        "jar_sha256": hashlib.sha256(jar.read_bytes()).hexdigest(),
        "inputs_sha256": {"edge_probes.py": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()},
        "nozzle_exit": nozzle_exit(jar, out, hpr),
        "tables": tables(jar, out, hpr),
    }
    output.write_text(json.dumps(record, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
