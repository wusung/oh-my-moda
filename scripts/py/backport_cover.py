#!/usr/bin/env -S python3 -I
"""backport 分支取代本線 revert（release.sh line_state 一行呼叫；2026-12-18 v0.7.0-rc.1 SA-070 事件）。

背景：計畫排除的任務合併在本線要 revert（REVS）。revert 衝突時 triage 以 backport-register.sh 開
<TaskID>-backport-v<X.Y.Z>，swe 在分支上做好（解完衝突的）revert 並 --seal。舊版 release.sh 只讓 backport
取代待 cherry-pick 的合併（PICKS），排除任務的合併不在 PICKS → backport 被略過、原 revert 照跑、同樣衝突。

用法（stdin＝release.sh 的 REVS 行「<本線承載 commit> <標籤> <main 合併> <原因>」，空行略過）：
  backport_cover.py --root <repo> cover <鍵> <登記時 main>
      印一行：該 backport 取代的 revert，每項「-<main 合併 40 位>」以空白分隔（沒有＝空行）。
      鍵＝TaskID → 標籤等於鍵；鍵＝main 合併 sha（7～40 位）→ main 合併以它開頭。且 main 合併須是登記時 main 的祖先
      （登記之後才合入 main 的同任務合併不算，與 PICKS 的取代規則相同）。
  backport_cover.py keep -- <-<main 合併>…>（「--」：token 以 - 開頭）
      印未被取代的 REVS 行（原樣、原順序）。
release.sh 把 cover 的輸出接在 PICKS 的 backport 項目尾端（「branch <分支> <鍵> <head> <涵蓋的 main 合併…> -<被取代的 revert…>」）；
apply_items 合併 backport 時，「-」項從合併清單（NEWM）移除，合併訊息記 `This reverts commit <承載>`（_replay 推算一致）。
"""
import argparse
import re
import subprocess
import sys

SHA_KEY = re.compile(r"^[0-9a-f]{7,40}$")


def rev_rows(text):
    """REVS 行 → [(原行, 標籤, main 合併)]；欄位不足的行略過。"""
    rows = []
    for line in text.splitlines():
        f = line.split()
        if len(f) >= 3:
            rows.append((line, f[1], f[2]))
    return rows


def key_matches(key, lab, merge):
    return merge.startswith(key) if SHA_KEY.match(key) else lab == key


def is_ancestor(root, a, b):
    r = subprocess.run(["git", "-C", root, "merge-base", "--is-ancestor", a, b],
                       stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return r.returncode == 0


def cover(root, key, tip, text):
    out = []
    for _line, lab, merge in rev_rows(text):
        if key_matches(key, lab, merge) and merge not in out and is_ancestor(root, merge, tip):
            out.append(merge)
    return ["-" + m for m in out]


def keep(tokens, text):
    drop = {t.lstrip("-") for t in tokens}
    return [line for line, _lab, merge in rev_rows(text) if merge not in drop]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=".")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("cover")
    c.add_argument("key")
    c.add_argument("tip")
    k = sub.add_parser("keep")
    k.add_argument("tokens", nargs="*")
    a = ap.parse_args(argv)
    text = sys.stdin.read()
    if a.cmd == "cover":
        print(" ".join(cover(a.root, a.key, a.tip, text)))
    else:
        for line in keep(a.tokens, text):
            print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
