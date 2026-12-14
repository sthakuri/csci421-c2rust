"""Run conditions A (single shot), B (compiler-feedback repair) and C (best-of-4)
on CRUST-Bench tasks against an OpenAI-compatible server (vLLM).

Design (per task, per seed):
  * Samples s0..s3 are drawn independently from the same prompt (seed = 1000*seed + i).
  * A  = s0.
  * B  = s0, then up to 3 repair rounds feeding `cargo test --no-run` errors back.
  * C  = first of s0..s3 that builds (selection uses the compiler only, never tests).
         pass@4 (any of the 4 passes tests) is logged as an oracle upper bound.
Every prompt, raw response, extracted file, compiler log and test log is saved.
"""
import argparse, json, os, re, shutil, sys, time, threading, hashlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from openai import OpenAI
from crust import (DATA, c_dir, c_files, interface_files, prepare_project, cargo,
                   compiler_errors, count_errors, count_unsafe)

ROOT = Path(__file__).parent
PROMPT_VERSION = "v0"
SYSTEM = ("You are an expert C and Rust programmer. You translate C code into safe, "
          "idiomatic Rust that compiles and behaves exactly like the original.")

USER_TMPL = """Translate the C project below into safe Rust by completing the provided Rust interface files.

Rules:
- Keep every public item of the interface exactly as given: names, signatures, struct and enum definitions, and `use`/`mod` lines. The tests depend on them.
- Replace every `unimplemented!()` with a working implementation that matches the C behaviour.
- Do not use `unsafe` anywhere.
- Use only the Rust standard library and the crates already listed in Cargo.toml: {deps}.
- You may add private helper functions, constants and `use` lines.
- Output every interface file IN FULL. Put each file in its own ```rust code block, directly after a line of the form:
### FILE: src/<file_name>.rs

## C source files
{c_src}
## Rust interface files to complete
{ifaces}"""

REPAIR_TMPL = """Your translation does not compile. These are the errors from `cargo test --no-run` (the tests in src/bin use your files):

```
{errors}
```
{missing}Fix all errors and output every interface file again IN FULL, using the same format (### FILE: src/<file_name>.rs followed by a ```rust block). Do not use `unsafe`."""


def cargo_deps(proj):
    toml = (DATA / "RBench" / proj / "Cargo.toml").read_text()
    m = re.search(r"\[dependencies\](.*?)(\n\[|\Z)", toml, re.S)
    deps = [l.split("=")[0].strip() for l in (m.group(1) if m else "").splitlines()
            if "=" in l and not l.strip().startswith("#")]
    return ", ".join(deps) if deps else "(none)"


def build_prompt(proj):
    croot = c_dir(proj)
    c_src = "".join(f"### {p.relative_to(croot)}\n```c\n{p.read_text(errors='replace')}\n```\n\n"
                    for p in c_files(proj))
    ifaces = "".join(f"### FILE: src/{p.name}\n```rust\n{p.read_text()}\n```\n\n"
                     for p in interface_files(proj))
    return USER_TMPL.format(deps=cargo_deps(proj), c_src=c_src, ifaces=ifaces)


FILE_RE = re.compile(r"#+\s*FILE:\s*`?(?:src/)?([\w\-]+\.rs)`?\s*\n+```(?:rust|rs)?\s*\n(.*?)```", re.S)


def extract_files(text, expected):
    found = {name: code for name, code in FILE_RE.findall(text)}
    if not found and len(expected) == 1:            # tolerate a single unlabeled block
        blocks = re.findall(r"```(?:rust|rs)?\s*\n(.*?)```", text, re.S)
        if blocks:
            found = {expected[0]: max(blocks, key=len)}
    files = {n: found[n] for n in expected if n in found}
    return files, [n for n in expected if n not in found]


def parse_tests(out):
    passed = sum(int(x) for x in re.findall(r"test result: \w+\. (\d+) passed", out))
    failed = sum(int(x) for x in re.findall(r"(\d+) failed;", out))
    return passed, failed


