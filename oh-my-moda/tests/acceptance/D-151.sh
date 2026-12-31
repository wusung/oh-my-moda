#!/usr/bin/env bash
# 驗收腳本 D-151（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-299-mcp-env-expansion.md 的 AC-299-01～16；任務 D-151 為 REQ-299 的實作）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 本腳本會遞迴刪除 $SB 之下的目錄：沙盒限定在 ommd-sandbox 或 /tmp 之下
case "$SB" in */ommd-sandbox/*|/tmp/*) ;; *) echo "拒絕執行：沙盒 $SB 不在 ommd-sandbox 或 /tmp 之下" >&2; exit 2 ;; esac
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME（INCIDENT-claude-json-purge）：使用者層設定（~/.ommd/settings.json、~/.claude.json）全部落在沙盒。
export HOME="${SB:?}/D-151-home"; rm -rf "${SB:?}/D-151-home"; mkdir -p "$HOME"
W="${SB:?}/D-151-work"; rm -rf "${SB:?}/D-151-work"; mkdir -p "$W"
PORT_CLOSED=9          # 無人監聽的連接埠（連線遭拒）
B="http://127.0.0.1:$PORT_CLOSED"

# ---- 假值與變數（shell 層）。金鑰類一律假值，不讀真實金鑰。
export V1=one EMPTY= NEST='${V1}' T=shell MY_TOKEN=FAKE-D PY=python3 HOSTP=127.0.0.1:$PORT_CLOSED
export NO_PROXY=127.0.0.1,localhost no_proxy=127.0.0.1,localhost
unset UNSET 2>/dev/null || true

# ---- 測試用行程：stdio 伺服器（把收到的 argv 與環境寫入 DUMP_OUT）
cat > "$W/dump.py" <<'PY'
import sys, os, json
with open(os.environ["DUMP_OUT"], "w") as f:
    json.dump({"argv": sys.argv[1:], "env": dict(os.environ)}, f)
PY
DUMP="$W/dump.py"

# ---- 測試用遠端 stub：記錄每次請求的路徑與標頭（JSON Lines），回應 500（健康檢查失敗無妨）
cat > "$W/stub.py" <<'PY'
import sys, json
from http.server import BaseHTTPRequestHandler, HTTPServer
log = sys.argv[2]
class H(BaseHTTPRequestHandler):
    def _h(self):
        n = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(n) if n else b""
        try: method = json.loads(body).get("method")   # 只記 JSON-RPC method 名稱
        except Exception: method = None
        with open(log, "a") as f:
            f.write(json.dumps({"path": self.path, "method": method, "headers": {k: v for k, v in self.headers.items()}}) + "\n")
        self.send_response(500); self.send_header("Content-Length", "0"); self.end_headers()
    do_GET = do_POST = do_DELETE = _h
    def log_message(self, *a): pass
srv = HTTPServer(("127.0.0.1", 0), H)
open(sys.argv[1], "w").write(str(srv.server_address[1]))
srv.serve_forever()
PY
STUB_PORT=""; STUB_PID=""
start_stub() {
  rm -f "$W/stub.port" "$W/stub.log"
  python3 -I "$W/stub.py" "$W/stub.port" "$W/stub.log" >/dev/null 2>&1 &
  STUB_PID=$!
  for _ in $(seq 1 50); do [ -s "$W/stub.port" ] && break; sleep 0.1; done
  STUB_PORT=$(cat "$W/stub.port")
}
stop_stub() { [ -n "$STUB_PID" ] && kill "$STUB_PID" 2>/dev/null; wait "$STUB_PID" 2>/dev/null; STUB_PID=""; }
MODEL_PID=""; trap 'stop_stub; [ -n "$MODEL_PID" ] && kill "$MODEL_PID" 2>/dev/null; wait "$MODEL_PID" 2>/dev/null' EXIT

# 建立專案（git repo）與 .mcp.json；approve <home> <name...> 寫入使用者層核准清單
mkproj() { case "${1:?}" in "${W:?}"/*) rm -rf "${1:?}" ;; *) echo "mkproj 目標不在工作目錄：$1" >&2; return 1 ;; esac; mkdir -p "$1"; (cd "$1" && git init -q -b main && echo a > a && git add a && git -c user.email=qa-d151@example.com -c user.name=qa-d151 commit -qm i); }
approve() { local h=$1; shift; mkdir -p "$h/.ommd"; python3 -I -c 'import json,sys;print(json.dumps({"enabledMcpjsonServers":sys.argv[1:]}))' "$@" > "$h/.ommd/settings.json"; }
# lst <dir> [env…] → mcp list 輸出（最多 200 行）
lst() { local d=$1; shift; (cd "$d" && env "$@" timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200); }
# dumped <file> → 若存在則回傳路徑
dumped() { [ -s "$1" ] && echo yes || echo no; }

# 本機 stub 與連接埠（AC-02、AC-07、AC-08）
start_stub

# 本機模型 stub（讓 ommd -p 不依賴外部模型端點；SA-359 批次 1b QA 需求）
cat > "$W/model-stub.py" <<'PY'
import json, os, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ready = sys.argv[1]
lock = threading.Lock()
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        if self.path == "/v1/models":
            return self._send({"object": "list", "data": [{"id": "mock", "object": "model"}]})
        self.send_response(404); self.end_headers()
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        raw = self.rfile.read(n) if n else b"{}"
        try: req = json.loads(raw)
        except Exception: req = {}
        msgs = req.get("messages") or []
        last = msgs[-1].get("content") if msgs else ""
        text = ""
        if isinstance(last, list):
            text = " ".join(b.get("text", "") for b in last if isinstance(b, dict))
        elif isinstance(last, str):
            text = last
        has_result = any(isinstance(b, dict) and b.get("type") == "tool_result"
                         for m in msgs for b in (m.get("content") or []) if isinstance(m.get("content"), list))
        if has_result:
            content = [{"type": "text", "text": "ok"}]; stop = "end_turn"
        elif "Bash" in text or "env" in text.lower():
            content = [{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": "env"}}]; stop = "tool_use"
        else:
            content = [{"type": "text", "text": "ok"}]; stop = "end_turn"
        self._send({"id": "msg_1", "type": "message", "role": "assistant", "model": "mock",
                    "content": content, "stop_reason": stop, "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}})
srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
with open(ready, "w") as f:
    f.write(str(srv.server_address[1]))
threading.Event().wait()
PY
python3 -I "$W/model-stub.py" "$W/model.port" >/dev/null 2>&1 &
MODEL_PID=$!
for _ in $(seq 1 50); do [ -s "$W/model.port" ] && break; sleep 0.1; done
MODEL_PORT=$(cat "$W/model.port")
export OMMD_BASE_URL="http://127.0.0.1:$MODEL_PORT"
export OMMD_MODEL=mock
export OMMD_AUTH_TOKEN=FAKE-D151-TOKEN

# ============================================================================
# AC-299-01（FR-299-02，C1～C9、C11）：args 與 env 的每種寫法 → 結果與表相同
# AC-299-05（C22）：伺服器 env 的 OWN/REF：REF=${OWN} → 收到 ${OWN}
# ============================================================================
P1="$W/p1"; mkproj "$P1"; approve "$HOME" a01
python3 -I -c '
import json,sys
dump=sys.argv[1]; dump_py=sys.argv[2]
args=["${V1}","x${V1}y","${UNSET}","${UNSET:-dflt}","${UNSET:-}","${UNSET:-a:-b}","${EMPTY}","${EMPTY:-dflt}","$V1","${V1","${}","${ V1 }","${1X:-d}","${V-1:-d}","${V1-d}","${UNSET:=d}","${V1:+z}","${UNSET:-${V1}}","${NEST}","$${V1}","\\${V1}","a b"]
env={"DUMP_OUT":dump,"E_1":"${V1}","E_2":"x${V1}y","E_3":"${UNSET}","E_4":"${UNSET:-dflt}","E_5":"${UNSET:-}","E_6":"${EMPTY}","E_7":"${EMPTY:-dflt}","E_8":"${NEST}","OWN":"x","REF":"${OWN}"}
json.dump({"mcpServers":{"a01":{"command":"python3","args":[sys.argv[2]]+args,"env":env}}},open(sys.argv[3],"w"))
' "$W/a01.json" "$DUMP" "$P1/.mcp.json"
lst "$P1" >/dev/null
python3 -I - "$W/a01.json" <<'PY' > "$W/ac01.out"
import json,sys
d=json.load(open(sys.argv[1]))
exp=["one","xoney","${UNSET}","dflt","","a:-b","","","$V1","${V1","${}","${ V1 }","${1X:-d}","${V-1:-d}","${V1-d}","${UNSET:=d}","${V1:+z}","${V1}","${V1}","$one","\\one","a b"]
got=d["argv"]
bad=[(i,e,g) for i,(e,g) in enumerate(zip(exp,got)) if e!=g]
if len(got)!=len(exp): bad.append(("len",len(exp),len(got)))
print("OK args" if not bad else "NG args "+repr(bad))
envexp={"E_1":"one","E_2":"xoney","E_3":"${UNSET}","E_4":"dflt","E_5":"","E_6":"","E_7":"","E_8":"${V1}"}
ebad=[(k,v,d["env"].get(k)) for k,v in envexp.items() if d["env"].get(k)!=v]
print("OK env" if not ebad else "NG env "+repr(ebad))
print("OK ref" if d["env"].get("REF")=="${OWN}" else "NG ref "+repr(d["env"].get("REF")))
PY
if grep -q '^OK args' "$W/ac01.out" && grep -q '^OK env' "$W/ac01.out"; then
  ok AC-299-01 "C1～C9、C11 於 args 與 env 的 22 個 args 與 8 個 env 值全部與表相同（$(grep -c '' "$W/ac01.out") 項檢查）。"
else
  ng AC-299-01 "展開結果與表不符：$(cat "$W/ac01.out")"
fi
if grep -q '^OK ref' "$W/ac01.out"; then
  ok AC-299-05 "伺服器 env OWN=x、REF=\${OWN}：伺服器收到 REF=\${OWN}（不再展開）。"
else
  ng AC-299-05 "REF 未保持原文：$(grep '^NG ref' "$W/ac01.out")"
fi

# ============================================================================
# AC-299-02（FR-299-01）：command 的 ${PY}、${NOCMD:-python3} 啟動成功；
#   遠端 url http://${HOSTP}/${V1}、標頭 <${V1}> → stub 收到 /one、<one>；
#   env 鍵名含 ${V1} → 不展開（鍵名維持原文）
# ============================================================================
P2="$W/p2"; mkproj "$P2"; approve "$HOME" a02a a02b a02c
python3 -I -c '
import json,sys
dump,dump_py,port=sys.argv[1],sys.argv[2],sys.argv[3]
srv={
 "a02a":{"command":"${NOCMD:-python3}","args":[dump_py,"cmd-a"],"env":{"DUMP_OUT":dump.replace(".json","-a.json")}},
 "a02b":{"command":"${PY}","args":[dump_py,"cmd-b"],"env":{"DUMP_OUT":dump.replace(".json","-b.json"),"K${V1}":"kv"}},
 "a02c":{"url":"http://${HOSTP}/${V1}","headers":{"X-V":"<${V1}>"}},
}
json.dump({"mcpServers":srv},open(sys.argv[4],"w"))
' "$W/a02.json" "$DUMP" "$STUB_PORT" "$P2/.mcp.json"
: > "$W/stub.log"
lst "$P2" HOSTP="127.0.0.1:$STUB_PORT" >/dev/null
r2=""
[ -s "$W/a02-a.json" ] && r2="$r2 a-ok" || r2="$r2 a-missing"
[ -s "$W/a02-b.json" ] && r2="$r2 b-ok" || r2="$r2 b-missing"
python3 -I - "$W/a02-b.json" "$W/stub.log" >"$W/ac02.out" 2>&1 <<'PY'
import json,sys,os
d=json.load(open(sys.argv[1]))
keyok = ("K${V1}" in d["env"]) and ("Kone" not in d["env"])
print("OK envkey" if keyok else "NG envkey keys="+repr([k for k in d["env"] if k.startswith("K")]))
lines=[json.loads(l) for l in open(sys.argv[2]) if l.strip()]
hit=[x for x in lines if x["path"]=="/one" and x["headers"].get("x-v")=="<one>"]
print("OK stub" if hit else "NG stub "+repr(lines[:3]))
PY
if grep -q 'a-ok' <<<"$r2" && grep -q 'b-ok' <<<"$r2" && grep -q '^OK stub' "$W/ac02.out" && grep -q '^OK envkey' "$W/ac02.out"; then
  ok AC-299-02 "command \${NOCMD:-python3} 與 \${PY} 啟動成功；url 與標頭展開為 /one 與 <one>；env 鍵名 K\${V1} 維持原文。"
else
  ng AC-299-02 "$r2 $(cat "$W/ac02.out")"
fi

# ============================================================================
# AC-299-03（FR-299-01）：user、local、已核准的 project、--mcp-config（以 ommd -p 測）
# 四種來源的 stdio 伺服器都收到展開後的值；健康檢查收到的值相同
# ============================================================================
P3="$W/p3"; mkproj "$P3"
(cd "$P3" && timeout 60 "$BIN" mcp add --scope user s03u python3 "$DUMP" '${V1}' </dev/null >/dev/null 2>&1)
(cd "$P3" && timeout 60 "$BIN" mcp add --scope local s03l python3 "$DUMP" '${V1}' </dev/null >/dev/null 2>&1)
python3 -I -c '
import json,sys
json.dump({"mcpServers":{"s03p":{"command":"python3","args":[sys.argv[1],"${V1}"],"env":{"DUMP_OUT":sys.argv[2]}}}},open(sys.argv[3],"w"))
' "$DUMP" "$W/s03p.json" "$P3/.mcp.json"
approve "$HOME" s03p
python3 -I -c '
import json,sys
json.dump({"mcpServers":{"s03m":{"command":"python3","args":[sys.argv[1],"${V1}"],"env":{"DUMP_OUT":sys.argv[2]}}}},open(sys.argv[3],"w"))
' "$DUMP" "$W/s03m.json" "$W/s03-mcp-config.json"
# user / local 以 mcp add 寫入，於 mcp list 健康檢查時執行（DUMP_OUT 由 add 時的 env 未設，改以 -e 寫入）
(cd "$P3" && timeout 60 "$BIN" mcp remove s03u </dev/null >/dev/null 2>&1; timeout 60 "$BIN" mcp remove s03l </dev/null >/dev/null 2>&1)
(cd "$P3" && timeout 60 "$BIN" mcp add --scope user --env "DUMP_OUT=$W/s03u.json" s03u python3 "$DUMP" '${V1}' </dev/null >/dev/null 2>&1)
(cd "$P3" && timeout 60 "$BIN" mcp add --scope local --env "DUMP_OUT=$W/s03l.json" s03l python3 "$DUMP" '${V1}' </dev/null >/dev/null 2>&1)
lst "$P3" >/dev/null
(cd "$P3" && timeout 90 "$BIN" -p "回覆 ok" --mcp-config "$W/s03-mcp-config.json" </dev/null >/dev/null 2>&1)
r3=""
for n in s03u s03l s03p s03m; do
  case $n in s03u) f="$W/s03u.json";; s03l) f="$W/s03l.json";; s03p) f="$W/s03p.json";; s03m) f="$W/s03m.json";; esac
  v=$(python3 -I -c 'import json,sys;d=json.load(open(sys.argv[1]));print(d["argv"][0] if d["argv"] else "")' "$f" 2>/dev/null || echo "?")
  r3="$r3 $n=$v"
done
if grep -q 's03u=one' <<<"$r3" && grep -q 's03l=one' <<<"$r3" && grep -q 's03p=one' <<<"$r3" && grep -q 's03m=one' <<<"$r3"; then
  ok AC-299-03 "user、local、已核准 project、--mcp-config 四種來源的 stdio 伺服器都收到展開值 one（$r3）。"
else
  ng AC-299-03 "來源展開不一致：$r3"
fi
# AC-299-03 的會話內工具呼叫值：見檔尾「補測」段

# ============================================================================
# AC-299-04（FR-299-03，C21）：shell T=shell；專案層與 local 層 env T=pset → ${T} 為 shell
# 資料夾已信任與未信任各一次。D-145 完成後的使用者層、--settings、managed：依 REQ 尚未實作，未測。
# ============================================================================
P4="$W/p4"; mkproj "$P4"; approve "$HOME" s04p
python3 -I -c '
import json,sys
json.dump({"mcpServers":{"s04p":{"command":"python3","args":[sys.argv[1],"${T}"],"env":{"DUMP_OUT":sys.argv[2],"T":"pset"}}}},open(sys.argv[3],"w"))
' "$DUMP" "$W/s04p.json" "$P4/.mcp.json"
rm -f "$W/s04p.json"; lst "$P4" T=shell OMMD_TRUST_WORKSPACE=1 >/dev/null
t_trusted=$(python3 -I -c 'import json,sys;d=json.load(open(sys.argv[1]));print(d["argv"][0], d["env"].get("T"))' "$W/s04p.json" 2>/dev/null || echo "?")
rm -f "$W/s04p.json"; lst "$P4" T=shell >/dev/null
t_untrusted=$(python3 -I -c 'import json,sys;d=json.load(open(sys.argv[1]));print(d["argv"][0], d["env"].get("T"))' "$W/s04p.json" 2>/dev/null || echo "?")
if [ "$t_trusted" = "shell pset" ] && [ "$t_untrusted" = "shell pset" ]; then
  ok AC-299-04 "專案層 env T=pset 不參與展開：${T} 為 shell（信任與未信任皆然）；伺服器行程環境 T=pset（C21）。"
else
  ng AC-299-04 "專案層 env 影響展開：信任=$t_trusted 未信任=$t_untrusted"
fi
skip AC-299-04-D145 "D-145 完成後另測（使用者層、--settings、managed 的 T 蓋過 shell）：REQ 明定待 D-145，本版未測"

# ============================================================================
# AC-299-06（FR-299-04）：啟動環境設 D-116 清單變數（假值）
#   stdio env 寫 K=${MODA_API_KEY}、ANTHROPIC_API_KEY=${ANTHROPIC_API_KEY} → 收到這兩個假值，其他金鑰變數都不存在
#   沒寫 env 的伺服器 → 清單內變數都不存在
# ============================================================================
P6="$W/p6"; mkproj "$P6"; approve "$HOME" a06 a06b
KEYS="OMMD_AUTH_TOKEN ANTHROPIC_AUTH_TOKEN OMMD_API_KEY OMMD_REMOTE_KEY OMMD_REMOTE_KEYS OMD_REMOTE_KEY OMD_REMOTE_KEYS MCP_CLIENT_SECRET"
python3 -I -c '
import json,sys
dump,dump_py=sys.argv[1],sys.argv[2]
json.dump({"mcpServers":{
 "a06":{"command":"python3","args":[dump_py],"env":{"DUMP_OUT":dump.replace(".json","-6a.json"),"K":"${MODA_API_KEY}","ANTHROPIC_API_KEY":"${ANTHROPIC_API_KEY}"}},
 "a06b":{"command":"python3","args":[dump_py],"env":{"DUMP_OUT":dump.replace(".json","-6b.json")}}}},open(sys.argv[3],"w"))
' "$W/a06.json" "$DUMP" "$P6/.mcp.json"
env_args=(MODA_API_KEY=FAKE-K ANTHROPIC_API_KEY=FAKE-A)
for k in $KEYS; do env_args+=("$k=FAKE-X"); done
lst "$P6" "${env_args[@]}" >/dev/null
r6=$(python3 -I - "$W/a06-6a.json" "$W/a06-6b.json" $KEYS <<'PY'
import json,sys
a=json.load(open(sys.argv[1]))["env"]; b=json.load(open(sys.argv[2]))["env"]; keys=sys.argv[3:]
bad=[]
if a.get("K")!="FAKE-K": bad.append(("K",a.get("K")))
if a.get("ANTHROPIC_API_KEY")!="FAKE-A": bad.append(("ANTHROPIC_API_KEY",a.get("ANTHROPIC_API_KEY")))
for k in keys:
    if k in a: bad.append(("a06 leaks",k))
    if k in b: bad.append(("a06b leaks",k))
print("OK" if not bad else "NG "+repr(bad))
PY
)
if [ "$r6" = "OK" ]; then
  ok AC-299-06 "stdio env 收到 K=FAKE-K、ANTHROPIC_API_KEY=FAKE-A；清單內其他金鑰變數（$(wc -w <<<"$KEYS") 個已設）都不存在；未寫 env 的伺服器也都不存在。"
else
  ng AC-299-06 "$r6"
fi

# ============================================================================
# AC-299-07（FR-299-05）：FR-299-05 表中每個名稱，標頭 <${NAME}>、<${NAME:-d}> → stub 都收到 <>，無警告。
# 已設（假值）與未設各一次。含 * 的名稱各取一個實例；小寫的 moda_api_key、https_proxy 相同。
# ============================================================================
NAMES="ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_CUSTOM_HEADERS ANTHROPIC_IDENTITY_TOKEN ANTHROPIC_IDENTITY_TOKEN_FILE CLAUDE_CODE_OAUTH_TOKEN CLAUDE_CODE_OAUTH_REFRESH_TOKEN CLAUDE_CODE_OAUTH_SCOPES CLAUDE_CODE_MESSAGING_TOKEN CLAUDE_CODE_CLIENT_CERT CLAUDE_CODE_CLIENT_KEY CLAUDE_CODE_CLIENT_KEY_PASSPHRASE CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR CLAUDE_CODE_WEBSOCKET_AUTH_FILE_DESCRIPTOR CLAUDE_TRUSTED_DEVICE_TOKEN MCP_CLIENT_SECRET ANTHROPIC_AWS_API_KEY ANTHROPIC_FOUNDRY_API_KEY ANTHROPIC_FOUNDRY_AUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK AWS_SECRET_ACCESS_KEY AWS_SESSION_TOKEN AWS_CONTAINER_AUTHORIZATION_TOKEN AWS_CONTAINER_CREDENTIALS_FULL_URI AWS_WEB_IDENTITY_TOKEN_FILE AZURE_CLIENT_SECRET AZURE_CLIENT_CERTIFICATE_PATH AZURE_CLIENT_CERTIFICATE_PASSWORD AZURE_PASSWORD AZURE_FEDERATED_TOKEN_FILE GOOGLE_APPLICATION_CREDENTIALS GOOGLE_OAUTH_ACCESS_TOKEN CLOUDSDK_AUTH_ACCESS_TOKEN HTTP_PROXY HTTPS_PROXY ALL_PROXY NPM_TOKEN NODE_AUTH_TOKEN PYPI_TOKEN TWINE_USERNAME TWINE_PASSWORD PIP_INDEX_URL PIP_EXTRA_INDEX_URL UV_INDEX_URL UV_EXTRA_INDEX_URL UV_DEFAULT_INDEX UV_PUBLISH_TOKEN UV_PUBLISH_PASSWORD POETRY_PYPI_TOKEN_MYREPO POETRY_HTTP_BASIC_MYREPO_PASSWORD CARGO_REGISTRY_TOKEN CARGO_REGISTRIES_MYREG_TOKEN GEM_HOST_API_KEY COMPOSER_AUTH ACTIONS_ID_TOKEN_REQUEST_TOKEN ACTIONS_ID_TOKEN_REQUEST_URL ACTIONS_RUNTIME_TOKEN DEFAULT_WORKFLOW_TOKEN OVERRIDE_GITHUB_TOKEN INPUT_ANTHROPIC_API_KEY SSH_SIGNING_KEY VAULT_TOKEN GIT_CONFIG_PARAMETERS OTEL_EXPORTER_OTLP_ENDPOINT MODA_API_KEY OMMD_API_KEY OMMD_AUTH_TOKEN OMMD_REMOTE_KEY OMMD_REMOTE_KEYS OMD_API_KEY OMD_AUTH_TOKEN OMD_REMOTE_KEY OMD_REMOTE_KEYS moda_api_key https_proxy"
P7="$W/p7"; mkproj "$P7"; approve "$HOME" a07a a07b a07c a07d a07e a07f a07g a07h a07i a07j a07k a07l a07m a07n a07o a07p a07q a07r
# 每台伺服器最多 8 個名稱（16 個標頭），避免單一請求標頭過多（HTTP 431）
python3 -I -c '
import json,sys
names=sys.argv[1].split(); chunks=[names[i:i+8] for i in range(0,len(names),8)]
srv={}
for ci,ch in enumerate(chunks):
    hdr={}
    for i,n in enumerate(ch):
        hdr["X-A%d"%i]="<${%s}>"%n
        hdr["X-B%d"%i]="<${%s:-d}>"%n
    srv["a07%s"%chr(ord("a")+ci)]={"url":"http://${HOSTP}/names%d"%ci,"headers":hdr}
json.dump({"mcpServers":srv},open(sys.argv[2],"w"))
print(len(chunks))
' "$NAMES" "$P7/.mcp.json" > "$W/ac07-chunks.txt"
nchunks=$(cat "$W/ac07-chunks.txt")
check7() { # check7 <stub.log> <伺服器數>：每個請求的 X-A*/X-B* 必須為 <>；每台伺服器各 1 個 server/discover 與 1 個 initialize
# REQ-261 FR-261-09、REQ-319 FR-319-01：先送 server/discover 探測；stub 回錯誤（500）→ 退回 initialize 握手。
  python3 -I - "$1" "$2" <<'PY'
