#!/usr/bin/env bash
# 驗收腳本 D-240（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081-usage-command.md 的 FR-081-08～10、AC-081-02、06～12、18～21）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1 分鐘。沙盒不得位於 git repo 內。
# stub 回報指定用量，以 `-p --output-format json` 的 total_cost_usd、`ommd usage`、狀態列 JSON 判定。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
[ -e /etc/oh-my-moda/managed-settings.json ] && { echo "SKIP all 主機有 /etc/oh-my-moda/managed-settings.json"; exit 0; }
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-240 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
import qa_lib
from qa_lib import *

M6 = "claude-sonnet-4-6"
qa_lib.MODELS.clear()
qa_lib.MODELS.extend(["moda", M6, M6 + "-20260101", "us.anthropic.%s-20260101-v1:0" % M6, M6 + "@20260101", "claude-haiku-5-5", "my-alias", "my-alias-2", "qa-unpriced"])
USAGE = {}


def reply(h):
    path = h.path
    req = json.loads(h.rfile.read(int(h.headers.get("content-length") or 0)) or b"{}")
    tag = path.split("/")[1]
    with LOCK:
        REQS.setdefault(tag, []).append({"req": req, "results": []})
        n = len(REQS[tag])
    seq = USAGE.get(tag) or [{}]
    u = dict({"input_tokens": 0, "output_tokens": 0}, **seq[min(n - 1, len(seq) - 1)])
    if path.endswith("/chat/completions"):
        us = {"prompt_tokens": u["input_tokens"], "completion_tokens": u["output_tokens"], "total_tokens": u["input_tokens"] + u["output_tokens"]}
        if not req.get("stream"):
            return h._json({"id": "c", "object": "chat.completion", "model": "m", "usage": us, "choices": [{"index": 0, "message": {"role": "assistant", "content": "STUB-DONE"}, "finish_reason": "stop"}]})
        ch = lambda c, **k: "data: %s\n\n" % json.dumps(dict({"id": "c", "object": "chat.completion.chunk", "model": "m", "choices": c}, **k))
        h.send_response(200); h.send_header("content-type", "text/event-stream"); h.end_headers(); h.close_connection = True
        return h.wfile.write((ch([{"index": 0, "delta": {"role": "assistant", "content": "STUB-DONE"}, "finish_reason": None}]) + ch([{"index": 0, "delta": {}, "finish_reason": "stop"}]) + ch([], usage=us) + "data: [DONE]\n\n").encode())
    bash = next((t["name"] for t in req.get("tools") or [] if t["name"].lower() == "bash"), None)
    tool = n < len(seq) and bash
    blk = {"type": "tool_use", "id": "toolu_%d" % n, "name": bash, "input": {"command": "true", "description": "qa"}} if tool else {"type": "text", "text": "STUB-DONE"}
    stop = "tool_use" if tool else "end_turn"
    base = {"id": "msg_%s_%d" % (tag, n), "type": "message", "role": "assistant", "model": req.get("model"), "stop_sequence": None}
    if not req.get("stream"):
        return h._json(dict(base, content=[blk], stop_reason=stop, usage=u))
    start, delta = (dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}) if tool else ({"type": "text", "text": ""}, {"type": "text_delta", "text": "STUB-DONE"})
    h.send_response(200); h.send_header("content-type", "text/event-stream"); h.end_headers(); h.close_connection = True
    for e, d in [("message_start", {"message": dict(base, content=[], stop_reason=None, usage=dict(u, output_tokens=0))}), ("content_block_start", {"index": 0, "content_block": start}),
                 ("content_block_delta", {"index": 0, "delta": delta}), ("content_block_stop", {"index": 0}),
                 ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": u["output_tokens"]}}), ("message_stop", {})]:
        h.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())


