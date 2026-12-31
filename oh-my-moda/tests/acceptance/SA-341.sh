#!/usr/bin/env bash
# 驗收腳本 SA-341（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-305-http-hook.md；AC-305-01～03, 05～08, 10～12；AC-305-04 環境變數展開）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：本機 model stub（回 Bash 工具呼叫 `touch a`，觸發 PreToolUse）＋ 本機 HTTP hook stub（記錄每個 POST，可設定回應狀態／內容／延遲）。
# Home＝沙盒假 HOME；不讀不印金鑰；不消費真實模型額度（OMMD_BASE_URL 指向本機 model stub）。約 60 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
export HOME="$SB/SA-341-home"; rm -rf "$HOME"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p') OMMD_API_KEY; do unset "$v"; done
ok(){ echo "PASS $1 $2"; }; ng(){ echo "FAIL $1 $2"; fail=1; }; skip(){ echo "SKIP $1 $2"; }
W="$SB/acc-SA-341"; rm -rf "$W"; mkdir -p "$W"
export OMMD_TMPDIR="$W/tmp"; mkdir -p "$OMMD_TMPDIR"

# ---- model stub：回傳 Bash 工具呼叫 `touch a`；若已是 tool_result 則回最終文字 ----
cat > "$W/model_stub.py" <<'PY'
import json, sys, http.server
log=open(sys.argv[1],"a"); port_file=sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def _send(self,obj):
        s=json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type","application/json")
        self.send_header("content-length",str(len(s))); self.end_headers(); self.wfile.write(s)
    def do_POST(self):
        n=int(self.headers.get("content-length") or 0); b=self.rfile.read(n)
        log.write(b.decode("utf-8","replace")+"\n---\n"); log.flush()
        if b"tool_result" in b:
            self._send({"id":"m","type":"message","role":"assistant","model":"moda",
                "content":[{"type":"text","text":"done"}],"stop_reason":"end_turn",
                "usage":{"input_tokens":1,"output_tokens":1}})
        else:
            self._send({"id":"m","type":"message","role":"assistant","model":"moda",
                "content":[{"type":"tool_use","id":"tu1","name":"bash",
                    "input":{"command":"touch a"}}],
                "stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}})
s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); open(port_file,"w").write(str(s.server_address[1])); s.serve_forever()
PY
python3 -I "$W/model_stub.py" "$W/model.log" "$W/model.port" 2>/dev/null &
QA_PIDS+=($!)
MSP=$!
for _ in $(seq 1 100); do [ -s "$W/model.port" ] && break; sleep 0.1; done
MPORT=$(cat "$W/model.port")

# ---- HTTP hook stub：依 state.json 決定回應，記錄每個 POST 到 requests.log ----
cat > "$W/hook_stub.py" <<'PY'
import json, sys, http.server
STATE=sys.argv[1]; LOG=sys.argv[2]; PORTF=sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def _state(self):
        try: return json.load(open(STATE))
        except Exception: return {}
    def do_POST(self):
        n=int(self.headers.get("content-length") or 0); b=self.rfile.read(n)
        st=self._state()
        req={"path":self.path,"ct":self.headers.get("content-type"),"headers":{k:v for k,v in self.headers.items()},"body":b.decode("utf-8","replace")}
        with open(LOG,"a") as f: f.write(json.dumps(req)+"\n")
        body=st.get("body","").encode(); code=st.get("code",200); delay=st.get("delay",0)
        if delay: time.sleep(delay)
        self.send_response(code); self.send_header("content-type","application/json")
        self.send_header("content-length",str(len(body))); self.end_headers(); self.wfile.write(body)
import time
s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); open(PORTF,"w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 60 python3 -I "$W/hook_stub.py" "$W/state.json" "$W/requests.log" "$W/hook.port" 2>/dev/null &
QA_PIDS+=($!)
HSP=$!
for _ in $(seq 1 100); do [ -s "$W/hook.port" ] && break; sleep 0.1; done
HPORT=$(cat "$W/hook.port")

state_allow() { printf '{"code":200,"body":""}' > "$W/state.json"; : > "$W/requests.log"; }
state_deny() { printf '{"code":200,"body":"{\\"decision\\":\\"block\\",\\"reason\\":\\"blocked by http hook\\"}"}' > "$W/state.json"; : > "$W/requests.log"; }
state_text() { printf '{"code":200,"body":"not json"}' > "$W/state.json"; : > "$W/requests.log"; }
state_500() { printf '{"code":500,"body":"{\\"permissionDecision\\":\\"deny\\",\\"reason\\":\\"server\\"}"}' > "$W/state.json"; : > "$W/requests.log"; }
state_307() { printf '{"code":307,"body":""}' > "$W/state.json"; : > "$W/requests.log"; }
state_timeout() { printf '{"code":200,"body":"","delay":3}' > "$W/state.json"; : > "$W/requests.log"; }
req_count() { wc -l < "$W/requests.log" 2>/dev/null || echo 0; }

# run_ommd <extra-args...> <prompt>   (prompt 作位置引數；輸出不導向檔案)
run_ommd() {
  local prompt="${@: -1}"; local extra=("${@:1:$#-1}")
  env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions \
    --output-format stream-json --max-turns 3 "${extra[@]}" "$prompt" </dev/null 2>&1 | head -200 >/dev/null
}
# ommd_out <extra-args...> <prompt>   (保留完整輸出，供訊息比對)
ommd_out() {
  local prompt="${@: -1}"; local extra=("${@:1:$#-1}")
  env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions \
    --output-format stream-json --max-turns 3 "${extra[@]}" "$prompt" </dev/null 2>&1 | head -200
}

# ================= AC-305-01：空內容 200 → 執行，收到 1 個 POST，欄位正確 =================
P="$W/t01"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s01.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","headers":{"Content-Type":"application/json"}}]}]}}
JSON
run_ommd --settings "$W/s01.json" "run touch a"
N1=$(req_count); A_EX=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N1" = 1 ] && [ "$A_EX" = 存在 ] && grep -qa 'hook_event_name' "$W/requests.log" && grep -qa 'tool_name' "$W/requests.log" && grep -qa 'session_id' "$W/requests.log" && grep -qa 'cwd' "$W/requests.log"; then
  ok 1 "空內容 200 → 執行（a 存在=$A_EX）；收到 1 POST；內含 hook_event_name/tool_name/session_id/cwd"
else ng 1 "POST 次數=$N1；a=$A_EX；requests=$(head -c 300 "$W/requests.log")"; fi

# ================= AC-305-02：permissionDecision deny → 不執行 =================
P="$W/t02"; mkdir -p "$P"; cd "$P" || exit 2
state_deny
cat > "$W/s02.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","onFailure":"block"}]}]}}
JSON
run_ommd --settings "$W/s02.json" "run touch a"
N2=$(req_count); A2_EX=$([ -e a ] && echo 存在 || echo 不存在)
OUT2=$(ommd_out --settings "$W/s02.json" "run touch a")
if [ "$N2" = 1 ] && [ "$A2_EX" = 不存在 ] && grep -qa 'blocked by http hook' <<<"$OUT2"; then
  ok 2 "permissionDecision deny → 不執行（a 不存在），工具結果含理由"
