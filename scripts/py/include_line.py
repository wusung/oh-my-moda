#!/usr/bin/env -S python3 -I
"""任務改歸較新的線：合併全部以 sha 納入到較新的線、且原屬的線沒有出貨這些合併（release.sh load_lines 一行呼叫；只用標準庫）。

背景（2026-12-23 RELEASE-include-line）：D-077 的合併 #559 在凍結線 v0.10.0 的切點內（切點紀錄「# tasks」列了 D-077），
  但被計畫排除、v0.10.0-rc.1 已 revert。取消排除並以 `**納入：** 84b5ab1c309e@0.11.0` 把合併歸到開放線後，
  release.sh 不再挑它進 v0.10.0（sha 納入優先，較舊的線不挑），「本線任務」卻仍列 D-077（任務歸屬只看切點紀錄／rc 報告），
  出版報告與正式版條件會把沒出貨的任務算成本線任務。

規則：任務 t 原屬待正式線 v（OWNER），且
  ① t 在 main 上至少有一個任務合併，每一個都以 sha 納入（**納入：** <sha>@<版號>）到比 v 新的版號；
  ② v 的最新 rc 合併清單（manifest）不含其中任何一個（v 沒有 rc＝只有切點：rc.1 會把不屬本線的合併 revert，視為不含）
  → t 改歸這些版號中最舊的一個；該版號不是待正式線（開放線或更新的版號）→ 取消歸屬（release.sh 歸開放線）。
  合併是否歸該線仍由 sha 納入決定（release.sh line_state），本程式只調整「本線任務」歸屬。

用法：include_line.py "<待正式線版號…>"
  stdin 每行一筆：`own <TaskID> <X.Y.Z>`、`merge <main 合併> <TaskID>`、`incl <main 合併> <X.Y.Z>`、`has <X.Y.Z> <main 合併>`（該線最新 rc 合併清單）
輸出：每個改歸的任務一行 `<TaskID> <X.Y.Z>`，取消歸屬為 `<TaskID> -`；沒有改動不印。exit 0；參數錯 exit 2。
"""
import sys


def vkey(v):
    return tuple(int(x) for x in v.split("."))


def reassign(pending, own, merges, incl, has):
    """own：{task: ver}；merges：{task: [c…]}；incl：{c: ver}；has：{ver: set(c)} → [(task, newver 或 '-')]"""
    out = []
    for t in sorted(own):
        v, cs = own[t], merges.get(t, [])
        if not cs or any(c not in incl or vkey(incl[c]) <= vkey(v) for c in cs):
            continue
        if any(c in has.get(v, ()) for c in cs):
            continue
        nv = min((incl[c] for c in cs), key=vkey)
        out.append((t, nv if nv in pending else "-"))
    return out


def parse(lines):
    own, merges, incl, has = {}, {}, {}, {}
    for line in lines:
        f = line.split()
        if len(f) != 3:
            continue
        k, a, b = f
        if k == "own":
            own[a] = b
        elif k == "merge":
            merges.setdefault(b, []).append(a)
        elif k == "incl":
            incl[a] = b
        elif k == "has":
            has.setdefault(a, set()).add(b)
    return own, merges, incl, has


def main(argv):
    if len(argv) != 2:
        print("用法：include_line.py \"<待正式線版號…>\"（stdin 見檔頭）", file=sys.stderr)
        return 2
    pending = set(argv[1].split())
    for t, nv in reassign(pending, *parse(sys.stdin)):
        print(t, nv)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
