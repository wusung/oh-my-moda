#!/usr/bin/env bash
# 驗收腳本 D-040（Windows 建置：unix 專屬權限碼加 #[cfg(unix)]）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：oh-my-moda/docs/requirements/backlog.md D-040 列、docs/test-reports/D-040.md、handoff/RC7-accept-qa.md 第 3 項。
# 1) Windows 建置不需黑箱：以 gh 核對部署 commit 的 CI run windows-build job（另列 rc.6 run 作對照）。
# 2) Linux 部署版回歸：D-040 改動的 unix 路徑（auth 憑證庫、setup-token、ExitPlanMode 計畫檔）權限仍為 0600／目錄 0700。
# 安全：沙盒假 HOME；unset OMMD_*/MODA_*/ANTHROPIC_*；K＝隨機測試金鑰；127.0.0.1 stub；每個 ommd 呼叫 timeout 60 … 2>&1 | head -200。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
HERE=$(cd "$(dirname "$0")" && pwd); BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
RUN=${D040_RUN:-50567364237}; RUN_RC6=${D040_RUN_RC6:-50553073598}; WANT=${D040_COMMIT:-82b21a054}
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

mkdir -p "$SB" || exit 2; SB=$(cd "$SB" && pwd -P)
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
# gh 唯讀查詢在切換沙盒 HOME 之前執行（沿用使用者既有 gh 登入，不讀取其設定檔內容）
J=$(cd /home/ubuntu/Workspace/oh-my-moda && gh run view "$RUN" --json headSha,conclusion,jobs 2>&1)
J6=$(cd /home/ubuntu/Workspace/oh-my-moda && gh run view "$RUN_RC6" --json headSha,jobs 2>&1)
ROOT="$SB/acc-d040"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
case "$HOME" in /home/ubuntu/Workspace/ommd-sandbox/*) ;; *) echo "HOME 不在沙盒：$HOME"; exit 2;; esac
K="d040-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
OUT="$ROOT/out"
mask() { sed -e "s/$K/<K>/g"; }

# ===== 1 CI：部署 commit 的 windows-build =====
echo "# 1 CI windows-build（run $RUN）"
SHA=$(jq -r .headSha <<<"$J" 2>/dev/null); WIN=$(jq -r '.jobs[]|select(.name=="windows-build")|.conclusion' <<<"$J" 2>/dev/null)
SHA6=$(jq -r .headSha <<<"$J6" 2>/dev/null); WIN6=$(jq -r '.jobs[]|select(.name=="windows-build")|.conclusion' <<<"$J6" 2>/dev/null)
echo "    run $RUN headSha=$SHA 整體=$(jq -r .conclusion <<<"$J" 2>/dev/null) jobs：$(jq -r '[.jobs[]|"\(.name)=\(.conclusion)"]|join(" ")' <<<"$J" 2>/dev/null)"
echo "    對照 rc.6 run $RUN_RC6 headSha=$SHA6 windows-build=$WIN6"
if [ "${SHA#"$WANT"}" != "$SHA" ] && [ "$WIN" = success ]; then ok 1 "run $RUN（$SHA）windows-build=success；rc.6 對照=$WIN6"
else ng 1 "run $RUN headSha=$SHA windows-build=$WIN"; fi

# ---- stub：無 tool_result 的請求回 ExitPlanMode tool_use，有 tool_result 回文字；GET /v1/models 只接受 K ----
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_VALID_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
def keyok(h):
    v = h.get("x-api-key") or h.get("authorization") or ""
    if v.lower().startswith("bearer "): v = v[7:]
    return v == K
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _log(self, s): open(LOG, "a").write(s + "\n")
    def _send(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        ok = keyok(self.headers); self._log(f"GET {self.path} key={'==K' if ok else '!=K'}")
        if not ok: return self._send(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid key"}})
        self._send(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False, "first_id": "moda", "last_id": "moda"})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        if not keyok(self.headers):
            self._log(f"POST {self.path} key=!=K"); return self._send(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid key"}})
        req = json.loads(body or b"{}"); model = req.get("model", "moda")
        msgs = req.get("messages", []); last = msgs[-1] if msgs else {}
        has_tr = isinstance(last.get("content"), list) and any(isinstance(c, dict) and c.get("type") == "tool_result" for c in last["content"])
        tools = [t.get("name") for t in req.get("tools", [])]
        self._log(f"POST {self.path} key==K tool_result={has_tr} ExitPlanMode_offered={'ExitPlanMode' in tools}")
        if has_tr:
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "toolu_d040", "name": "ExitPlanMode", "input": {"plan": "D040-PLAN step 1"}}]; stop = "tool_use"
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
            for i, b in enumerate(blocks):
                if b["type"] == "text":
                    ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}}),
                           ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["text"]}})]
                else:
                    ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}),
                           ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
                ev.append(("content_block_stop", {"type": "content_block_stop", "index": i}))
            ev += [("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {"type": "message_stop"})]
            for e, d in ev: self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            self._send(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/stub.log"
STUB_VALID_KEY="$K" timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  沙盒 HOME=$HOME；stub=$OMMD_BASE_URL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# ===== 2 auth 憑證庫（auth/store.rs）=====
echo "# 2 auth login/status/logout"
printf '%s\n' "$K" | timeout 60 "$BIN" auth login --provider moda 2>&1 | head -200 >"$OUT/login.txt"; L2=${PIPESTATUS[1]}
timeout 60 "$BIN" auth status </dev/null 2>&1 | head -200 >"$OUT/status1.txt"; S2=${PIPESTATUS[0]}
# 憑證檔位置：0.9.0 起（SA-221）~/.ommd/.credentials.json；rc.14 以前 ~/.moda/auth.json。
# 判定：至少一個存在，且每個存在的檔 600、所在目錄 700（不讀檔案內容）。
CRED=""; CRED_OK=1
for f in "$HOME/.ommd/.credentials.json" "$HOME/.moda/auth.json"; do
  [ -e "$f" ] || continue
  fp=$(stat -c %a "$f"); dp=$(stat -c %a "$(dirname "$f")")
  CRED="$CRED ${f#$HOME/}=$fp（$(basename "$(dirname "$f")")/=$dp）"
  { [ "$fp" = 600 ] && [ "$dp" = 700 ]; } || CRED_OK=0
done
[ -n "$CRED" ] || CRED_OK=0
timeout 60 "$BIN" auth logout </dev/null 2>&1 | head -200 >"$OUT/logout.txt"; O2=${PIPESTATUS[0]}
timeout 60 "$BIN" auth status </dev/null 2>&1 | head -200 >"$OUT/status2.txt"
echo "    login rc=$L2 $(mask <"$OUT/login.txt" | head -1)；status rc=$S2 $(head -c 200 "$OUT/status1.txt")"
echo "    憑證檔：${CRED:-無}；logout rc=$O2 → $(head -c 120 "$OUT/status2.txt")"
if [ $L2 -eq 0 ] && [ $S2 -eq 0 ] && [ "$(jq -r .loggedIn "$OUT/status1.txt" 2>/dev/null)" = true ] && [ "$CRED_OK" = 1 ] \
   && [ $O2 -eq 0 ] && [ "$(jq -r .loggedIn "$OUT/status2.txt" 2>/dev/null)" = false ]; then ok 2 "auth 正常：檔 600、目錄 700，登入/登出狀態正確"
else ng 2 "login=$L2 status=$S2 憑證檔=${CRED:-無} logout=$O2"; fi

# ===== 3 setup-token（setup_token.rs）=====
echo "# 3 setup-token"
printf '%s\n' "$K" | timeout 60 "$BIN" setup-token 2>&1 | head -200 >"$OUT/st-ok.txt"; T3=${PIPESTATUS[1]}
F3=$(stat -c %a "$HOME/.ommd/token.json" 2>/dev/null || echo 無); D3=$(stat -c %a "$HOME/.ommd" 2>/dev/null || echo 無)
rm -f "$HOME/.ommd/token.json"
printf '%s\n' "d040-invalid" | timeout 60 "$BIN" setup-token 2>&1 | head -200 >"$OUT/st-bad.txt"; T3B=${PIPESTATUS[1]}
F3B=$([ -e "$HOME/.ommd/token.json" ] && echo 有 || echo 無)
echo "    有效 K：rc=$T3 $(mask <"$OUT/st-ok.txt" | head -1)；token.json=$F3 .ommd/=$D3"
echo "    無效金鑰：rc=$T3B $(head -1 "$OUT/st-bad.txt")；token.json $F3B"
if [ $T3 -eq 0 ] && [ "$F3" = 600 ] && [ "$D3" = 700 ] && [ $T3B -ne 0 ] && [ "$F3B" = 無 ]; then ok 3 "setup-token 正常：檔 600、目錄 700；無效金鑰不寫檔"
else ng 3 "有效 rc=$T3 檔=$F3 目錄=$D3；無效 rc=$T3B 檔=$F3B"; fi

# ===== 4 plan 模式 ExitPlanMode（exit_plan_mode.rs）=====
# 2026-12-23 改走互動模式（tmux＋qa_lib 的 stub）：D-065 起 -p 不再提供 ExitPlanMode，原本的 -p 走法到不了寫檔路徑。
echo "# 4 互動模式 plan → ExitPlanMode → 核准"
umask 022   # 固定 umask：權限要由程式自己收緊，不能靠執行環境
SHELL=/bin/bash python3 -I - "$ROOT" "$BINP" "$HERE" D-040-plan <<'PY' || fail=1
import sys, stat
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾；沒有 D-114 的版本會忽略
ASK, OPT = r"❯ 1\. Yes\b", r"[k\d]\. +keep-planning"   # SA-355 M12：核准詢問改為 Yes／No 選單（游標在 Yes）
def drive(c, args, prompt):
    """互動模式送出 prompt；核准詢問（Yes／No 選單）按數字 1 選 Yes，ExitPlanMode 的核准選單選 2（核准，逐次詢問）。回傳是否走到 stub 的結尾文字。"""
    c.tui(*args)
    if not c.wait(PROMPT, 25): return False
    n = lambda rx: len(re.findall(rx, c.screen()))
    time.sleep(1); a = o = 0; c.key(prompt); end = time.time() + 40
    while time.time() < end:
        if n(ASK) > a: a = n(ASK); time.sleep(.5); c.tm("send-keys", "-t", c.tag, "1")   # SA-355 M12：數字 1 = Yes（不送 y）
        elif n(OPT) > o: o = n(OPT); time.sleep(.5); c.key("2")
        elif n("STUB-DONE"): time.sleep(1); return True
        time.sleep(.15)
    return False
c = Case("plan", answer=script([("ExitPlanMode", {"plan": "D040-PLAN step 1"})]))
done = drive(c, ("--permission-mode", "plan"), "make a plan")
offered = bool(c.reqs) and "ExitPlanMode" in c.reqs[0]["tools"]
res = "".join(text_of(r) for r in c.results); m = re.search(r'"plan_file"\s*:\s*"([^"]+)"', res)
said = m.group(1) if m else ""; pf = said.replace("~", c.home, 1) if said.startswith("~/") else said
mode = lambda p: oct(stat.S_IMODE(os.stat(p).st_mode))[2:] if p and os.path.exists(p) else "無"
body = open(pf).read() if pf and os.path.isfile(pf) else ""
plans = c.home + "/.moda/plans"; stray = [os.path.join(d, f) for d, _, fs in os.walk(c.proj) for f in fs]
check(4, done and offered and "plan_approved" in res and os.path.dirname(pf) == plans and mode(pf) == "600" and mode(plans) == "700" and "D040-PLAN" in body and not stray,
      "互動 ExitPlanMode：有提供工具=%s、走完=%s、計畫檔=%s（權限 %s，須 600；含計畫內容=%s）、所在目錄權限=%s（須 700）、專案目錄內多出的檔=%s；tool_result：%s" % (offered, done, pf.replace(c.home, "$HOME") or "無", mode(pf), "D040-PLAN" in body, mode(plans), stray, one(res, 300)))
finish()
PY
skip 5 "paste cache（paste.rs）需 TTY 互動貼上；環境禁止 ommd 搭配 PTY 包裝，未測"
exit $fail