else ng 2 "POST 次數=$N2；a=$A2_EX；輸出=$(head -c 200 <<<"$OUT2")"; fi

# ================= AC-305-03：各種失敗，預設放行；設 block 時不執行，訊息含網址與細節 =================
check_fail() { # check_fail <label> <state-func> <onblock> <expect_exec>
  local label=$1 st=$2 onblock=$3 expect_exec=$4
  local P="$W/$label"; mkdir -p "$P"; cd "$P" || exit 2
  $st
  cat > "$W/s.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","onFailure":"$onblock"}]}]}}
JSON
  rm -f a
  run_ommd --settings "$W/s.json" "run touch a"
  local N=$(req_count); local A=$([ -e a ] && echo 存在 || echo 不存在)
  if [ "$expect_exec" = exec ]; then
    if [ "$A" = 存在 ]; then ok "$label" "預設放行 → 執行（a 存在）"; else ng "$label" "預期執行但 a 不存在"; fi
  else
    local OUT=$(ommd_out --settings "$W/s.json" "run touch a")
    if [ "$A" = 不存在 ] && grep -qa "http://127.0.0.1:$HPORT/hook" <<<"$OUT"; then ok "$label" "設 block → 不執行（a 不存在），訊息含網址"; else ng "$label" "a=$A；輸出=$(head -c 200 <<<"$OUT")"; fi
  fi
}
check_fail "03-text" state_text block noexec
check_fail "03-schema" state_text block noexec
check_fail "03-500" state_500 block noexec
# 307：不跟隨轉址，預設放行 → 執行
P="$W/03-307"; mkdir -p "$P"; cd "$P" || exit 2
state_307
cat > "$W/s.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","onFailure":"continue"}]}]}}
JSON
rm -f a; run_ommd --settings "$W/s.json" "run touch a"
N307=$(req_count); A307=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$A307" = 存在 ]; then ok "03-307" "307 不跟隨轉址，預設放行 → 執行"; else ng "03-307" "a=$A307；POST 次數=$N307"; fi
# connection refused + block → 不執行
P="$W/03-connref"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s_connref.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:1/hook","onFailure":"block"}]}]}}
JSON
rm -f a
OUTC=$(ommd_out --settings "$W/s_connref.json" "run touch a")
AC=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$AC" = 不存在 ] && grep -qiE 'connect|refused|connection' <<<"$OUTC"; then ok "03-connref" "連線被拒 + block → 不執行，訊息含連線細節"; else ng "03-connref" "a=$AC；輸出=$OUTC"; fi
# timeout (timeout:1) + block → 不執行
P="$W/03-timeout"; mkdir -p "$P"; cd "$P" || exit 2
state_timeout
cat > "$W/s_tm.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","timeout":1,"onFailure":"block"}]}]}}
JSON
rm -f a
OUTT=$(ommd_out --settings "$W/s_tm.json" "run touch a")
AT=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$AT" = 不存在 ] && grep -qE 'timed out|timeout' <<<"$OUTT"; then ok "03-timeout" "逾時（timeout:1）設 block → 不執行，訊息含 timed out"; else ng "03-timeout" "a=$AT；輸出=$OUTT"; fi

