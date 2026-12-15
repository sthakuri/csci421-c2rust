# Compiler Feedback vs. Resampling for LLM C-to-safe-Rust Translation (CSCI 421)

At a matched budget of four model calls, does feeding `cargo` compiler errors back to an LLM
(condition B) translate C to safe Rust better than drawing independent samples and keeping the
first one that compiles (condition C)?

**Main result (held-out test set, 30 projects × 3 seeds).** With Qwen2.5-Coder-32B-AWQ, the pass rates were:

* A (single-shot): 8.9%
* B (compiler repair): 17.8%
* C (best-of-4): 12.2%

Repair beat single-shot (pooled McNemar p = 0.008), but its lead over best-of-4 is not significant (p = 0.18) and reversed on the dev set. Three of repair's wins come from one project where the model added a trait bound to the interface. Without them, B vs A gives p = 0.06. Qwen2.5-Coder-7B almost never passed (≤ 3.3%). Full analysis: `report/final_report.md`.

## Layout
| File | Purpose |
|---|---|
| `setup_lab41.sh` (in `~`) | Creates the `concurust` conda env (vLLM, PyTorch) and installs Rust stable and nightly (with Miri) under `/tmp/$USER` |
| `crust.py` | Helpers: find the C and interface files, lay out a buildable project, run cargo, parse errors, count `unsafe` |
| `select_tasks.py` | Picks the 40 smallest CRUST-Bench projects whose stubs compile and writes `tasks.json` (10 dev / 30 test, shuffle seed 421) |
| `run_experiment.py` | Runs conditions A/B/C against an OpenAI-compatible server and saves every artifact; skips task-seeds that already have a `result.json`, so a crashed run can be resumed |
| `prompts/` | `system.txt`, `user.txt` (task template) and `repair.txt` (compiler-feedback template), loaded by `run_experiment.py` |
| `analyze.py` | Summarises one or more runs (see "Metrics") and writes `runs/<run>_summary.json` |
| `runs/<run>/` | `config.json` (all settings and the full prompt text), then per task and seed: `prompt.txt`, `result.json`, and one folder per candidate |
| `report/final_report.md` | Final report (Markdown source; `.docx`/`.pdf` versions next to it) |

Each candidate folder (`sample0`–`sample3` for the independent samples, `repair1`–`repair3` for the repair rounds) holds:

* `response.md`: the raw model output;
* the extracted `.rs` files;
* `build.log` and, if the candidate built, `test.log`;
* `meta.json`: tokens, latency, build and test results, `unsafe` count;
* for repair rounds only, `repair_prompt.txt`.

## Conditions (per task and seed)
* Four samples s0–s3 are drawn independently from the same prompt (vLLM seed `1000*seed + i`).
* **A** single shot = s0 (1 call).
* **B** compiler-feedback repair = s0, then up to 3 rounds feeding `cargo test --no-run` errors back (≤ 4 calls).
  Each repair prompt holds the original task, the latest code and its errors (earlier rounds are dropped).
  Files the model leaves out are carried over from the previous round.
* **C** best-of-4 = first of s0–s3 that builds (4 calls). Selection uses the compiler only, never the tests.

Fixed across conditions: model, prompts, temperature 0.7, top-p 0.95, max 8,192 output tokens, 32,768-token context.

## Metrics (`analyze.py`)
* **Pass** (primary, fixed before the test runs): builds, all provided tests pass within 120 s, every interface file present.
* **Build**: `cargo test --no-run` succeeds, so both the library and the test programs compile.
* **Safe pass**: pass *and* no `unsafe`. `unsafe` is counted outside comments and strings; plain "pass" does not reject it.
* **pass@4**: any of s0–s3 passes. This is an upper bound that uses the tests. Repair can exceed it, because it writes new code.
* **Cost**: calls, prompt and completion tokens, LLM time. Time is only rough, because requests run concurrently.
* **Exact McNemar tests** on paired outcomes (B vs A, C vs A, B vs C; pass and build), computed three ways: pooled over all task-seeds, per seed, and by task-level majority. Seeds of one task are correlated, so the per-seed and majority versions are the conservative ones.
* **Interface drift**: failed builds whose errors point into the benchmark's tests (`src/bin/`), meaning the candidate no longer matches the interface the tests expect.
* Repair dynamics (errors per round), compiler error codes, and per-task results.

## Runs in `runs/`
| Run | Split | Model | GPUs | Prompt | Notes |
|---|---|---|---|---|---|
| `dev_qwen7b_v0` | dev | 7B | 1 | v0 | Nov 21; vLLM 0.34, rustc 1.100.0 |
| `dev_qwen32b_v0` | dev | 32B-AWQ | 2 | v0 | Nov 21 |
| `dev_qwen7b_v0_rerun` | dev | 7B | 2 | v0 | Dec 14 replication; launched as `dev_qwen7b_v1`, renamed because the prompt text was still v0 (see `config.json` → `note`) |
| `dev_qwen7b_v1` | dev | 7B | 2 | v1 | Trial of an extra rule not to change interface types; **rejected** (see "Prompt versions") |
| `test_qwen7b_v0` | test | 7B | 2 | v0 | Dec 14; vLLM 0.35.0, rustc 1.100.1. Interrupted once and resumed (`config_first_launch.json`, marker line in the log) |
| `test_qwen32b_v0` | test | 32B-AWQ | 2 | v0 | Dec 14 |

