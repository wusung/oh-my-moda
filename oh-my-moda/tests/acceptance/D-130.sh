#!/usr/bin/env bash
# 驗收腳本 D-130（defect，REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md；條件來源：backlog D-130 Notes）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 條件：stream-json／json／text 加 --verbose 時 stdout 只有協定內容，TRACE／DEBUG 紀錄改走 stderr；不帶 --verbose 時三種格式不變。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-130 <<'PY'
import json, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾
c = Case("d130", model="moda")
def lines(s):
    return [l for l in s.splitlines() if l.strip()]
def jl_ok(s):
    try:
        return all(isinstance(json.loads(l), dict) for l in lines(s)) and len(lines(s)) > 0
    except ValueError:
        return False
def jobj_ok(s):
    try:
        return isinstance(json.loads(s), dict)
    except ValueError:
        return False
def stderr_logs(e):
    return bool(re.search(r"TRACE|DEBUG|INFO|WARN", e))

v = c.run("--output-format", "stream-json", "--verbose", "-p", "hi")
out_sj_v, err_sj_v, rc_sj_v = v.out, v.err, v.rc
c2 = Case("d130b", model="moda").run("--output-format", "stream-json", "-p", "hi")
out_sj_nv, err_sj_nv, rc_sj_nv = c2.out, c2.err, c2.rc
check("1", rc_sj_v == 0 and jl_ok(out_sj_v) and len(lines(out_sj_v)) == len(lines(out_sj_nv)) and stderr_logs(err_sj_v) and not re.search(r"TRACE|DEBUG", out_sj_v),
      "stream-json --verbose：rc=%s；stdout %d 行全部為合法 JSON＝%s；行數與不帶 --verbose（%d 行）相同＝%s；stderr 含紀錄＝%s；stdout 不含 TRACE/DEBUG＝%s；stdout 首行=%s"
      % (rc_sj_v, len(lines(out_sj_v)), jl_ok(out_sj_v), len(lines(out_sj_nv)), len(lines(out_sj_v)) == len(lines(out_sj_nv)), stderr_logs(err_sj_v), not re.search(r"TRACE|DEBUG", out_sj_v), one(lines(out_sj_v)[:1], 160)))

j = Case("d130j", model="moda").run("--output-format", "json", "--verbose", "-p", "hi")
check("2", j.rc == 0 and jobj_ok(j.out) and not re.search(r"TRACE|DEBUG", j.out),
      "json --verbose：rc=%s；stdout 可整段 json.loads＝%s；stdout 無 TRACE/DEBUG＝%s；stdout 前 120 字=%s" % (j.rc, jobj_ok(j.out), not re.search(r"TRACE|DEBUG", j.out), one(j.out, 120)))

t = Case("d130t", model="moda").run("--output-format", "text", "--verbose", "-p", "hi")
check("3", t.rc == 0 and t.out.strip() == "STUB-DONE" and not re.search(r"TRACE|DEBUG", t.out),
      "text --verbose：rc=%s；stdout 只有模型回覆＝%s；stdout=%s" % (t.rc, t.out.strip() == "STUB-DONE", one(t.out, 160)))

tn = Case("d130tn", model="moda").run("--output-format", "text", "-p", "hi")
jn = Case("d130jn", model="moda").run("--output-format", "json", "-p", "hi")
check("4", tn.rc == 0 and tn.out.strip() == "STUB-DONE" and jn.rc == 0 and jobj_ok(jn.out) and rc_sj_nv == 0 and jl_ok(out_sj_nv),
      "不帶 --verbose：text rc=%s stdout=%s；json rc=%s 可整段解析=%s；stream-json rc=%s 每行可解析=%s" % (tn.rc, one(tn.out, 60), jn.rc, jobj_ok(jn.out), rc_sj_nv, jl_ok(out_sj_nv)))
finish()
PY
