#!/usr/bin/env python3
"""Times slime-physics and Jolt on the same scenes, and prints a Markdown table: measure.py [rounds] [scene ...]

Both libraries take turns, `rounds` times (3 unless told), so that what disturbs one disturbs the other. Each figure is the median of the
rounds. A run begins once the machine is quiet, and is taken again if other programs then used more than half a core. `Others` is what they used in the worst
round that was kept: above that half, the machine never was quiet, and the figures of the line are no reference.
Each build must be there: build-jolt.sh, then JOLT_VARIANT=<variant> cargo build --release --target-dir target/<variant>.
"""

import collections
import os
import pathlib
import resource
import statistics
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).parent
# The build, the library, its threads, and the cores that it is held to.
RUNS = [
    ("double", "ours", 1, None),
    ("double", "jolt", 1, None),
    ("single", "jolt", 1, None),
    ("usual", "jolt", 1, None),
    ("double", "ours", 4, "0-3"),
    ("double", "jolt", 4, "0-3"),
    ("single", "jolt", 4, "0-3"),
    ("usual", "jolt", 4, "0-3"),
    ("double", "ours", 6, "0-5"),
    ("double", "jolt", 6, "0-5"),
    ("double", "ours", 8, None),
    ("double", "jolt", 8, None),
    ("single", "jolt", 8, None),
    ("usual", "jolt", 8, None),
    ("double", "ours", 16, None),
    ("double", "jolt", 16, None),
]

# How many cores the machine's other programs may use, and how many times a run is tried for it.
QUIET = 0.5
TRIES = 3


def busy():
    """The seconds of processor that the whole machine used."""
    fields = [int(field) for field in open("/proc/stat").readline().split()[1:9]]
    return (sum(fields) - fields[3] - fields[4]) / os.sysconf("SC_CLK_TCK")


def own():
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    return used.ru_utime + used.ru_stime


def quiet():
    """Waits for a second in which nothing else works, for a minute at most."""
    for _ in range(60):
        before = busy()
        time.sleep(1)
        if busy() - before <= QUIET:
            return


def run(command):
    """What the program told, and how many cores the others used meanwhile: the quietest of a few tries."""
    tries = []
    while len(tries) < TRIES:
        quiet()
        begun, before, mine = time.time(), busy(), own()
        done = subprocess.run(command, capture_output=True, text=True, check=True, timeout=120)
        load = max(0.0, busy() - before - (own() - mine)) / (time.time() - begun)
        tries.append((load, done.stdout))
        if load <= QUIET:
            break
    return min(tries)


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
    scenes = sys.argv[2:] or ["large", "balls", "stools", "modest", "handheld", "loose", "hill", "shapes", "fall", "small"]
    figures = collections.defaultdict(list)
    others = collections.defaultdict(float)
    for _ in range(rounds):
        for scene in scenes:
            for build, library, threads, cores in RUNS:
                # Jolt's other builds, and more threads than the engine's lowest machine has, on one scene alone, to keep the whole short.
                if scene != "large" and (build != "double" or threads == 16):
                    continue
                program = HERE / f"target/{build}/release/slime-physics-reference"
                command = [program, library, str(threads), scene]
                if cores:
                    command = ["taskset", "-c", cores, *command]
                load, told = run(command)
                name = "slime-physics" if library == "ours" else f"Jolt, {build}"
                row = (scene, name, f"{threads}, on {threads} cores" if cores else str(threads))
                others[row] = max(others[row], load)
                for line in told.splitlines():
                    what, *times = line.split("\t")[3:]
                    if len(times) == 3:
                        figures[row, what].append([float(time) for time in times])
    print("| Scene | Library | Threads | Step | Falling | Copy | Put back | Others |")
    print("|---|---|---|---|---|---|---|---|")
    for row in others:
        cells = []
        for what in ["step", "falling", "copy", "put back"]:
            taken = figures[row, what]
            usual, worst = (statistics.median(times[place] for times in taken) for place in (0, 1))
            digits = 0 if usual >= 100 else 1
            cells.append(f"{usual:,.{digits}f} / {worst:,.{digits}f}")
        print(f"| {' | '.join(row)} | {' | '.join(cells)} | {others[row]:.1f} |")


main()