Handler.do_POST = reply
T = 1000000
IN, OUT = {"input_tokens": T}, {"output_tokens": T}
CR = {"cache_read_input_tokens": T}
W5 = {"cache_creation_input_tokens": T, "cache_creation": {"ephemeral_5m_input_tokens": T, "ephemeral_1h_input_tokens": 0}}
W1 = {"cache_creation_input_tokens": T, "cache_creation": {"ephemeral_5m_input_tokens": 0, "ephemeral_1h_input_tokens": T}}
ALL5 = (IN, OUT, CR, W5, W1)
N = [0]
ROW = {"input": 2.4, "output": 12, "cacheRead": 0.24, "cacheWrite5m": 3, "cacheWrite1h": 4.8}
EX = {"multiplier": 0.85, "overrides": {M6: ROW}}


def run(pricing, usage, model=M6, args=(), layers=None, providers=None, git=False, mu=None):
    """一次 -p；回傳 (total_cost_usd, Case, 解析後 JSON)。usage 可為單一 dict 或每次請求一個 dict 的清單。"""
    with LOCK:
        N[0] += 1
        tag = "t%d" % N[0]
    USAGE[tag] = usage if isinstance(usage, list) else [usage]
    kw = dict(layers or {})
    if pricing is not None:
        kw["managed"] = {"modelPricing": pricing}
    if providers:
        kw["user"] = {"providers": {providers: {"baseURL": "%s/%s/v1" % (URL, tag), "apiKey": "qa-fake", "models": {"m": {}}}}}
    c = Case(tag, model=None, env={"OMMD_TRUST_WORKSPACE": "1"} if git else None, **kw)
    if git:
        subprocess.run(["timeout", "20", "git", "init", "-q", c.proj], check=True, env=c.env)
    c.run("-p", "go", "--model", model, "--output-format", "json", "--permission-mode", "bypassPermissions", *args)
    try:
        j = json.loads(c.out)
        return j.get("total_cost_usd"), c, j
    except ValueError:
        return None, c, {}


def costs(pricing, usages=ALL5, **kw):
    rs = par([(lambda u=u: run(pricing, u, **kw)) for u in usages], 5)
    return [round(r[0], 6) if r[0] is not None else None for r in rs], rs


def close(a, b):
    return len(a) == len(b) and all(x is not None and y is not None and abs(x - y) < 1e-6 for x, y in zip(a, b))


def warns(c):
    return [l for l in c.err.splitlines() if "modelPricing" in l]


# 基準（無 modelPricing）
base, brs = costs(None)
info("基準", "無 modelPricing：input／output／cacheRead／write5m／write1h 各 1M＝%s；costBasis=%s；請求數=%s" % (base, brs[0][2].get("modelUsage"), [len(r[1].reqs) for r in brs]))
check("基準", all(x and x > 0 for x in base) and all(len(r[1].reqs) == 1 for r in brs), "每次只有一個請求且各項有費用：%s" % base)

got, rs = costs(EX)
check("AC-06", close(got, [2.04, 10.2, 0.204, 2.55, 4.08]) and not any(warns(r[1]) for r in rs), "REQ 範例，五項各 1M＝%s（預期 2.04、10.20、0.204、2.55、4.08）；警告=%s" % (got, warns(rs[0][1])))
check("AC-06-basis", "managed" in json.dumps(rs[0][2].get("modelUsage")), "modelUsage=%s" % json.dumps(rs[0][2].get("modelUsage")))
got, rs = costs({"overrides": {M6: ROW}})
check("FR-08-overrides", close(got, [2.4, 12, 0.24, 3, 4.8]), "只有 overrides（不乘 1.1、不乘倍率）＝%s" % got)
got, rs = costs({"multiplier": 0.5})
check("AC-07-只有倍率", close(got, [x / 2 for x in base]) and not warns(rs[0][1]), "multiplier 0.5＝%s（基準 %s）" % (got, base))
got, rs = costs({"multiplier": 10}, (IN,))
check("FR-08-倍率上限", close(got, [base[0] * 10]) and not warns(rs[0][1]), "multiplier 10＝%s" % got)
for bad in (0, -1, 11, "x"):
    a, c, _ = run({"multiplier": bad, "overrides": {M6: ROW}}, IN)
    b, c2, _ = run({"multiplier": bad}, IN)
    w = warns(c)
    check("AC-07-%r" % bad, a is not None and close([a, b], [2.4, base[0]]) and len(w) == 1 and "multiplier" in w[0], "multiplier=%r：有 overrides＝%s（預期 2.4）、沒有＝%s（預期基準）；警告 %d 則 %s" % (bad, a, b, len(w), w[:2]))

