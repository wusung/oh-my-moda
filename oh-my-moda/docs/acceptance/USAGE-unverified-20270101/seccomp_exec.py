"""用法：seccomp_exec.py <eperm|enosys|harmless> <程式> [引數…]。只限制本行程與子行程（libseccomp）。"""
import ctypes
import errno
import os
import sys

mode, prog = sys.argv[1], sys.argv[2:]
if mode != "none":
    lib = ctypes.CDLL("libseccomp.so.2", use_errno=True)
    lib.seccomp_init.restype = ctypes.c_void_p
    lib.seccomp_init.argtypes = [ctypes.c_uint32]
    lib.seccomp_rule_add.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_int, ctypes.c_uint]
    lib.seccomp_load.argtypes = [ctypes.c_void_p]
    lib.seccomp_syscall_resolve_name.argtypes = [ctypes.c_char_p]
    # harmless：同樣載入過濾器（含 no_new_privs），但只擋用不到的 kexec_load，作為對照
    name = b"kexec_load" if mode == "harmless" else b"pidfd_open"
    code = errno.ENOSYS if mode == "enosys" else errno.EPERM
    ctx = lib.seccomp_init(0x7FFF0000)  # SCMP_ACT_ALLOW
    if lib.seccomp_rule_add(ctx, 0x00050000 | code, lib.seccomp_syscall_resolve_name(name), 0) or lib.seccomp_load(ctx):
        sys.exit("seccomp 載入失敗")
os.execv(prog[0], prog)
