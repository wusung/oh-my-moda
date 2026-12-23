# 驗收腳本共用（不是驗收腳本，副檔名不用 .sh 以免被回歸執行）：啟動互動模式，實際回答 .mcp.json 伺服器的核准詢問。
# 用法：. "$(dirname "${BASH_SOURCE[0]}")/mcp_ask.bash"；mcp_ask <執行檔> <要答 y 的名稱，空白分隔>
#   在目前目錄啟動，列在第 2 參數的伺服器答 y，其餘答 N，進到輸入列後 /exit。印出被詢問的伺服器名稱（JSON 陣列，已排序）。
# D-086 起核准存在使用者的 ~/.ommd.json，不看 .mcp.json 的 approved 欄位；要得到「已核准」狀態就得真的回答。
mcp_ask() {
  timeout 40 python3 -I - "$1" "${2:-}" <<'PY' 2>&1 | tail -1
import json, os, pty, re, select, subprocess, sys, time
yes = sys.argv[2].split()
m, s = pty.openpty()
p = subprocess.Popen(["timeout", "30", sys.argv[1]], stdin=s, stdout=s, stderr=s, close_fds=True, start_new_session=True); os.close(s)
raw, asked, pos, end = b"", [], 0, time.time() + 25
def plain(b):
    t = re.sub(r"\x1b\[\d+;1H", "\n", b.decode("utf-8", "replace"))   # v0.10.0 起以游標定位畫輸入列
    return re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07|\x1b[()][0-9A-B]|\x1b[=>78]|\r", "", t)
while time.time() < end and p.poll() is None:
    if select.select([m], [], [], 0.2)[0]:
        try: d = os.read(m, 65536)
        except OSError: break
        raw += d
        if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
    txt = plain(raw)
    q = re.compile(r"'([\w-]+)'[^\n]*\n.*?\[y/a/N\]: ?", re.S).search(txt, pos)
    if q:
        asked.append(q[1]); pos = q.end(); os.write(m, b"y\r" if q[1] in yes else b"N\r"); continue
    if re.search(r"\n[>❯] ", txt[pos:]): break
os.write(m, b"/exit\r")
try: p.wait(5)
except subprocess.TimeoutExpired: p.terminate()
print(json.dumps(sorted(asked)))
PY
}
