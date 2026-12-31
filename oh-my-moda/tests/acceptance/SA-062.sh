#!/usr/bin/env bash
# 驗收腳本 SA-062（REQ-062-background-session-commands.md，AC-062-01～06）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-23 改寫：舊版呼叫不存在的 `ommd session agents` 並以假 ID 往下測。改用頂層 agents／attach／logs／stop／rm／respawn 與 `--bg` 印出的 ID，
#   模型是 127.0.0.1 stub（提示含 SLOW 時延遲 30 秒，讓會話維持 running）。約 15 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
exec python3 -I - "$SB" "$BIN" "$HERE" SA-062 <<'PY'
import glob, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def answer(r):
    if "SLOW" in r["last"]:
        time.sleep(30)
    return {"text": "REPLY-MARK"}


def cmd(c, *a, t=20):
    """執行一個子命令；輸出寫到檔案，避免背景會話握住管線而等到它結束。回傳（結束碼、輸出）。"""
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
    c.agents_rc = rc
    return {m[1]: (m[2], m[3]) for m in re.finditer(r"^- ID: (\S+) .*?Status: (\S+)\s+PID: (\S+)", out, re.M)}


def until(f, t=15):
    end = time.time() + t
    while True:
        v = f()
        if v or time.time() > end:
            return v
        time.sleep(0.4)


c = Case("a", answer, env={"OMMD_TRUST_WORKSPACE": "1"})
i1, i2 = bg(c, "SLOW one"), bg(c, "SLOW two")
if not (i1 and i2):
    check("1", False, "--bg 沒有印出會話 ID：%s、%s；其餘條件無法驗" % (i1, i2))
    finish()
st = agents(c)
check("1", c.agents_rc == 0 and all(st.get(i, ("",))[0] == "running" for i in (i1, i2)), "agents 列出 %s、%s 且為 running：rc=%s %s" % (i1, i2, c.agents_rc, st))

# 2 執行中的會話：logs 有它的終端輸出，之後仍在執行、行程不變；2b 已回覆的會話：logs 含模型回覆
out = until(lambda: (lambda r: r if r[0] == 0 and "Welcome to" in r[1] else None)(cmd(c, "logs", i1))) or cmd(c, "logs", i1)
now = agents(c)
check("2", out[0] == 0 and "Welcome to" in out[1] and now.get(i1) == st.get(i1), "logs %s rc=%s，含終端輸出=%s；前後狀態 %s→%s" % (i1, out[0], "Welcome to" in out[1], st.get(i1), now.get(i1)))
i3 = bg(c, "QUICK three")
out = until(lambda: (lambda r: r if "REPLY-MARK" in r[1] else None)(cmd(c, "logs", i3))) or cmd(c, "logs", i3)
check("2b", out[0] == 0 and "REPLY-MARK" in out[1], "logs %s rc=%s，含該會話收到的模型回覆=%s" % (i3, out[0], "REPLY-MARK" in out[1]))

# 3 stop → stopped；attach 重新接回
rc, out = cmd(c, "stop", i1)
now = agents(c)
check("3a", rc == 0 and now.get(i1, ("",))[0] == "stopped", "stop rc=%s；agents 狀態=%s" % (rc, now.get(i1)))
rc, out = cmd(c, "attach", i1)
check("3b", rc == 0 and "not found" not in out, "attach 已停止的會話 rc=%s：%s" % (rc, one(out, 200)))

# 5 respawn --all：先做，才有兩個執行中＋一個已停止（D-127）
i4 = bg(c, "SLOW four")
cmd(c, "stop", i1)
b = agents(c)
run = [i for i in (i2, i4) if b.get(i, ("",))[0] == "running"]
rc, out = cmd(c, "respawn", "--all")
a = agents(c)
check("5a", rc == 0 and len(run) == 2 and all(a[i][1] not in ("-", b[i][1]) for i in run if i in a) and all(i in a for i in run) and a.get(i1) == b.get(i1) and b[i1][0] == "stopped",
      "respawn --all rc=%s：執行中 %s 換行程 %s→%s；已停止者 %s→%s；輸出「%s」" % (rc, run, [b[i] for i in run], [a.get(i) for i in run], b.get(i1), a.get(i1), one(out, 200)))
b = agents(c)
rc, out = cmd(c, "respawn", "--all", i2)
check("5b", rc == 2 and "unexpected argument '--all'" not in out and agents(c) == b, "respawn --all <id> rc=%s（應為 2，且不是因為沒有 --all 選項）、沒有會話被重啟：%s" % (rc, one(out, 200)))
for i, (s, _) in agents(c).items():
    if s != "stopped":
        cmd(c, "stop", i)
b = agents(c)
rc, out = cmd(c, "respawn", "--all")
check("5c", rc == 0 and "No running background sessions to respawn" in out and agents(c) == b, "沒有執行中的會話時 respawn --all rc=%s：%s" % (rc, one(out, 200)))

# 4 rm 已停止的會話 → 不再列出；以短 ID 續接；對話記錄保留（以會話 UUID 續接時，請求含先前的提示）
sess = {f: open(f, encoding="utf-8", errors="replace").read() for f in glob.glob(c.home + "/.moda/sessions/*.json*")}
uuid = next((os.path.basename(f).split(".")[0] for f, s in sess.items() if "QUICK three" in s), None)
rc, out = cmd(c, "rm", i3)
check("4a", rc == 0 and i3 not in agents(c), "rm %s rc=%s；agents 仍列出=%s" % (i3, rc, i3 in agents(c)))
rc, out = cmd(c, "--resume", i3, "-p", "AFTER-RM")
check("4b", rc == 0 and "REPLY-MARK" in out, "--resume <短 ID> rc=%s：%s" % (rc, one(out, 200)))
n = len(c.reqs)
rc, out = cmd(c, "--resume", uuid or "none", "-p", "AFTER-RM-UUID")
body = json.dumps([r["req"]["messages"] for r in c.reqs[n:]], ensure_ascii=False)
check("4c", rc == 0 and "QUICK three" in body, "rm 後以會話 UUID %s 續接 rc=%s，請求含先前的提示=%s" % (uuid, rc, "QUICK three" in body))

# 6 不存在的 ID：明確錯誤、非零
r = {k: cmd(c, k, "nonexistent-id") for k in ("attach", "logs", "stop", "rm")}
check("6", all(v[0] != 0 and "nonexistent-id" in v[1] and "not found" in v[1] for v in r.values()), "不存在的 ID：%s" % {k: (v[0], one(v[1], 80)) for k, v in r.items()})
finish()
PY
