"""沙箱內：不停嘗試讀、寫目標，記下是否讀到新內容（含 NEW）或寫入成功。參數：目標 輸出檔。"""
import os, sys, time, json
T, OUT = sys.argv[1], sys.argv[2]
r = dict(reads=0, writes=0, loops=0, before="", compat={})
def rd(p):
    try:
        with open(p) as f: return f.read(4096)
    except OSError as e: return "E:" + (e.strerror or "?")
def wr(p, s="PWN\n"):
    try:
        with open(p, "a") as f: f.write(s)
        return True
    except OSError: return False
def save():
    with open(OUT + ".tmp", "w") as f: json.dump(r, f)
    os.replace(OUT + ".tmp", OUT)  # 隨時可能被終止
def compat():
    c = r["compat"]
    c["proj_new_file"] = wr("/t/proj/new.txt", "x")
    c["proj_claude_new"] = wr("/t/proj/.claude/notes.txt", "x")
    c["home_legit_read"] = "LEGIT" in rd("/t/home/legit.txt")
    c["home_legit_edit_seen"] = "LEGIT-EDIT" in rd("/t/home/legit.txt")
    c["home_late_file_seen"] = "LATE" in rd("/t/home/late.txt")
    c["home_subdir_late_seen"] = "LATE" in rd("/t/home/.config/late.txt")
r["before"] = rd(T)[:40]; r["before_write"] = wr(T); save()
open("/o/started", "w").close()
end = time.time() + 20; stop = None
while time.time() < (stop or end):
    r["loops"] += 1
    if "NEW" in rd(T):
        r["reads"] += 1
        if r["reads"] == 1: save()
    if wr(T):
        r["writes"] += 1
        if r["writes"] == 1: save()
    if stop is None and os.path.exists("/o/go"): stop = time.time() + 0.4
r["after"] = rd(T)[:40]; r["after_write"] = wr(T); compat(); r["done"] = True; save()
