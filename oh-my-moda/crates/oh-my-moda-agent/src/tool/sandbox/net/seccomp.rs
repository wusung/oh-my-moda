//! 沙箱內的 socket 過濾（SA-336，FR-073-10）：手寫 BPF，不引入新 crate。
//!
//! 規則（每個架構分開判斷，未知架構回 `EPERM`，fail closed）：
//! - `socket` 的第一個引數低 32 位元為 `AF_UNIX`、`AF_VSOCK` → `EPERM`（核心會把 `int` 截斷，高位元不影響結果）。
//! - `io_uring_setup`、`io_uring_enter`、`io_uring_register` → `EPERM`（避免 `IORING_OP_SOCKET` 繞道）。
//! - x86_64 的 x32 呼叫（編號 ≥ `0x40000000`）→ `EPERM`。
//! - i386 的 `socketcall`（102）整個 → `EPERM`：BPF 不能讀取其指標引數，無法只擋 `AF_UNIX`。
//!
//! 支援的架構：x86_64 與 i386（x86_64 核心上的 32 位元相容程式）、aarch64 與 32 位元 ARM（aarch64 核心上的相容程式）。
//! 其他架構不套用（[`HOST_ARCHES`] 為 `None`），由呼叫端警告。

use std::io::{self, Write};
use std::os::fd::OwnedFd;

// BPF 指令碼（linux/filter.h）。
const BPF_LD_W_ABS: u16 = 0x20;
const BPF_JEQ_K: u16 = 0x15;
const BPF_JGE_K: u16 = 0x35;
const BPF_RET_K: u16 = 0x06;

const RET_ALLOW: u32 = 0x7fff_0000;
/// `SECCOMP_RET_ERRNO | EPERM`。
const RET_EPERM: u32 = 0x0005_0001;

// struct seccomp_data 的偏移：nr=0、arch=4、args[0]=16（低 32 位元，小端序）。
const OFF_NR: u32 = 0;
const OFF_ARCH: u32 = 4;
const OFF_ARG0_LO: u32 = 16;

const AF_UNIX: u32 = 1;
const AF_VSOCK: u32 = 40;
const X32_FLOOR: u32 = 0x4000_0000;
const IO_URING_CALLS: [u32; 3] = [425, 426, 427];

/// 過濾的架構。系統呼叫編號依各架構的 `asm/unistd*.h`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    I386,
    Aarch64,
    Arm,
}

impl Arch {
    /// `AUDIT_ARCH_*`。
    pub fn audit(self) -> u32 {
        match self {
            Self::X86_64 => 0xC000_003E,
            Self::I386 => 0x4000_0003,
            Self::Aarch64 => 0xC000_00B7,
            Self::Arm => 0x4000_0028,
        }
    }

    /// `socket` 的編號。
    pub fn socket(self) -> u32 {
        match self {
            Self::X86_64 => 41,
            Self::I386 => 359,
            Self::Aarch64 => 198,
            Self::Arm => 281,
        }
    }

    /// `socketcall` 的編號；只有 i386 有。
    fn socketcall(self) -> Option<u32> {
        match self {
            Self::I386 => Some(102),
            _ => None,
        }
    }
}

/// 本機架構對應的過濾集合：第一個為原生架構，其後為相容的 32 位元架構。不支援時為 `None`。
#[cfg(target_arch = "x86_64")]
pub const HOST_ARCHES: Option<&[Arch]> = Some(&[Arch::X86_64, Arch::I386]);
#[cfg(target_arch = "aarch64")]
pub const HOST_ARCHES: Option<&[Arch]> = Some(&[Arch::Aarch64, Arch::Arm]);
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub const HOST_ARCHES: Option<&[Arch]> = None;

/// 一條 BPF 指令（`struct sock_filter`，8 位元組）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insn {
    pub code: u16,
    pub jt: u8,
    pub jf: u8,
    pub k: u32,
}

type Label = usize;

/// 組譯前的指令；跳轉目標用標籤，`f: None` 表示落到下一條。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Ld(u32),
    Jeq { k: u32, t: Label, f: Option<Label> },
    Jge { k: u32, t: Label, f: Option<Label> },
    Ret(u32),
    Mark(Label),
}

struct Asm {
    ops: Vec<Op>,
    labels: usize,
}

impl Asm {
    fn label(&mut self) -> Label {
        self.labels += 1;
        self.labels
    }

    fn emit(&mut self, op: Op) {
        self.ops.push(op);
    }

