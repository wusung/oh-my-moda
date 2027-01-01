"""主機端：監看被保護路徑的每一層，只在路徑本身的某一段被置換或建立時動作。
參數：kill|repair <沙箱行程 pid> <案例目錄> <JSON 清單 [[相對路徑, mask|maskdir|ro], ...]> <紀錄檔>
repair：加入沙箱的掛載命名空間重新遮蔽，不終止命令；失敗時才終止。"""
import ctypes, fcntl, json, os, signal, stat, struct, sys, time
act, pid, base, prot, log = sys.argv[1], int(sys.argv[2]), sys.argv[3], json.loads(sys.argv[4]), sys.argv[5]
C = ctypes.CDLL(None, use_errno=True)
def ck(v, w):
    if v < 0 or (w == "mount" and v): e = ctypes.get_errno(); raise OSError(e, w + ": " + os.strerror(e))
    return v
lf = os.open(log + ".tmp", os.O_CREAT | os.O_WRONLY, 0o600)  # 切換命名空間後就開不到主機路徑
ino = ck(C.inotify_init1(os.O_CLOEXEC), "inotify")
MASK = 0x40 | 0x80 | 0x100 | 0x200 | 0x01000000  # MOVED_FROM MOVED_TO CREATE DELETE ONLYDIR
hostfd = os.open(base, os.O_RDONLY)  # 切換命名空間後仍要用
names = {}  # wd -> (上層相對路徑, 要注意的名稱)
def watch():  # 重複加入同一個目錄沒有影響；目錄換新後會加上新的
    os.fchdir(hostfd)
    for rel, _ in prot:
        parts = rel.split("/")
        for i in range(1, len(parts)):  # home、proj 本身之內
            up = "/".join(parts[:i])
            wd = C.inotify_add_watch(ino, up.encode(), MASK)
            if wd >= 0: names.setdefault(wd, set()).add(parts[i])
if act == "repair":
    mnt = os.open(f"/proc/{pid}/ns/mnt", os.O_RDONLY)
    usr = fcntl.ioctl(mnt, 0xB701)  # NS_GET_USERNS：擁有該掛載命名空間的使用者命名空間
    watch()
    ck(C.setns(usr, 0x10000000), "setns user"); ck(C.setns(mnt, 0x20000), "setns mnt")
else: watch()
SC = C.syscall; SC.restype = ctypes.c_long
def sc(n, *a): return ck(SC(n, *[ctypes.c_long(x) if isinstance(x, int) else x for x in a]), "sys%d" % n)
def target(p):
    """逐層開啟，不跟隨連結；途中有連結時回 ELOOP。"""
    fd = os.open("/", os.O_PATH)
    for part in p.strip("/").split("/"):
        nx = os.open(part, os.O_PATH | os.O_NOFOLLOW, dir_fd=fd); os.close(fd); fd = nx
        if stat.S_ISLNK(os.fstat(fd).st_mode): os.close(fd); raise OSError(40, "途中是連結")
    return fd
def is_mount(fd):  # statx STATX_ATTR_MOUNT_ROOT
    b = ctypes.create_string_buffer(256); sc(332, fd, b"", 0x1000, 0, b)
    return bool(struct.unpack_from("Q", b, 8)[0] & 0x2000)
def cover(p, kind):
    """準備好已是唯讀、nosuid、nodev 的分離掛載，再一次掛上：沒有短暫可寫的中間狀態。已有掛載時回 False。"""
    t = target(p)
    try:
        if is_mount(t): return False
        if kind == "maskdir":
            f = sc(430, b"tmpfs", 1); sc(431, f, 1, b"mode", b"0700", 0); sc(431, f, 6, None, None, 0); m = sc(432, f, 1, 1 | 2 | 4); os.close(f)
        elif kind == "mask": m = sc(428, -100, b"/dev/null", 1 | os.O_CLOEXEC)
        else: m = sc(428, t, b"", 0x1000 | 1 | os.O_CLOEXEC)
        try:
            sc(442, m, b"", 0x1000, struct.pack("4Q", 1 | 2 | 4, 0, 0, 0), 32); sc(429, m, b"", t, b"", 4 | 0x40)
        finally: os.close(m)
        return True
    finally: os.close(t)
stats = dict(events=0, actions=0, us=[], errors=[], ready=True)
def flush():
    b = json.dumps(stats).encode(); os.pwrite(lf, b.ljust(200000), 0)
def remask():
    n = 0
    for rel, kind in prot:
        for left in range(50, -1, -1):  # 補掛途中又被置換：重新判斷
            try: n += cover("/t/" + rel, kind); break
            except OSError as e:
                if e.errno == 2 and not os.path.lexists("/t/" + rel): break
                if e.errno in (2, 16, 22) and left: stats["retry"] = stats.get("retry", 0) + 1; continue
                stats["errors"].append(f"{rel}: {e}"); break
    return n
flush(); print("ready", flush=True)
while True:
    buf = os.read(ino, 65536); t = time.perf_counter(); hit = False; i = 0
    while i < len(buf):
        wd, m, _, ln = struct.unpack_from("iIII", buf, i); nm = buf[i + 16:i + 16 + ln].split(b"\0")[0].decode(); i += 16 + ln
        hit |= nm in names.get(wd, ())
    if not hit: continue
    stats["events"] += 1
    if act == "kill":
        os.kill(pid, signal.SIGKILL); stats["actions"] += 1; flush(); break
    n = remask(); watch(); n += remask(); stats["actions"] += n; stats["us"].append(round((time.perf_counter() - t) * 1e6)); flush()
    if stats["errors"]: os.kill(pid, signal.SIGKILL); break
