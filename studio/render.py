"""Renders scenes with the Blender already installed on this computer.

    python render.py brand/scenes.py:shop brand/scenes.py:poster          preview, 1000 px
    python render.py brand/scenes.py:shop --width 2880 --samples 200      final

Set BLENDER to the executable when it is not in a usual place.
"""

import argparse
import glob
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor


def blender():
    named = os.environ.get("BLENDER") or shutil.which("blender")
    if named:
        return named
    usual = [
        r"C:\Program Files\Blender Foundation\Blender *\blender.exe",
        r"C:\Program Files (x86)\Steam\steamapps\common\Blender\blender.exe",
        "/Applications/Blender.app/Contents/MacOS/Blender",
        "/snap/bin/blender",
        "/var/lib/flatpak/exports/bin/org.blender.Blender",
    ]
    found = [p for pattern in usual for p in glob.glob(pattern)]
    if not found:
        sys.exit("Blender 4.2 or newer not found. Install it from blender.org, or set BLENDER to its path.")
    return sorted(found)[-1]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("scene", nargs="+", help="file.py:scene")
    ap.add_argument("-w", "--width", type=int, default=1000)
    ap.add_argument("-s", "--samples", type=int, default=48)
    ap.add_argument("-j", "--jobs", type=int, default=2, help="renders at the same time on one GPU")
    ap.add_argument("--ratio", type=float, help="wider format; keeps the height and opens the sides")
    a = ap.parse_args()

    exe, here = blender(), os.path.dirname(os.path.abspath(__file__))
    env = dict(os.environ, PYTHONPATH=here)
    if a.ratio:
        env["KIT_RATIO"] = str(a.ratio)

    def run(job):
        file, _, scene = job.rpartition(":")
        if not os.path.isfile(file):
            return job, f"{file or job} does not exist. Use file.py:scene"
        cmd = [exe, "--background", "--python-use-system-env", "--python-exit-code", "1", "--python", file]
        cmd += ["--", scene, str(a.width), str(a.samples)]
        p = subprocess.run(cmd, env=env, capture_output=True, text=True, errors="replace")
        saved = [x for x in p.stdout.splitlines() if x.startswith("SAVED ")]
        if p.returncode == 0 and saved:
            print(saved[-1][6:], flush=True)
            return job, None
        return job, "\n".join((p.stderr or p.stdout).strip().splitlines()[-6:])

    with ThreadPoolExecutor(max(1, a.jobs)) as pool:
        failed = [(job, why) for job, why in pool.map(run, a.scene) if why]
    for job, why in failed:
        print(f"{job} failed:\n{why}", file=sys.stderr)
    sys.exit(bool(failed))


if __name__ == "__main__":
    main()