rates = {"input": 1, "output": 2, "cacheRead": 0.1}
got, rs = costs({"overrides": {M6: dict(rates, cacheWrite=3)}}, (W5, W1))
check("AC-08-cacheWrite", close(got, [3, 3]), "只寫 cacheWrite:3 → 5m／1h＝%s" % got)
got, rs = costs({"overrides": {M6: dict(rates, cacheWrite=3, cacheWrite1h=5)}}, (W5, W1))
check("AC-08-另寫1h", close(got, [3, 5]), "另寫 cacheWrite1h:5 → 5m／1h＝%s" % got)
two = {"overrides": {M6: {k: v for k, v in ROW.items() if k != "output"}, "my-alias": ROW}}
a, c, _ = run(two, IN)
b, c2, _ = run(two, IN, model="my-alias")
w = warns(c)
check("AC-08-缺output", close([a, b], [base[0], 2.4]) and len(w) == 1 and M6 in w[0] and "output" in w[0], "缺 output 的列＝%s（預期基準 %s）、其他列＝%s（預期 2.4）；警告 %s" % (a, base[0], b, w))

K = {"overrides": {M6: ROW, "my-alias": ROW}}
for m in (M6 + "-20260101", "us.anthropic.%s-20260101-v1:0" % M6, M6 + "@20260101"):
    a, c, _ = run(K, IN, model=m)
    check("AC-09-%s" % m, close([a], [2.4]), "鍵 %s → 模型 %s＝%s（預期 2.4）；%s" % (M6, m, a, "" if a is not None else one(c.err + c.out)))
a, c, _ = run(K, IN, model="my-alias")
b, c2, _ = run(K, IN, model="my-alias-2")
n2 = run(None, IN, model="my-alias-2")[0]
check("AC-09-alias", close([a, b], [2.4, n2]) and n2 != 2.4, "my-alias＝%s（預期 2.4）；my-alias-2＝%s（未設定時 %s）" % (a, b, n2))
dk = {"overrides": {M6 + "-20260101": ROW}}
a = run(dk, IN, model=M6 + "-20260101")[0]
b = run(dk, IN)[0]
check("AC-18", close([a, b], [2.4, base[0]]), "鍵為帶日期 ID：該 ID＝%s、不帶日期＝%s（基準 %s）" % (a, b, base[0]))

H = "claude-haiku-5-5"
HROW = {"input": 1, "output": 2, "cacheRead": 0.1, "cacheWrite5m": 1, "cacheWrite1h": 1}
LP = lambda above: {"overrides": {H: dict(HROW, longPrompt=dict(HROW, input=10, abovePromptTokens=above))}}
a, c, _ = run(LP(100000), [{"input_tokens": 60000}, {"input_tokens": 60000}], model=H)
check("AC-10-兩次60k", close([a], [0.12]) and len(c.reqs) == 2, "兩次請求各 60,000＝%s（預期一般單價 0.12）；請求數 %d" % (a, len(c.reqs)))
b, c, _ = run(LP(100000), {"input_tokens": 100001}, model=H)
check("AC-10-100001", close([b], [1.00001]), "單次 100,001＝%s（預期 longPrompt 1.00001）" % b)
b0 = run(LP(100000), {"input_tokens": 100000}, model=H)[0]
check("AC-10-100000", close([b0], [0.1]), "單次 100,000（未超過）＝%s（預期 0.1）" % b0)
d, c, _ = run(LP(200000), {"input_tokens": 100001}, model=H)
w = warns(c)
check("AC-19", close([d], [0.100001]) and w and "abovePromptTokens" in " ".join(w), "abovePromptTokens=200000＝%s（預期一般單價 0.100001）；警告 %s" % (d, w))
bad = {"overrides": {M6: dict(rates, cacheWrite=3, cacheWrite5m=-1)}}
got, rs = costs(bad, (IN, W5, W1))
w = warns(rs[0][1])
check("AC-20-無效", close(got, [base[0], base[3], base[4]]) and len(w) == 1 and "cacheWrite5m" in w[0], "cacheWrite:3＋cacheWrite5m:-1＝%s（預期原價 %s）；警告 %s" % (got, [base[0], base[3], base[4]], w))
got, rs = costs({"overrides": {M6: dict(rates, cacheWrite=3)}}, (IN, W5, W1))
check("AC-20-對照", close(got, [1, 3, 3]), "拿掉 cacheWrite5m＝%s" % got)