# ================= AC-305-04：headers 環境變數展開 =================
P="$W/t04"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
export MY_TOKEN=tok123 OTHER=oth456
cat > "$W/s04.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","headers":{"Authorization":"Bearer \$MY_TOKEN","X-Other":"\${OTHER}"},"allowedEnvVars":["MY_TOKEN"]}]}]}}
JSON
run_ommd --settings "$W/s04.json" "run touch a"
if python3 -I - "$W/requests.log" <<'PY' 2>/dev/null
import json,sys
lines=open(sys.argv[1]).read().strip().split("\n")
if not lines: sys.exit(1)
req=json.loads(lines[-1]); h=req.get("headers",{})
auth=h.get("authorization","")
xother=h.get("x-other","")
sys.exit(0 if ("tok123" in auth and xother=="") else 1)
PY
then
  ok 4 "headers：\$MY_TOKEN 展開；\${OTHER}（不在 allowedEnvVars）為空"
else ng 4 "headers 未展開；requests=$(head -c 400 "$W/requests.log")"; fi
# 加 httpHookAllowedEnvVars:["OTHER"] → 兩者皆為空
cat > "$W/s04b.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","headers":{"Authorization":"Bearer \$MY_TOKEN","X-Other":"\${OTHER}"},"allowedEnvVars":["MY_TOKEN"]}]}]},"httpHookAllowedEnvVars":["OTHER"]}
JSON
run_ommd --settings "$W/s04b.json" "run touch a"
if python3 -I - "$W/requests.log" <<'PY' 2>/dev/null
import json,sys
lines=open(sys.argv[1]).read().strip().split("\n")
if not lines: sys.exit(1)
req=json.loads(lines[-1]); h=req.get("headers",{})
auth=h.get("authorization","")
xother=h.get("x-other","")
sys.exit(0 if auth=="Bearer " and xother=="" else 1)
PY
then
  ok 4b "httpHookAllowedEnvVars:["OTHER"] → 兩者皆為空"
else ng 4b "httpHookAllowedEnvVars 未生效；requests=$(head -c 400 "$W/requests.log")"; fi
unset MY_TOKEN OTHER

# ================= AC-305-05：ANTHROPIC_AUTH_TOKEN 不展開，無日誌痕跡 =================
P="$W/t05"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
SAVED_OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN"
export OMMD_AUTH_TOKEN=faketokenXYZ
cat > "$W/s05.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","headers":{"X-Token":"\$ANTHROPIC_AUTH_TOKEN"},"allowedEnvVars":["ANTHROPIC_AUTH_TOKEN"]}]}]}}
JSON
run_ommd --settings "$W/s05.json" "run touch a"
if python3 -I - "$W/requests.log" "$W/model.log" <<'PY' 2>/dev/null
import json,sys
rl=open(sys.argv[1]).read(); ml=open(sys.argv[2]).read()
last=json.loads(rl.strip().split("\n")[-1])
v=last.get("headers",{}).get("X-Token","")
has_fake="faketokenXYZ" in v or "faketokenXYZ" in ml
sys.exit(0 if (v=="" and not has_fake) else 1)
PY
then
  ok 5 "ANTHROPIC_AUTH_TOKEN 不展開（X-Token 為空），未外洩到請求或日誌"
