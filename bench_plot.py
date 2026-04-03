#!/usr/bin/env python3
"""Run rl4 + Linux IPC benchmarks in QEMU and generate comparison charts."""

import subprocess, re, sys, os

ARCHS = ["x86_64", "riscv64", "aarch64"]
TESTS = ["null syscall", "IPC roundtrip", "notification roundtrip"]
LABELS = ["Null Syscall", "IPC Roundtrip", "Notification Roundtrip"]

# ---------------------------------------------------------------------------
# rl4 benchmark collection
# ---------------------------------------------------------------------------

def run_rl4_bench(arch, project_dir):
    result = subprocess.run(
        ["timeout", "--signal=KILL", "50", "make", f"ARCH={arch}", "run"],
        cwd=project_dir,
        capture_output=True, text=True, timeout=60,
    )
    return result.stdout + result.stderr

def run_linux_bench(arch, project_dir):
    linux_dir = os.path.join(project_dir, "linux_bench")
    result = subprocess.run(
        ["timeout", "--signal=KILL", "40", "make", f"run-{arch}"],
        cwd=linux_dir,
        capture_output=True, text=True, timeout=50,
    )
    return result.stdout + result.stderr

def parse_summary(text):
    """Extract latency (ns) and throughput (ops/s) from Summary block."""
    latency_ns = {}
    throughput = {}
    for test_key, label in zip(TESTS, LABELS):
        pattern = re.escape(test_key) + r"\.+\s*(\d+)\s+ticks\s+(\d+)\s+ns\s+(\d+)\s+ops/s"
        m = re.search(pattern, text)
        if m:
            latency_ns[label] = int(m.group(2))
            throughput[label] = int(m.group(3))
    return latency_ns, throughput

def collect_rl4_data(project_dir, out_dir):
    data = {}
    for arch in ARCHS:
        print(f"    {arch}...", end=" ", flush=True)
        try:
            text = run_rl4_bench(arch, project_dir)
        except subprocess.TimeoutExpired:
            text = ""
        lat, thr = parse_summary(text)
        if lat:
            data[arch] = {"latency_ns": lat, "throughput": thr}
            with open(os.path.join(out_dir, f"bench_rl4_{arch}.log"), "w") as f:
                f.write(text)
            print("ok")
        else:
            print("FAILED")
    return data

def collect_linux_data(project_dir, out_dir):
    data = {}
    for arch in ARCHS:
        print(f"    {arch}...", end=" ", flush=True)
        try:
            text = run_linux_bench(arch, project_dir)
        except subprocess.TimeoutExpired:
            text = ""
        lat, thr = parse_summary(text)
        if lat:
            data[arch] = {"latency_ns": lat, "throughput": thr}
            with open(os.path.join(out_dir, f"bench_linux_{arch}.log"), "w") as f:
                f.write(text)
            print("ok")
        else:
            print("FAILED")
    return data

# ---------------------------------------------------------------------------
# Plotting: grouped bars comparing rl4 vs Linux per architecture
# ---------------------------------------------------------------------------

