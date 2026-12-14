"""Shared helpers for CRUST-Bench projects: locate files, lay out a buildable
Rust project, and run cargo with a timeout."""
import os, re, shutil, subprocess, time
from pathlib import Path

DATA = Path(os.environ.get("CRUST_DATA", "/tmp/suvash.shah/crust"))
C_EXT = {".c", ".h"}


def c_dir(proj):
    """CBench folder for an RBench project (names differ by '-' vs '_' / case)."""
    if (DATA / "CBench" / proj).is_dir():
        return DATA / "CBench" / proj
    # RBench prefixes names that start with a digit with "proj_"
    norm = lambda s: s.lower().replace("-", "_").removeprefix("proj_")
    for d in (DATA / "CBench").iterdir():
        if norm(d.name) == norm(proj):
            return d
    raise FileNotFoundError(f"no CBench folder for {proj}")


def c_files(proj):
    """C sources/headers of a project, excluding its own test files."""
    root = c_dir(proj)
    out = []
    for p in sorted(root.rglob("*")):
        rel = p.relative_to(root)
        if p.is_file() and p.suffix in C_EXT and not any(
            part in {"tests", "test", ".git"} or part.startswith("test") for part in rel.parts
        ):
            out.append(p)
    return out


def interface_files(proj):
    return sorted((DATA / "RBench" / proj / "src" / "interfaces").glob("*.rs"))


def nonblank_loc(paths):
    return sum(sum(1 for l in Path(p).read_text(errors="replace").splitlines() if l.strip()) for p in paths)


def prepare_project(proj, dst, replacements=None):
    """Copy RBench/<proj> to dst and move src/interfaces/*.rs into src/ (what the
    benchmark's own check_build.py does). `replacements` maps interface file name
    -> new Rust source (the model's translation)."""
    dst = Path(dst)
    shutil.rmtree(dst, ignore_errors=True)
    shutil.copytree(DATA / "RBench" / proj, dst, ignore=shutil.ignore_patterns("target"))
    iface_dir = dst / "src" / "interfaces"
    for f in iface_dir.glob("*.rs"):
        shutil.move(str(f), dst / "src" / f.name)
    shutil.rmtree(iface_dir, ignore_errors=True)
    for name, code in (replacements or {}).items():
        (dst / "src" / name).write_text(code)
    return dst


def cargo(args, cwd, target_dir, timeout):
    env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir), "RUSTFLAGS": "-Awarnings",
           "CARGO_TERM_COLOR": "never"}
    t0 = time.time()
    try:
        r = subprocess.run(["cargo", *args], cwd=cwd, capture_output=True, text=True,
                           timeout=timeout, env=env)
        return r.returncode, r.stdout, r.stderr, time.time() - t0, False
    except subprocess.TimeoutExpired as e:
        return -1, (e.stdout or b"").decode(errors="replace") if isinstance(e.stdout, bytes) else (e.stdout or ""), \
            (e.stderr or b"").decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or ""), \
            time.time() - t0, True


def compiler_errors(stderr, max_chars=6000):
    """Keep only the error blocks (drop warnings / progress lines) for feedback."""
    blocks, cur, keep = [], [], False
    for line in stderr.splitlines():
        if re.match(r"^(error|warning)(\[\w+\])?:", line):
            if keep and cur:
                blocks.append("\n".join(cur))
            cur, keep = [line], line.startswith("error") and "could not compile" not in line \
                and "aborting due to" not in line
        else:
            cur.append(line)
    if keep and cur:
        blocks.append("\n".join(cur))
    text = "\n\n".join(blocks)
    return text[:max_chars] + ("\n... (more errors truncated)" if len(text) > max_chars else "")


def count_errors(stderr):
    return len(re.findall(r"^error(\[\w+\])?:", stderr, re.M)) - len(
        re.findall(r"^error: (could not compile|aborting due to)", stderr, re.M))


def count_unsafe(code):
    stripped = re.sub(r"//[^\n]*|/\*.*?\*/", "", code, flags=re.S)
    stripped = re.sub(r'"(\\.|[^"\\])*"', '""', stripped)
    return len(re.findall(r"\bunsafe\b", stripped))
