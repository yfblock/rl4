# rl4 微内核实现规划

一个类似 seL4 的 Rust 微内核，运行在 x86_64 架构上，使用 Capability 机制，通过 QEMU 仿真。

## 架构概览

```
┌─────────────────────────────────────┐
│           User Space (Ring 3)       │
│  ┌──────────┐  ┌──────────────────┐ │
│  │  Init     │  │  User Tasks      │ │
│  │  Process  │  │  (future)        │ │
│  └────┬─────┘  └────────┬─────────┘ │
│       │   syscall/sysret │           │
├───────┼──────────────────┼───────────┤
│       ▼    Kernel (Ring 0)▼          │
│  ┌─────────────────────────────────┐ │
│  │         Capability System       │ │
│  │  CNode → CSlot → Cap(Object)   │ │
│  ├─────────────────────────────────┤ │
│  │  IPC (Endpoint / Notification)  │ │
│  ├─────────────────────────────────┤ │
│  │  Scheduler (Round-Robin)        │ │
│  ├─────────────────────────────────┤ │
│  │  Memory: Untyped → Retype       │ │
│  ├─────────────────────────────────┤ │
│  │  x86_64 HAL: GDT/IDT/Paging    │ │
│  │  4-Level Page Table / TSS/APIC  │ │
│  └─────────────────────────────────┘ │
└─────────────────────────────────────┘
```

## 分阶段实施计划

### 阶段 1：引导与基础硬件抽象 (Boot & HAL)

- [x] 1.1 项目结构搭建
  - workspace 组织：`kernel`(主内核)、`arch`(架构抽象)
  - 构建系统：`rust-toolchain.toml`、`.cargo/config.toml`
  - 自定义 target: `x86_64-rl4.json`
  - Makefile 用于构建和 QEMU 启动
  - `linker.ld` 内核链接脚本
- [x] 1.2 Multiboot2 引导 → Long Mode
  - `boot.S`：multiboot2 header → 保护模式 → 设置初始页表 → 进入 64 位 long mode → 跳转 Rust
- [x] 1.3 基础硬件初始化
  - 串口 (COM1) 输出（主要调试手段）
  - GDT（64 位模式）
  - IDT + 异常处理（64 位 ISR）
  - TSS（64 位任务状态段）
  - PIC 8259 初始化（后续可换 APIC）
- [x] **QEMU 测试点**：内核启动，串口输出 "rl4 kernel booted on x86_64"

### 阶段 2：内存管理

- [x] 2.1 物理内存管理
  - 解析 Multiboot2 内存映射信息
  - Bitmap 物理页帧分配器 (4KB 页)
- [x] 2.2 虚拟内存 (4-Level Paging)
  - PML4 → PDPT → PD → PT
  - 内核高半区映射 (内核映射到 0xFFFF_8000_0000_0000+)
  - 页面错误处理
- [x] 2.3 seL4 风格 Untyped Memory
  - Untyped 对象：表示一块原始物理内存
  - Retype 操作：将 Untyped 拆分为具体内核对象
- [x] **QEMU 测试点**：分配/释放物理页，建立页表映射并读写

### 阶段 3：Capability 系统（核心）

- [x] 3.1 基础 Capability 结构
  - `Cap`：对象引用 + 权限位 + badge
  - `CSlot`：存储单个 Capability 的槽
  - `CNode`：包含 2^n 个 CSlot 的容器
- [x] 3.2 Capability 操作
  - `mint`：复制并缩减权限/设置 badge
  - `copy`：复制 capability
  - `delete`：删除 capability
  - `revoke`：撤销所有衍生 capability
- [x] 3.3 内核对象类型
  - `UntypedCap`、`CNodeCap`、`TCBCap`
  - `EndpointCap`、`NotificationCap`
  - `PageTableCap`、`PageCap`、`VSpaceCap`
- [x] **QEMU 测试点**：创建 CNode，Retype Untyped，mint/copy/delete capability

