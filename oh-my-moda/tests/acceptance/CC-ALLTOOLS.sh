#!/usr/bin/env bash
# 驗收腳本 CC-ALLTOOLS（REQ-250 AC-250-R04，2026-12-20 修訂）。用法：bash <本檔> <沙盒路徑> <執行檔>
# 以 127.0.0.1 stub 實跑 -p --output-format stream-json，比對 init 的 tools、送給模型的工具清單、結束碼與錯誤輸出。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" CC-ALLTOOLS <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def case(i, value, want):
    c = Case("t" + i, env={"OMMD_TRUST_WORKSPACE": "1"})
    c.run("--tools", value, "-p", "--output-format", "stream-json", "--verbose", "hello")
    init = None
    for l in c.out.splitlines():
        try:
            j = json.loads(l)
        except ValueError:
            continue
        if isinstance(j, dict) and j.get("subtype") == "init":
            init = j.get("tools")
    sent = c.reqs[0]["tools"] if c.reqs else None
    low = lambda x: None if x is None else sorted(str(t).lower() for t in x)
    # 錯誤輸出：點名 --tools 或未知名稱、或 error 開頭的行（與本項無關的 scratchpad 等警告不算）
    err = [l for l in c.err.splitlines() if re.search(r"--tools|bogus|unknown tool|未知工具|^error", l, re.I)]
    check(i, c.rc == 0 and low(init) == want and low(sent) == want and not err,
          "--tools %r：結束碼=%s、init tools=%s、送模型的工具=%s、錯誤輸出=%s（應為 0、%s、%s、沒有）" % (value, c.rc, init, sent, err or "沒有", want, want))


par([lambda: case("1", "", []), lambda: case("2", "Bogus", []), lambda: case("3", "Read,Bogus", ["read"])], 3)
for i, m in (("4", "AC-250-R01 總表列齊 9 種內建工具（讀 REQ-250，見驗收檔）"), ("5", "AC-250-R02 每個缺口都有 FR 與 AC（讀 REQ-250，見驗收檔）"), ("6", "AC-250-R03 預設註冊的工具（見驗收檔）"),
             ("7", "AC-250-R05 互動模式與 -p 一致（見驗收檔）"), ("8", "AC-250-R06 六件套行為對齊（見驗收檔）")):
    print("SKIP %s %s" % (i, m))
finish()
PY
