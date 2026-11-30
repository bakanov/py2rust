"""Compare structural/iteration allocations between two py2rust source packages."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
GENERATE = """from pathlib import Path
from py2rust.compiler.pipeline import compile_project
from py2rust.compiler.project_output import write_service_project

root = Path(__import__('sys').argv[1])
code = compile_project(root, entry='probe.py')
write_service_project(code, Path(__import__('sys').argv[2]))
"""


def generate(package: Path, source: Path, output: Path, target: Path) -> Path:
    output.mkdir(parents=True)
    env = dict(os.environ, PYTHONPATH=str(package), PYTHONDONTWRITEBYTECODE="1")
    subprocess.run(
        [sys.executable, "-c", GENERATE, str(source), str(output)],
        cwd=output,
        env=env,
        check=True,
    )
    main = output / "src/main.rs"
    original = main.read_text()
    assert original.count("fn main()") == 1
    main.write_text(
        original.replace("fn main()", "fn generated_entry()", 1)
        + "\n"
        + (ROOT / "benchmarks/ownership/harness.rs").read_text()
    )
    manifest = output / "Cargo.toml"
    manifest.write_text(manifest.read_text() + "\n[features]\nalloc-metrics = []\n")
    subprocess.run(
        [
            "cargo",
            "build",
            "--release",
            "--locked",
            "--offline",
            "--manifest-path",
            str(manifest),
            "--target-dir",
            str(target),
            "--features",
            "alloc-metrics",
        ],
        check=True,
    )
    return target / "release/py2rust-service"


def measure(binary: Path, repeats: int) -> dict:
    result = subprocess.run(
        ["/usr/bin/time", "-f", "%M", str(binary), str(repeats)],
        capture_output=True,
        text=True,
        check=False,
        timeout=120,
    )
    assert result.returncode == 0, result.stderr
    metrics = json.loads(result.stdout.strip().splitlines()[-1])
    metrics["max_rss_kib"] = int(result.stderr.strip().splitlines()[-1])
    return metrics


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, default=ROOT)
    parser.add_argument("--output", type=Path, required=True, help="Fresh output directory on a Linux filesystem")
    parser.add_argument("--repeats", type=int, default=100)
    args = parser.parse_args()
    assert args.repeats > 0
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    target = output / "target"
    binaries = {}
    for name, package in [("baseline", args.baseline), ("candidate", args.candidate)]:
        binary = generate(package.resolve(), ROOT / "benchmarks/ownership", output / name, target)
        preserved = output / f"{name}-probe"
        preserved.write_bytes(binary.read_bytes())
        preserved.chmod(binary.stat().st_mode)
        binaries[name] = preserved
    report = {name: measure(binary, args.repeats) for name, binary in binaries.items()}
    baseline, candidate = report["baseline"], report["candidate"]
    report["reduction"] = {
        "allocations": baseline["allocations"] - candidate["allocations"],
        "allocated_bytes": baseline["allocated_bytes"] - candidate["allocated_bytes"],
        "max_rss_kib": baseline["max_rss_kib"] - candidate["max_rss_kib"],
    }
    (output / "results.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
