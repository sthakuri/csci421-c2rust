# Compiler Feedback vs. Resampling for LLM C-to-safe-Rust Translation (CSCI 421)

Does feeding `cargo` compiler errors back to an LLM (condition B) translate C to safe Rust
better than drawing the same number of independent samples (condition C)?

## Layout
| File | Purpose |
|---|---|
| `setup_lab41.sh` (in `~`) | Creates the `concurust` conda env (vLLM, PyTorch), Rust stable + nightly/Miri |
| `crust.py` | Helpers: locate C/interface files, lay out a buildable project, run cargo, parse errors |
| `select_tasks.py` | Picks the 40 smallest CRUST-Bench projects whose stubs compile → `tasks.json` (10 dev / 30 test) |
| `run_experiment.py` | Runs conditions A/B/C against an OpenAI-compatible server and saves every artifact |
| `prompts/` | `system.txt`, `user.txt` (task template) and `repair.txt` (compiler-feedback template), loaded by `run_experiment.py` |
| `analyze.py` | Aggregates a run: rates (mean ± SD over seeds), cost, exact McNemar tests, error codes |
| `runs/<run>/` | `config.json` (prompts, settings) and per task/seed: prompt, raw responses, Rust files, build/test logs |
| `runs/<run>_summary.json` | Output of `analyze.py` |

## Conditions (per task and seed)
* Four samples s0–s3 are drawn independently from the same prompt (vLLM seed `1000*seed + i`).
* **A** single shot = s0 (1 call).
* **B** compiler-feedback repair = s0, then up to 3 rounds feeding `cargo test --no-run` errors back (≤ 4 calls).
  Each repair prompt holds the original task, the latest code and its errors (earlier rounds are dropped).
* **C** best-of-4 = first of s0–s3 that builds (4 calls). Selection uses the compiler only, never the tests.
  pass@4 (any sample passes the tests) is reported separately as an oracle upper bound.

A task **passes** if the translation builds, all provided tests pass within 120 s, and every interface file is present.
`unsafe` occurrences are counted (comments and strings excluded).

## Reproduce
```bash
bash ~/setup_lab41.sh && source ~/.bashrc && conda activate concurust
git clone --depth 1 https://github.com/anirudhkhatry/CRUST-bench.git
mkdir -p /tmp/$USER/crust && (cd /tmp/$USER/crust && unzip -q ~/csci421-c2rust/CRUST-bench/datasets/CRUST_bench.zip)
python select_tasks.py                       # writes tasks.json

# 7B model (one GPU)
CUDA_VISIBLE_DEVICES=0 vllm serve Qwen/Qwen2.5-Coder-7B-Instruct --port 8000 --max-model-len 32768 --seed 0
python run_experiment.py --run-name dev_qwen7b_v0 --split dev --seeds 0 1 2

# 32B AWQ model (two GPUs)
vllm serve Qwen/Qwen2.5-Coder-32B-Instruct-AWQ --port 8000 --tensor-parallel-size 2 --max-model-len 32768 --seed 0
python run_experiment.py --run-name dev_qwen32b_v0 --split dev --seeds 0 1 2 \
       --model Qwen/Qwen2.5-Coder-32B-Instruct-AWQ

python analyze.py dev_qwen7b_v0 dev_qwen32b_v0
```
Generation settings: temperature 0.7, top-p 0.95, max 8192 output tokens, 32 768-token context.
Hardware: lab41, 2 × NVIDIA RTX 4090 (24 GB), 32 CPU cores, 183 GB RAM.

## Reused code and data
* CRUST-Bench dataset (Khatry et al., COLM 2025), https://github.com/anirudhkhatry/CRUST-bench — the
  interface layout step mirrors its `src/check_benchmarks/check_build.py`.
* vLLM for serving, the `openai` Python client, cargo/rustc 1.100.0.
* Code written with help from Claude (Anthropic); all results were produced by running it on lab41.
