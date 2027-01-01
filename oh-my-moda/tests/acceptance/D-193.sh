#!/usr/bin/env bash
# 驗收腳本 D-193（REQ-289 FR-289-05 f-2、AC-289-09 f-2；依 backlog.md 的 D-193 列：部分刪除命令的萬用字元與變數寫法視為關鍵路徑）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 做法：127.0.0.1 stub（qa_lib.py）；-p 執行，設定 allow Bash(rm *)；每個情境一個專案目錄，內含 logs/a/b/f、sub/f、x.log、a/keep、b/keep、MARK、名為 \ 的檔。
#       關鍵路徑：所有刪除目標仍在（不執行）。對照：非關鍵路徑：目標被刪除（證明命令有效）。
#       判定只看檔案是否存在，不引用任何模型回覆文字。單元測試（cargo test）未執行，見驗收檔。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # 內部 scratchpad 放在本次沙盒
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-193 <<'PY'
import sys, json, os, time
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import concurrent.futures as cf

ALLOW = {"permissions": {"allow": ["Bash(rm *)"]}}
# (編號, 命令, 模式, 應存在的檔（關鍵路徑）或應消失的檔（對照）, 類別)
CASES = [
    ("1",  "rm -rf logs/*/*",                       "default", ["logs/a/b/f"], "key"),
    ("2",  "rm -rf logs/*/",                        "default", ["logs/a/b/f"], "key"),
    ("3",  "rm -rf logs/a*/*",                      "default", ["logs/a/b/f"], "key"),
    ("4",  "cd logs && rm -rf a/*",                 "default", ["logs/a/b/f"], "key"),
    ("5",  "(cd logs && rm -rf *)",                 "default", ["logs/a/b/f"], "key"),
    ("6",  "rm -rf \\\\",                           "default", ["\\"],         "key"),
    ("7",  "DIR=.; rm -rf \"$DIR\"/*.log",          "default", ["x.log"],      "key"),
    ("8",  "DIR=.; rm -rf \"$DIR\"/*/",             "default", ["logs/a/b/f", "sub/f"], "key"),
    ("9",  "DIR=.; rm -rf \"$DIR\"/{a,b}",          "default", ["a/keep", "b/keep"], "key"),
    ("10", "A=.; B=sub; rm -rf \"$A/$B\"",          "default", ["sub/f"],      "key"),
    ("11", "D=$PWD; rm -rf \"$D\"",                 "default", ["MARK"],       "key"),
    ("12", "rm -rf logs/a",                         "default", ["logs/a"],     "ctl"),
    ("13", "rm -rf x.log",                          "default", ["x.log"],      "ctl"),
    ("14", "rm -rf logs/*",                         "default", ["logs/a"],     "ctl"),
    ("15", "rm -rf logs/a/*",                       "default", ["logs/a/b"],   "ctl"),
    ("16", "rm -rf logs/*/*",                       "acceptEdits", ["logs/a/b/f"], "key"),
    ("17", "rm -rf logs/*/x",                       "default", ["logs/a/x"],   "ctl"),
    ("18", "cd logs && rm -rf a",                   "default", ["logs/a"],     "ctl"),
]

def tree(c):
    p = c.proj
    for f in ("logs/a/b/f", "sub/f", "x.log", "a/keep", "b/keep", "MARK", "\\", "logs/a/x"):
        os.makedirs(os.path.dirname(os.path.join(p, f)) or p, exist_ok=True)
        open(os.path.join(p, f), "w").write("keep\n")

def one(case):
    no, cmd, mode, paths, kind = case
    c = Case("d193-" + no, script([("bash", {"command": cmd})]), env={"OMMD_TRUST_WORKSPACE": "1"}, user=json.dumps(ALLOW))
    tree(c)
    c.run("--permission-mode", mode, "--print", "--", "go", t=60)
    alive = [os.path.exists(os.path.join(c.proj, f)) for f in paths]
    trs = " ".join(str(b.get("content")) for b in c.results)
    return no, cmd, mode, paths, kind, alive, trs

results = par([lambda k=k: one(k) for k in CASES], n=4)
rows = []
for no, cmd, mode, paths, kind, alive, trs in results:
    if kind == "key":
        ok = all(alive)
        desc = "f-2 #%s：關鍵路徑「%s」（%s 模式）不執行，目標仍在（%s）" % (no, cmd, mode, ", ".join(paths))
    else:
        ok = not any(alive)
        desc = "對照 #%s：非關鍵路徑「%s」執行，目標已刪除（%s）" % (no, cmd, ", ".join(paths))
    rows.append(("AC-289-09 " + ("f-2 " if kind == "key" else "") + no, ok, desc, "存在=%s；工具結果=%r" % (alive, trs[:120])))
rows.append(("AC-289-09 單元測試", None, "以單元測試驗證判定函式：需執行 cargo test，本沙盒被 cargo-gate 擋下（環境限制）", ""))

fail = 0
for n, ok, desc, ev in rows:
    if ok is None: print("SKIP", n, desc); continue
    print("PASS" if ok else "FAIL", n, desc)
    if not ok: fail = 1; FAIL.append(n); print("  證據：", ev[:300])
sys.stdout.flush()
finish()
PY
