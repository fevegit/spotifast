import json
import statistics
import sys
from pathlib import Path

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
failed = []
for scenario in ("background", "minimized", "navigation", "scroll", "playback"):
    for metric, tolerance in (("window_ms", 100), ("working_set_mib", 12), ("private_mib", 12),
                              ("cpu_one_core_percent", 3), ("gpu_engine_sum_percent", 5)):
        values = []
        for build in ("baseline", "candidate"):
            samples = [r[metric] for r in rows if r["scenario"] == scenario and r["build"] == build]
            if len(samples) < 3:
                raise SystemExit(f"Invalid samples for {scenario} {build} {metric}")
            if metric == "gpu_engine_sum_percent":
                # GPU counters are optional on Windows. Treat them as unavailable
                # only when both builds consistently lack the counter; a mixed
                # run cannot support a fair comparison.
                if all(v is None for v in samples):
                    values.append(None)
                    continue
                available = [v for v in samples if v is not None]
                if len(available) < 2:
                    raise SystemExit(f"Insufficient GPU samples for {scenario} {build}")
                samples = available
            if any(v is None or not 0 <= v < float("inf") for v in samples):
                raise SystemExit(f"Invalid samples for {scenario} {build} {metric}")
            values.append(statistics.median(samples))
        if metric == "gpu_engine_sum_percent" and values == [None, None]:
            print(scenario, metric, "unavailable")
            continue
        if metric == "gpu_engine_sum_percent" and any(v is None for v in values):
            failed.append((scenario, metric, "counter availability differs"))
            continue
        before, after = values
        print(scenario, metric, before, after)
        if after > before + max(tolerance, before * 0.20):
            failed.append((scenario, metric))
if failed:
    raise SystemExit(f"Performance regressions: {failed}")