def plot(rl4, linux, out_dir):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    import numpy as np

    entries = []
    for arch in ARCHS:
        if arch in rl4:
            entries.append((f"rl4/{arch}", rl4[arch], "#4C72B0" if arch == "x86_64"
                            else "#55A868" if arch == "riscv64" else "#C44E52"))
        if arch in linux:
            entries.append((f"Linux/{arch}", linux[arch], "#7AAED6" if arch == "x86_64"
                            else "#A2D89B" if arch == "riscv64" else "#E89B9D"))

    n = len(entries)
    x = np.arange(len(LABELS))
    width = 0.8 / max(n, 1)

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(16, 6))
    fig.suptitle("rl4 vs Linux  —  IPC Benchmark (QEMU)", fontsize=14, fontweight="bold")

    for i, (name, d, color) in enumerate(entries):
        offset = (i - n / 2 + 0.5) * width
        vals = [d["latency_ns"].get(lb, 0) for lb in LABELS]
        bars = ax1.bar(x + offset, vals, width, label=name, color=color,
                       edgecolor="white", linewidth=0.5)
        for bar, v in zip(bars, vals):
            if v > 0:
                ax1.text(bar.get_x() + bar.get_width()/2, bar.get_height(),
                         f"{v}", ha="center", va="bottom", fontsize=6, rotation=45)

    ax1.set_ylabel("Latency (ns)")
    ax1.set_title("Latency  (lower is better)")
    ax1.set_xticks(x)
    ax1.set_xticklabels(LABELS, fontsize=9)
    ax1.legend(fontsize=7, ncol=2)
    ax1.set_ylim(bottom=0)
    ax1.grid(axis="y", alpha=0.3)

    for i, (name, d, color) in enumerate(entries):
        offset = (i - n / 2 + 0.5) * width
        vals = [d["throughput"].get(lb, 0) for lb in LABELS]
        display = [v / 1000 for v in vals]
        bars = ax2.bar(x + offset, display, width, label=name, color=color,
                       edgecolor="white", linewidth=0.5)
        for bar, v in zip(bars, vals):
            if v > 0:
                ax2.text(bar.get_x() + bar.get_width()/2, bar.get_height(),
                         f"{v/1000:.0f}K", ha="center", va="bottom", fontsize=6, rotation=45)

    ax2.set_ylabel("Throughput (K ops/sec)")
    ax2.set_title("Throughput  (higher is better)")
    ax2.set_xticks(x)
    ax2.set_xticklabels(LABELS, fontsize=9)
    ax2.legend(fontsize=7, ncol=2)
    ax2.set_ylim(bottom=0)
    ax2.grid(axis="y", alpha=0.3)

    fig.tight_layout(rect=[0, 0, 1, 0.93])
    out = os.path.join(out_dir, "bench_result.png")
    fig.savefig(out, dpi=150)
    print(f"\n  Chart saved to {out}")
    plt.close(fig)

# ---------------------------------------------------------------------------
# Summary text file
# ---------------------------------------------------------------------------

def write_summary(rl4, linux, out_dir):
    path = os.path.join(out_dir, "bench_summary.txt")
    lines = []
    lines.append("rl4 vs Linux  — IPC Benchmark Results (QEMU)")
    lines.append("=" * 64)

    hdr = f"  {'Test':<28s} {'Latency':>10s} {'Throughput':>14s}"
    sep = f"  {'-'*28} {'-'*10} {'-'*14}"

    for tag, dataset in [("rl4", rl4), ("Linux", linux)]:
        lines.append("")
        for arch in ARCHS:
            if arch not in dataset:
                continue
            d = dataset[arch]
            lines.append(f"  [{tag}/{arch}]")
            lines.append(hdr)
            lines.append(sep)
            for lb in LABELS:
                lat = d["latency_ns"].get(lb, 0)
                thr = d["throughput"].get(lb, 0)
                lines.append(f"  {lb:<28s} {lat:>7} ns  {thr:>10} ops/s")
            lines.append("")

    with open(path, "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"  Summary saved to {path}")

# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

def main():
    project_dir = os.path.dirname(os.path.abspath(__file__))
    out_dir = os.path.join(project_dir, "results")
    os.makedirs(out_dir, exist_ok=True)

    print("Collecting rl4 benchmark data...")
    rl4 = collect_rl4_data(project_dir, out_dir)

    print("Collecting Linux benchmark data...")
    linux = collect_linux_data(project_dir, out_dir)

    if not rl4 and not linux:
        print("No data collected.")
        sys.exit(1)

    print("\n=== Results ===")
    for tag, dataset in [("rl4", rl4), ("Linux", linux)]:
        for arch in ARCHS:
            if arch not in dataset:
                continue
            d = dataset[arch]
            print(f"\n  {tag}/{arch}:")
            for lb in LABELS:
                lat = d["latency_ns"].get(lb, 0)
                thr = d["throughput"].get(lb, 0)
                print(f"    {lb:<26s}  {lat:>8} ns  {thr:>10} ops/s")

    print("\nGenerating outputs...")
    write_summary(rl4, linux, out_dir)
    plot(rl4, linux, out_dir)

if __name__ == "__main__":
    main()