The test projects were run only once per model, after the prompt was frozen.

## Prompt versions
* **v0** (final, frozen before any test run) is the text in `prompts/`:

  ```
  2fa6f628ebafda0ccc7c549d2265d0accf0ba092055290f6a652f1fee407f903  prompts/system.txt
  c2f6bd31521c10dc4dbc2529911247a2389709434208f74a46bb926640497b83  prompts/user.txt
  406e4809ba6c7f821f49b98e3da830fa0ee8a84abd30b260994df6ecbb83972d  prompts/repair.txt
  ```

  Check with `sha256sum prompts/*.txt`.
* **v1** added a rule to both prompts never to change interface types, motivated by interface drift during repair on the dev set. Before running it, the rule for adopting v1 was fixed: dev pass rate must not fall and drift must not rise. On 7B, A and C each lost one dev case, so v1 was rejected and v0 kept. The v1 text is stored in `runs/dev_qwen7b_v1/config.json`.

## Reproduce
```bash
# 1. Environment (installs to /tmp/$USER; rerun if /tmp is cleared)
bash ~/setup_lab41.sh && source ~/.bashrc && conda activate concurust
# In non-interactive shells ~/.bashrc does not load Rust, so set it explicitly:
export CARGO_HOME=/tmp/$USER/cargo RUSTUP_HOME=/tmp/$USER/rustup HF_HOME=/tmp/$USER/hf && . $CARGO_HOME/env

# 2. Data
git clone --depth 1 https://github.com/anirudhkhatry/CRUST-bench.git
mkdir -p /tmp/$USER/crust && (cd /tmp/$USER/crust && unzip -q ~/csci421-c2rust/CRUST-bench/datasets/CRUST_bench.zip)
python select_tasks.py                       # writes tasks.json (already committed)

# 3. Serve a model (detached, so it survives the shell that started it)
setsid nohup vllm serve Qwen/Qwen2.5-Coder-7B-Instruct --port 8000 --tensor-parallel-size 2 \
      --max-model-len 32768 --seed 0 > /tmp/$USER/vllm.log 2>&1 < /dev/null &
#   for 32B: Qwen/Qwen2.5-Coder-32B-Instruct-AWQ with the same flags

# 4. Run (dev for tuning; test once, after the prompt is frozen)
python run_experiment.py --run-name test_qwen7b_v0  --split test --seeds 0 1 2
python run_experiment.py --run-name test_qwen32b_v0 --split test --seeds 0 1 2 \
       --model Qwen/Qwen2.5-Coder-32B-Instruct-AWQ

# 5. Analyse
python analyze.py test_qwen7b_v0 test_qwen32b_v0
```

The original dev runs used `CUDA_VISIBLE_DEVICES=0` and no `--tensor-parallel-size` for 7B. Splitting the model across GPUs changes floating-point order, so the same seed does not always reproduce the same sample.

**Things that went wrong, so you don't repeat them:**

* `/tmp` on lab41 can be cleared, which removes the conda env, the models and the dataset. All results live in `runs/` under the home directory.
* A vLLM server started as a background job of a session can be stopped when that session ends. Start it with `setsid nohup`, as above. If a run dies anyway, rerun the same command: finished task-seeds are skipped.
* `pkill -f "vllm serve"` also kills the shell running it if that shell's command line contains the same text. Stop the server by PID instead:

  ```bash
  kill $(ps -eo pid,args | awk '/[v]llm serve/ && !/bash -c/ {print $1}')
  ```

Hardware: lab41, 2 × NVIDIA RTX 4090 (24 GB), 32 CPU cores, 183 GB RAM. One test run took 18 min (7B) and 43 min (32B).

## Known benchmark issues found
* `libqueue`: the "safe" interface declares `tail: Option<*mut QueueNode<T>>`, a raw pointer, so every passing translation used `unsafe`. Use the safe-pass metric for this project.
* `Phills_DHT`: all of repair's passes tightened the interface's `impl<T>` to `impl<T: Clone>`. The tests still compile because they only use cloneable types, so "pass" does not guarantee the interface was kept.

## Reused code and data
* CRUST-Bench dataset (Khatry et al., COLM 2025), https://github.com/anirudhkhatry/CRUST-bench. The
  interface layout step mirrors its `src/check_benchmarks/check_build.py`.
* Qwen2.5-Coder-7B-Instruct and Qwen2.5-Coder-32B-Instruct-AWQ from Hugging Face.
* vLLM (0.34 for dev runs, 0.35.0 for test runs), the `openai` Python client, cargo/rustc 1.100.0 and 1.100.1.
* Code written with help from Claude (Anthropic). All results were produced by running it on lab41.
