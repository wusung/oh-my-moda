"""主機端：監看被保護路徑的每一層，只在路徑本身的某一段被置換或建立時動作。
參數：kill|repair <沙箱行程 pid> <案例目錄> <JSON 清單 [[相對路徑, mask|maskdir|ro], ...]> <紀錄檔>
repair：加入沙箱的掛載命名空間重新遮蔽，不終止命令；失敗時才終止。"""
import ctypes, fcntl, json, os, signal, struct, sys, time
act, pid, base, prot, log = sys.argv[1], int(sys.argv[2]), sys.argv[3], json.loads(sys.argv[4]), sys.argv[5]
C = ctypes.CDLL(None, use_errno=True)
def ck(v, w):
    if v < 0 or (w == "mount" and v): e = ctypes.get_errno(); raise OSError(e, w + ": " + os.strerror(e))
    return v
lf = os.open(log + ".tmp", os.O_CREAT | os.O_WRONLY, 0o600)  # 切換命名空間後就開不到主機路徑
ino = ck(C.inotify_init1(os.O_CLOEXEC), "inotify")
MASK = 0x40 | 0x80 | 0x100 | 0x200 | 0x01000000  # MOVED_FROM MOVED_TO CREATE DELETE ONLYDIR
hostfd, procfd = os.open(base, os.O_RDONLY), os.open("/proc", os.O_RDONLY)  # 切換命名空間後仍要用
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
def mount(s, t, fs, fl, data=None): ck(C.mount(s and s.encode(), t.encode(), fs and fs.encode(), fl, data and data.encode()), "mount")
def mounted(p):
    with open(os.open("self/mountinfo", os.O_RDONLY, dir_fd=procfd)) as f: return any(l.split()[4] == p for l in f)
stats = dict(events=0, actions=0, us=[], errors=[], ready=True)
def flush():
    b = json.dumps(stats).encode(); os.pwrite(lf, b.ljust(200000), 0)
def remask():
    n = 0
    for rel, kind in prot:
        p = "/t/" + rel
        for left in range(50, -1, -1):  # 補掛途中又被置換：重新判斷
          if not os.path.lexists(p) or mounted(p): break
          try:
            if os.path.islink(p): raise OSError(40, "目標變成連結")
            if kind == "maskdir": mount("tmpfs", p, "tmpfs", 1 | 2 | 4, "size=4k,mode=0700")
            elif kind == "mask": mount("/dev/null", p, None, 4096); mount(None, p, None, 32 | 4096 | 1 | 2 | 4)
            else:
                mount(p, p, None, 4096 | 16384); mount(None, p, None, 32 | 4096 | 1 | 2 | 4)
            n += 1; break
          except OSError as e:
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
