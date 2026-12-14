"""Rank CRUST-Bench projects by C size, check that the unmodified stub interfaces
compile with their tests, and pick the 40 smallest valid projects
(10 dev / 30 test, fixed random split, seed 421)."""
import json, os, random
from pathlib import Path
from crust import DATA, c_files, interface_files, nonblank_loc, prepare_project, cargo

WORK = Path(os.environ.get("WORK", "/tmp/suvash.shah/work/sanity"))
OUT = Path(__file__).parent / "tasks.json"


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    rows = []
    for proj in sorted(os.listdir(DATA / "RBench")):
        cf, ifs = c_files(proj), interface_files(proj)
        rows.append({"project": proj, "c_files": len(cf), "c_loc": nonblank_loc(cf),
                     "iface_files": len(ifs), "iface_loc": nonblank_loc(ifs)})
    rows.sort(key=lambda r: (r["c_loc"], r["project"]))
    chosen, skipped = [], []
    for r in rows:
        if len(chosen) == 40:
            break
        if r["c_loc"] == 0 or r["iface_files"] == 0:
            skipped.append((r["project"], "no C or interface files")); continue
        d = prepare_project(r["project"], WORK / r["project"])
        code, _, err, _, to = cargo(["test", "--no-run", "-q"], d, WORK / "_target" / r["project"], 600)
        if code != 0:
            last = [l for l in err.splitlines() if l.startswith("error")][:1]
            skipped.append((r["project"], "timeout" if to else (last[0] if last else "build failed")))
            print("skip", r["project"], skipped[-1][1]); continue
        chosen.append(r)
        print(f"ok   {r['project']:<28} C LOC={r['c_loc']:>5}  iface files={r['iface_files']}")
    order = [r["project"] for r in chosen]
    random.Random(421).shuffle(order)
    dev = set(order[:10])
    for r in chosen:
        r["split"] = "dev" if r["project"] in dev else "test"
    OUT.write_text(json.dumps({"selection_rule": "40 smallest projects by non-blank C LOC "
                               "(excluding test files) whose stub interfaces compile with tests; "
                               "dev/test split by random.Random(421).shuffle",
                               "selected": chosen, "skipped": skipped,
                               "all_projects_ranked": rows}, indent=1))
    print("selected", len(chosen), "dev", len(dev), "->", OUT)


if __name__ == "__main__":
    main()
