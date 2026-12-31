"""Repeat isolated demo measurements. No real account or playback is used."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--gpu", action="store_true")
    args = parser.parse_args()
    rows = []
    with tempfile.TemporaryDirectory() as temp:
        for repeat in range(3):
            for scenario, page in (("background", "home"), ("minimized", "home"),
                                   ("navigation", "home"), ("scroll", "home"), ("playback", "home")):
                for label, exe in (("baseline", args.baseline), ("candidate", args.candidate)):
                    env = os.environ.copy()
                    env["SPOTIFAST_BENCH_TIMED"] = "1"
                    if args.gpu:
                        env["SPOTIFAST_BENCH_GPU"] = "1"
                    if scenario == "minimized":
                        env["SPOTIFAST_BENCH_MINIMIZE"] = "1"
                    if scenario in ("navigation", "scroll"):
                        env["SPOTIFAST_BENCH_INPUT"] = scenario
                    result = subprocess.run([sys.executable, str(ROOT / "isolated-demo.py"),
                        str(exe.resolve(strict=True)), "--demo", "--demo-language", "es",
                        "--demo-page", page, *(["--demo-show", "soloist-playing"] if scenario == "playback" else []),
                        "--demo-size", "1508x821"], capture_output=True, text=True,
                        check=True, timeout=50, env=env)
                    data = json.loads(result.stdout)
                    samples = data["samples"]
                    stable = [s for s in samples if 3 <= s[0] <= 7]
                    if len(stable) < 2:
                        raise RuntimeError("Insufficient samples")
                    first, last = stable[0], stable[-1]
                    rows.append({"repeat": repeat, "scenario": scenario, "build": label,
                        "window_ms": round(data["ready_seconds"] * 1000) if data["ready_seconds"] else None,
                        "cpu_one_core_percent": round(100 * (last[1] - first[1]) / (last[0] - first[0]), 2),
                        "working_set_mib": round(statistics.median(s[2] for s in stable), 1),
                        "gpu_engine_sum_percent": data["gpu_engine_sum_percent"],
                        "gpu_counter_instances": data["gpu_counter_instances"],
                        "posted_input_count": data["posted_input_count"]})
                    args.output.write_text(json.dumps(rows, indent=2), encoding="utf-8")
    print(args.output)

if __name__ == "__main__":
    main()
