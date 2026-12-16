"""OpenRocket 26.xx against HPR Sim on a motor's nozzle exit (#1353, ADR-435).

OpenRocket's development line saves a motor's nozzle exit diameter as `<nozzleexitdiameter>` and
corrects the motor's thrust for the air's pressure with it. HPR Sim reads it into the motor's
nozzle, with standard sea-level pressure as the pressure the curve was measured at. This script
checks that choice against OpenRocket's own flights:

1. It loads the edge build's own example, "A simple model rocket", from inside the jar, gives its
   first simulation's configuration (an A8) a 12.3 mm exit, and saves the design to OUT_DIR as
   `nozzle-exit.ork`, then with no exit as `nozzle-none.ork`.
2. It flies that simulation in OpenRocket with the exit and without it, from sea level and from
   1,400 m, as the simulation's launch altitude.
3. It flies each saved file with HPR Sim, `HPR sim FILE --config 1 --elevation <m> --json`, and
   prints both programs' apogees as JSON.

The jar is the universal one of the edge snap's revision 1773, `26.xx-SNAPSHOT-44feea394`
(`docs/research/openrocket-edge-snap-oracle.md` says how to fetch it and take the jar out). It
starts without the graphical module, as that note found it must, and needs Java 17. Run from the
repository root, after `cargo build -p fusionspace-hpr-cli`:

    refs/venv/bin/python validation/oracles/openrocket/edge_nozzle_exit.py \\
        JAR OUT_DIR target/debug/hpr

OpenRocket is GPL: it is run here as an external program through its public API, never read.
"""

import json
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


def save(document_, path):
    from info.openrocket.core.document import StorageOptions
    from info.openrocket.core.file import GeneralRocketSaver
    from java.io import File

    options = StorageOptions()
    options.setFileType(StorageOptions.FileType.OPENROCKET)
    options.setSaveSimulationData(False)
    options.setExplicitlySet(True)
    GeneralRocketSaver().save(File(str(path)), document_, options)


def hpr_apogee(hpr, path, site_m):
    done = subprocess.run(
        [hpr, "sim", str(path), "--config", "1", "--elevation", str(site_m), "--json"],
        capture_output=True, text=True, check=True)
    return json.loads(done.stdout)["summary"]["apogee"]["height_above_ground_m"]


def main():
    if len(sys.argv) != 4:
        sys.exit("usage: edge_nozzle_exit.py JAR OUT_DIR HPR")
    jar, out, hpr = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
    out.mkdir(parents=True, exist_ok=True)
    version = start(jar)
    from info.openrocket.core.file import GeneralRocketLoader
    from java.io import File

    example = out / "example.ork"
    with zipfile.ZipFile(jar) as archive:
        example.write_bytes(archive.read(EXAMPLE))
    document_ = GeneralRocketLoader(File(str(example))).load()
    simulation = document_.getSimulation(0)
    mount = motor_mounts(document_.getRocket())[0]
    motor_config = mount.getMotorConfig(simulation.getFlightConfigurationId())
    designation = str(motor_config.getMotor().getDesignation())

    record = {"openrocket": version, "motor": designation, "exit_m": EXIT_M, "flights": []}
    files = {}
    for exit_m, name in [(EXIT_M, "nozzle-exit.ork"), (0.0, "nozzle-none.ork")]:
        motor_config.setNozzleExitDiameter(exit_m)
        files[exit_m] = out / name
        save(document_, files[exit_m])
    for site_m in SITES_M:
        for exit_m in [EXIT_M, 0.0]:
            motor_config.setNozzleExitDiameter(exit_m)
            simulation.getOptions().setLaunchAltitude(site_m)
            simulation.simulate()
            record["flights"].append({
                "site_m": site_m,
                "exit_m": exit_m,
                "openrocket_apogee_m": float(simulation.getSimulatedData().getMaxAltitude()),
                "hpr_apogee_m": hpr_apogee(hpr, files[exit_m], site_m),
            })
    print(json.dumps(record, indent=1))


if __name__ == "__main__":
    main()