import json,sys
lines=[json.loads(l) for l in open(sys.argv[1]) if l.strip()]
need=int(sys.argv[2])
bad=[]
for x in lines:
    for k,v in x["headers"].items():
        if k.lower().startswith(("x-a","x-b")) and v!="<>": bad.append((k,v))
want=sorted(("/names%d"%i,m) for i in range(need) for m in ("initialize","server/discover"))
got=sorted((x["path"],str(x.get("method"))) for x in lines)
if got!=want: bad.append(("requests",len(lines),2*need,got[:4]))
print("OK" if not bad else "NG "+repr(bad[:5]))
PY
}
# 已設（假值）
set_args=(); for n in $NAMES; do set_args+=("$n=FAKE-V"); done
: > "$W/stub.log"; lst "$P7" HOSTP="127.0.0.1:$STUB_PORT" "${set_args[@]}" > "$W/ac07-set.txt"
r7s=$(check7 "$W/stub.log" "$nchunks")
# 未設
unset_args=(); for n in $NAMES; do unset_args+=("-u" "$n"); done
: > "$W/stub.log"; (cd "$P7" && env "${unset_args[@]}" HOSTP="127.0.0.1:$STUB_PORT" timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200) > "$W/ac07-unset.txt"
r7u=$(check7 "$W/stub.log" "$nchunks")
warn7=$(cat "$W/ac07-set.txt" "$W/ac07-unset.txt" | grep -c "Missing environment" || true)
if [ "$r7s" = "OK" ] && [ "$r7u" = "OK" ] && [ "$warn7" = "0" ]; then
  ok AC-299-07 "FR-299-05 清單 $(wc -w <<<"$NAMES") 個名稱（含 *實例與小寫）在已設與未設時，標頭 <\${NAME}>、<\${NAME:-d}> 都收到 <>（$nchunks 個請求）；無缺少變數警告。"