### 阶段 4：线程与调度

- [x] 4.1 TCB（线程控制块）
  - 64 位寄存器上下文保存/恢复
  - 线程状态：Running, Ready, Blocked, Inactive
  - 关联 CSpace + VSpace
- [x] 4.2 调度器
  - Round-Robin 调度
  - 上下文切换（汇编 save/restore）
- [x] 4.3 Timer 中断
  - PIT / APIC Timer 配置
  - 时间片抢占
- [x] **QEMU 测试点**：创建多个内核线程，轮转调度执行

### 阶段 5：IPC 机制

- [x] 5.1 同步 IPC (Endpoint)
  - Send / Recv / Call / ReplyRecv
  - 消息通过寄存器传递 (MR0-MR3)
  - 阻塞语义
- [x] 5.2 异步通知 (Notification)
  - Signal / Wait
  - 位图通知字 (notification word)
- [x] **QEMU 测试点**：两个内核线程通过 Endpoint 互发消息

### 阶段 6：系统调用接口

- [x] 6.1 syscall/sysret 机制
  - MSR 配置 (STAR, LSTAR, SFMASK)
  - syscall 入口（汇编）
- [x] 6.2 seL4 风格系统调用
  - `seL4_Send / Recv / Call / ReplyRecv`
  - `seL4_Untyped_Retype`
  - `seL4_TCB_Configure`
  - `seL4_CNode_Copy / Mint / Delete / Revoke`
- [x] **QEMU 测试点**：从 Ring 0 模拟 syscall 路径验证

### 阶段 7：用户空间

- [x] 7.1 用户态切换
  - Ring 0 → Ring 3 (sysretq / iretq)
  - 用户态地址空间
- [x] 7.2 Init 进程
  - 内嵌最小用户程序
  - 通过 syscall 打印消息
- [x] **QEMU 测试点**：Init 进程在 Ring 3 运行，syscall 打印 "Hello from userspace"

## 文件结构

```
rl4/
├── Cargo.toml                 # workspace
├── Makefile                   # 构建 + QEMU
├── rust-toolchain.toml        # nightly toolchain
├── x86_64-rl4.json            # custom target
├── linker.ld                  # 内核链接脚本
├── kernel/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs            # 内核入口
│       ├── serial.rs          # 串口输出
│       ├── cap/
│       │   ├── mod.rs         # capability 核心
│       │   ├── cnode.rs       # CNode
│       │   └── rights.rs      # 权限
│       ├── mem/
│       │   ├── mod.rs
│       │   ├── phys.rs        # 物理内存分配
│       │   ├── paging.rs      # 4-level 页表
│       │   └── untyped.rs     # Untyped memory
│       ├── task/
│       │   ├── mod.rs
│       │   ├── tcb.rs         # TCB
│       │   └── scheduler.rs   # 调度器
│       ├── ipc/
│       │   ├── mod.rs
│       │   ├── endpoint.rs    # 同步 IPC
│       │   └── notification.rs
│       └── syscall/
│           ├── mod.rs         # syscall 分发
│           └── handlers.rs
├── arch/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── boot.S             # 引导：multiboot2 → long mode
│       ├── gdt.rs
│       ├── idt.rs
│       ├── tss.rs
│       ├── pic.rs
│       └── context.S          # 上下文切换
└── user/
    └── init/
        ├── Cargo.toml
        └── src/
            └── main.rs
```

## 关键设计决策

1. **x86_64 Long Mode**：Multiboot2 从 32 位保护模式启动，手动切换到 64 位
2. **4 级页表**：PML4 → PDPT → PD → PT，内核映射到高半区
3. **syscall/sysret**：64 位下高效的系统调用机制
4. **静态对象池**：内核中避免动态分配（seL4 设计哲学）
5. **Capability 全路径寻址**：所有内核对象通过 capability 访问
6. **每阶段 QEMU 验证**：确保每一步都可运行可测试
