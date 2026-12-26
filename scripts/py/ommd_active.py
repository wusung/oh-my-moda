#!/usr/bin/env -S python3 -I
"""ommd 行程登記讀取（D-187）：回報仍存活、且 pid_start 相符的 ommd 工作目錄與執行檔路徑。

起因：D-187 讓 ommd 不可被其他行程讀 `/proc/<pid>/{cwd,exe,fd}`，清理腳本不再能靠它判斷目錄使用中。
登記由 Rust 端 `crates/oh-my-moda-cli/src/active_registry.rs` 寫入：`$HOME/.local/state/oh-my-moda/active/<pid>`，
內容每列 `<pid_start>\\t<路徑>\\n`（同一 pid_start）：啟動時的 cwd、exe，以及執行期間進入過的目錄。fd（開啟檔案）不登記，不在保護範圍內（已知限制）。

判定：登記的 pid 在 `<proc>/<pid>/stat` 可讀，且第 22 欄（starttime）與 `pid_start` 相符 → 該登記的 cwd 與 exe 視為使用中；
  pid 已不存在或 starttime 不符（pid 被重用）→ 不回報（呼叫端照舊判斷）。
失敗關閉：登記目錄存在但讀不到、登記檔名不是 pid、行程仍在而內容格式錯誤（列數為 0、列內容不符、同檔 pid_start 不一致）→ 退出碼 1，呼叫端必須不刪除。登記目錄不存在 → 沒有登記（不是錯誤）。

用法：python3 -I scripts/py/ommd_active.py paths   → stdout 每行一個路徑（bytes 原樣輸出，cwd 與 exe），exit 0；失敗 → stderr 一行原因，exit 1
環境（測試用）：HOME（登記位於 $HOME/.local/state/oh-my-moda/active）、OMMD_ACTIVE_PROC（行程根目錄，預設 /proc）。
"""
import os
import re
import sys
from pathlib import Path


class RegistryError(Exception):
    pass


ROW = re.compile(rb"(\d+)\t(/[^\n]+)\Z")


def registry_dir(home=None):
    """同 Rust active_registry::dir：${XDG_STATE_HOME:-$HOME/.local/state}/oh-my-moda/active（非絕對路徑的 XDG_STATE_HOME 忽略）。
    home 有給時（測試）一律以 home/.local/state 為準。"""
    if home is None:
        xdg = os.environ.get("XDG_STATE_HOME", "")
        if xdg and os.path.isabs(xdg):
            return Path(xdg) / "oh-my-moda/active"
        home = os.environ.get("HOME", "")
    if not home:
        raise RegistryError("沒有 HOME 與 XDG_STATE_HOME，無法定位登記目錄")
    return Path(home) / ".local/state/oh-my-moda/active"


def start_time(pid, proc):
    """`<proc>/<pid>/stat` 第 22 欄 → int；讀不到（行程已不存在）或格式不符 → None。"""
    try:
        with open(f"{proc}/{pid}/stat", "rb") as f:
            raw = f.read().decode("utf-8", "replace")
    except OSError:
        return None
    try:
        return int(raw.rpartition(")")[2].split()[19])
    except (IndexError, ValueError):
        return None


def read_entry(d, name):
    """→ (pid_start, [路徑 bytes…])。讀不到或格式錯誤 → RegistryError。"""
    try:
        data = (d / name).read_bytes()
    except OSError as e:
        raise RegistryError(f"登記檔 {name} 讀不到（{e.__class__.__name__}）") from e
    rows = data.split(b"\n")
    if rows[-1] != b"" or len(rows) < 2:
        raise RegistryError(f"登記檔 {name} 格式錯誤")
    starts, paths = set(), []
    for row in rows[:-1]:
        m = ROW.match(row)
        if not m:
            raise RegistryError(f"登記檔 {name} 格式錯誤")
        starts.add(int(m.group(1)))
        paths.append(m.group(2))
    if len(starts) != 1:
        raise RegistryError(f"登記檔 {name} 的 pid_start 不一致")
    return starts.pop(), paths


def paths_of(pid, proc="/proc"):
    """→ 行程 pid 登記的路徑（str）；沒有登記或 pid_start 不符 → None。讀不到或格式錯誤 → RegistryError。"""
    d = registry_dir()
    try:
        os.stat(d / str(pid))
    except FileNotFoundError:
        return None
    except OSError as e:
        raise RegistryError(f"登記檔 {pid} 讀不到（{e.__class__.__name__}）") from e
    start, paths = read_entry(d, str(pid))
    return [os.fsdecode(p) for p in paths] if start_time(pid, proc) == start else None


def entries(home=None, proc="/proc"):
    """→ [(pid, pid_start, [路徑 bytes…])]。目錄不存在 → []；讀不到或格式錯誤 → RegistryError。
    行程已不存在的壞檔略過：它不占用任何目錄，算成錯誤會讓所有清理一直停擺（2026-12-26 開發版留下的舊格式殘檔）。"""
    d = registry_dir(home)
    try:
        names = os.listdir(d)
    except FileNotFoundError:
        return []
    except OSError as e:
        raise RegistryError(f"登記目錄 {d} 讀不到（{e.__class__.__name__}）")
    out = []
    for name in sorted(names):
        if not name.isdigit():
            raise RegistryError(f"登記檔名稱不是 pid：{name}")
        try:
            start, paths = read_entry(d, name)
        except RegistryError:
            if os.path.isdir(proc) and not os.path.lexists(f"{proc}/{name}"):
                continue
            raise
        out.append((int(name), start, paths))
    return out


def live_paths(home=None, proc="/proc"):
    """→ 仍存活且 pid_start 相符的登記路徑（cwd 與 exe，bytes 集合）。讀不到或格式錯誤 → RegistryError。"""
    out = set()
    for pid, start, paths in entries(home, proc):
        if start_time(pid, proc) == start:
            out.update(paths)
    return out


def main(argv):
    if argv[1:] != ["paths"]:
        print("用法：ommd_active.py paths", file=sys.stderr)
        return 2
    try:
        paths = live_paths(proc=os.environ.get("OMMD_ACTIVE_PROC", "/proc"))
    except RegistryError as e:
        print(f"ommd 登記：{e}", file=sys.stderr)
        return 1
    for c in sorted(paths):
        sys.stdout.buffer.write(c + b"\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
