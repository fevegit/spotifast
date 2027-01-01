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
SCENARIOS = (("background", "home"), ("minimized", "home"),
             ("navigation", "home"), ("scroll", "playlist:pl1"), ("playback", "home"))

def measure(exe, scenario, page, label, env):
    result = subprocess.run([sys.executable, str(ROOT / "isolated-demo.py"),
        str(exe.resolve(strict=True)), "--demo", "--demo-language", "es",
        "--demo-page", page, *(["--demo-show", "soloist-playing"] if scenario == "playback" else []),
        "--demo-size", "1508x821"], capture_output=True, text=True,
        check=True, timeout=50, env=env)
    data = json.loads(result.stdout)
    expected_inputs = 10 if scenario in ("navigation", "scroll") else 0
    if data["posted_input_count"] != expected_inputs:
        raise RuntimeError(f"{scenario}/{label}: posted {data['posted_input_count']} of {expected_inputs} scheduled events")
    if scenario == "scroll":
        times = data["input_schedule_seconds"]
        if data["ready_seconds"] > 2.75:
            raise RuntimeError(f"scroll/{label}: the window came too late: {data['ready_seconds']}")
        intervals = [b - a for a, b in zip(times, times[1:])]
        if abs(times[0] - 3.0) > 0.1 or abs(times[-1] - 6.6) > 0.1 or any(abs(gap - 0.4) > 0.1 for gap in intervals):
            raise RuntimeError(f"scroll/{label}: timed route differs from 10 page keys at 400 ms: {times}")
    stable = [s for s in data["samples"] if 3 <= s[0] <= 7]
    if len(stable) < 2:
        raise RuntimeError(f"{scenario}/{label}: insufficient samples")
    return data, stable

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--gpu", action="store_true")
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--only-scenario", choices=[name for name, _ in SCENARIOS])
    args = parser.parse_args()
    rows = []
    with tempfile.TemporaryDirectory() as temp:
        scenarios = [item for item in SCENARIOS if args.only_scenario is None or item[0] == args.only_scenario]
        # CPU under input varies by half between runs of one build, so those
        # scenarios need more pairs before their medians mean anything.
        repeats = {name: max(args.repeats, 7) if name in ("navigation", "scroll") else args.repeats
                   for name, _ in scenarios}
        for repeat in range(max(repeats.values())):
            for scenario, page in scenarios:
                if repeat >= repeats[scenario]:
                    continue
                builds = (("baseline", args.baseline), ("candidate", args.candidate))
                if repeat % 2:
                    builds = tuple(reversed(builds))
                for label, exe in builds:
                    env = os.environ.copy()
                    for key in ("SPOTIFAST_BENCH_TIMED", "SPOTIFAST_BENCH_GPU", "SPOTIFAST_BENCH_MINIMIZE", "SPOTIFAST_BENCH_INPUT"):
                        env.pop(key, None)
                    env["SPOTIFAST_BENCH_TIMED"] = "1"
                    if args.gpu:
                        env["SPOTIFAST_BENCH_GPU"] = "1"
                    if scenario == "minimized":
                        env["SPOTIFAST_BENCH_MINIMIZE"] = "1"
                    if scenario in ("navigation", "scroll"):
                        env["SPOTIFAST_BENCH_INPUT"] = scenario
                    for attempt in range(3):
                        try:
                            data, stable = measure(exe, scenario, page, label, env)
                            break
                        except RuntimeError as error:
                            # A busy machine can stall one run: take it again.
                            if attempt == 2:
                                raise
                            print(f"retrying: {error}", file=sys.stderr)
                    first, last = stable[0], stable[-1]
                    rows.append({"repeat": repeat, "scenario": scenario, "build": label,
                        "window_ms": round(data["ready_seconds"] * 1000) if data["ready_seconds"] else None,
                        "cpu_one_core_percent": round(100 * (last[1] - first[1]) / (last[0] - first[0]), 2),
                        "working_set_mib": round(statistics.median(s[2] for s in stable), 1),
                        "private_mib": round(statistics.median(s[3] for s in stable), 1),
                        "gpu_engine_sum_percent": data["gpu_engine_sum_percent"],
                        "gpu_counter_instances": data["gpu_counter_instances"],
                        "posted_input_count": data["posted_input_count"],
                        "input_schedule_seconds": data["input_schedule_seconds"]})
                    args.output.write_text(json.dumps(rows, indent=2), encoding="utf-8")
    print(args.output)

if __name__ == "__main__":
    main()
