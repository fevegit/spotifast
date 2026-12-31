import json
import statistics
import sys
from pathlib import Path

rows = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
failed = []
for scenario in ("background", "minimized", "navigation", "scroll", "playback"):
    for metric, tolerance in (("window_ms", 100), ("working_set_mib", 12), ("cpu_one_core_percent", 3)):
        values = []
        for build in ("baseline", "candidate"):
            samples = [r[metric] for r in rows if r["scenario"] == scenario and r["build"] == build]
            if len(samples) != 3 or any(v is None or not 0 <= v < float("inf") for v in samples):
                raise SystemExit(f"Invalid samples for {scenario} {build} {metric}")
            values.append(statistics.median(samples))
        before, after = values
        print(scenario, metric, before, after)
        if after > before + max(tolerance, before * 0.20):
            failed.append((scenario, metric))
if failed:
    raise SystemExit(f"Performance regressions: {failed}")