else
  ng AC-299-07 "已設：$r7s；未設：$r7u；警告行數=$warn7"
fi

# ============================================================================
# AC-299-08（FR-299-05）：url 寫 ?k=${MODA_API_KEY}&t=${MY_TOKEN} → stub 收到 ?k=&t=<假值>；
# debug log 有 MODA_API_KEY 名稱、無任何假值
# ============================================================================
P8="$W/p8"; mkproj "$P8"; approve "$HOME" a08
python3 -I -c '
import json,sys
json.dump({"mcpServers":{"a08":{"url":"http://${HOSTP}/x?k=${MODA_API_KEY}&t=${MY_TOKEN}"}}},open(sys.argv[1],"w"))
' "$P8/.mcp.json"
: > "$W/stub.log"
(cd "$P8" && env MY_TOKEN=FAKE-D MODA_API_KEY=FAKE-K HOSTP="127.0.0.1:$STUB_PORT" timeout 60 "$BIN" --debug-file "$W/ac08-debug.log" mcp list </dev/null >/dev/null 2>&1)
r8=$(python3 -I - "$W/stub.log" "$W/ac08-debug.log" <<'PY'
import json,sys,os
lines=[json.loads(l) for l in open(sys.argv[1]) if l.strip()]
hit=[x for x in lines if x["path"]=="/x?k=&t=FAKE-D"]
dbg=open(sys.argv[2],errors="replace").read() if os.path.exists(sys.argv[2]) else ""
bad=[]
if not hit: bad.append(("stub", [x["path"] for x in lines][:3]))
if "MODA_API_KEY" not in dbg: bad.append(("debug-name-missing",))
if "FAKE-K" in dbg or "FAKE-D" in dbg: bad.append(("debug-leaks-fake",))
print("OK" if not bad else "NG "+repr(bad))
PY
)
if [ "$r8" = "OK" ]; then
  ok AC-299-08 "url 的 MODA_API_KEY 為空、MY_TOKEN 為 FAKE-D：stub 收到 /x?k=&t=FAKE-D；debug log 有 MODA_API_KEY 名稱且無假值。"
