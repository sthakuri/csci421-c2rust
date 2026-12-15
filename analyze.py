"""Aggregate results of a run: per-condition rates (mean ± SD over seeds), cost,
exact McNemar tests on paired (task, seed) outcomes, and compiler-error codes."""
import json, re, sys, statistics as st
from collections import Counter
from math import comb
from pathlib import Path

ROOT = Path(__file__).parent


def load(run):
    rows = [json.loads(p.read_text()) for p in sorted((ROOT / "runs" / run).glob("*/seed*/result.json"))]
    if not rows:
        sys.exit(f"no results for {run}")
    return rows


def mcnemar_exact(x, y):
    """Two-sided exact McNemar p-value for paired booleans x, y."""
    b = sum(1 for i, j in zip(x, y) if i and not j)
    c = sum(1 for i, j in zip(x, y) if j and not i)
    n = b + c
    if n == 0:
        return b, c, 1.0
    k = min(b, c)
    p = 2 * sum(comb(n, i) for i in range(k + 1)) / 2 ** n
    return b, c, min(1.0, p)


def msd(vals):
    return (st.mean(vals), st.stdev(vals) if len(vals) > 1 else 0.0)


def summarize(run):
    rows = load(run)
    seeds = sorted({r["seed"] for r in rows})
    projs = sorted({r["project"] for r in rows})
    out = {"run": run, "model": rows[0]["model"], "n_tasks": len(projs), "seeds": seeds,
           "n_task_seeds": len(rows), "conditions": {}}
    for cond in "ABC":
        per_seed = {m: [] for m in ("test_pass", "build_ok")}
        for s in seeds:
            rs = [r for r in rows if r["seed"] == s]
            for m in per_seed:
                per_seed[m].append(100 * sum(r[cond][m] for r in rs) / len(rs))
        allc = [r[cond] for r in rows]
        out["conditions"][cond] = {
            "pass_rate_mean": msd(per_seed["test_pass"])[0], "pass_rate_sd": msd(per_seed["test_pass"])[1],
            "pass_rate_per_seed": per_seed["test_pass"],
            "build_rate_mean": msd(per_seed["build_ok"])[0], "build_rate_sd": msd(per_seed["build_ok"])[1],
            "build_rate_per_seed": per_seed["build_ok"],
            "tasks_solved_any_seed": sum(any(r[cond]["test_pass"] for r in rows if r["project"] == p) for p in projs),
            "unsafe_total": sum(c["unsafe"] for c in allc),
            "unsafe_outputs": sum(c["unsafe"] > 0 for c in allc),
            # passes the tests AND contains no `unsafe` (pass alone does not reject unsafe code)
            "safe_pass_count": sum(c["test_pass"] and c["unsafe"] == 0 for c in allc),
            "unsafe_in_passing": sum(c["unsafe"] for c in allc if c["test_pass"]),
            "calls_mean": st.mean(c["calls"] for c in allc),
            "prompt_tokens_mean": st.mean(c["prompt_tokens"] for c in allc),
            "completion_tokens_mean": st.mean(c["completion_tokens"] for c in allc),
            "total_tokens_mean": st.mean(c["prompt_tokens"] + c["completion_tokens"] for c in allc),
            "llm_s_mean": st.mean(c["llm_s"] for c in allc),
            "build_test_s_mean": st.mean(c["build_s"] for c in allc),
        }
    out["pass_at_4_mean"] = msd([100 * sum(r["pass_at_4"] for r in rows if r["seed"] == s) /
                                 sum(1 for r in rows if r["seed"] == s) for s in seeds])
    key = lambda r: (r["project"], r["seed"])
    rows.sort(key=key)
    tests = {}
    for x, y in (("B", "A"), ("C", "A"), ("B", "C")):
        for m in ("test_pass", "build_ok"):
            b, c, p = mcnemar_exact([r[x][m] for r in rows], [r[y][m] for r in rows])
            tests[f"{x}_vs_{y}_{m}"] = {"x_only": b, "y_only": c, "p": p}
    out["mcnemar_pooled_task_seed"] = tests
    # seeds of one task are correlated, so also test each seed alone and the task-level majority over seeds
    per_seed_tests, majority = {}, {}
    for x, y in (("B", "A"), ("C", "A"), ("B", "C")):
        for m in ("test_pass", "build_ok"):
            k = f"{x}_vs_{y}_{m}"
            per_seed_tests[k] = {}
            for s in seeds:
                rs = [r for r in rows if r["seed"] == s]
                b, c, p = mcnemar_exact([r[x][m] for r in rs], [r[y][m] for r in rs])
                per_seed_tests[k][s] = {"x_only": b, "y_only": c, "p": p}
            maj = lambda cond, p: 2 * sum(r[cond][m] for r in rows if r["project"] == p) > \
                sum(1 for r in rows if r["project"] == p)
            b, c, p = mcnemar_exact([maj(x, q) for q in projs], [maj(y, q) for q in projs])
            majority[k] = {"x_only": b, "y_only": c, "p": p}
    out["mcnemar_per_seed"] = per_seed_tests
    out["mcnemar_task_majority"] = majority
    # B repair dynamics
    br = [r["B"] for r in rows if not r["A"]["build_ok"]]
    out["B_repair"] = {
        "A_build_failures": len(br),
        "fixed_by_repair": sum(b["build_ok"] for b in br),
        "fixed_and_pass": sum(b["test_pass"] for b in br),
        "rounds_hist": dict(Counter(b["rounds_used"] for b in br)),
        "errors_per_round": [b["errors_per_round"] for b in br],
    }
    out["C_selected_sample_hist"] = dict(Counter(r["C"]["selected_sample"] for r in rows))
    out["build_at_4_hist"] = dict(Counter(r["build_at_4"] for r in rows))
    # per-task table
    out["per_task"] = {p: {c: f"{sum(r[c]['test_pass'] for r in rows if r['project'] == p)}/{len(seeds)}"
                           for c in "ABC"} | {"A_build": f"{sum(r['A']['build_ok'] for r in rows if r['project'] == p)}/{len(seeds)}"}
                       for p in projs}
    # compiler error codes in first attempts (sample0..3) that failed to build
    codes, fails = Counter(), 0
    trunc = 0
    for d in (ROOT / "runs" / run).glob("*/seed*/sample*"):
        m = json.loads((d / "meta.json").read_text())
        if m["finish_reason"] == "length":
            trunc += 1
        if not m["build_ok"]:
            fails += 1
            codes.update(set(re.findall(r"^error\[(E\d{4})\]", (d / "build.log").read_text(), re.M)))
    out["first_attempt_samples"] = len(list((ROOT / "runs" / run).glob("*/seed*/sample*")))
    out["first_attempt_build_failures"] = fails
    out["truncated_outputs"] = trunc
    out["error_codes_in_failed_samples"] = codes.most_common(12)
    # interface drift: a failed build with errors inside the benchmark's test files (src/bin) means the
    # candidate no longer matches the interface the tests were written against
    drift = {"sample": [0, 0], "repair": [0, 0]}
    for d in (ROOT / "runs" / run).glob("*/seed*/*"):
        kind = "sample" if d.name.startswith("sample") else "repair" if d.name.startswith("repair") else None
        if kind is None or not (d / "build.log").exists():
            continue
        m = json.loads((d / "meta.json").read_text())
        drift[kind][1] += 1
        if not m["compiles"] and re.search(r"-->\s*src/bin/", (d / "build.log").read_text(errors="replace")):
            drift[kind][0] += 1
    out["interface_drift"] = {k: {"drifted": v[0], "candidates": v[1]} for k, v in drift.items()}
    return out