class Runner:
    def __init__(self, args):
        self.a = args
        self.client = OpenAI(base_url=args.base_url, api_key="EMPTY", timeout=1800)
        self.out = ROOT / "runs" / args.run_name
        self.work = Path(args.work) / args.run_name
        self.lock = threading.Lock()

    def chat(self, messages, seed):
        t0 = time.time()
        r = self.client.chat.completions.create(
            model=self.a.model, messages=messages, temperature=self.a.temperature,
            top_p=self.a.top_p, max_tokens=self.a.max_tokens, seed=seed)
        return {"text": r.choices[0].message.content or "", "finish_reason": r.choices[0].finish_reason,
                "prompt_tokens": r.usage.prompt_tokens, "completion_tokens": r.usage.completion_tokens,
                "latency_s": round(time.time() - t0, 2)}

    def evaluate(self, proj, files, missing, tag, run_tests):
        """Write candidate, build (lib + test bins), optionally run tests."""
        d = prepare_project(proj, self.work / "proj" / tag, files)
        tgt = self.work / "target" / tag
        code, so, se, bt, bto = cargo(["test", "--no-run"], d, tgt, 600)
        res = {"missing_files": missing, "build_ok": code == 0 and not missing,
               "compiles": code == 0, "n_errors": max(count_errors(se), 0), "build_s": round(bt, 1),
               "build_timeout": bto, "unsafe": sum(count_unsafe(c) for c in files.values()),
               "leftover_unimplemented": sum(len(re.findall(r"\b(unimplemented|todo)!\(", c))
                                             for c in files.values()),
               "errors_text": compiler_errors(se), "build_log": se[-20000:]}
        res["tests_passed"] = res["tests_failed"] = 0
        res["test_pass"] = False
        if run_tests and code == 0:
            tc, tso, tse, tt, tto = cargo(["test", "--no-fail-fast"], d, tgt, self.a.test_timeout)
            p, f = parse_tests(tso)
            res.update(tests_passed=p, tests_failed=f, test_s=round(tt, 1), test_timeout=tto,
                       test_pass=(tc == 0 and p > 0 and f == 0 and not missing and not tto),
                       test_log=(tso + tse)[-20000:])
        shutil.rmtree(tgt, ignore_errors=True)
        return res

    def run_task(self, proj, seed):
        tdir = self.out / proj / f"seed{seed}"
        if (tdir / "result.json").exists():
            return json.loads((tdir / "result.json").read_text())
        tdir.mkdir(parents=True, exist_ok=True)
        expected = [p.name for p in interface_files(proj)]
        user = build_prompt(proj)
        base = [{"role": "system", "content": SYSTEM}, {"role": "user", "content": user}]
        (tdir / "prompt.txt").write_text(user)

        # --- independent samples s0..s3 (A = s0, C = best-of-4) ---
        samples = []
        with ThreadPoolExecutor(4) as ex:
            resps = list(ex.map(lambda i: self.chat(base, 1000 * seed + i), range(4)))
        for i, r in enumerate(resps):
            files, missing = extract_files(r["text"], expected)
            ev = self.evaluate(proj, files, missing, f"{proj}_s{seed}_c{i}", run_tests=True)
            samples.append({**r, **ev, "files": files})

        # --- B: repair s0 with compiler feedback ---
        rounds = [samples[0]]
        cur = samples[0]
        for k in range(1, self.a.max_repairs + 1):
            if cur["build_ok"]:
                break
            missing_note = (f"These files were missing from your answer: {', '.join(cur['missing_files'])}\n\n"
                            if cur["missing_files"] else "")
            prev = "".join(f"### FILE: src/{n}\n```rust\n{c}```\n\n" for n, c in cur["files"].items()) \
                or cur["text"]
            msgs = base + [{"role": "assistant", "content": prev},
                           {"role": "user", "content": REPAIR_TMPL.format(
                               errors=cur["errors_text"] or "(no compiler output)", missing=missing_note)}]
            r = self.chat(msgs, 1000 * seed + 100 + k)
            files, missing = extract_files(r["text"], expected)
            # keep files from the previous round that the model did not resend
            merged = {**cur["files"], **files}
            missing = [n for n in expected if n not in merged]
            ev = self.evaluate(proj, merged, missing, f"{proj}_s{seed}_r{k}", run_tests=True)
            cur = {**r, **ev, "files": merged, "repair_prompt": msgs[-1]["content"]}
            rounds.append(cur)

        def summ(cands):
            last = cands[-1]
            return {"build_ok": last["build_ok"], "test_pass": last["test_pass"], "unsafe": last["unsafe"],
                    "tests_passed": last["tests_passed"], "tests_failed": last["tests_failed"],
                    "calls": len(cands),
                    "prompt_tokens": sum(c["prompt_tokens"] for c in cands),
                    "completion_tokens": sum(c["completion_tokens"] for c in cands),
                    "llm_s": round(sum(c["latency_s"] for c in cands), 1),
                    "build_s": round(sum(c["build_s"] + c.get("test_s", 0) for c in cands), 1)}

        pick = next((i for i, s in enumerate(samples) if s["build_ok"]), 0)
        C = summ(samples) | {k: samples[pick][k] for k in
                             ("build_ok", "test_pass", "unsafe", "tests_passed", "tests_failed")}
        C["selected_sample"] = pick
        result = {"project": proj, "seed": seed, "model": self.a.model, "prompt_version": PROMPT_VERSION,
                  "A": summ(samples[:1]), "B": summ(rounds) | {"rounds_used": len(rounds) - 1,
                                                               "errors_per_round": [r["n_errors"] for r in rounds]},
                  "C": C, "pass_at_4": any(s["test_pass"] for s in samples),
                  "build_at_4": sum(s["build_ok"] for s in samples)}
        # save everything needed to reproduce the analysis
        for name, cands in (("sample", samples), ("repair", rounds[1:])):
            for i, c in enumerate(cands, start=0 if name == "sample" else 1):
                cd = tdir / f"{name}{i}"
                cd.mkdir(exist_ok=True)
                (cd / "response.md").write_text(c["text"])
                for fn, code in c["files"].items():
                    (cd / fn).write_text(code)
                (cd / "build.log").write_text(c["build_log"])
                if "test_log" in c:
                    (cd / "test.log").write_text(c["test_log"])
                if "repair_prompt" in c:
                    (cd / "repair_prompt.txt").write_text(c["repair_prompt"])
                meta = {k: v for k, v in c.items() if k not in ("text", "files", "build_log", "test_log",
                                                                  "repair_prompt", "errors_text")}
                (cd / "meta.json").write_text(json.dumps(meta, indent=1))
        (tdir / "result.json").write_text(json.dumps(result, indent=1))
        with self.lock:
            print(f"{proj:<24} seed{seed}  A={'P' if result['A']['test_pass'] else ('b' if result['A']['build_ok'] else '-')}"
                  f"  B={'P' if result['B']['test_pass'] else ('b' if result['B']['build_ok'] else '-')}"
                  f"(r{result['B']['rounds_used']})  C={'P' if C['test_pass'] else ('b' if C['build_ok'] else '-')}"
                  f"  builds@4={result['build_at_4']}", flush=True)
        return result


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--split", default="dev", choices=["dev", "test", "all"])
    ap.add_argument("--seeds", type=int, nargs="+", default=[0, 1, 2])
    ap.add_argument("--model", default="Qwen/Qwen2.5-Coder-7B-Instruct")
    ap.add_argument("--base-url", default="http://localhost:8000/v1")
    ap.add_argument("--run-name", required=True)
    ap.add_argument("--temperature", type=float, default=0.7)
    ap.add_argument("--top-p", type=float, default=0.95)
    ap.add_argument("--max-tokens", type=int, default=8192)
    ap.add_argument("--max-repairs", type=int, default=3)
    ap.add_argument("--test-timeout", type=int, default=120)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--work", default="/tmp/suvash.shah/work")
    ap.add_argument("--projects", nargs="*")
    a = ap.parse_args()
    tasks = json.loads((ROOT / "tasks.json").read_text())["selected"]
    projs = [t["project"] for t in tasks if a.split == "all" or t["split"] == a.split]
    if a.projects:
        projs = [p for p in projs if p in a.projects] or a.projects
    r = Runner(a)
    r.out.mkdir(parents=True, exist_ok=True)
    (r.out / "config.json").write_text(json.dumps(vars(a) | {"prompt_version": PROMPT_VERSION,
        "system_prompt": SYSTEM, "user_template": USER_TMPL, "repair_template": REPAIR_TMPL,
        "projects": projs, "started": time.strftime("%Y-%m-%d %H:%M:%S")}, indent=1))
    jobs = [(p, s) for s in a.seeds for p in projs]
    t0 = time.time()
    with ThreadPoolExecutor(a.workers) as ex:
        list(ex.map(lambda j: r.run_task(*j), jobs))
    print(f"done {len(jobs)} task-seeds in {time.time() - t0:.0f}s")


if __name__ == "__main__":
    main()
