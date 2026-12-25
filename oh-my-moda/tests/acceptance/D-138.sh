#!/usr/bin/env bash
# 驗收腳本 D-138（defect：`-p "/code-review"` 與 `/review` 沒有執行審查）。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-276-code-review-command.md（FR-276-11、AC-276-14）
# 條件來源：/home/ubuntu/Workspace/oh-my-moda/handoff/D-138-swe-20262240.md 的 Acceptance Criteria 1～7（-p 部分）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。127.0.0.1 stub 依 /<tag> 路徑分情境、每情境獨立 HOME 與 git 專案，全部並行。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-138-home"; mkdir -p "$HOME" || exit 2
ROOT="$SB/acc-D-138-$$"; mkdir -p "$ROOT" || exit 2
cat > "$ROOT/d138.py" <<'PY'
import http.server, json, os, re, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
ROOT, BIN = sys.argv[1:3]
FAIL = []; REQS = {}; CFG = {}; LOCK = threading.Lock()
RV = "You are a code review subagent"
FIND = json.dumps([{"file": "a.rs", "line": 1, "summary": "QA138-FINDING", "suggestion": "remove panic", "tags": []}])
def one(s, n=300): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, good, bad=None):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(good if cond else (bad or good), 600)), flush=True)
    if not cond: FAIL.append(i)
def info(i, s): print("INFO %s %s" % (i, one(s, 600)), flush=True)
def text_of(c):
    if isinstance(c, str): return c
    if isinstance(c, dict): return c.get("text") or text_of(c.get("content") or "")
    return "\n".join(text_of(x) for x in c or [])
def kind(raw):
    if RV in raw: return "review"
    if "You are verifying code review findings" in raw: return "verify"
    return "main"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        tag = self.path.split("/")[1]; txt = raw.decode("utf-8", "replace")
        if "count_tokens" in self.path: return self._json({"input_tokens": 1})
        req = json.loads(raw); msgs = req.get("messages") or []; k = kind(txt)
        rec = {"t": time.time(), "kind": k, "last": text_of(msgs[-1].get("content")) if msgs else "", "done": None}
        with LOCK:
            REQS.setdefault(tag, []).append(rec); cfg = dict(CFG.get(tag, {}))
        if k == "review" and cfg.get("review_fail"):
            rec["done"] = time.time()
            return self._json({"type": "error", "error": {"type": "invalid_request_error", "message": "QA138-REJECTED"}}, 400)
        if k == "review": time.sleep(cfg.get("delay", 0)); text = FIND
        elif k == "verify": text = "[1]"
        else: text = "STUB-REPLY"
        rec["done"] = time.time(); mid = "msg_%d" % time.time_ns(); model = req.get("model") or "moda"
        if not req.get("stream"):
            return self._json({"id": mid, "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": text}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        body = b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in [
            ("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
            ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
            ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": text}}),
            ("content_block_stop", {"index": 0}),
            ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
            ("message_stop", {})])
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.send_header("content-length", str(len(body)))
        self.end_headers()
        try: self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError): pass
