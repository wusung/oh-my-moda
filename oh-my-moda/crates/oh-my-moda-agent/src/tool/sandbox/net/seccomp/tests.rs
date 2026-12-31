//! 過濾程式的單元測試（SA-336，FR-073-10）。以小型 BPF 直譯器驗證判斷結果，不依賴核心。

use super::*;

const ALLOW: u32 = RET_ALLOW;
const DENY: u32 = RET_EPERM;

/// 以 `seccomp_data` 的三個欄位執行過濾程式；`arg0` 只取低 32 位元，與核心的 `int` 截斷一致。
fn run(prog: &[Insn], arch: u32, nr: u32, arg0: u64) -> u32 {
    let load = |off: u32| match off {
        OFF_NR => nr,
        OFF_ARCH => arch,
        OFF_ARG0_LO => arg0 as u32,
        other => panic!("未預期的偏移 {other}"),
    };
    let mut acc = 0u32;
    let mut pc = 0usize;
    loop {
        let i = prog[pc];
        pc += 1;
        match i.code {
            BPF_LD_W_ABS => acc = load(i.k),
            BPF_JEQ_K => pc += usize::from(if acc == i.k { i.jt } else { i.jf }),
            BPF_JGE_K => pc += usize::from(if acc >= i.k { i.jt } else { i.jf }),
            BPF_RET_K => return i.k,
            other => panic!("未知指令 {other:#x}"),
        }
    }
}

fn x86() -> Vec<Insn> {
    filter(&[Arch::X86_64, Arch::I386]).expect("組譯")
}

#[test]
fn x86_64_socket_unix_and_vsock_are_denied_inet_allowed() {
    let p = x86();
    let x = Arch::X86_64.audit();
    assert_eq!(run(&p, x, 41, 1), DENY, "AF_UNIX");
    assert_eq!(run(&p, x, 41, 40), DENY, "AF_VSOCK");
    assert_eq!(run(&p, x, 41, 2), ALLOW, "AF_INET");
    assert_eq!(run(&p, x, 41, 10), ALLOW, "AF_INET6");
}

#[test]
fn socket_high_bits_do_not_hide_af_unix() {
    // 核心把 domain 當成 int 使用：0x1_0000_0001 的低 32 位元為 AF_UNIX。
    let p = x86();
    assert_eq!(run(&p, Arch::X86_64.audit(), 41, 0x1_0000_0001), DENY);
}

#[test]
fn socketpair_and_ordinary_calls_are_allowed() {
    let p = x86();
    let x = Arch::X86_64.audit();
    assert_eq!(run(&p, x, 53, 1), ALLOW, "socketpair 不擋");
    assert_eq!(run(&p, x, 0, 0), ALLOW, "read");
    assert_eq!(run(&p, x, 42, 0), ALLOW, "connect 不擋（socket 已擋）");
}

#[test]
fn io_uring_calls_are_denied() {
    let p = x86();
    for nr in [425, 426, 427] {
        assert_eq!(run(&p, Arch::X86_64.audit(), nr, 0), DENY, "{nr}");
    }
}

#[test]
fn x32_numbers_are_denied_even_when_they_alias_socket() {
    let p = x86();
    let x = Arch::X86_64.audit();
    assert_eq!(run(&p, x, 0x4000_0000 + 41, 2), DENY, "x32 socket");
    assert_eq!(run(&p, x, 0x4000_0000, 0), DENY, "x32 任何呼叫");
}

#[test]
fn i386_socketcall_is_denied_entirely_and_socket_is_checked() {
    let p = x86();
    let i = Arch::I386.audit();
    assert_eq!(run(&p, i, 102, 1), DENY, "socketcall 整個擋下");
    assert_eq!(run(&p, i, 359, 1), DENY, "i386 socket AF_UNIX");
    assert_eq!(run(&p, i, 359, 2), ALLOW, "i386 socket AF_INET");
    assert_eq!(run(&p, i, 425, 0), DENY, "i386 io_uring_setup");
}

#[test]
fn unknown_architecture_fails_closed() {
    let p = x86();
    assert_eq!(run(&p, 0x1234_5678, 0, 0), DENY);
    // aarch64 不在 x86 過濾集合內，視為未知架構。
    assert_eq!(run(&p, Arch::Aarch64.audit(), 0, 0), DENY);
}

#[test]
fn aarch64_and_arm_use_their_own_numbers() {
    let p = filter(&[Arch::Aarch64, Arch::Arm]).expect("組譯");
    assert_eq!(run(&p, Arch::Aarch64.audit(), 198, 1), DENY, "aarch64 socket AF_UNIX");
    assert_eq!(run(&p, Arch::Aarch64.audit(), 198, 2), ALLOW);
    assert_eq!(run(&p, Arch::Arm.audit(), 281, 1), DENY, "arm socket AF_UNIX");
    assert_eq!(run(&p, Arch::Arm.audit(), 281, 2), ALLOW);
    // 32 位元 ARM 的 281 在 aarch64 上不是 socket 之外的呼叫；x86 的 41 也不得被當成 socket。
    assert_eq!(run(&p, Arch::Aarch64.audit(), 41, 1), ALLOW, "aarch64 的 41 不是 socket");
    assert_eq!(run(&p, Arch::Aarch64.audit(), 425, 0), DENY);
    assert_eq!(run(&p, Arch::Arm.audit(), 427, 0), DENY);
}

#[test]
fn audit_constants_match_linux_headers() {
    // linux/audit.h：EM_* | __AUDIT_ARCH_64BIT | __AUDIT_ARCH_LE
    assert_eq!(Arch::X86_64.audit(), 62 | 0x8000_0000 | 0x4000_0000);
    assert_eq!(Arch::Aarch64.audit(), 183 | 0x8000_0000 | 0x4000_0000);
    assert_eq!(Arch::I386.audit(), 3 | 0x4000_0000);
    assert_eq!(Arch::Arm.audit(), 40 | 0x4000_0000);
}

#[cfg(target_arch = "x86_64")]
#[test]
fn native_numbers_match_libc_on_x86_64() {
    assert_eq!(Arch::X86_64.socket(), libc::SYS_socket as u32);
}

#[cfg(target_arch = "aarch64")]
#[test]
fn native_numbers_match_libc_on_aarch64() {
    assert_eq!(Arch::Aarch64.socket(), libc::SYS_socket as u32);
}

#[test]
fn host_program_serializes_eight_bytes_per_instruction() {
    let Some(bytes) = host_program().expect("組譯") else { return };
    assert!(!bytes.is_empty());
    assert_eq!(bytes.len() % 8, 0);
    let insns = filter(HOST_ARCHES.expect("支援的主機")).expect("組譯");
    assert_eq!(bytes.len(), insns.len() * 8);
    // 第一條是 `LD arch`。
    assert_eq!(u16::from_le_bytes([bytes[0], bytes[1]]), BPF_LD_W_ABS);
    assert_eq!(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]), OFF_ARCH);
}

#[test]
fn write_program_returns_readable_pipe_with_same_bytes() {
    use std::io::Read;
    let bytes = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let fd = write_program(&bytes).expect("寫入");
    let mut file = std::fs::File::from(fd);
    let mut out = Vec::new();
    file.read_to_end(&mut out).expect("讀取");
    assert_eq!(out, bytes);
}