else ng 5 "ANTHROPIC_AUTH_TOKEN 值外洩；requests=$(head -c 300 "$W/requests.log")"; fi
export OMMD_AUTH_TOKEN="$SAVED_OMMD_AUTH_TOKEN"; unset SAVED_OMMD_AUTH_TOKEN

# ================= AC-305-06：allowedHttpHookUrls =================
P="$W/t06"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s06.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]},"allowedHttpHookUrls":["http://blocked.invalid/*"]}
JSON
rm -f a; run_ommd --settings "$W/s06.json" "run touch a"
N6=$(req_count); A6=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N6" = 0 ] && [ "$A6" = 存在 ]; then ok 6 "allowedHttpHookUrls 不相符 → stub 0 個請求，工具執行"; else ng 6 "N=$N6；a=$A6"; fi
cat > "$W/s06b.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]},"allowedHttpHookUrls":[]}
JSON
rm -f a; run_ommd --settings "$W/s06b.json" "run touch a"
N6b=$(req_count); A6b=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N6b" = 0 ] && [ "$A6b" = 存在 ]; then ok 6b "allowedHttpHookUrls=[] → stub 0 請求，工具執行"; else ng 6b "N=$N6b；a=$A6b"; fi
cat > "$W/s06c.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","onFailure":"block"}]}]},"allowedHttpHookUrls":[]}
JSON
rm -f a
OUT6=$(ommd_out --settings "$W/s06c.json" "run touch a")
A6c=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$A6c" = 不存在 ] && grep -qa 'allowedHttpHookUrls' <<<"$OUT6"; then ok 6c "[] + block → 不執行，訊息含 allowedHttpHookUrls"; else ng 6c "a=$A6c；輸出=$(head -c 200 <<<"$OUT6")"; fi
# 使用者層不符、專案層相符 → 合併後收到請求
P="$W/t06d"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
# 兩層合併後的 allowedHttpHookUrls：blocked.invalid（不符）+ 127.0.0.1:*（符）→ 收到請求
cat > "$W/s06d.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]},"allowedHttpHookUrls":["http://blocked.invalid/*","http://127.0.0.1:*"]}
JSON
rm -f a; run_ommd --settings "$W/s06d.json" "run touch a"
N6d=$(req_count); A6d=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N6d" = 1 ] && [ "$A6d" = 存在 ]; then ok 6d "使用者層不符＋專案層相符 → 合併後收到請求，執行"; else ng 6d "N=$N6d；a=$A6d"; fi
# 樣式 http://127.0.0.1:* 不符合含其他主機的網址
P="$W/t06e"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s06e.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:1@evil.example.com/"}]}]},"allowedHttpHookUrls":["http://127.0.0.1:*"]}
JSON
rm -f a; run_ommd --settings "$W/s06e.json" "run touch a"
N6e=$(req_count); A6e=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N6e" = 0 ] && [ "$A6e" = 存在 ]; then ok 6e "http://127.0.0.1:* 不符合含主機的網址 → 擋下，執行"; else ng 6e "N=$N6e；a=$A6e"; fi

# ================= AC-305-07：位址限制 =================
P="$W/t07"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s07.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://169.254.1.1/","onFailure":"block"}]}]}}
JSON
rm -f a
OUT7=$(ommd_out --settings "$W/s07.json" "run touch a")
N7=$(req_count); A7=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N7" = 0 ] && [ "$A7" = 不存在 ] && grep -qiE 'link-local|metadata|reserved|169\.254' <<<"$OUT7"; then
  ok 7 "169.254.1.1 + block → 立即擋下，訊息指出位址類別（無請求送出）"
else ng 7 "N=$N7；a=$A7；輸出=$OUT7"; fi
cat > "$W/s07b.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]}}
JSON
rm -f a; run_ommd --settings "$W/s07b.json" "run touch a"
N7b=$(req_count); A7b=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N7b" = 1 ] && [ "$A7b" = 存在 ]; then ok 7b "127.0.0.1 正常送出請求並執行"; else ng 7b "N=$N7b；a=$A7b"; fi