S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True
threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]
def git(d, *a): subprocess.run(["git", "-C", d, "-c", "user.name=qa", "-c", "user.email=qa@sandbox.invalid", "-c", "commit.gpgsign=false", *a], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def case(tag, args, stdin=None, delay=0, review_fail=False, t=90):
    home = "%s/%s/home" % (ROOT, tag); proj = "%s/%s/proj" % (ROOT, tag)
    os.makedirs(home + "/.ommd", exist_ok=True); os.makedirs(proj, exist_ok=True)
    with LOCK: CFG[tag] = {"delay": delay, "review_fail": review_fail}; REQS[tag] = []
    git(proj, "init", "-q", "-b", "main"); open(proj + "/a.rs", "w").write("fn a() {}\n")
    git(proj, "add", "a.rs"); git(proj, "commit", "-qm", "base")
    git(proj, "checkout", "-qb", "feat"); open(proj + "/a.rs", "w").write("fn a() { panic!() }\n")
    git(proj, "commit", "-qam", "change")
    env = {k: v for k, v in os.environ.items() if not re.match(r"^(OMMD|OMD|MODA|ANTHROPIC|CLAUDE_CODE)_", k)}
    env.update(HOME=home, OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-" + os.urandom(8).hex(), OMMD_MODEL="moda",
               LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1", GIT_CONFIG_NOSYSTEM="1")
    t0 = time.time()
    p = subprocess.run(["timeout", str(t), BIN, *args], cwd=proj, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                       input=(stdin.encode() if stdin is not None else b""))
    t1 = time.time()
    with LOCK: reqs = list(REQS[tag])
    return {"rc": p.returncode, "out": p.stdout.decode("utf-8", "replace"), "err": p.stderr.decode("utf-8", "replace"),
            "t0": t0, "t1": t1, "rev": [r for r in reqs if r["kind"] == "review"], "main": [r for r in reqs if r["kind"] == "main"],
            "all": reqs}
def jlines(out):
    res = []
    for l in out.splitlines():
        l = l.strip()
        if not l.startswith("{"): continue
        try: res.append(json.loads(l))
        except ValueError: pass
    return res
JOBS = {
    "cr":    lambda: case("cr", ["-p", "/code-review"], delay=10),
    "rv":    lambda: case("rv", ["-p", "/review"], delay=3),
    "hi":    lambda: case("hi", ["-p", "/code-review high"]),
    "fail":  lambda: case("fail", ["-p", "/code-review"], review_fail=True),
    "fixx":  lambda: case("fixx", ["-p", "/code-review --fixx"]),
    "jok":   lambda: case("jok", ["-p", "--output-format", "json", "/code-review"], delay=2),
    "jfail": lambda: case("jfail", ["-p", "--output-format", "json", "/code-review"], review_fail=True),
    "sok":   lambda: case("sok", ["-p", "--output-format", "stream-json", "/code-review"], delay=2),
    "sfail": lambda: case("sfail", ["-p", "--output-format", "stream-json", "/code-review"], review_fail=True),
    "stdin": lambda: case("stdin", ["-p"], stdin="/code-review\n", delay=2),
    "nx":    lambda: case("nx", ["-p", "/code-reviewx"]),
    "up":    lambda: case("up", ["-p", "/CODE-REVIEW"]),
    "pl":    lambda: case("pl", ["-p", "please run /code-review"]),
    "cost":  lambda: case("cost", ["-p", "/cost"]),
    "dbg":   lambda: case("dbg", ["-p", "/debug"]),
}
with ThreadPoolExecutor(8) as ex: R = dict(zip(JOBS, ex.map(lambda f: f(), JOBS.values())))
for k, r in R.items():
    print("  [%s] rc=%s 用時 %.1fs；審查請求 %d／主對話請求 %d；stdout：%s；stderr：%s" % (k, r["rc"], r["t1"] - r["t0"], len(r["rev"]), len(r["main"]), one(r["out"], 200), one(r["err"], 200)), flush=True)
# AC-276-14：審查期間沒有主對話請求；行程在審查完成後才結束；stdout 含 findings；exit 0
r = R["cr"]; done = max([x["done"] or 0 for x in r["rev"]] or [0])
check("1", r["rc"] == 0 and r["rev"] and r["t1"] >= done and "QA138-FINDING" in r["out"] and not r["main"],
      "/code-review -p：審查完成後才結束（審查回應 %.1fs、結束 %.1fs）、stdout 含 findings、exit 0、主對話請求 0 次" % (done - r["t0"], r["t1"] - r["t0"]),
      "rc=%s 審查請求 %d 筆 主對話請求 %d 筆 stdout=%s" % (r["rc"], len(r["rev"]), len(r["main"]), one(r["out"])))
check("1a", r["t1"] - r["t0"] >= 9.5, "延遲 10 秒時行程耗時 %.1fs（≥9.5）" % (r["t1"] - r["t0"]), "耗時 %.1fs 短於審查延遲，未等待審查" % (r["t1"] - r["t0"]))
# D-138 條件 2：/review 結果相同
r = R["rv"]; check("2", r["rc"] == 0 and "QA138-FINDING" in r["out"] and not r["main"] and r["rev"],
      "/review -p：exit 0、stdout 含 findings、主對話請求 0 次", "/review -p：rc=%s 審查 %d 主 %d stdout=%s" % (r["rc"], len(r["rev"]), len(r["main"]), one(r["out"])))
# /code-review high 標頭為 high
r = R["hi"]; check("2h", r["rc"] == 0 and re.search(r"high", r["out"]) and not r["main"] and r["rev"],
      "/code-review high -p：標頭含 high（%s）" % one(r["out"][:160]), "/code-review high -p：無 high 標頭或未審查：rc=%s stdout=%s" % (r["rc"], one(r["out"][:200])))
# D-138 條件 3：審查失敗 → exit 1、stderr 有原因、主對話請求 0、stdout 不得像成功
r = R["fail"]; check("3", r["rc"] == 1 and r["err"].strip() and not r["main"] and "QA138-FINDING" not in r["out"] and "found no issues" not in r["out"],
      "審查失敗：exit 1、stderr 有原因（%s）、主對話請求 0、stdout 無成功文字" % one(r["err"], 200),
      "審查失敗：rc=%s stderr=%s 主對話 %d 筆 stdout=%s" % (r["rc"], one(r["err"], 200), len(r["main"]), one(r["out"], 200)))
# 條件 4：--fixx → exit 1、點名 --fixx、列出有效旗標、模型請求 0
r = R["fixx"]; check("4", r["rc"] == 1 and "--fixx" in r["err"] and "--include-nits" in r["err"] and not r["all"],
      "--fixx：exit 1、stderr 點名 --fixx 並列出有效旗標、模型請求 0", "--fixx：rc=%s stderr=%s 請求 %d" % (r["rc"], one(r["err"], 300), len(r["all"])))
# 條件 5：json 成功與失敗
r = R["jok"]; js = jlines(r["out"]); res = [x for x in js if x.get("type") == "result"]
check("5a", r["rc"] == 0 and res and res[-1].get("is_error") is False and "QA138-FINDING" in str(res[-1].get("result", "")) and not r["main"],
      "json 成功：exit 0、result 含 findings、is_error false、主對話 0", "json 成功：rc=%s 輸出=%s" % (r["rc"], one(r["out"], 300)))
r = R["jfail"]; js = jlines(r["out"]); res = [x for x in js if x.get("type") == "result"]
check("5b", r["rc"] == 1 and res and res[-1].get("is_error") is True and r["err"].strip() and not r["main"],
      "json 失敗：exit 1、result is_error true、stderr 有原因、主對話 0", "json 失敗：rc=%s 輸出=%s stderr=%s" % (r["rc"], one(r["out"], 300), one(r["err"], 200)))
r = R["sok"]; js = jlines(r["out"]); ty = [(x.get("type"), x.get("subtype") or x.get("status")) for x in js]
ts = [x for x in js if x.get("type") == "system" and x.get("subtype") == "task_started"]
tn = [x for x in js if x.get("type") == "system" and x.get("subtype") == "task_notification"]
tsk = [x for x in js if x.get("type") == "task_started" or (x.get("subtype") == "task_started")]
ev = [x.get("type") + ":" + str(x.get("subtype", "")) for x in js]
i_init = next((i for i, x in enumerate(js) if x.get("type") == "system" and x.get("subtype") == "init"), -1)
i_ts = next((i for i, x in enumerate(js) if "task_started" in json.dumps(x)[:200]), -1)
i_tn = next((i for i, x in enumerate(js) if "task_notification" in json.dumps(x)[:200] and "completed" in json.dumps(x)), -1)
i_res = next((i for i, x in enumerate(js) if x.get("type") == "result"), -1)
bg_false = i_ts >= 0 and js[i_ts].get("is_backgrounded") is False
check("5c", r["rc"] == 0 and 0 <= i_init < i_ts < i_tn < i_res and bg_false and not r["main"] and "QA138-FINDING" in r["out"],
      "stream-json 成功：順序 init→task_started(is_backgrounded false)→task_notification(completed)→result，exit 0，主對話 0（事件：%s）" % " ".join(ev),
      "stream-json 成功：rc=%s 順序 %s；輸出 %s" % (r["rc"], " ".join(ev), one(r["out"], 300)))
r = R["sfail"]; js = jlines(r["out"]); res = [x for x in js if x.get("type") == "result"]
failed_tn = any("failed" in json.dumps(x) for x in js if "task_notification" in json.dumps(x)[:200])
check("5d", r["rc"] == 1 and res and res[-1].get("is_error") is True and r["err"].strip() and not r["main"],
      "stream-json 失敗：exit 1、result is_error true、stderr 有原因、主對話 0（task_notification failed：%s）" % failed_tn,
      "stream-json 失敗：rc=%s 事件 %s stderr=%s" % (r["rc"], " ".join(x.get("type", "") for x in js), one(r["err"], 200)))
# 條件 6：stdin 與參數結果相同
r = R["stdin"]; check("6", r["rc"] == 0 and "QA138-FINDING" in r["out"] and not r["main"] and r["rev"],
      "stdin 送 /code-review：與參數寫法相同（exit 0、findings、主對話 0）", "stdin：rc=%s 審查 %d 主 %d stdout=%s" % (r["rc"], len(r["rev"]), len(r["main"]), one(r["out"])))
# 條件 7：不受影響的寫法各送 1 次主對話，內容為原文
for k, text in [("nx", "/code-reviewx"), ("up", "/CODE-REVIEW"), ("pl", "please run /code-review")]:
    r = R[k]; check("7" + k, len(r["main"]) == 1 and not r["rev"] and text in r["main"][0]["last"] and r["rc"] == 0,
                    "%s：主對話請求 1 次、內容含原文、未審查" % text, "%s：主 %d 審查 %d rc=%s 最後訊息=%s" % (text, len(r["main"]), len(r["rev"]), r["rc"], one(r["main"][-1]["last"] if r["main"] else "", 160)))
for k, text in [("cost", "/cost"), ("dbg", "/debug")]:
    r = R[k]; info("7" + k, "%s -p 輸出（rc=%s）：%s" % (text, r["rc"], one(r["out"], 300)))
    check("7" + k, not r["rev"], "%s -p：未進審查流程（審查請求 0）" % text, "%s -p 進入了審查：審查請求 %d" % (text, len(r["rev"])))
info("7pre", "修正前後逐位元組比對 /cost、/debug 需要修正前的執行檔，本次未取得，SKIP（原因：無修正前執行檔）")
print("RESULT " + ("FAIL " + ",".join(FAIL) if FAIL else "ALL-PASS"), flush=True)
os._exit(1 if FAIL else 0)
PY
timeout 300 python3 -I "$ROOT/d138.py" "$ROOT" "$BIN" </dev/null; rc=$?
exit $rc