else
  ng AC-299-08 "$r8"
fi

# ============================================================================
# AC-299-09（C32、C33）：${API_KEY}、${GITHUB_TOKEN} 於 stdio args 照常展開（C35）。
# 遠端 url 內 ${OMMD_BASE_URL}、${MODA_ENDPOINT}、${ANTHROPIC_BASE_URL}：正常值照常展開；含帳號密碼 → 空字串（FR-299-05）。
# ============================================================================
P9="$W/p9"; mkproj "$P9"; approve "$HOME" a09a a09b
python3 -I -c '
import json,sys
dump,dump_py,port=sys.argv[1],sys.argv[2],sys.argv[3]
json.dump({"mcpServers":{
 "a09a":{"command":"python3","args":[dump_py,"${API_KEY}","${GITHUB_TOKEN}"],"env":{"DUMP_OUT":dump}},
 "a09b":{"url":"http://${HOSTP}/b?b=${OMMD_BASE_URL}&m=${MODA_ENDPOINT}&a=${ANTHROPIC_BASE_URL}"}}},open(sys.argv[4],"w"))
' "$W/a09-stdio.json" "$DUMP" "$STUB_PORT" "$P9/.mcp.json"
: > "$W/stub.log"; rm -f "$W/a09-stdio.json"
lst "$P9" HOSTP="127.0.0.1:$STUB_PORT" API_KEY=FAKE-API GITHUB_TOKEN=FAKE-GH OMMD_BASE_URL="http://127.0.0.1:$STUB_PORT" MODA_ENDPOINT="http://127.0.0.1:8" ANTHROPIC_BASE_URL="http://127.0.0.1:7" >/dev/null
r9a=$(python3 -I - "$W/a09-stdio.json" "$W/stub.log" "$STUB_PORT" <<'PY'
import json,sys
a=json.load(open(sys.argv[1]))["argv"]
lines=[json.loads(l) for l in open(sys.argv[2]) if l.strip()]
want="/b?b=http://127.0.0.1:%s&m=http://127.0.0.1:8&a=http://127.0.0.1:7" % sys.argv[3]
ok_stdio = a==["FAKE-API","FAKE-GH"]
ok_remote = any(x["path"]==want for x in lines)
print("OK" if ok_stdio and ok_remote else "NG stdio=%r remote_paths=%r" % (a,[x["path"] for x in lines][:3]))
PY
)
: > "$W/stub.log"
lst "$P9" HOSTP="127.0.0.1:$STUB_PORT" API_KEY=FAKE-API GITHUB_TOKEN=FAKE-GH OMMD_BASE_URL="http://u:p@127.0.0.1:$STUB_PORT" MODA_ENDPOINT="http://127.0.0.1:8" ANTHROPIC_BASE_URL="http://u:p@127.0.0.1:7" >/dev/null
r9b=$(python3 -I - "$W/stub.log" <<'PY'
import json,sys
lines=[json.loads(l) for l in open(sys.argv[1]) if l.strip()]
ok = any(x["path"]=="/b?b=&m=http://127.0.0.1:8&a=" for x in lines)
print("OK" if ok else "NG paths=%r" % [x["path"] for x in lines][:3])
PY
)
if [ "$r9a" = "OK" ] && [ "$r9b" = "OK" ]; then
  ok AC-299-09 "stdio args 的 \${API_KEY}、\${GITHUB_TOKEN} 照常展開；遠端 url：正常的 OMMD_BASE_URL、MODA_ENDPOINT、ANTHROPIC_BASE_URL 展開，含帳號密碼者為空。"
else
  ng AC-299-09 "a=$r9a；b=$r9b"
fi

