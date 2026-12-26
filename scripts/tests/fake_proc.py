"""假 /proc 建立器（D-187 測試共用）：stat／status／comm／cmdline／environ 為一般檔（可讀）；
cwd／exe 預設為一般檔——readlink 失敗＝讀不到，與 ommd 行程對同使用者的拒讀相同。傳 cwd=／exe= 路徑則建符號連結（可讀）。
"""
import os
import pathlib


def add(root, pid, *, uid=None, comm="ommd", cmdline=("ommd", "--interactive"), environ=None,
        cwd=None, exe=None, unreadable=("cwd", "exe"), start=None):
    d = pathlib.Path(root) / str(pid)
    d.mkdir(parents=True, exist_ok=True)
    uid = os.getuid() if uid is None else uid
    (d / "status").write_text(f"Name:\t{comm}\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\n")
    (d / "stat").write_text(f"{pid} ({comm}) S 1 {pid} {pid} 0 -1" + (" 0" * 13 + f" {start}" if start is not None else "") + "\n")
    (d / "comm").write_text(comm + "\n")
    (d / "cmdline").write_bytes("".join(a + "\0" for a in cmdline).encode())
    (d / "environ").write_bytes("".join(f"{k}={v}\0" for k, v in (environ or {}).items()).encode())
    if "environ" in unreadable:   # D-187 的 ommd：environ 也讀不到
        (d / "environ").unlink()
    for name, target in (("cwd", cwd), ("exe", exe)):
        if name in unreadable:
            (d / name).write_text("not a link")
        elif target:
            os.symlink(target, d / name)
    return d


def register(home, pid, start, *paths, text=None):
    """在 <home> 寫入 ommd 的登記檔（ommd_active.py 的格式；text＝直接指定內容）。"""
    d = pathlib.Path(home) / ".local/state/oh-my-moda/active"
    d.mkdir(parents=True, exist_ok=True)
    (d / str(pid)).write_text(text if text is not None else "".join(f"{start}\t{p}\n" for p in paths))
    return d
