#!/usr/bin/env bash
# D-339 黑箱驗收：互動 /config 不顯示金鑰、HTTP 標頭值、網址中的帳號密碼與查詢字串
# （REQ-296 AC-296-11、FR-296-02；docs/usage.md「/config 顯示目前生效的設定」）。
# 本機 stub 模型、假 HOME、執行時隨機產生的假值，不讀真實憑證。用法：D-339.sh <沙盒> [ommd]
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-339 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def fake(label):
    return "%s%s" % (label, os.urandom(8).hex())


def flat(s):
    s = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)", "", s)
    return re.sub(r"[\x00-\x20]+", "", s)


def show(tag, settings):
    """開互動會話、輸入 /config，回傳 (整段畫面＋原始輸出（去控制碼與空白）, Case)。視窗 200x2000，避免捲出畫面。"""
    c = Case(tag, model=None, endpoint=False, env={"OMMD_TRUST_WORKSPACE": "1"}, user=settings)
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", "timeout", "90", BIN])
    raw = c.d + "/raw.log"
    c.tm("new-session", "-d", "-s", tag, "-x", "200", "-y", "2000", "-c", c.proj, cmd, ";",
         "set-option", "-g", "remain-on-exit", "on", ";", "pipe-pane", "-o", "-t", tag, "cat >> " + shlex.quote(raw))
    up = c.wait(PROMPT, 30)
    c.key("/config")
    shown = c.wait("X-D339-Header", 20)
    time.sleep(2)
    screen = c.screen()
    c.key("D339 hi")       # 送一個一般提示詞：證明設定中的假金鑰確實生效
    end = time.time() + 20
    while time.time() < end and not c.reqs:
        time.sleep(0.2)
    time.sleep(1)
    c.key("/exit")
    time.sleep(1)
    whole = flat(screen) + "\n" + flat(open(raw, errors="replace").read() if os.path.exists(raw) else "")
    check(tag + "-0", up and shown, "輸入列出現=%s、/config 輸出出現=%s" % (up, shown))
    return whole, c


def settings_for(tag, v, extra=False):
    s = {
        "model": {"name": v["name"], "endpoint": "http://%s:%s@127.0.0.1:%d/%s/v1" % (v["muser"], v["mpw"], PORT, tag), "api_key": v["key"]},
        "hooks": {"Stop": [{"hooks": [
            {"type": "http", "url": "http://%s:%s@127.0.0.1:9/hookpath?t=%s" % (v["huser"], v["hpw"], v["hq"]), "headers": {"X-D339-Header": v["hdr"]}},
            {"type": "command", "command": "true %s" % v["cmdmark"]},
        ]}]},
    }
    if extra:
        s["providers"] = {"d339prov": {"baseURL": "http://%s:%s@127.0.0.1:9/provpath/v1?t=%s" % (v["puser"], v["ppw"], v["pq"]), "apiKey": v["pkey"]}}
        s["env"] = {"D339_SERVICE_API_KEY": v["envkey"]}
    return s


V = {k: fake(k.upper()) for k in ("muser", "mpw", "key", "huser", "hpw", "hq", "hdr", "cmdmark", "puser", "ppw", "pq", "pkey", "envkey")}
V["name"] = "moda-d339-name"
MODELS.append(V["name"])

whole, c = show("d339main", settings_for("d339main", V))
for i, k, label in (("1", "key", "model.api_key"), ("2", "hdr", "HTTP hook 標頭值"), ("3a", "mpw", "端點網址密碼"), ("3b", "muser", "端點網址帳號"),
                    ("3c", "hpw", "hook 網址密碼"), ("3d", "huser", "hook 網址帳號"), ("3e", "hq", "hook 網址查詢字串")):
    check(i, V[k] not in whole, "%s 不出現於畫面與原始輸出（出現=%s）" % (label, V[k] in whole))
check("4a", V["name"] in whole, "對照：模型名稱照常顯示")
check("4b", "X-D339-Header" in whole and "hookpath" in whole, "對照：標頭名稱與 hook 網址路徑照常顯示")
check("4c", V["cmdmark"] in whole, "對照（同一偵測方式，值放在非機密欄位 command）：找得到")
check("4d", "<secret>" in whole, "金鑰顯示為 <secret>（docs/usage.md）")
keys = [r["key"] for r in c.reqs]
check("5", V["key"] in keys, "對照：假 api_key 確實是生效設定（stub 收到的金鑰相符=%s，請求 %d 次）" % (V["key"] in keys, len(keys)))

whole, c = show("d339extra", settings_for("d339extra", V, extra=True))
check("6a", V["pkey"] not in whole, "providers.<id>.apiKey 不出現（出現=%s）" % (V["pkey"] in whole))
for i, k, label in (("6b", "ppw", "providers 網址密碼"), ("6c", "puser", "providers 網址帳號"), ("6d", "pq", "providers 網址查詢字串")):
    check(i, V[k] not in whole, "%s 不出現（出現=%s）" % (label, V[k] in whole))
check("6e", "d339prov" in whole and "網址不得包含帳號密碼" in whole, "對照：帶帳密的 baseURL 被停用並印出原因（畫面含供應商名稱與原因），該訊息不含網址值")
info("7", "settings 的 env：值出現=%s、鍵名出現=%s（/config 不列出 env 區段時，值未出現不能當作遮蔽證據）" % (V["envkey"] in whole, "D339_SERVICE_API_KEY" in whole))

s3 = settings_for("d339query", V)
s3["providers"] = {"d339q": {"baseURL": "http://127.0.0.1:9/provpath/v1?t=%s" % V["pq"], "apiKey": V["pkey"]}}
whole, c = show("d339query", s3)
check("8a", V["pq"] not in whole, "帶查詢字串（會被停用）的供應商：baseURL 查詢字串不出現（出現=%s）" % (V["pq"] in whole))
check("8b", V["pkey"] not in whole, "帶查詢字串（會被停用）的供應商：apiKey 不出現（出現=%s）" % (V["pkey"] in whole))
check("8c", "d339q" in whole and "網址不得包含查詢字串" in whole, "對照：帶查詢字串的 baseURL 被停用並印出原因（畫面含供應商名稱與原因），該訊息不含網址值")

V["mq"] = fake("MQ")
s4 = settings_for("d339clean", V)
s4["model"]["endpoint"] = "http://127.0.0.1:%d/d339clean/v1?t=%s" % (PORT, V["mq"])
s4["providers"] = {"d339ok": {"baseURL": "http://127.0.0.1:9/provpath/v1", "apiKey": V["pkey"]}}
whole, c = show("d339clean", s4)
check("9a", V["pkey"] not in whole, "啟用中的供應商：apiKey 不出現（出現=%s）" % (V["pkey"] in whole))
check("9b", "d339ok" in whole and "provpath" in whole, "對照：啟用中的供應商名稱與網址路徑照常顯示（名稱=%s、路徑=%s）" % ("d339ok" in whole, "provpath" in whole))
check("9c", V["mq"] not in whole and "d339clean/v1" in whole, "端點網址查詢字串不出現（出現=%s）；對照：同一網址的路徑照常顯示（%s）" % (V["mq"] in whole, "d339clean/v1" in whole))
finish()
PY
