"""沙箱內、執行命令前套用 Landlock。參數：排除清單 JSON、可寫根 JSON，其後為命令。
由根目錄往下逐層列舉：不在排除路徑上的項目給完整權限；途中的目錄只給列目錄權限。"""
import ctypes, json, os, struct, sys
C = ctypes.CDLL(None, use_errno=True); C.syscall.restype = ctypes.c_long
excl, wr = json.loads(sys.argv[1]), json.loads(sys.argv[2])
abi = C.syscall(444, None, 0, 1)
RD, ALL, FILE = 1 | 4 | 8, (1 << 15) - 1, 1 | 2 | 4 | (1 << 14)
fd = C.syscall(444, struct.pack("Q", ALL), 8, 0); assert fd >= 0, os.strerror(ctypes.get_errno())
def allow(p, rights):
    try: f = os.open(p, os.O_PATH | os.O_CLOEXEC)
    except OSError: return
    if not os.path.isdir(p): rights &= FILE
    if C.syscall(445, fd, 1, struct.pack("=Qi", rights, f), 0): print("規則失敗", p, os.strerror(ctypes.get_errno()), file=sys.stderr)
    os.close(f)
def go(p):
    writable = any(p == w or p.startswith(w + "/") for w in wr)
    kind = [k for e, k in excl if e == p]
    if kind:
        if kind[0] == "ro": allow(p, RD)
        return
    pre = p.rstrip("/") + "/"
    if os.path.islink(p): return
    if any(e.startswith(pre) for e, _ in excl) or any(w.startswith(pre) for w in wr):
        allow(p, 8)
        if any(k == "ro" and e.startswith(pre) for e, k in excl) and not any(k != "ro" and e.startswith(pre) for e, k in excl): allow(p, RD)
        for n in os.listdir(p): go(pre + n)
    else: allow(p, ALL if writable or p in ("/dev", "/proc", "/tmp") else RD)
go("/")
C.prctl(38, 1, 0, 0, 0); assert C.syscall(446, fd, 0) == 0, os.strerror(ctypes.get_errno())
os.execv(sys.argv[3], sys.argv[3:])