def table(s):
    names = {"A": "A. Single-shot (1 call)", "B": "B. Compiler-feedback repair (≤4 calls)",
             "C": "C. Best-of-4, compiler-selected (4 calls)"}
    print(f"\n{s['run']}  model={s['model']}  tasks={s['n_tasks']}  seeds={s['seeds']}")
    print(f"{'Condition':<44}{'Pass %':>14}{'Build %':>14}{'Calls':>7}{'Tokens':>9}{'LLM s':>8}{'unsafe':>8}")
    for c in "ABC":
        d = s["conditions"][c]
        print(f"{names[c]:<44}{d['pass_rate_mean']:>7.1f} ± {d['pass_rate_sd']:<4.1f}"
              f"{d['build_rate_mean']:>7.1f} ± {d['build_rate_sd']:<4.1f}{d['calls_mean']:>7.2f}"
              f"{d['total_tokens_mean']:>9.0f}{d['llm_s_mean']:>8.1f}{d['unsafe_total']:>8}")
    print(f"pass@4 (oracle, uses tests): {s['pass_at_4_mean'][0]:.1f} ± {s['pass_at_4_mean'][1]:.1f}")
    print("safe passes (pass and no unsafe) / unsafe in passing code:",
          {c: f"{s['conditions'][c]['safe_pass_count']}/{s['n_task_seeds']}, {s['conditions'][c]['unsafe_in_passing']}"
           for c in "ABC"})
    for k, v in s["mcnemar_pooled_task_seed"].items():
        per_seed = "  ".join(f"s{sd}:{t['x_only']}/{t['y_only']} p={t['p']:.2f}"
                          for sd, t in s["mcnemar_per_seed"][k].items())
        mj = s["mcnemar_task_majority"][k]
        print(f"  McNemar {k:<22} pooled x-only={v['x_only']:>2} y-only={v['y_only']:>2} p={v['p']:.3f}"
              f" | per seed {per_seed} | task-majority {mj['x_only']}/{mj['y_only']} p={mj['p']:.2f}")
    print("B repair:", {k: v for k, v in s["B_repair"].items() if k != "errors_per_round"})
    print("C selected sample:", s["C_selected_sample_hist"], " builds@4:", s["build_at_4_hist"])
    print("first-attempt build failures:", s["first_attempt_build_failures"], "/", s["first_attempt_samples"],
          " truncated outputs:", s["truncated_outputs"])
    print("error codes:", s["error_codes_in_failed_samples"])
    print("interface drift:", {k: f"{v['drifted']}/{v['candidates']}" for k, v in s["interface_drift"].items()})
    print("per task:")
    for p, v in s["per_task"].items():
        print(f"  {p:<20} {v}")


if __name__ == "__main__":
    for run in sys.argv[1:]:
        s = summarize(run)
        (ROOT / "runs" / f"{run}_summary.json").write_text(json.dumps(s, indent=1))
        table(s)
