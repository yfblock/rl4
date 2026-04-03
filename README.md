# rl4 Microkernel

`rl4` is a high-performance, seL4-inspired microkernel written in Rust. It implements a capability-based security model, efficient synchronous IPC, and asynchronous notifications, supporting multiple architectures including x86_64, RISC-V (rv64gc), and AArch64 (ARMv8).

## 🚀 Key Features

- **Capability-Based Security**: Every kernel resource is managed through a capability system (CNode, CSlot, Untyped Memory, Retype).
- **High-Performance IPC**: Synchronous Endpoints and Asynchronous Notifications optimized for low-latency communication.
- **Memory Management**: 
  - 4-level paging support (x86_64).
  - seL4-style Untyped memory model for fine-grained physical memory allocation.
  - High-half kernel mapping.
- **Multi-Architecture Support**: A unified kernel core with a specialized Hardware Abstraction Layer (`arch/`).
- **Preemptive Scheduler**: A robust Round-Robin scheduler for thread management.
- **Modern System Call Interface**: Utilizing efficient instructions like `syscall`/`sysret` (on x86_64).

## 📊 Performance (vs. Linux)

Benchmarks conducted in QEMU demonstrate that `rl4` achieves significantly lower IPC and Notification latency compared to a standard Linux kernel.

| Architecture | Test | rl4 Latency | Linux Latency | Speedup |
| :--- | :--- | :--- | :--- | :--- |
| **x86_64** | IPC Roundtrip | **~5.38 µs** | ~55.07 µs | **~10.2x** |
| | Notification Roundtrip | **~1.77 µs** | ~49.98 µs | **~28.2x** |
| **RISC-V** | IPC Roundtrip | **~9.20 µs** | ~63.70 µs | **~6.9x** |
| | Notification Roundtrip | **~2.80 µs** | ~49.20 µs | **~17.6x** |
| **AArch64** | IPC Roundtrip | **~8.70 µs** | ~107.84 µs | **~12.4x** |
| | Notification Roundtrip | **~1.71 µs** | ~92.62 µs | **~54.1x** |

> Data sourced from `results/bench_summary.txt`. Benchmarks measured round-trip times in QEMU environments.

## 🛠 Project Structure

- `kernel/`: Platform-independent microkernel logic (Cap system, IPC, Scheduling, etc.).
- `arch/`: Architecture-specific HAL for x86_64, riscv64, and aarch64.
- `user/`: Minimal user-space environment and initialization process (`init`).
- `linux_bench/`: Comparative benchmark suite against the Linux kernel.
- `results/`: Performance measurement logs and summary reports.

## 🏁 Getting Started

### Prerequisites

- [Rust Nightly](https://rust-lang.github.io/rustup/concepts/channels.html)
- [QEMU](https://www.qemu.org/)
- `grub2-mkrescue` (for generating x86_64 bootable ISOs)
- `llvm-tools-preview` (for `rust-objcopy`)

### Building and Running

Use the provided `Makefile` to build and run `rl4` for your target architecture.

```bash
# Build and run on x86_64 (default)
make ARCH=x86_64 run

# Build and run on RISC-V (rv64gc)
make ARCH=riscv64 run

# Build and run on AArch64 (ARMv8)
make ARCH=aarch64 run
```

## 📅 Current Status

- [x] Multiboot2 & Long Mode Boot (x86_64)
- [x] Physical and Virtual Memory Management (4-level Paging)
- [x] Capability System (CNode, Untyped, Retype, Mint, Copy)
- [x] Synchronous IPC (Endpoints) & Asynchronous Notifications
- [x] Preemptive Round-Robin Scheduler
- [x] Syscall/Sysret interface (Ring 0 to Ring 3 transitions)
- [x] User-space Init process
- [x] Cross-platform support (x86_64, RISC-V, AArch64)

## 📜 License

This project's license is not yet specified. Refer to the repository for updates.