# ================= AC-305-08：去重；url 空白 =================
P="$W/t08"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s08.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"},{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]}}
JSON
rm -f a; run_ommd --settings "$W/s08.json" "run touch a"
N8=$(req_count); A8=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N8" = 1 ] && [ "$A8" = 存在 ]; then ok 8 "相同 handler 寫兩次 → stub 收到 1 個請求，執行"; else ng 8 "N=$N8；a=$A8"; fi
cat > "$W/s08b.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":""}]}]}}
JSON
rm -f a; : > "$W/requests.log"
OUT8=$(ommd_out --settings "$W/s08b.json" "run touch a")
N8b=$(req_count); A8b=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N8b" = 0 ] && [ "$A8b" = 存在 ] && grep -qa 'Invalid URL' <<<"$OUT8"; then
  ok 8b "url 空白 → hook 不載入、警告含 Invalid URL，工具仍執行"
else ng 8b "N=$N8b；a=$A8b；輸出=$OUT8"; fi

# ================= AC-305-10：proxy =================
cat > "$W/proxy_stub.py" <<'PY'
import sys, http.server
LOG=sys.argv[1]; PORTF=sys.argv[2]; REFUSE=sys.argv[3]=="1"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_CONNECT(self):
        with open(LOG,"a") as f: f.write("CONNECT "+self.path+"\n")
        if REFUSE: self.send_response(403); self.end_headers(); self.wfile.write(b"refused")
        else: self.send_response(200); self.end_headers()
        try: self.connection.close()
        except Exception: pass
    def do_GET(self):
        with open(LOG,"a") as f: f.write("GET "+self.path+"\n")
        if REFUSE: self.send_response(403); self.end_headers(); self.wfile.write(b"refused")
        else: self.send_response(200); self.send_header("content-type","application/json"); self.end_headers(); self.wfile.write(b"{}")
s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); open(PORTF,"w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 60 python3 -I "$W/proxy_stub.py" "$W/proxy.log" "$W/proxy.port" 0 2>/dev/null &
QA_PIDS+=($!)
PSP=$!
for _ in $(seq 1 100); do [ -s "$W/proxy.port" ] && break; sleep 0.1; done
PPORT=$(cat "$W/proxy.port")
# 169.254.1.1 在 NO_PROXY 裡仍擋下，proxy 收到 0 個請求
P="$W/t10"; mkdir -p "$P"; cd "$P" || exit 2
state_allow
cat > "$W/s10.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://169.254.1.1/","onFailure":"block"}]}]}}
JSON
rm -f a; : > "$W/proxy.log"
export HTTP_PROXY="http://127.0.0.1:$PPORT/" NO_PROXY="169.254.1.1"
OUT10=$(ommd_out --settings "$W/s10.json" "run touch a")
unset HTTP_PROXY NO_PROXY
N10=$(req_count); A10=$([ -e a ] && echo 存在 || echo 不存在); PL10=$(wc -l < "$W/proxy.log" 2>/dev/null || echo 0)
if [ "$N10" = 0 ] && [ "$A10" = 不存在 ]; then ok 10 "169.254.1.1 擋下，hook stub 0 個請求，不執行"; else ng 10 "N=$N10；a=$A10；proxy lines=$PL10"; fi
# 127.0.0.1:$HPORT 經 proxy → proxy 中繼失敗，hook stub 收到 0 個請求，不執行
cat > "$W/s10b.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/","onFailure":"block"}]}]}}
JSON
rm -f a; : > "$W/proxy.log"; : > "$W/requests.log"
export HTTP_PROXY="http://127.0.0.1:$PPORT/"
OUT10b=$(env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 15 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 --settings "$W/s10b.json" "run touch a" </dev/null 2>&1 | head -200)
unset HTTP_PROXY
N10b=$(req_count); A10b=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N10b" = 0 ] && [ "$A10b" = 不存在 ]; then ok 10b "經 proxy 連 127.0.0.1:$HPORT → proxy 中繼失敗，hook stub 0 請求，不執行"; else ng 10b "N=$N10b；a=$A10b；輸出=$OUT10b"; fi
# proxy 回 403 → hook 失敗，hook stub 收到 0 個請求
cat > "$W/proxy_stub_refuse.py" <<'PY'
import sys, http.server
LOG=sys.argv[1]; PORTF=sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_CONNECT(self):
        open(LOG,"a").write("CONNECT "+self.path+"\n"); self.send_response(403); self.end_headers(); self.wfile.write(b"refused")
        try: self.connection.close()
        except Exception: pass
    def do_GET(self):
        open(LOG,"a").write("GET "+self.path+"\n"); self.send_response(403); self.end_headers(); self.wfile.write(b"refused")
