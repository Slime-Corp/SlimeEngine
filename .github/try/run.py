"""Puts deliberate faults in the crate, one at a time, and says which tests catch each."""
import json, re, subprocess, sys, time
sys.path.insert(0, ".github/try")
from faults import F

SRC = "crates/slime-physics/src/"
shard, shards = int(sys.argv[1]), int(sys.argv[2])
todo = [int(n) for n in sys.argv[3].split(",")][shard::shards]
NAMES = "hulls rays parts copies bounds calculated round grounds piles ground_rays".split()
BUILD = ["cargo", "test", "--release", "--no-run", "--message-format=json", "-p", "slime-physics", "--lib"]
for name in NAMES:
    BUILD += ["--test", name]

def build():
    done = subprocess.run(BUILD, capture_output=True, text=True)
    found = {}
    for line in done.stdout.splitlines():
        if line.startswith("{"):
            told = json.loads(line)
            if told.get("executable") and told.get("profile", {}).get("test"):
                found[told["target"]["name"]] = told["executable"]
    return done, found

def check():
    done, found = build()
    if done.returncode:
        return "NO BUILD " + " | ".join(re.findall(r"error.{0,160}", done.stdout + done.stderr)[:3])
    assert len(found) == len(NAMES) + 1, found
    runs = {
        name: subprocess.Popen(["timeout", "-k", "5", "600", path, "--test-threads", "2"], cwd="crates/slime-physics",
                               stdout=open(f"/tmp/{name}.out", "w"), stderr=subprocess.STDOUT)
        for name, path in found.items()
    }
    while runs:
        for name, run in list(runs.items()):
            if run.poll() is None:
                continue
            del runs[name]
            if run.returncode:
                for other in runs.values():
                    other.kill()
                told = open(f"/tmp/{name}.out").read()
                return f"caught by {name}: " + (", ".join(sorted(set(re.findall(r"^    (\S+)$", told, re.M)))[:4]) or f"exit {run.returncode}")
        time.sleep(0.2)
    return "NOT CAUGHT"

print("BASE", check(), flush=True)
for n in todo:
    name, before, after = F[n]
    kept = open(SRC + name).read()
    assert kept.count(before) == 1, n
    open(SRC + name, "w").write(kept.replace(before, after))
    began = time.time()
    told = check()
    open(SRC + name, "w").write(kept)
    print(f"RESULT {n:3} {name} {after.strip()[:60]!r} -> {told} ({time.time() - began:.0f} s)", flush=True)
print("END", flush=True)
