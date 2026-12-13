"""Native control: does the driver give a fresh process a Vulkan device?

Each round counts the driver's channel refusals in the kernel log while idle,
during ten serial `vulkaninfo --summary` runs, and during three bursts of
eight at once. `vulkaninfo` creates one device and exits.
"""
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor


def refusals() -> int:
    log = subprocess.run(["journalctl", "-k", "-b"], capture_output=True, text=True).stdout
    return log.count("kchangrpapiConstruct_IMPL")


def device() -> bool:
    run = subprocess.run(["vulkaninfo", "--summary"], capture_output=True, timeout=60)
    return run.returncode == 0


def others() -> int:
    found = subprocess.run(
        ["pgrep", "-fc", "target/ci/deps/|nextest run"], capture_output=True, text=True
    )
    return int(found.stdout.strip() or 0)


rounds = int(sys.argv[1]) if len(sys.argv) > 1 else 3
for index in range(rounds):
    a = refusals()
    time.sleep(8)
    b = refusals()
    serial = [device() for _ in range(10)]
    c = refusals()
    with ThreadPoolExecutor(8) as pool:
        burst = [ok for _ in range(3) for ok in pool.map(lambda _: device(), range(8))]
    d = refusals()
    print(
        f"{time.strftime('%T')} round {index}: idle 8 s klog={b - a} | "
        f"serial fail={serial.count(False)}/10 klog={c - b} | "
        f"burst fail={burst.count(False)}/24 klog={d - c} | test procs={others()}",
        flush=True,
    )