um = run(None, IN, model="qa-unpriced")[0]
mm, c, j = run({"multiplier": 0.5}, IN, model="qa-unpriced")
check("AC-21", um is not None and close([mm, run({"multiplier": 0.5}, IN)[0]], [um, base[0] / 2]), "沒有單價的模型：未設定＝%s、multiplier 0.5＝%s；有單價的模型為一半；basis=%s" % (um, mm, json.dumps(j.get("modelUsage"))))
cu = run(None, IN, model="cust/m", providers="cust")[0]
cm = run({"multiplier": 0.5}, IN, model="cust/m", providers="cust")[0]
co = run({"multiplier": 0.5, "overrides": {"cust/m": ROW}}, IN, model="cust/m", providers="cust")[0]
check("FR-08-自訂供應商", cu is not None and close([cm, co], [cu, 1.2]), "自訂供應商 cust/m：未設定＝%s、只有倍率＝%s（預期同未設定）、完全相同鍵 overrides＋倍率＝%s（預期 1.2）" % (cu, cm, co))

# 既有格式（AC-11）
got, rs = costs(0.5)
check("AC-11-數字", close(got, [x / 2 for x in base]) and not warns(rs[0][1]), "0.5＝%s" % got)
leg = {M6: 0.5, "*": 0.8}
a = run(leg, IN)[0]
u0 = run(None, IN, model="claude-haiku-5-5")[0]      # 其他「有內建單價」的模型
b, c, _ = run(leg, IN, model="claude-haiku-5-5")
check("AC-11-物件倍率", u0 is not None and close([a, b], [base[0] * 0.5, u0 * 0.8]) and not warns(c), "{m:0.5,*:0.8}：m＝%s（基準 %s）、其他模型 haiku-5-5＝%s（基準 %s）；警告 %s" % (a, base[0], b, u0, warns(c)))
info("AC-11-無單價", "`*` 對沒有內建單價的模型 my-alias：未設定 %s、設定後 %s" % (run(None, IN, model="my-alias")[0], run(leg, IN, model="my-alias")[0]))
got, rs = costs({M6: {"cacheWrite": 3}}, (IN, W5, W1))
w = warns(rs[0][1])
check("AC-11-只有cacheWrite", close(got, [0, 3, 3]) and w, "只有 cacheWrite 的費率物件：input／5m／1h＝%s（缺少的費率照舊以 0 計）；警告 %s" % (got, w))
for label, obj in (("PerMillion", {k + "PerMillion": v for k, v in (("input", 3), ("output", 15), ("cacheRead", 0.3), ("cacheWrite", 3.75))}), ("5m1h", {"input": 3, "output": 15, "cacheRead": 0.3, "cacheWrite5m": 3.75, "cacheWrite1h": 6})):
    got, rs = costs({M6: obj})
    exp = [3, 15, 0.3, 3.75, 3.75 if label == "PerMillion" else 6]
    check("AC-11-%s" % label, close(got, exp) and not warns(rs[0][1]), "%s＝%s（預期 %s）" % (label, got, exp))