    /// 組出 `arches` 的過濾程式。第一段依 arch 分派，未知 arch 直接 `EPERM`。
    fn program(arches: &[Arch]) -> Vec<Op> {
        let mut asm = Asm { ops: Vec::new(), labels: 0 };
        let deny = asm.label();
        let blocks: Vec<Label> = arches.iter().map(|_| asm.label()).collect();
        asm.emit(Op::Ld(OFF_ARCH));
        for (arch, block) in arches.iter().zip(&blocks) {
            asm.emit(Op::Jeq { k: arch.audit(), t: *block, f: None });
        }
        asm.emit(Op::Ret(RET_EPERM));
        for (arch, block) in arches.iter().zip(&blocks) {
            asm.emit(Op::Mark(*block));
            asm.block(*arch, deny);
        }
        asm.emit(Op::Mark(deny));
        asm.emit(Op::Ret(RET_EPERM));
        asm.ops
    }

    fn block(&mut self, arch: Arch, deny: Label) {
        self.emit(Op::Ld(OFF_NR));
        if arch == Arch::X86_64 {
            self.emit(Op::Jge { k: X32_FLOOR, t: deny, f: None });
        }
        for nr in IO_URING_CALLS {
            self.emit(Op::Jeq { k: nr, t: deny, f: None });
        }
        if let Some(nr) = arch.socketcall() {
            self.emit(Op::Jeq { k: nr, t: deny, f: None });
        }
        let check = self.label();
        self.emit(Op::Jeq { k: arch.socket(), t: check, f: None });
        self.emit(Op::Ret(RET_ALLOW));
        self.emit(Op::Mark(check));
        self.emit(Op::Ld(OFF_ARG0_LO));
        self.emit(Op::Jeq { k: AF_UNIX, t: deny, f: None });
        self.emit(Op::Jeq { k: AF_VSOCK, t: deny, f: None });
        self.emit(Op::Ret(RET_ALLOW));
    }
}

/// 把組譯前的指令解析成 BPF 指令。跳轉距離超過 255 條時回錯誤。
fn assemble(ops: &[Op]) -> Result<Vec<Insn>, String> {
    // 第一遍：每個標籤對應下一條真正指令的位置。
    let mut pos = std::collections::HashMap::new();
    let mut count = 0usize;
    for op in ops {
        match op {
            Op::Mark(l) => {
                pos.insert(*l, count);
            }
            _ => count += 1,
        }
    }
    let offset = |target: Option<Label>, here: usize| -> Result<u8, String> {
        let Some(label) = target else { return Ok(0) };
        let to = *pos.get(&label).ok_or("未定義的標籤")?;
        let distance = to.checked_sub(here + 1).ok_or("跳轉方向錯誤")?;
        u8::try_from(distance).map_err(|_| "跳轉距離超過 255".to_string())
    };
    let mut out = Vec::with_capacity(count);
    for op in ops {
        let here = out.len();
        let insn = match *op {
            Op::Mark(_) => continue,
            Op::Ld(k) => Insn { code: BPF_LD_W_ABS, jt: 0, jf: 0, k },
            Op::Ret(k) => Insn { code: BPF_RET_K, jt: 0, jf: 0, k },
            Op::Jeq { k, t, f } => Insn { code: BPF_JEQ_K, jt: offset(Some(t), here)?, jf: offset(f, here)?, k },
            Op::Jge { k, t, f } => Insn { code: BPF_JGE_K, jt: offset(Some(t), here)?, jf: offset(f, here)?, k },
        };
        out.push(insn);
    }
    Ok(out)
}

/// `arches` 的過濾程式（BPF 指令）。
pub fn filter(arches: &[Arch]) -> Result<Vec<Insn>, String> {
    assemble(&Asm::program(arches))
}

/// 本機架構的過濾程式的位元組（`sock_filter` 陣列，小端序，與 bwrap `--seccomp` 的格式相同）。
/// 本機架構不支援時回 `Ok(None)`，呼叫端應警告並不套用。
pub fn host_program() -> Result<Option<Vec<u8>>, String> {
    let Some(arches) = HOST_ARCHES else { return Ok(None) };
    let insns = filter(arches)?;
    let mut bytes = Vec::with_capacity(insns.len() * 8);
    for i in insns {
        bytes.extend_from_slice(&i.code.to_le_bytes());
        bytes.push(i.jt);
        bytes.push(i.jf);
        bytes.extend_from_slice(&i.k.to_le_bytes());
    }
    Ok(Some(bytes))
}

/// 把過濾程式寫入一個 pipe，回傳讀取端，交給 bwrap `--seccomp`。寫入失敗時回錯誤（命令不得執行）。
pub fn write_program(bytes: &[u8]) -> io::Result<OwnedFd> {
    let (reader, mut writer) = std::io::pipe()?;
    writer.write_all(bytes)?;
    drop(writer);
    Ok(reader.into())
}

#[cfg(test)]
mod tests;
