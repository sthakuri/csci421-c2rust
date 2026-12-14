#!/usr/bin/env bash
# ConcuRust environment setup for NDSU lab41 (no sudo needed)
# Usage:  bash setup_lab41.sh                 (uses /data/$USER)
#         DATA=/tmp/$USER bash setup_lab41.sh  (uses another folder)
# Safe to re-run: steps that are already done get skipped.

set -euo pipefail

DATA="${DATA:-/tmp/$USER}"
ENV_NAME=concurust
PY_VER=3.12

echo "==> Using storage folder: $DATA"
if ! mkdir -p "$DATA"/{hf,conda-pkgs,cargo,rustup,cache} 2>/dev/null; then
    echo "ERROR: can't create $DATA (permission denied)."
    echo "Ask the lab admin to create it for you, or run with another folder, e.g.:"
    echo "    DATA=/tmp/\$USER bash $0"
    exit 1
fi

# ---------------------------------------------------------------
# 1. Shell settings (guarded so lab42/lab43 don't break,
#    since ~/.bashrc is on the shared NFS home)
# ---------------------------------------------------------------
if ! grep -q "ConcuRust lab setup" ~/.bashrc; then
cat >> ~/.bashrc <<EOF

# >>> ConcuRust lab setup >>>
LAB_DATA="$DATA"
if [ -d "\$LAB_DATA/miniforge3" ] || [ -d "\$LAB_DATA/hf" ]; then
    export HF_HOME=\$LAB_DATA/hf
    export CONDA_PKGS_DIRS=\$LAB_DATA/conda-pkgs
    export CARGO_HOME=\$LAB_DATA/cargo
    export RUSTUP_HOME=\$LAB_DATA/rustup
    export XDG_CACHE_HOME=\$LAB_DATA/cache
    export PIP_CACHE_DIR=\$LAB_DATA/cache/pip
    [ -f "\$CARGO_HOME/env" ] && . "\$CARGO_HOME/env"
    [ -f \$LAB_DATA/miniforge3/etc/profile.d/conda.sh ] && . \$LAB_DATA/miniforge3/etc/profile.d/conda.sh
fi
# <<< ConcuRust lab setup <<<
EOF
echo "==> Added env settings to ~/.bashrc"
fi

export HF_HOME=$DATA/hf
export CONDA_PKGS_DIRS=$DATA/conda-pkgs
export CARGO_HOME=$DATA/cargo
export RUSTUP_HOME=$DATA/rustup
export XDG_CACHE_HOME=$DATA/cache
export PIP_CACHE_DIR=$DATA/cache/pip

# ---------------------------------------------------------------
# 2. Miniforge (conda) on the local disk
# ---------------------------------------------------------------
if [ ! -d "$DATA/miniforge3" ]; then
    echo "==> Installing Miniforge"
    cd "$DATA"
    curl -fsSLo miniforge.sh \
      "https://github.com/conda-forge/miniforge/releases/latest/download/Miniforge3-Linux-x86_64.sh"
    bash miniforge.sh -b -p "$DATA/miniforge3"
    rm miniforge.sh
fi
. "$DATA/miniforge3/etc/profile.d/conda.sh"

# ---------------------------------------------------------------
# 3. Conda env with C/LLVM tools (clang, libclang for C parsing)
# ---------------------------------------------------------------
if ! conda env list | grep -q "^$ENV_NAME "; then
    echo "==> Creating conda env '$ENV_NAME'"
    conda create -y -n "$ENV_NAME" -c conda-forge \
        python=$PY_VER clang clangxx clang-tools llvmdev libclang \
        cmake make pkg-config bear valgrind git
fi
conda activate "$ENV_NAME"

# ---------------------------------------------------------------
# 4. Python packages (vLLM pulls in a matching PyTorch)
# ---------------------------------------------------------------
echo "==> Installing Python packages"
pip install -U pip
pip install vllm openai "huggingface_hub[cli]" \
    pandas numpy matplotlib tqdm pyyaml jupyter ipykernel \
    tree-sitter tree-sitter-c tree-sitter-rust
python -m ipykernel install --user --name "$ENV_NAME" --display-name "Python ($ENV_NAME)"

# ---------------------------------------------------------------
# 5. Rust toolchain + tools for checking translated code
# ---------------------------------------------------------------
if [ ! -x "$CARGO_HOME/bin/rustup" ]; then
    echo "==> Installing Rust"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path
fi
. "$CARGO_HOME/env"
rustup component add clippy rustfmt rust-src
rustup toolchain install nightly --component miri,rust-src   # Miri finds UB and data races in unsafe Rust

# Optional: c2rust as a baseline translator. Needs LLVM from the conda env.
# Uncomment if you want it (build takes a while):
# LLVM_CONFIG_PATH=$(which llvm-config) cargo install --locked c2rust

# ---------------------------------------------------------------
# 6. Quick check
# ---------------------------------------------------------------
echo
echo "==> Versions"
python --version
clang --version | head -1
rustc --version
cargo --version
python - <<'EOF'
import torch
print("torch", torch.__version__, "| CUDA available:", torch.cuda.is_available(),
      "| GPUs:", torch.cuda.device_count())
for i in range(torch.cuda.device_count()):
    print("  ", i, torch.cuda.get_device_name(i))
EOF

echo
echo "Done. Run:  source ~/.bashrc && conda activate $ENV_NAME"
