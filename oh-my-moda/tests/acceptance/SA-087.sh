#!/usr/bin/env bash
# 驗收腳本 SA-087（REQ：docs/requirements/sa/REQ-067-auto-mode-command.md，AC-067-01～05，2026-12-20 改寫後的條文）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 3 秒。
# 2026-12-23 改寫：舊版用改寫前的規則格式（label／tool 物件）與 --label bash，且沒有隔離 HOME。
#   改為字串規則、整組取代、去 ** 的前綴比對；規則寫在假 HOME 的使用者設定檔；stub 確認三個子命令都不送請求（NFR-067-01）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-087 <<'PY'
import json, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
CATS = ["allow", "environment", "hard_deny", "soft_deny"]
RULE = "Deploy Staging: running ./deploy.sh staging is allowed"
def js(c, *a):
    """執行並只把 stdout 當 JSON 解析（NFR-067-03：不得混入其他行）。"""
    c.run("auto-mode", *a)
    try: return json.loads(c.out)
    except ValueError: return None
U = lambda c: c.home + "/.ommd/settings.json"
raw = lambda c: open(U(c)).read()
n = lambda d: {k: len(v) for k, v in d.items()} if isinstance(d, dict) else d
CASES = []
def case(tag, **k): c = Case(tag, **k); CASES.append(c); return c

c = case("a1"); d = js(c, "defaults"); rd = c.rc; g = js(c, "config")
c2 = case("a1b", user={"theme": "dark"}); g2 = js(c2, "config")
check("1", rd == c.rc == c2.rc == 0 and isinstance(d, dict) and sorted(d) == CATS and any(d.values()) and g == d and g2 == d,
      "defaults rc=%s 條數=%s；config（沒有設定檔）相等=%s；config（設定檔沒有 autoMode）相等=%s" % (rd, n(d), g == d, g2 == d))
d = d or {}
info("1", "defaults 的規則型別：%s；範例 %s" % (sorted({type(r).__name__ for v in d.values() for r in v}), json.dumps((d.get("allow") or [None])[0], ensure_ascii=False)))

c = case("a2", user={"theme": "dark", "autoMode": {"allow": [RULE]}}); g = js(c, "config") or {}; e = c.err
check("2a", c.rc == 0 and g.get("allow") == [RULE] and all(g.get(k) == d.get(k) for k in CATS if k != "allow"),
      "自訂字串規則後 config.allow=%s；其餘三類同 defaults=%s；stderr「%s」" % (json.dumps(g.get("allow"), ensure_ascii=False), all(g.get(k) == d.get(k) for k in CATS if k != "allow"), one(e, 250)))
c.run("auto-mode", "reset", "-y"); r, m = c.rc, one(c.out + c.err, 160); s = json.loads(raw(c)); g = js(c, "config")
check("2b", r == 0 and g == d and s == {"theme": "dark"}, "reset -y rc=%s「%s」；config 等同 defaults=%s；設定檔剩 %s" % (r, m, g == d, s))
# 附帶：預設規則若是物件，改用同格式的自訂規則，說明覆寫機制本身是否有效（不計入 AC）
if d.get("allow") and isinstance(d["allow"][0], dict):
    o = {"label": "custom:x", "description": "x", "tool": "bash", "pattern": "echo x"}
    c = case("a2o", user={"autoMode": {"allow": [o]}}); g = js(c, "config") or {}
    info("2", "舊的物件格式規則：config.allow=%s；整組取代=%s（REQ 要求字串格式，不計入判定）" % (json.dumps(g.get("allow"), ensure_ascii=False), [x.get("label") for x in g.get("allow") or []] == ["custom:x"]))

c = case("a3"); E = {k: [] for k in CATS}
def label(l):
    g = js(c, "defaults", "--label", l); return c.rc, g
res = []
for l in ("organization", "**organization", "ORGANIZATION"):
    r, g = label(l); v = (g or {}).get("environment") or []
    res.append((r == 0 and isinstance(g, dict) and sorted(g) == CATS and len(v) == 1 and isinstance(v[0], str) and v[0].startswith("**Organization**: None configured") and not any(g[k] for k in CATS if k != "environment"),
                "%s→rc=%s %s environment=%s" % (l, r, n(g), json.dumps(v, ensure_ascii=False)[:120])))
check("3a", all(x for x, _ in res), "；".join(x for _, x in res))
# 2026-12-31 AC-067-03 前綴改中文（732684d96）；另加單一條件對照「允許閱讀」改「禁止」。
r, g = label("security discussion: 允許閱讀"); v = (g or {}).get("allow") or []
check("3b", r == 0 and isinstance(g, dict) and sorted(g) == CATS and len(v) == 1 and str(v[0]).startswith("Security Discussion: 允許閱讀") and not any(g[k] for k in CATS if k != "allow"), "security discussion: 允許閱讀→rc=%s %s allow=%s" % (r, n(g), json.dumps(v, ensure_ascii=False)[:160]))
r, g = label("security discussion: 禁止"); check("3b-對照", r == 0 and g == E, "security discussion: 禁止→rc=%s %s" % (r, g))
r, g = label("zzz-none"); check("3c", r == 0 and g == E, "zzz-none→rc=%s %s" % (r, g))
info("3", "defaults 全文含 Organization=%s、Security Discussion=%s" % tuple(x in json.dumps(d) for x in ("Organization", "Security Discussion")))

c = case("a4", user={"theme": "dark", "autoMode": {"allow": [RULE]}}); b = raw(c); c.run("auto-mode", "reset"); r, m = c.rc, one(c.out + c.err)
p = subprocess.run(["timeout", "30", BIN, "auto-mode", "reset"], input=b"y\n", cwd=c.proj, env=c.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
check("4", r != 0 and p.returncode != 0 and raw(c) == b and re.search(r"-y\b|--yes", m), "stdin 為 /dev/null：rc=%s；管線送 y：rc=%s；設定檔未變=%s；訊息「%s」" % (r, p.returncode, raw(c) == b, m))

T = '{\n   "theme" : "dark",\n "permissions": {"allow": ["Read"]}}\n'
c = case("a5"); put(U(c), T); c.run("auto-mode", "reset", "-y")
check("5", c.rc == 0 and raw(c) == T, "rc=%s 內容逐位元組相同=%s；訊息「%s」" % (c.rc, raw(c) == T, one(c.out + c.err)))
k = sum(len(x.reqs) for x in CASES); check("NFR-01", k == 0, "config／defaults／reset 期間 stub 收到 %d 個請求" % k)
finish()
PY
