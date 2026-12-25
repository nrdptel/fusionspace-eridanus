"""A Monte Carlo run in a forked process, and Ctrl-C in one."""

import _thread
import os
import signal
import subprocess
import sys
import threading
import time

import pytest

from fusionspace import hpr

SITE = (32.99, -106.97, 1400.0)


def rocket() -> hpr.Rocket:
    """The guide's 54 mm rocket on an H54, with no parachute."""
    built = hpr.Rocket("R", 0.0563)
    built.add_nose("ogive", 0.22, "abs", wall_m=0.0015)
    built.add_tube(0.9, 0.00115, "kraft_phenolic")
    built.add_motor_tube(0.2, 0.029, 0.001, "kraft_phenolic")
    built.add_fins(
        3,
        root_chord_m=0.1,
        tip_chord_m=0.04,
        span_m=0.045,
        sweep_m=0.05,
        thickness_m=0.003175,
        material="birch_plywood",
    )
    built.add_mass(0.2, position="top", offset_m=0.07)
    built.set_motor(hpr.Motor.from_catalog("H54"))
    return built


# A run in this process, then one in its forked child, which an alarm ends if it hangs.
FORKED = """
import os, signal, sys
from fusionspace import hpr
sys.path.insert(0, {tests!r})
from test_long_use import SITE, rocket

def run():
    return hpr.MonteCarlo(rocket(), hpr.Environment(*SITE), 1.8, runs=8, mass_sd_fraction=0.02)

apogees = list(run()["apogee_m"])
child = os.fork()
if child == 0:
    signal.alarm(60)
    os._exit(0 if list(run()["apogee_m"]) == apogees else 3)
sys.exit(os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]))
"""


def test_a_forked_process_flies_a_run_after_its_parent_has():
    """A forked process has none of its parent's threads, so a run on the parent's pool of them
    never ended. `multiprocessing` forks by default on Linux up to Python 3.13."""
    if not hasattr(os, "fork"):
        return  # Windows has no fork, so a run can't meet this there.
    script = FORKED.format(tests=str(__file__).rpartition("test_long_use")[0])
    done = subprocess.run(
        [sys.executable, "-c", script], capture_output=True, text=True, timeout=120, check=False
    )
    assert done.returncode == 0, f"{done.returncode}\n{done.stdout}{done.stderr}"


def test_ctrl_c_stops_a_run():
    """A run of 100,000 flights takes minutes. Ctrl-C ends it within a block of flights."""
    # A shell's background job starts with Ctrl-C ignored, and Python then leaves it so.
    before = signal.signal(signal.SIGINT, signal.default_int_handler)
    ctrl_c = threading.Timer(0.5, _thread.interrupt_main)
    started = time.monotonic()
    ctrl_c.start()
    try:
        with pytest.raises(KeyboardInterrupt):
            hpr.MonteCarlo(
                rocket(), hpr.Environment(*SITE), 1.8, runs=100_000, mass_sd_fraction=0.02
            )
    finally:
        ctrl_c.cancel()
        signal.signal(signal.SIGINT, before)
    assert time.monotonic() - started < 30.0
