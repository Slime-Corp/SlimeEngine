#!/usr/bin/env python3
"""Times slime-physics and Jolt on the same scenes, and prints a Markdown table: measure.py [rounds] [scene ...]

Both libraries take turns, `rounds` times (3 unless told), so that what disturbs one disturbs the other. Each figure is the median of the
rounds. `others` is how many cores the machine's other programs used meanwhile, in the worst round: above 1, the figures of that line are no reference.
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
    ("double", "ours", 4, "0-3"),
    ("double", "jolt", 4, "0-3"),
    ("single", "jolt", 4, "0-3"),
    ("double", "ours", 8, None),
    ("double", "jolt", 8, None),
    ("single", "jolt", 8, None),
    ("double", "ours", 16, None),
    ("double", "jolt", 16, None),
]


def busy():
    """The seconds of processor that the whole machine used."""
    fields = [int(field) for field in open("/proc/stat").readline().split()[1:9]]
    return (sum(fields) - fields[3] - fields[4]) / os.sysconf("SC_CLK_TCK")


def own():
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    return used.ru_utime + used.ru_stime


def main():
    rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
    scenes = sys.argv[2:] or ["large", "loose", "hill", "fall", "small"]
    figures = collections.defaultdict(list)
    others = collections.defaultdict(float)
    for _ in range(rounds):
        for scene in scenes:
            for build, library, threads, cores in RUNS:
                program = HERE / f"target/{build}/release/slime-physics-reference"
                command = [program, library, str(threads), scene]
                if cores:
                    command = ["taskset", "-c", cores, *command]
                begun, before, mine = time.time(), busy(), own()
                done = subprocess.run(command, capture_output=True, text=True, check=True, timeout=120)
                load = max(0.0, busy() - before - (own() - mine)) / (time.time() - begun)
                name = "slime-physics" if library == "ours" else f"Jolt, {build}"
                row = (scene, name, f"{threads}, on 4 cores" if cores else str(threads))
                others[row] = max(others[row], load)
                for line in done.stdout.splitlines():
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