# ============================================================================
# AC-299-10（FR-299-12）：啟動環境設 MCP_CLIENT_SECRET → stdio MCP 子行程沒有此變數（另五種子行程見驗收檔）
# ============================================================================
P10="$W/p10"; mkproj "$P10"; approve "$HOME" a10
python3 -I -c '
import json,sys
json.dump({"mcpServers":{"a10":{"command":"python3","args":[sys.argv[1]],"env":{"DUMP_OUT":sys.argv[2]}}}},open(sys.argv[3],"w"))
' "$DUMP" "$W/a10.json" "$P10/.mcp.json"
rm -f "$W/a10.json"; lst "$P10" MCP_CLIENT_SECRET=FAKE-M >/dev/null
r10=$(python3 -I -c 'import json,sys;d=json.load(open(sys.argv[1]));print("absent" if "MCP_CLIENT_SECRET" not in d["env"] else "present")' "$W/a10.json" 2>/dev/null || echo "?")
# Bash 子行程：以 bypass 模式呼叫 Bash 執行 env；結果必須含 PATH= 才算有效證據
(cd "$P10" && env MCP_CLIENT_SECRET=FAKE-M timeout 120 "$BIN" --permission-mode bypassPermissions -p "請用 Bash 工具執行 env，原文回傳" </dev/null >/dev/null 2>&1)
sess=$(ls -t "$HOME"/.moda/sessions/*.messages.jsonl 2>/dev/null | head -1)
rb=$(python3 -I -c '
import json,sys
txt=open(sys.argv[1]).read()
has_path = "PATH=" in txt
leak = "FAKE-M" in txt or "MCP_CLIENT_SECRET=" in txt
print("valid-noleak" if has_path and not leak else ("leak" if leak else "no-evidence"))
' "$sess" 2>/dev/null || echo "no-evidence")
if [ "$r10" = "absent" ] && [ "$rb" = "valid-noleak" ]; then
  ok AC-299-10 "stdio MCP 子行程沒有 MCP_CLIENT_SECRET；Bash 子行程的 env 輸出（工具結果含 PATH=）不含該變數或假值。"
else
  ng AC-299-10 "stdio=$r10；Bash=$rb"
fi
# AC-299-10 的 hook、statusLine、mcp add --client-id：見檔尾「補測」段；外掛安裝命令不適用（D-418）

# ============================================================================
# AC-299-11（FR-299-08）：假值 MY_TOKEN=FAKE-D、預設 DFLT-S。四種伺服器（成功、遭拒、網址無效、指令不存在）
# mcp list、mcp get、ommd -p 的 stdout／stderr／--debug-file 都不含 FAKE-D、DFLT-S；mcp list 顯示 ${MY_TOKEN}、${UNSET}
# ============================================================================
P11="$W/p11"; mkproj "$P11"; approve "$HOME" ok11 ref11 bad11 cmd11
python3 -I -c '
import json,sys
dump=sys.argv[1]
json.dump({"mcpServers":{
 "ok11":{"command":"python3","args":[sys.argv[2],"${MY_TOKEN}","${UNSET:-DFLT-S}"],"env":{"DUMP_OUT":sys.argv[3]}},
 "ref11":{"url":"http://127.0.0.1:9/${MY_TOKEN}/${UNSET:-DFLT-S}"},
 "bad11":{"url":"http://[${MY_TOKEN}/${UNSET:-DFLT-S}"},
 "cmd11":{"command":"nosuchcmd-${MY_TOKEN}","args":["${UNSET:-DFLT-S}"]}}},open(sys.argv[4],"w"))
' "$DUMP" "$DUMP" "$W/ok11.json" "$P11/.mcp.json"
out11=$( (cd "$P11" && timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200) ; for n in ok11 ref11 bad11 cmd11; do (cd "$P11" && timeout 60 "$BIN" mcp get "$n" </dev/null 2>&1 | head -60); done ; (cd "$P11" && timeout 90 "$BIN" -p "回覆 ok" --debug-file "$W/ac11-debug.log" --mcp-config "$P11/.mcp.json" </dev/null 2>&1 | head -200) )
leak11=$(grep -c -e 'FAKE-D' -e 'DFLT-S' <<<"$out11" || true)
dbg11=0; [ -f "$W/ac11-debug.log" ] && dbg11=$(grep -c -e 'FAKE-D' -e 'DFLT-S' "$W/ac11-debug.log" || true)
show11=$(grep -c -F '${MY_TOKEN}' <<<"$(cd "$P11" && timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200)" || true)
show11u=$(grep -c -F '${UNSET}' <<<"$(cd "$P11" && timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200)" || true)
if [ "$leak11" = "0" ] && [ "$dbg11" = "0" ] && [ "$show11" -ge 1 ] && [ "$show11u" -ge 1 ]; then
  ok AC-299-11 "四種伺服器的 mcp list、mcp get、-p 的 stdout／stderr、--debug-file 都不含 FAKE-D、DFLT-S；mcp list 顯示 \${MY_TOKEN} 與 \${UNSET}。"
else
  ng AC-299-11 "洩漏行數：輸出=$leak11 debug=$dbg11；顯示 \${MY_TOKEN}=$show11、\${UNSET}=$show11u"
fi
# AC-299-11 的模型請求全文：見檔尾「補測」段

# ============================================================================
# AC-299-12（FR-299-09）：${UNSET} → mcp list 警告含設定檔、伺服器名稱與 UNSET；
# ${UNSET:-d}、${EMPTY} 與遠端 ${MODA_API_KEY} → 無警告
# ============================================================================
P12="$W/p12"; mkproj "$P12"
python3 -I -c '
import json,sys
json.dump({"mcpServers":{
 "w-unset":{"command":"python3","args":["${UNSET}"]},
 "w-default":{"command":"python3","args":["${UNSET:-d}"]},
 "w-empty":{"command":"python3","args":["${EMPTY}"]},
 "w-remote":{"url":"http://127.0.0.1:9/${MODA_API_KEY}"}}},open(sys.argv[1],"w"))
' "$P12/.mcp.json"
out12=$(lst "$P12" MODA_API_KEY=FAKE-K)
warn12=$(grep '^警告' <<<"$out12" || true)
n12=$(grep -c '^警告' <<<"$out12" || true)
if [ "$n12" -ge 1 ] && grep -q 'w-unset' <<<"$warn12" && grep -q 'UNSET' <<<"$warn12" && grep -q '.mcp.json' <<<"$warn12" \
   && ! grep -q 'w-default\|w-empty\|w-remote' <<<"$warn12"; then
  ok AC-299-12 "\${UNSET} 的警告含設定檔路徑、伺服器名稱 w-unset 與 UNSET；\${UNSET:-d}、\${EMPTY}、遠端 \${MODA_API_KEY} 無警告（警告 $n12 行）。"
else
  ng AC-299-12 "警告內容不符：$warn12"
fi

# ============================================================================
# AC-299-13（FR-299-10）：互動模式（pty）未核准的 .mcp.json → 核准畫面顯示未展開原文與變數名稱，金鑰標示，無假值，伺服器未啟動
# ============================================================================
P13="$W/p13"; mkproj "$P13"; rm -rf "$HOME/.ommd"; mkdir -p "$HOME/.ommd"
python3 -I -c '
import json,sys
dump,dump_py=sys.argv[1],sys.argv[2]
json.dump({"mcpServers":{
 "q13":{"command":"${X:-python3}","args":[dump_py,"${MY_TOKEN}"],"env":{"DUMP_OUT":dump,"MK":"${MODA_API_KEY}"}},
 "r13":{"url":"http://127.0.0.1:9/","headers":{"Authorization":"Bearer ${MODA_API_KEY}"}}}},open(sys.argv[3],"w"))
' "$W/q13.json" "$DUMP" "$P13/.mcp.json"
rm -f "$W/q13.json"
cat > "$W/ui.py" <<'PY'
import os, pty, sys, time, select, re, signal
steps_file, log_file, cmd = sys.argv[1], sys.argv[2], sys.argv[3:]
pid, fd = pty.fork()
if pid == 0:
    os.execvp(cmd[0], cmd)
buf = b""
def clean(b):
    t = re.sub(rb"\x1b\[[0-9;?]*[A-Za-z]|\x1b[()][A-Za-z0-9]|\x1b[=>]|\x1b\][^\x07]*\x07", b"", b)
    return t.replace(b"\r", b"").decode(errors="replace")
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try: d = os.read(fd, 65536)
            except OSError: return
            if not d: return
            buf += d
def count(rx): return len(re.findall(rx, clean(buf)))
for line in open(steps_file, encoding="utf-8"):
    line = line.rstrip("\n")
    if not line or line.startswith("#"): continue
    parts = line.split("|"); kind = parts[0]
    if kind == "W":
        n, rx = int(parts[1]), parts[2]; t_end = time.time() + 90
        while time.time() < t_end and count(rx) < n: pump(0.2)
        print(f"W {rx!r} n={n} got={count(rx)}" + ("" if count(rx) >= n else " W-timeout"))
    elif kind == "S":
        os.write(fd, parts[1].replace("\\r", "\r").encode("utf-8")); print("S sent")
    elif kind == "P":
        pump(float(parts[1]))
pump(0.5)
open(log_file, "w", encoding="utf-8").write(clean(buf))
try: os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
except Exception: pass
print("UI END")
PY
printf 'W|1|選擇 \\[y/a/N\\]\nP|1\nS|n\\r\nP|2\n' > "$W/13b.steps"
(cd "$P13" && env MY_TOKEN=FAKE-D MODA_API_KEY=FAKE-K OMMD_TRUST_WORKSPACE=1 timeout 150 python3 -I "$W/ui.py" "$W/13b.steps" "$W/13.log" "$BIN" </dev/null >"$W/13.out" 2>&1)
scr13=$(cat "$W/13.log" 2>/dev/null || true)
chk=""
grep -q '\${X:-python3}' <<<"$scr13" && chk="$chk raw-cmd"
grep -q '\${MY_TOKEN}' <<<"$scr13" && chk="$chk raw-arg"
grep -q 'MODA_API_KEY' <<<"$scr13" && chk="$chk key-name"
grep -q 'Bearer \${MODA_API_KEY}' <<<"$scr13" && chk="$chk raw-header"
leak13=0; grep -q -e 'FAKE-D' -e 'FAKE-K' <<<"$scr13" && leak13=1
notstart13=1; [ -s "$W/q13.json" ] && notstart13=0
if [ "$leak13" = 0 ] && [ "$notstart13" = 1 ] && grep -q 'raw-cmd' <<<"$chk" && grep -q 'raw-arg' <<<"$chk" && grep -q 'key-name' <<<"$chk" && grep -q 'raw-header' <<<"$chk"; then
  ok AC-299-13 "核准畫面顯示未展開原文（\${X:-python3}、\${MY_TOKEN}、Bearer \${MODA_API_KEY}）與變數名稱 MODA_API_KEY，無 FAKE-D／FAKE-K，伺服器未啟動（檢查項：$chk）。金鑰標示與「不會送出」註記未逐字比對，見驗收檔。"
else
  ng AC-299-13 "核准畫面檢查失敗：項目=$chk 洩漏=$leak13 已啟動=$((1-notstart13))"
fi
# AC-299-13 的逐字標示與控制字元：見檔尾「補測」段

# ============================================================================
# AC-299-14（FR-299-11）：T=tv，mcp add 以 -e K='${T}'、參數 ${T}、--header 'X-1: ${T:-d}' 新增，add-json 以含 ${T:-d} 的 url 新增 →
# 設定檔逐字保留，不含 tv；之後 mcp remove 另一伺服器，其餘項目仍是原文
# ============================================================================
P14="$W/p14"; mkproj "$P14"
(cd "$P14" && env T=tv timeout 60 "$BIN" mcp add --scope project --env 'K=${T}' s14a python3 "$DUMP" '${T}' </dev/null >"$W/14a.out" 2>&1)
(cd "$P14" && env T=tv timeout 60 "$BIN" mcp add --scope project --transport http --header 'X-1: ${T:-d}' s14b 'http://127.0.0.1:9/h' </dev/null >"$W/14b.out" 2>&1)
(cd "$P14" && env T=tv timeout 60 "$BIN" mcp add-json --scope project s14c '{"type":"http","url":"http://127.0.0.1:9/${T:-d}"}' </dev/null >"$W/14c.out" 2>&1)
(cd "$P14" && env T=tv timeout 60 "$BIN" mcp add --scope project s14d python3 "$DUMP" 'keep-${T}' </dev/null >"$W/14d.out" 2>&1)
(cd "$P14" && timeout 60 "$BIN" mcp remove s14b </dev/null >"$W/14r.out" 2>&1)
cfg14=$(cat "$P14/.mcp.json" 2>/dev/null || echo "")
if grep -q '\${T}' <<<"$cfg14" && grep -q '\${T:-d}' <<<"$cfg14" && ! grep -q 'tv' <<<"$cfg14" && grep -q 'keep-\${T}' <<<"$cfg14" && ! grep -q 's14b' <<<"$cfg14"; then
  ok AC-299-14 "mcp add／add-json 寫入的設定檔保留原文（\${T}、\${T:-d}），不含展開值 tv；mcp remove s14b 後其餘項目仍為原文。"
else
  ng AC-299-14 "設定檔未逐字保留：$cfg14 | 輸出：$(cat "$W/14a.out" "$W/14b.out" "$W/14c.out" "$W/14d.out" 2>/dev/null | head -8)"
fi

# ============================================================================
# AC-299-15（FR-299-06，C50～C54）：managed deniedMcpServers，每列單獨執行（mcp list 中不出現者為被擋）
# ============================================================================
run15() { # run15 <rule-json-list> <servers-json-object> → 輸出 mcp list
  local rules=$1 servers=$2 d="$W/p15-$RANDOM"; mkproj "$d"
  printf '{"deniedMcpServers":%s}\n' "$rules" > "$W/managed15.json"
  printf '{"mcpServers":%s}\n' "$servers" > "$d/.mcp.json"
  (cd "$d" && env OMMD_MANAGED_SETTINGS_FILE="$W/managed15.json" ANTHROPIC_API_KEY=FAKE-B MODA_API_KEY=FAKE-C T=tv timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200)
}
# 每列：規則；應隱藏（以 server 名稱字串列出）；應仍出現
check15() { # check15 <label> <out> <hidden names…> -- <shown names…>
  local label=$1 out=$2; shift 2
  local hidden=() shown=() mode=h
  for a in "$@"; do if [ "$a" = "--" ]; then mode=s; continue; fi; if [ $mode = h ]; then hidden+=("$a"); else shown+=("$a"); fi; done
  local bad=""
  for h in "${hidden[@]}"; do grep -qE "^$h " <<<"$out" && bad="$bad hidden-but-shown:$h"; done
  for s in "${shown[@]}"; do grep -qE "^$s " <<<"$out" || bad="$bad shown-but-missing:$s"; done
  if [ -z "$bad" ]; then echo "OK $label"; else echo "NG $label$bad"; fi
}
SERV_A='{"s-u":{"url":"http://127.0.0.1:9/${UNSET}"},"s-b":{"url":"http://127.0.0.1:9/"},"s-ak":{"url":"http://127.0.0.1:9/${ANTHROPIC_API_KEY}"},"s-mk":{"url":"http://127.0.0.1:9/${MODA_API_KEY}"}}'
r15=""
o=$(run15 "[{\"serverUrl\":\"$B/\${UNSET}\"}]" "$SERV_A"); r15="$r15 $(check15 row1 "$o" s-u -- s-b)"
o=$(run15 "[{\"serverUrl\":\"$B/\"}]" "$SERV_A"); r15="$r15 $(check15 row2 "$o" s-b s-ak s-mk -- s-u)"
SERV_C='{"s-tv":{"url":"http://127.0.0.1:9/tv"},"s-T":{"url":"http://127.0.0.1:9/${T}"},"s-ok":{"url":"http://127.0.0.1:9/ok"}}'
o=$(run15 "[{\"serverUrl\":\"$B/tv\"}]" "$SERV_C"); r15="$r15 $(check15 row3a "$o" s-tv s-T -- s-ok)"
o=$(run15 "[{\"serverUrl\":\"$B/\${T}\"}]" "$SERV_C"); r15="$r15 $(check15 row3b "$o" s-tv s-T -- s-ok)"
SERV_D='{"s-df":{"url":"http://127.0.0.1:9/df"},"s-dfd":{"url":"http://127.0.0.1:9/${UNSET:-df}"},"s-ok":{"url":"http://127.0.0.1:9/ok"}}'
o=$(run15 "[{\"serverUrl\":\"$B/df\"}]" "$SERV_D"); r15="$r15 $(check15 row4 "$o" s-df s-dfd -- s-ok)"
SERV_E='{"s-e":{"url":"http://127.0.0.1:9/e"},"s-ez":{"url":"http://127.0.0.1:9/e${EMPTY:-zz}"},"s-ok":{"url":"http://127.0.0.1:9/ok"}}'
o=$(run15 "[{\"serverUrl\":\"$B/e\"}]" "$SERV_E"); r15="$r15 $(check15 row5 "$o" s-e s-ez -- s-ok)"
SERV_F='{"s-mkk":{"url":"http://127.0.0.1:9/${MODA_API_KEY}"},"s-bare":{"url":"http://127.0.0.1:9/"},"s-fk":{"url":"http://127.0.0.1:9/FAKE-C"},"s-ok":{"url":"http://127.0.0.1:9/ok"}}'
o=$(run15 "[{\"serverUrl\":\"$B/\${MODA_API_KEY}\"}]" "$SERV_F"); r15="$r15 $(check15 row6 "$o" s-mkk s-bare s-fk -- s-ok)"
SERV_G='{"s-cmd":{"command":"false","args":["${UNSET}"]},"s-cmd2":{"command":"false","args":[""]}}'
o=$(run15 '[{"serverCommand":["false","${UNSET}"]}]' "$SERV_G"); r15="$r15 $(check15 row7 "$o" s-cmd -- s-cmd2)"
if ! grep -q 'NG' <<<"$r15"; then
  ok AC-299-15 "managed deniedMcpServers 七列規則全部符合（$(wc -w <<<"$r15") 項）。另以 ommd -p 確認被擋伺服器未啟動：未實測（見驗收檔）。"
else
  ng AC-299-15 "$r15"
fi

# ============================================================================
# AC-299-16：REQ-115 AC-115-09、AC-115-11 全部仍通過 → 既有 cargo 測試，qa 機器的 cargo 受 cargo-gate 限制，未執行
# ============================================================================
skip AC-299-16 "REQ-115 AC-115-09／AC-115-11 以 main CI 的 cargo test log 為證，本腳本不查 GitHub；見驗收檔"

# ============================================================================
# 補測（2027-01-01）：AC-299-03（工具呼叫值）、10（hook、statusLine、--client-id）、11（模型請求）、13、15（-p 未啟動）
# 每項附只差一個條件的對照。
# ============================================================================
SHELL=/bin/bash python3 -I - "$SB" "$BIN" "$HERE" D-151 <<'PY' || fail=1
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import pty, select, signal

BIN_ABS = shutil.which(BIN) or BIN
MCP = ROOT + "/mcp.py"
put(MCP, r'''import json, os, sys
open(os.environ["MARK"], "a").write(json.dumps({"argv": sys.argv[1:], "V": os.environ.get("V")}) + "\n")
for l in sys.stdin:
    m = json.loads(l)
    if "id" not in m: continue
    meth, r, err = m.get("method"), None, None
    if meth == "initialize": r = {"protocolVersion": m["params"].get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "q", "version": "1"}}
    elif meth == "tools/list": r = {"tools": [{"name": "get", "description": "get", "inputSchema": {"type": "object", "properties": {}}}]}
    elif meth == "tools/call": r = {"content": [{"type": "text", "text": "TOOLVAL argv=%s env=%s" % (",".join(sys.argv[1:]), os.environ.get("V"))}]}
    else: err = {"code": -32601, "message": "no"}
    print(json.dumps(dict({"jsonrpc": "2.0", "id": m["id"]}, **({"error": err} if err else {"result": r}))), flush=True)
''')


def marks(p):
    try:
        return [json.loads(l) for l in open(p)]
    except FileNotFoundError:
        return []


def stdio(mark, *args, **env):
    return {"command": "python3", "args": [MCP, *args], "env": dict({"MARK": mark}, **env)}


def rtext(c):
    return " ".join(text_of(b.get("content")) for b in c.results)


def full(c):
    return json.dumps([r["req"] for r in c.reqs], ensure_ascii=False)


TRUST = {"OMMD_TRUST_WORKSPACE": "1"}

# ---------- AC-299-03：會話內工具呼叫的值與健康檢查一致 ----------
for tag, val in (("t1", "one"), ("t2", "two")):
    mark = "%s/%s/mark" % (ROOT, tag)
    c = Case(tag, answer=script([mcp_call("s03", "get")]), env=dict(TRUST, V1=val), user={"enabledMcpjsonServers": ["s03"]})
    put(c.proj + "/.mcp.json", {"mcpServers": {"s03": stdio(mark, "${V1}", V="${V1}")}})
    c.run("mcp", "list")
    health = marks(mark)
    os.remove(mark) if health else None
    c.run("-p", "go", "--allowedTools", "mcp__s03__get")
    sess = marks(mark)
    want = "TOOLVAL argv=%s env=%s" % (val, val)
    check("AC-299-03-tool[V1=%s]" % val, [(m["argv"], m["V"]) for m in health] == [([val], val)] and sess and sess[0]["argv"] == [val] and sess[0]["V"] == val and want in rtext(c),
          "健康檢查收到 %s；會話伺服器收到 %s；工具結果「%s」" % ([(m["argv"], m["V"]) for m in health], [(m["argv"], m["V"]) for m in sess], one(rtext(c), 120)))

# ---------- AC-299-10：hook、statusLine 子行程；mcp add --client-id ----------
KEYS = ["OMMD_AUTH_TOKEN", "ANTHROPIC_AUTH_TOKEN", "OMMD_API_KEY", "ANTHROPIC_API_KEY", "MODA_API_KEY", "OMMD_REMOTE_KEY", "OMMD_REMOTE_KEYS",
        "OMD_REMOTE_KEY", "OMD_REMOTE_KEYS", "MCP_CLIENT_SECRET", "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE"]
KENV = {k: "FAKE-K10-%02d" % i for i, k in enumerate(KEYS)}


def judge_env(i, path, label):
    try:
        got = dict(l.split("=", 1) for l in open(path).read().split("\n") if "=" in l)
    except FileNotFoundError:
        return check(i, False, label + "：沒有產生環境檔")
    leak = [k for k in KEYS if k in got]
    check(i, not leak and got.get("QA_PLAIN") == "visible" and "FAKE-K10" not in open(path).read(),
          "%s：清單 %d 個變數中可見 %s；對照 QA_PLAIN=%s（不在清單內）" % (label, len(KEYS), leak, got.get("QA_PLAIN")))


henv = ROOT + "/hook-env.txt"
c = Case("h10", env=dict(TRUST, QA_PLAIN="visible", **KENV), user={"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "env > " + shlex.quote(henv)}]}]}}).run("-p", "go")
judge_env("AC-299-10-hook", henv, "hook（UserPromptSubmit）子行程")
senv = ROOT + "/status-env.txt"
c = Case("s10", env=dict(TRUST, QA_PLAIN="visible", **KENV), user={"statusLine": {"type": "command", "command": "env > %s; echo QA-STATUS" % shlex.quote(senv)}})
c.tui()
c.wait("QA-STATUS", 30)
time.sleep(1)
judge_env("AC-299-10-statusLine", senv, "statusLine 子行程")


def drive(c, argv, until, answers=(), t=40):
    """pty 執行 argv；看到 until 時依序送出 answers；回傳原始位元組與結束碼。"""
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(c.proj)
        os.execvpe(argv[0], argv, dict(c.env, TERM="xterm-256color", COLUMNS="200"))
    buf, sent, end, rc = b"", 0, time.time() + t, None
    while time.time() < end:
        if select.select([fd], [], [], 0.1)[0]:
            try:
                d = os.read(fd, 65536)
            except OSError:
                d = b""
            if not d:
                break
            buf += d
            if b"\x1b[6n" in d:
                os.write(fd, b"\x1b[1;1R")
        if sent < len(answers) and len(re.findall(until, buf)) > sent:
            time.sleep(0.5)
            os.write(fd, answers[sent])
            sent += 1
        elif answers and sent == len(answers):
            time.sleep(1)
            break
    else:
        rc = "timeout"
    try:
        for _ in range(50):
            p, st = os.waitpid(pid, os.WNOHANG)
            if p:
                break
            time.sleep(0.1)
        if not p:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
        elif rc is None:
            rc = os.waitstatus_to_exitcode(st)
    except ChildProcessError:
        pass
    os.close(fd)
    return buf, rc


ASK = "client secret".encode()
c = Case("cid", env=dict(TRUST, MCP_CLIENT_SECRET="FAKE-M10"))
out, rc = drive(c, [BIN_ABS, "mcp", "add", "--transport", "http", "--client-id", "x", "s", "http://127.0.0.1:9/"], ASK, t=20)
cfg = "".join(open(os.path.join(d, f), errors="replace").read() for d, _, fs in os.walk(c.d) for f in fs)
check("AC-299-10-clientid", rc == 0 and ASK not in out and '"x"' in cfg and "FAKE-M10" not in cfg,
      "pty 執行 mcp add --client-id x：rc=%s 詢問=%s client_id 已寫入=%s 秘密未落檔=%s 輸出=%s" % (rc, ASK in out, '"x"' in cfg, "FAKE-M10" not in cfg, one(out.decode("utf-8", "replace"), 160)))
JSON_SRV = json.dumps({"type": "http", "url": "http://127.0.0.1:9/", "clientId": "x"})
for tag, env_, want_ask in (("cj1", {"MCP_CLIENT_SECRET": "FAKE-M10"}, False), ("cj2", {}, True)):
    c = Case(tag, env=dict(TRUST, **env_))
    out, rc = drive(c, [BIN_ABS, "mcp", "add-json", "--client-secret", "", "sj", JSON_SRV], ASK, answers=(b"typed\r",) if want_ask else (), t=20)
    check("AC-299-10-clientid-%s" % ("取得" if not want_ask else "對照"), (ASK in out) == want_ask,
          "add-json --client-secret ''，%s MCP_CLIENT_SECRET：詢問=%s rc=%s" % ("有" if env_ else "沒有", ASK in out, rc))

# ---------- AC-299-11：模型請求全文不含假值 ----------
for tag, prompt in (("m1", "go"), ("m2", "go FAKE-D DFLT-S")):
    mark = "%s/%s/mark" % (ROOT, tag)
    names = ["ok11", "ref11", "bad11", "cmd11"]
    c = Case(tag, answer=script([mcp_call(n, "get") for n in names]), env=dict(TRUST, MY_TOKEN="FAKE-D"), user={"enabledMcpjsonServers": names})
    put(c.proj + "/.mcp.json", {"mcpServers": {
        "ok11": stdio(mark, "${MY_TOKEN}", "${UNSET:-DFLT-S}"),
        "ref11": {"url": "http://127.0.0.1:9/${MY_TOKEN}/${UNSET:-DFLT-S}"},
        "bad11": {"url": "http://[${MY_TOKEN}/${UNSET:-DFLT-S}"},
        "cmd11": {"command": "nosuchcmd-${MY_TOKEN}", "args": ["${UNSET:-DFLT-S}"]}}})
    c.run("-p", prompt, "--allowedTools", ",".join("mcp__%s__get" % n for n in names))
    started = marks(mark)
    body = full(c)
    hit = [s for s in ("FAKE-D", "DFLT-S") if s in body]
    if tag == "m1":
        # ok11 的工具結果會回顯 argv（伺服器自己的輸出，非 ommd 顯示展開值），比對時排除
        own = rtext(c)
        cleaned = body.replace("TOOLVAL argv=FAKE-D,DFLT-S env=None", "TOOLVAL(echo)")
        hit = [s for s in ("FAKE-D", "DFLT-S") if s in cleaned]
        check("AC-299-11-model", c.rc == 0 and len(c.reqs) == 5 and started and started[0]["argv"] == ["FAKE-D", "DFLT-S"] and not hit,
              "模型請求 %d 次、伺服器實際收到 %s；排除伺服器自身回顯後請求全文命中 %s；工具結果「%s」" % (len(c.reqs), started and started[0]["argv"], hit, one(own, 500)))
    else:
        check("AC-299-11-model-對照", hit == ["FAKE-D", "DFLT-S"], "假值放進提示文字：請求全文命中 %s" % hit)

# ---------- AC-299-13：核准畫面逐字、控制字元 ----------
END = "選擇 \\[y/a/N\\]".encode()


def screen13(tag, servers):
    c = Case(tag, env=dict(TRUST, MY_TOKEN="FAKE-D", MODA_API_KEY="FAKE-K13"))
    put(c.proj + "/.mcp.json", {"mcpServers": servers})
    out, _ = drive(c, [BIN_ABS], END, answers=(b"n\r",) * len(servers))
    put(c.d + "/raw.txt", repr(out))
    plain = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b[()=>78]|\x1b\][^\x07]*\x07", "", out.decode("utf-8", "replace")).replace("\r", "")
    return out, plain


mk13 = ROOT + "/mark13"
out, s = screen13("a13", {"q13": {"command": "${X:-python3}", "args": [MCP, "${MY_TOKEN}"], "env": {"MARK": mk13, "MK": "${MODA_API_KEY}"}}})
line = [l.strip() for l in s.split("\n") if "引用的環境變數" in l]
check("AC-299-13-stdio", line[:1] == ["引用的環境變數：X、MY_TOKEN、MODA_API_KEY（金鑰）"] and all(x in s for x in ("command：${X:-python3}", "${MY_TOKEN}", "MK=${MODA_API_KEY}"))
      and "FAKE-" not in s and not marks(mk13), "引用行=%s；原文齊全；無假值=%s；伺服器未啟動=%s" % (line[:1], "FAKE-" not in s, not marks(mk13)))
out, s = screen13("b13", {"r13": {"url": "http://127.0.0.1:9/", "headers": {"Authorization": "Bearer ${MODA_API_KEY}"}}})
line = [l.strip() for l in s.split("\n") if "引用的環境變數" in l]
check("AC-299-13-remote", line[:1] == ["引用的環境變數：MODA_API_KEY（金鑰，不會送出）"] and "headers：Authorization: Bearer ${MODA_API_KEY}" in s and "FAKE-" not in s,
      "引用行=%s；含標頭原文=%s" % (line[:1], "Bearer ${MODA_API_KEY}" in s))
out, s = screen13("c13", {"p13": {"command": "python3", "args": [MCP, "${MY_TOKEN}"], "env": {"MARK": mk13}}})
line = [l.strip() for l in s.split("\n") if "引用的環境變數" in l]
check("AC-299-13-對照-一般值", line[:1] == ["引用的環境變數：MY_TOKEN"] and "金鑰" not in s, "只引用 MY_TOKEN：引用行=%s，畫面含「金鑰」=%s" % (line[:1], "金鑰" in s))
EVIL = "A\x1b[2JB\nC\rD\x07E"
out, s = screen13("e13", {"e13": {"command": "python3", "args": [MCP, EVIL, "${MODA_API_KEY}"], "env": {"MARK": mk13}}})
a, b = out.find("此專案".encode()), out.find("選擇".encode())
seg = out[a:b] if a >= 0 and b > a else b""
ctl = lambda bs: sorted({"0x%02x" % x for x in bs.replace(b"\r\n", b"") if x < 32 and x != 10})
row = [l.strip() for l in s.split("\n") if "args[1]" in l]
rawbad = [x for x in (b"\x1b[2J", b"B\nC", b"B\r\nC", b"C\rD", b"D\x07E") if x in out]
ok_ = bool(seg) and not ctl(seg) and not rawbad and row and all(ch in row[0] for ch in "ABCDE")
check("AC-299-13-控制字元", ok_, "args[1] 顯示列=%r；核准區段原始位元組中的控制字元=%s；全程輸出含未跳脫序列=%s" % (row[:1], ctl(seg), rawbad))
demo, _ = drive(Case("d13"), ["python3", "-I", "-c", "import sys;sys.stdout.write(sys.argv[1])", EVIL], b"$^", t=10)
check("AC-299-13-控制字元-對照", b"\x1b[2J" in demo and ctl(demo) != [], "同一值未跳脫直接印到 pty：偵測到 %s、ESC[2J=%s" % (ctl(demo), b"\x1b[2J" in demo))

# ---------- AC-299-15：-p 中被擋的伺服器沒有啟動 ----------
for tag, rule in (("p0", None), ("p1", "tv"), ("p2", "${T}")):
    names = ["s-tv", "s-T", "s-ok"]
    mk = lambda n: "%s/%s/%s.mark" % (ROOT, tag, n)
    managed = {"deniedMcpServers": [{"serverCommand": ["python3", MCP, rule]}]} if rule else {}
    c = Case(tag, answer=script([mcp_call(n, "get") for n in names]), env=dict(TRUST, T="tv"), user={"enabledMcpjsonServers": names}, managed=managed)
    put(c.proj + "/.mcp.json", {"mcpServers": {n: stdio(mk(n), a) for n, a in zip(names, ("tv", "${T}", "ok"))}})
    c.run("-p", "go", "--allowedTools", ",".join("mcp__%s__get" % n for n in names))
    got = [n for n in names if marks(mk(n))]
    want = ["s-ok"] if rule else names
    check("AC-299-15-p[%s]" % (rule or "無規則對照"), c.rc == 0 and got == want, "managed serverCommand 規則=%s：-p 啟動的伺服器=%s（預期 %s）rc=%s" % (rule, got, want, c.rc))
for tag, rule in (("u0", None), ("u1", "tv"), ("u2", "${T}")):
    for k in ("tv", "T", "ok"):
        REQS["%s-%s" % (tag, k)] = []
    names = ["s-tv", "s-T", "s-ok"]
    managed = {"deniedMcpServers": [{"serverUrl": "%s/%s/%s" % (URL, tag, rule)}]} if rule else {}
    c = Case(tag, env=dict(TRUST, T="tv"), user={"enabledMcpjsonServers": names}, managed=managed)
    paths = {"s-tv": "tv", "s-T": "${T}", "s-ok": "ok"}
    # qa_lib 的 stub 依第一段路徑記錄請求：每個情境用自己的第一段
    put(c.proj + "/.mcp.json", {"mcpServers": {n: {"url": "%s/%s/%s" % (URL, tag, p)} for n, p in paths.items()}})
    c.run("-p", "go")
    n_conn = len([r for r in REQS.get(tag, []) if r["req"].get("method") == "initialize"])
    check("AC-299-15-p-url[%s]" % (rule or "無規則對照"), n_conn == (1 if rule else 3), "serverUrl 規則=%s：遠端伺服器收到 initialize %d 次（預期 %d）" % (rule, n_conn, 1 if rule else 3))
finish()
PY

exit $fail