# AC-12／FR-10
a, c, j = run({"multiplier": 0.5, "m": 0.8, "overides": {}}, IN)
w = warns(c)
check("AC-12", close([a], [base[0] / 2]) and len(w) == 2 and sum("overides" in x for x in w) == 1 and sum(bool(re.search(r"modelPricing[.\[\"']*m\b", x)) for x in w) == 1, "multiplier 生效＝%s；警告 %s" % (a, w))
check("FR-10-stdout", bool(j) and "modelPricing" not in c.out and c.rc == 0, "警告在 stderr，-p 的 stdout 仍是合法 JSON；rc=%s" % c.rc)
g, c, _ = run("abc", IN)
check("FR-10-無效值", close([g], [base[0]]) and len(warns(c)) == 1, "modelPricing=\"abc\"：費用＝%s；警告 %s" % (g, warns(c)))
pr = {"modelPricing": {"multiplier": 0.5}}
for lab, kw in (("使用者", dict(layers={"user": pr})), ("專案（已信任 git repo）", dict(layers={"project": pr}, git=True)), ("--settings", dict(args=("--settings", json.dumps(pr))))):
    a = run(None, IN, **kw)[0]
    check("AC-12-%s" % lab, close([a], [base[0]]), "%s層 modelPricing 不生效：%s（基準 %s）" % (lab, a, base[0]))

# --max-budget-usd
two_req = [{"input_tokens": T}, {"input_tokens": 1}]
res = []
for price in (2.0, 4.0):
    a, c, j = run({"overrides": {M6: dict(ROW, input=price)}}, two_req, args=("--max-budget-usd", "3"))
    res.append((len(c.reqs), j.get("subtype"), a))
check("FR-08-budget", res[0][0] >= 2 and res[0][1] == "success" and res[1][0] == 1 and res[1][1] == "error_max_budget_usd", "--max-budget-usd 3，managed input 單價 2／4：(請求數, subtype, cost)=%s" % res)

# `ommd usage`（/usage）
def usage_cmd(pricing):
    a, c, j = run(pricing, {"input_tokens": T, "output_tokens": T})
    # usage.md：`ommd usage` 取 OMMD_SESSION_ID 的歷史，模型名稱取目前生效模型
    c.env.update(OMMD_SESSION_ID=j.get("session_id", ""), OMMD_MODEL=M6)
    c.run("usage")
    return c.out


u_ex, u_base, u_half = usage_cmd(EX), usage_cmd(None), usage_cmd(0.5)
money = lambda s: [float(x.replace(",", "")) for x in re.findall(r"\$([0-9][0-9,]*\.?[0-9]*)", s)]
check("FR-08-usage", "configured rates" in u_ex and money(u_ex) and abs(money(u_ex)[0] - 12.24) < 0.001 and "configured rates" not in u_base, "`ommd usage`：REQ 範例（input＋output 各 1M，預期 $12.24、configured rates）=%s「%s」；未設定=%s" % (money(u_ex)[:2], one(u_ex, 250), money(u_base)[:2]))
check("AC-02", "configured rates" in u_half and money(u_half) and money(u_base) and abs(money(u_half)[0] - money(u_base)[0] / 2) < 0.001, "modelPricing 0.5：%s 對 %s，標註 configured rates=%s" % (money(u_half)[:1], money(u_base)[:1], "configured rates" in u_half))

# 狀態列
def statusline(tag, pricing):
    USAGE[tag] = [{"input_tokens": T}]
    dump = ROOT + "/" + tag + ".json"
    c = Case(tag, model=M6, env={"OMMD_TRUST_WORKSPACE": "1"}, managed={"modelPricing": pricing}, user={"statusLine": {"type": "command", "command": "cat > %s; echo QA-SL" % dump}})
    c.tui()
    ready = c.wait(PROMPT, 30)
    c.key("go")
    c.wait("STUB-DONE", 30)
    end, cost = time.time() + 15, None
    while time.time() < end:
        try:
            cost = json.load(open(dump))["cost"]["total_cost_usd"]
            if cost:
                break
        except Exception:
            pass
        time.sleep(0.3)
    return ready, cost, c.screen()


r1 = statusline("sl1", dict(EX, bogus=1))
check("FR-08-statusline", r1[1] is not None and abs(r1[1] - 2.04) < 1e-6, "狀態列 cost.total_cost_usd＝%s（預期 2.04）" % r1[1])
check("FR-10-statusline-警告", "QA-SL" in r1[2] and not any("modelPricing" in l for l in r1[2].splitlines() if "QA-SL" in l), "狀態列該行不含警告；畫面中含 modelPricing 的行=%s" % [l.strip() for l in r1[2].splitlines() if "modelPricing" in l])
finish()
PY