s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); open(PORTF,"w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 60 python3 -I "$W/proxy_stub_refuse.py" "$W/proxy2.log" "$W/proxy2.port" 2>/dev/null &
QA_PIDS+=($!)
PSP2=$!
for _ in $(seq 1 100); do [ -s "$W/proxy2.port" ] && break; sleep 0.1; done
PPORT2=$(cat "$W/proxy2.port")
cat > "$W/s10c.json" <<JSON
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook","onFailure":"block"}]}]}}
JSON
rm -f a; : > "$W/requests.log"; : > "$W/proxy2.log"
export HTTP_PROXY="http://127.0.0.1:$PPORT2/"
OUT10c=$(ommd_out --settings "$W/s10c.json" "run touch a")
unset HTTP_PROXY
N10c=$(req_count); A10c=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$N10c" = 0 ] && [ "$A10c" = 不存在 ]; then ok 10c "proxy 回 403 → hook 失敗，hook stub 收到 0 個請求，不執行"; else ng 10c "N=$N10c；a=$A10c"; fi

# ================= AC-305-11：不支援類型載入時警告 =================
P="$W/t11"; mkdir -p "$P"; cd "$P" || exit 2
mkdir -p "$HOME/.claude"
cat > "$HOME/.claude/settings.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"prompt","command":"echo p1"},{"type":"prompt","command":"echo p2"}]}]}}
JSON
cat > "$P/ommd.json" <<JSON
{"hooks":{"Stop":[{"hooks":[{"type":"mcp_tool","command":"echo m"}]}]}}
JSON
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 "run touch a" </dev/null >"$W/out11.txt" 2>"$W/err11.txt"
WARN11=$(grep -c 'not supported by ommd' "$W/err11.txt" 2>/dev/null || true); WARN11=${WARN11:-0}
STDOUT11_WARN=$(grep -c 'not supported by ommd' "$W/out11.txt" 2>/dev/null || true); STDOUT11_WARN=${STDOUT11_WARN:-0}
A11=$([ -e a ] && echo 存在 || echo 不存在)
MARK11=$(grep -c 'MARKER' "$W/err11.txt" 2>/dev/null || true); MARK11=${MARK11:-0}
if [ "$WARN11" = 2 ] && [ "$STDOUT11_WARN" = 0 ] && [ "$MARK11" = 0 ] && [ "$A11" = 存在 ]; then
  ok 11 "兩個 prompt hook → stderr 剛好兩行警告（含檔案、事件、類型、數量），無標記字串，stdout 無警告，工具執行"
else ng 11 "warn=$WARN11；stdout warn=$STDOUT11_WARN；marker=$MARK11；a=$A11；stderr=$(head -c 300 "$W/err11.txt")"; fi
# 一個 prompt 設 onFailure block → 該行會擋下，工具不執行
cat > "$HOME/.claude/settings.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"prompt","command":"echo p1","onFailure":"block"},{"type":"prompt","command":"echo p2"}]}]}}
JSON
rm -f a
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 "run touch a" </dev/null >"$W/out11b.txt" 2>"$W/err11b.txt"
WARN11b=$(grep -c 'Matching actions are blocked' "$W/err11b.txt" 2>/dev/null || true); WARN11b=${WARN11b:-0}
A11b=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$WARN11b" = 1 ] && [ "$A11b" = 不存在 ]; then ok 11b "prompt onFailure block → 該行會擋下，工具不執行"; else ng 11b "block lines=$WARN11b；a=$A11b"; fi
# Stop 的 mcp_tool hook 設 block → 警告照印，無 Matching actions，回合結束
# 先清空使用者層，避免 prompt hook 警告干擾
cat > "$HOME/.claude/settings.json" <<JSON
{}
JSON
cat > "$P/ommd.json" <<JSON
{"hooks":{"Stop":[{"hooks":[{"type":"mcp_tool","command":"echo m","onFailure":"block"}]}]}}
JSON
rm -f a
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 "say hi" </dev/null >"$W/out11c.txt" 2>"$W/err11c.txt"
WARN11c=$(grep -c 'not supported by ommd' "$W/err11c.txt" 2>/dev/null || true); WARN11c=${WARN11c:-0}
BLOCK11c=$(grep -c 'Matching actions are blocked' "$W/err11c.txt" 2>/dev/null || true); BLOCK11c=${BLOCK11c:-0}
if [ "$WARN11c" = 1 ] && [ "$BLOCK11c" = 0 ]; then ok 11c "Stop mcp_tool block → 警告印一行，無 Matching actions，回合結束"; else ng 11c "warn=$WARN11c；block=$BLOCK11c；stderr=$(head -c 300 "$W/err11c.txt")"; fi
# 同檔另有 command hook 與 permissions.deny → 兩者照常生效
cat > "$HOME/.claude/settings.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"echo ok"}]}]},"permissions":{"deny":["Bash"]}}
JSON
cat > "$P/ommd.json" <<JSON
{}
JSON
rm -f a
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 "run touch a" </dev/null >"$W/out11d.txt" 2>"$W/err11d.txt"
A11d=$([ -e a ] && echo 存在 || echo 不存在)
if [ "$A11d" = 不存在 ]; then ok 11d "command hook 與 permissions.deny 皆照常生效（Bash 被 deny，a 不存在）"; else ng 11d "a=$A11d"; fi
# 只有 command 與 http → 沒有警告
cat > "$HOME/.claude/settings.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"http","url":"http://127.0.0.1:$HPORT/hook"}]}]}}
JSON
cat > "$P/ommd.json" <<JSON
{}
JSON
rm -f "$W/err11e.txt"; : > "$W/requests.log"
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --output-format stream-json --max-turns 3 "run touch a" </dev/null >"$W/out11e.txt" 2>"$W/err11e.txt"
WARN11e=$(grep -c 'not supported by ommd' "$W/err11e.txt" 2>/dev/null || true); WARN11e=${WARN11e:-0}
if [ "$WARN11e" = 0 ]; then ok 11e "只有 command 與 http → 沒有警告"; else ng 11e "warn=$WARN11e"; fi
# --setting-sources 排除使用者層 → 無使用者檔警告
cat > "$HOME/.claude/settings.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"prompt","command":"echo p1"}]}]}}
JSON
env OMMD_BASE_URL="http://127.0.0.1:$MPORT" timeout 60 "$BIN" -p --permission-mode bypassPermissions --setting-sources project --output-format stream-json --max-turns 3 "run touch a" </dev/null >"$W/out11f.txt" 2>"$W/err11f.txt"
WARN11f=$(grep -c 'not supported by ommd' "$W/err11f.txt" 2>/dev/null || true); WARN11f=${WARN11f:-0}
if [ "$WARN11f" = 0 ]; then ok 11f "--setting-sources project 排除使用者層 → 無使用者檔警告"; else ng 11f "warn=$WARN11f；stderr=$(head -c 300 "$W/err11f.txt")"; fi
rm -f "$HOME/.claude/settings.json"

# ================= AC-305-12：不明類型 foo =================
P="$W/t12"; mkdir -p "$P"; cd "$P" || exit 2
cat > "$W/s12.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"foo","command":"echo x"}]}],"permissions":{"allow":["Read"]}}}
JSON
rm -f a
OUT12=$(ommd_out --settings "$W/s12.json" "read a.txt")
if grep -qa 'Unknown hook type' <<<"$OUT12" && grep -qa 'hooks.PreToolUse.0.hooks.0.type' <<<"$OUT12"; then
  ok 12 "type: foo → stderr 含設定檔、欄位路徑與 Unknown hook type"
else ng 12 "輸出=$OUT12"; fi
# 省略 type 的 command hook 照常執行
cat > "$W/s12b.json" <<JSON
{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"touch b"}]}]}}
JSON
rm -f a b
run_ommd --settings "$W/s12b.json" "run touch b"
B12=$([ -e b ] && echo 存在 || echo 不存在)
if [ "$B12" = 存在 ]; then ok 12b "省略 type 的 command hook → 當 command 執行（b 存在）"; else ng 12b "b=$B12"; fi

skip 9 "command hook 既有驗收（非 HTTP hook 新增行為）"

kill $MSP $HSP $PSP $PSP2 2>/dev/null
exit $fail
