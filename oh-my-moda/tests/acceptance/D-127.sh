#!/usr/bin/env bash
# 驗收腳本 D-127（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-062-background-session-commands.md，AC-062-05；FR-062-06、FR-036-08）。
#   用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：頂層 `ommd respawn --all`。模型是 127.0.0.1 stub（提示含 SLOW 時延遲 30 秒，讓會話維持 running）。
#   不呼叫 rm（本腳本不涉及刪除）。HOME 隔離在沙盒內。約 60 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-127-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" D-127 <<'PY'
import glob, hashlib, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def answer(r):
    if "SLOW" in r["last"]:
        time.sleep(30)
    return {"text": "REPLY-MARK"}


def cmd(c, *a, t=25):
    """執行子命令，輸出寫到檔案（背景會話會握住管線）。回傳（結束碼、輸出）。"""
    p = "%s/out-%d.txt" % (c.d, time.time_ns())
    with open(p, "wb") as f:
        rc = subprocess.run(["timeout", str(t), BIN, *a], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.STDOUT).returncode
    return rc, open(p, encoding="utf-8", errors="replace").read()


def bg(c, prompt):
    rc, out = cmd(c, "--bg", prompt)
    m = re.search(r"backgrounded · ([0-9a-f]{8})", out)
    return m[1] if rc == 0 and m else None


def agents(c):
    """{ID: (狀態, PID)}"""
    rc, out = cmd(c, "agents")
    return {m[1]: (m[2], m[3]) for m in re.finditer(r"^- ID: (\S+) .*?Status: (\S+)\s+PID: (\S+)", out, re.M)}


def until(f, t=20):
    end = time.time() + t
    while True:
        v = f()
        if v or time.time() > end:
            return v
        time.sleep(0.4)


def snap(c, sid):
    """含會話 ID 的檔案內容雜湊（已停止者的紀錄是否被改動）。"""
    h = {}
    for f in glob.glob(c.home + "/**/*", recursive=True):
        if os.path.isfile(f):
            try:
                s = open(f, "rb").read()
            except OSError:
                continue
            if sid.encode() in s or sid in os.path.basename(f):
                h[f] = hashlib.sha256(s).hexdigest()
    return h


c = Case("a", answer, env={"OMMD_TRUST_WORKSPACE": "1"})
i2, i4, i1 = bg(c, "SLOW two"), bg(c, "SLOW four"), bg(c, "SLOW one")
if not (i1 and i2 and i4):
    check("setup", False, "--bg 沒有印出會話 ID：%s %s %s；其餘條件無法驗" % (i2, i4, i1))
    finish()
cmd(c, "stop", i1)
b = until(lambda: (lambda s: s if s.get(i2, ("",))[0] == "running" and s.get(i4, ("",))[0] == "running" and s.get(i1, ("",))[0] == "stopped" else None)(agents(c)))
b = b or agents(c)
s1_before = snap(c, i1)

# AC-062-05 (1)：兩個執行中、一個已停止 → respawn --all 結束碼 0；執行中的兩個換新行程；已停止者狀態與紀錄不變
rc, out = cmd(c, "respawn", "--all")
a = agents(c)
changed = all(i in a and a[i][0] == "running" and a[i][1] not in ("-", "") and a[i][1] != b.get(i, ("", ""))[1] for i in (i2, i4))
s1_after = snap(c, i1)
check("1", rc == 0 and changed and a.get(i1) == b.get(i1) and s1_before == s1_after and b.get(i1, ("",))[0] == "stopped",
      "respawn --all rc=%s；執行中 %s→%s、%s→%s；已停止 %s：狀態 %s→%s，紀錄雜湊相同=%s；輸出：%s"
      % (rc, i2, b.get(i2), i4, b.get(i4), i1, b.get(i1), a.get(i1), s1_before == s1_after, one(out, 160)))

# AC-062-05 (2)：respawn --all <id> → 結束碼 2，沒有會話被重啟（不是因為沒有 --all 選項）
b2 = agents(c)
rc, out = cmd(c, "respawn", "--all", i2)
check("2", rc == 2 and "unexpected argument '--all'" not in out and agents(c) == b2,
      "respawn --all <id> rc=%s（應為 2）；會話狀態不變=%s；輸出：%s" % (rc, agents(c) == b2, one(out, 160)))

# AC-062-05 (3)：只剩已停止者 → 印出沒有執行中的會話，結束碼 0，不更動
for i, (st, _) in agents(c).items():
    if st != "stopped":
        cmd(c, "stop", i)
b3 = until(lambda: (lambda s: s if all(v[0] == "stopped" for v in s.values()) and s else None)(agents(c))) or agents(c)
s1_before3 = snap(c, i1)
rc, out = cmd(c, "respawn", "--all")
check("3", rc == 0 and "No running background sessions to respawn" in out and agents(c) == b3 and snap(c, i1) == s1_before3,
      "只剩已停止者時 respawn --all rc=%s（應為 0）；輸出：%s；狀態不變=%s" % (rc, one(out, 160), agents(c) == b3))
finish()
PY
