#!/usr/bin/env bash
# 驗收腳本 D-103（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-291-skill-listing-to-model.md，AC-291-01～19）。
# 用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 全部以 127.0.0.1 stub 擷取請求驗證；HOME＝沙盒內假 HOME；AC-291-02 以 python pty 驅動互動模式。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)

ROOT="$SB/acc-d103"; mkdir -p "$ROOT" || exit 2
ROOT=$(mktemp -d "$ROOT/run-XXXXXX") || exit 2
mkdir -p "$ROOT/home" "$ROOT/proj" "$ROOT/bulk/proj" "$ROOT/plug" "$ROOT/out" "$ROOT/req" "$ROOT/cfg" || exit 2
export HOME="$ROOT/home"
export OMMD_API_KEY="d103-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda   # D-064：未設模型不送請求；值＝stub /v1/models 回的 id
unset SLASH_COMMAND_TOOL_CHAR_BUDGET
(cd "$ROOT/proj" && git init -q .) || exit 2          # repo 根，技能搜尋在此停止
(cd "$ROOT/bulk/proj" && git init -q .) || exit 2
SCEN="$ROOT/scenario.json"; OUT="$ROOT/out"; CFG="$ROOT/cfg"; REQ="$ROOT/req"
U="$HOME/.claude/skills"; P="$ROOT/proj/.claude/skills"; C="$ROOT/proj/.claude/commands"; PL="$ROOT/plug"
BK="$ROOT/bulk/proj/.claude/skills"

# ---- stub：記錄每個請求；依 scenario.calls 逐次回 tool_use，之後回 final 文字；內文含 SUBAGENT-PROBE-ZZ 者回 SUB-DONE
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
PROBE = "SUBAGENT-PROBE-ZZ"
def n_results(req):
    n = 0
    for m in req.get("messages", []):
        c = m.get("content")
        if isinstance(c, list):
            n += sum(1 for b in c if isinstance(b, dict) and b.get("type") == "tool_result")
    return n
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def rec(self, body, method):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        try: b = json.loads(body or b"{}")
        except Exception: b = {"_raw": body.decode("utf-8", "replace")[:500]}
        with open(os.path.join(REQD, "%03d.json" % n), "w", encoding="utf-8") as f:
            json.dump({"n": n, "method": method, "path": self.path, "body": b}, f, ensure_ascii=False)
        return b
    def _json(self, code, obj):
        b = json.dumps(obj, ensure_ascii=False).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self.rec(b"", "GET")
        sc = json.load(open(SCEN, encoding="utf-8"))
        if self.path.rstrip("/").endswith("/models"):
            return self._json(200, {"data": sc.get("models", [{"id": "moda", "type": "model"}]), "has_more": False})
        self._json(404, {"error": "not found"})
    def ev(self, e, d):
        self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d, ensure_ascii=False))).encode()); self.wfile.flush()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = self.rec(body, "POST"); sc = json.load(open(SCEN, encoding="utf-8"))
        if self.path.rstrip("/").endswith("/chat/completions"):
            return self._json(200, {"id": "c", "object": "chat.completion", "choices": [{"index": 0, "finish_reason": "stop",
                                    "message": {"role": "assistant", "content": "STUB-MODA-OK"}}]})
        raw = body.decode("utf-8", "replace"); model = req.get("model", "moda")
        calls = sc.get("calls", []); k = n_results(req)
        if PROBE in raw:
            blocks = [{"type": "text", "text": "SUB-DONE"}]
        elif k < len(calls):
            blocks = [{"type": "tool_use", "id": "toolu_%d" % k, "name": calls[k]["name"], "input": calls[k]["input"]}]
        else:
            blocks = [{"type": "text", "text": sc.get("final", "DONE-TURN")}]
        stop = "tool_use" if blocks[0]["type"] == "tool_use" else "end_turn"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        self.close_connection = True
        self.ev("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
        for i, b in enumerate(blocks):
            if b["type"] == "tool_use":
                self.ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}})
                self.ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"], ensure_ascii=False)}})
            else:
                self.ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}})
                self.ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["text"]}})
            self.ev("content_block_stop", {"type": "content_block_stop", "index": i})
        self.ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}})
        self.ev("message_stop", {"type": "message_stop"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# ---- pty 驅動：以 TUI 互動送出一則訊息，等到第一個 POST 被記錄後結束
cat > "$ROOT/pty.py" <<'PY'
import os, pty, sys, time, select, signal, glob, json, fcntl, termios, struct
binp, cwd, reqd, pdir = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
pid, fd = pty.fork()
if pid == 0:
    os.chdir(cwd); os.environ["TERM"] = "xterm-256color"
    os.execvp(binp, [binp, "--plugin-dir", pdir])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
def posts():
    n = 0
    for f in glob.glob(os.path.join(reqd, "*.json")):
        try:
            if json.load(open(f, encoding="utf-8")).get("method") == "POST": n += 1
        except Exception: pass
    return n
start = time.time(); sent = None; buf = b""; trusted = False; tt = None
while time.time() - start < 70:
    r, _, _ = select.select([fd], [], [], 0.2)
    if r:
        try: data = os.read(fd, 65536)
        except OSError: break
        if not data: break
        buf += data
        if b"\x1b[6n" in data: os.write(fd, b"\x1b[1;1R")
        if not trusted and b"Trust this folder" in buf:
            time.sleep(1); os.write(fd, b"\x1b[B"); time.sleep(0.5); os.write(fd, b"\r")
            trusted = True; tt = time.time()
    if sent is None and time.time() - start > 8 and (not trusted or time.time() - tt > 5):
        os.write(fd, b"hi\r"); sent = time.time()
    if sent is not None and posts() > 0:
        time.sleep(1); break
    if sent is not None and time.time() - sent > 45: break
try: os.kill(pid, signal.SIGKILL)
except Exception: pass
try: os.waitpid(pid, 0)
except Exception: pass
sys.stdout.write("pty bytes=%d posts=%d trusted=%s\n" % (len(buf), posts(), trusted))
PY

# ---- 固定 fixture（AC-291-01～19 共用；使用者、專案、命令、外掛各來源）
mkskill() { mkdir -p "$1/$2" && printf -- '---\n%b\n---\n%b\n' "$3" "$4" > "$1/$2/SKILL.md"; }
mkskill "$U" usr-skill 'description: 用戶技能描述' 'USR-BODY'
mkskill "$U" dis-skill 'description: DIS-DESC\ndisable-model-invocation: true' 'DIS-BODY'
mkskill "$U" hid-skill 'description: HID-DESC\nuser-invocable: false' 'HID-BODY'
mkskill "$U" wtu-skill 'description: A-DESC\nwhen_to_use: B-WHEN' 'WTU-BODY'
mkskill "$U" nodesc-skill 'user-invocable: true' '\n\nNODESC-FIRST\nrest-of-body'
LONG=$(head -c 3000 /dev/zero | tr '\0' 'L')
mkskill "$U" longdesc-skill "description: $LONG" 'LONG-BODY'
mkskill "$U" esc-skill 'description: 用 <branch> 分支' 'ESC-BODY'
mkskill "$U" ovr-name 'description: OVR-NAME-DESC' 'OVR-NAME-BODY'
mkskill "$U" ovr-uio 'description: OVR-UIO-DESC' 'OVR-UIO-BODY'
mkskill "$U" ovr-off 'description: OVR-OFF-DESC' 'OVR-OFF-BODY'
mkskill "$U" arg-skill 'description: ARG-DESC' 'ARG-BODY start $ARGUMENTS end'
mkskill "$U" noph-skill 'description: NOPH-DESC' 'NOPH-BODY'
mkskill "$U" dup-skill 'description: USER-VER' 'DUP-USER-BODY'
mkskill "$U" ask-skill 'description: ASK-DESC\nallowed-tools: Bash' 'ASK-BODY'
mkskill "$U" marker-skill 'description: MARK-DESC' 'MARK-BODY'
printf '#!/bin/sh\ntouch "%s/MARKER-AC15"\n' "$ROOT" > "$U/marker-skill/run.sh"
mkskill "$P" proj-skill 'description: 專案技能描述' 'PROJ-BODY'
mkskill "$P" dup-skill 'description: PROJ-VER' 'DUP-PROJ-BODY'
mkskill "$P" samecmd 'description: SKILL-VER' 'SAME-SKILL-BODY'
mkdir -p "$C"
printf -- '---\ndescription: 命令描述\n---\nCMD-BODY\n' > "$C/cmd-x.md"
printf -- '---\ndescription: CMD-VER\n---\nSAME-CMD-BODY\n' > "$C/samecmd.md"
mkdir -p "$PL/.claude-plugin"; echo '{"name":"plug"}' > "$PL/.claude-plugin/plugin.json"
mkskill "$PL/skills" plug-skill 'description: 外掛技能描述' 'PLUG-BODY'
mkskill "$PL/skills" dup-skill 'description: PLUG-DUP' 'PLUG-DUP-BODY'
D900=$(head -c 900 /dev/zero | tr '\0' 'x')
for i in $(seq -w 1 60); do mkskill "$BK" "bulk-$i" "description: $D900" "BULK-BODY-$i"; done

echo '{"skillOverrides":{"ovr-name":"name-only","ovr-uio":"user-invocable-only","ovr-off":"off"}}' > "$CFG/ovr.json"
echo '{"skillListingMaxDescChars":100}' > "$CFG/len100.json"
echo '{"permissions":{"deny":["Skill"]}}' > "$CFG/deny-skill.json"
echo '{"permissions":{"deny":["Skill(usr-skill)"]}}' > "$CFG/deny-named.json"

# ---- stub 啟動
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$REQ" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(cd "$ROOT/proj" && timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

# ---- 工具函式
SC_NONE='{}'
mkscen() { printf '%s\n' "$1" > "$SCEN"; rm -f "$REQ"/*.json; }
# run <tag> <scenario JSON> <env 前綴（可空）> <工作目錄> <ommd 參數…>
run() { local tag=$1 sc=$2 envs=$3 dir=$4; shift 4
  local extra=(); [ "$dir" = "$ROOT/proj" ] && extra=(--plugin-dir "$PL")
  mkscen "$sc"
  ( cd "$dir" && env $envs timeout 120 "$BIN" "${extra[@]}" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; exit "${PIPESTATUS[0]}" ); RC=$?
  mkdir -p "$OUT/$tag.req"; rm -f "$OUT/$tag.req"/*.json; cp "$REQ"/*.json "$OUT/$tag.req/" 2>/dev/null
  echo "  [$tag] rc=$RC POST 數=$(pcount "$OUT/$tag.req")；輸出=「$(head -c 160 "$OUT/$tag.out" | tr '\n' ' ')」"
}
PF()      { for f in "$1"/[0-9]*.json; do [ -e "$f" ] && jq -e 'select(.method=="POST")' "$f" >/dev/null 2>&1 && echo "$f"; done; }
pcount()  { PF "$1" | wc -l; }
PFN()     { PF "$1" | sed -n "$2"p; }                                   # 第 n 個 POST
SKF()     { local f; for f in $(PF "$1"); do jq -e '(.body.tools // []) | map(.name) | index("Skill")' "$f" >/dev/null 2>&1 && { echo "$f"; return; }; done; }
HDR='The following skills are available for use with the Skill tool:'
LISTING() { [ -n "${1:-}" ] && jq -r --arg h "$HDR" '[.. | strings | select(contains($h))][0] // empty' "$1" 2>/dev/null \
  | sed -n '/The following skills are available/,$p' | awk 'NR<=2 {print; next} /^- /{print; next} {exit}'; }
TRES()    { [ -n "${1:-}" ] && jq -r '.. | objects | select(.type?=="tool_result") | "\(.is_error // false)\t\(.content | tostring)"' "$1" 2>/dev/null; }
ALLS()    { [ -n "${1:-}" ] && jq -r '.. | strings' "$1" 2>/dev/null; }
hasline() { printf '%s\n' "$1" | grep -qxF -- "$2"; }
hasskill() { [ -n "${1:-}" ] && jq -e '(.body.tools // []) | map(.name) | index("Skill")' "$1" >/dev/null 2>&1; }

# ================= AC-291-01、03、04、09：-p 基本清單 =================
echo "== 基本清單（-p hi；fixture：使用者／專案／自訂命令／外掛）"
run r1 "$SC_NONE" "" "$ROOT/proj" -p hi
F1=$(SKF "$OUT/r1.req"); L1=$(LISTING "$F1")
if [ -n "$F1" ] && hasskill "$F1" && [ "$(printf '%s\n' "$L1" | head -1)" = "$HDR" ] \
   && [ -z "$(printf '%s\n' "$L1" | sed -n 2p)" ] \
   && hasline "$L1" "- usr-skill: 用戶技能描述" && hasline "$L1" "- proj-skill: 專案技能描述" \
   && hasline "$L1" "- cmd-x: 命令描述" && hasline "$L1" "- plug:plug-skill: 外掛技能描述" \
   && [ "$(grep -o -F "$HDR" "$F1" | wc -l)" = 1 ]; then
  ok 1 "請求 tools 含 Skill；清單首行為 S2 標題、空一行；usr/proj/cmd/plug 各一列（外掛為 plug:plug-skill）；清單只出現一次"
else ng 1 "tools含Skill=$(hasskill "$F1" && echo y || echo n)；清單=「$(printf '%s' "$L1" | head -c 300 | tr '\n' '|')」；標題出現次數=$(grep -o -F "$HDR" "${F1:-/dev/null}" | wc -l)"; fi
n1=$(printf '%s\n' "$L1" | grep -nF -- '- usr-skill:' | cut -d: -f1); n2=$(printf '%s\n' "$L1" | grep -nF -- '- proj-skill:' | cut -d: -f1)
n3=$(printf '%s\n' "$L1" | grep -nF -- '- cmd-x:' | cut -d: -f1); n4=$(printf '%s\n' "$L1" | grep -nF -- '- plug:plug-skill:' | cut -d: -f1)
info 1 "來源順序（S3 使用者<專案<命令<外掛）行號 usr=$n1 proj=$n2 cmd=$n3 plug=$n4（不列入 AC 判定）"

echo "== AC-291-03 disable-model-invocation／user-invocable"
if ! printf '%s\n' "$L1" | grep -qE '^- dis-skill(:| |$)' && hasline "$L1" "- hid-skill: HID-DESC"; then
  ok 3 "disable-model-invocation: true 的 dis-skill 不在清單；user-invocable: false 的 hid-skill 在清單（- hid-skill: HID-DESC）"
else ng 3 "清單含 dis-skill=$(printf '%s\n' "$L1" | grep -c '^- dis-skill'), hid-skill 列=$(printf '%s\n' "$L1" | grep -c '^- hid-skill')"; fi

echo "== AC-291-04 description＋when_to_use；無 description 取內文第一個非空行"
if hasline "$L1" "- wtu-skill: A-DESC - B-WHEN" && hasline "$L1" "- nodesc-skill: NODESC-FIRST"; then
  ok 4 "- wtu-skill: A-DESC - B-WHEN；無 description 的 nodesc-skill 顯示 NODESC-FIRST"
else ng 4 "wtu 列=「$(printf '%s\n' "$L1" | grep -F -- '- wtu-skill')」 nodesc 列=「$(printf '%s\n' "$L1" | grep -F -- '- nodesc-skill')」"; fi

echo "== AC-291-09 角括號跳脫"
if hasline "$L1" "- esc-skill: 用 &lt;branch&gt; 分支" && ! printf '%s\n' "$L1" | grep -qF '<branch>'; then
  ok 9 "描述 <branch> 顯示為 &lt;branch&gt;，清單內無原始 <branch>"
else ng 9 "esc 列=「$(printf '%s\n' "$L1" | grep -F -- '- esc-skill')」"; fi

# ================= AC-291-02：互動模式 =================
echo "== AC-291-02 互動模式（python pty）"
mkscen "$SC_NONE"
( cd "$ROOT/proj" && timeout 90 python3 -I "$ROOT/pty.py" "$BIN" "$ROOT/proj" "$REQ" "$PL" > "$OUT/r2.pty.txt" 2>&1 ); RC2=$?
mkdir -p "$OUT/r2.req"; rm -f "$OUT/r2.req"/*.json; cp "$REQ"/*.json "$OUT/r2.req/" 2>/dev/null
F2=$(SKF "$OUT/r2.req"); L2=$(LISTING "$F2")
info 2 "pty rc=$RC2 $(tail -1 "$OUT/r2.pty.txt" 2>/dev/null)"
if [ -n "$L2" ] && [ "$L2" = "$L1" ]; then ok 2 "互動模式送出一則訊息，請求含 Skill 工具，清單文字與 -p（AC-291-01）逐字相同"
else ng 2 "互動清單 空或不同：F2=${F2:-無} 長度=${#L2}；tail=$(tail -c 300 "$OUT/r2.pty.txt" 2>/dev/null | tr -d '\r' | tr '\n' '|')"; fi

# ================= AC-291-05：長度上限 =================
echo "== AC-291-05 單筆描述上限"
run r5a "$SC_NONE" "" "$ROOT/proj" -p hi
F5=$(SKF "$OUT/r5a.req"); L5=$(LISTING "$F5")
D5=$(printf '%s\n' "$L5" | grep -F -- '- longdesc-skill: ' | sed 's/^- longdesc-skill: //' | head -1)
R5=$(printf '%s' "$D5" | python3 -I -c 'import sys; d=sys.stdin.read(); print(len(d), d.endswith("…"))')
run r5b "$SC_NONE" "" "$ROOT/proj" --settings "$CFG/len100.json" -p hi
F5b=$(SKF "$OUT/r5b.req"); L5b=$(LISTING "$F5b")
D5b=$(printf '%s\n' "$L5b" | grep -F -- '- longdesc-skill: ' | sed 's/^- longdesc-skill: //' | head -1)
R5b=$(printf '%s' "$D5b" | python3 -I -c 'import sys; print(len(sys.stdin.read()))')
if [ "$R5" = "1536 True" ] && [ "$R5b" = 100 ]; then ok 5 "3000 字元描述截為 1536 字元且以 … 結尾；skillListingMaxDescChars:100 → 100 字元"
else ng 5 "預設上限結果=「$R5」（期望 1536 True）；max=100 長度=$R5b"; fi

# ================= AC-291-06、07：總量上限 =================
echo "== AC-291-06 / 07 總量預算（60 個 900 字元描述）"
SC6='{"models":[{"id":"moda","type":"model","max_input_tokens":200000,"context_window":200000}]}'
run r6 "$SC6" "" "$ROOT/bulk/proj" --debug-file "$OUT/r6.dbg" -p hi
F6=$(SKF "$OUT/r6.req"); L6=$(LISTING "$F6")
NB6=$(printf '%s\n' "$L6" | grep -cE '^- bulk-[0-9]+$')
NN6=$(printf '%s\n' "$L6" | grep -oE '^- bulk-[0-9]+' | sort -u | wc -l)
ND6=$(printf '%s\n' "$L6" | grep -cE '^- bulk-[0-9]+: ')
NONBULK=$(printf '%s\n' "$L6" | grep -E '^- ' | grep -vE '^- bulk-' | grep -vE '^- .+: ' | wc -l)
NOTB=$(printf '%s\n' "$L6" | grep -E '^- ' | grep -vE '^- bulk-' | wc -l)
info 6 "60 名稱唯一=$NN6；僅名稱列=$NB6；有描述的 bulk 列=$ND6；非 bulk 列=$NOTB（無描述者=$NONBULK）；debug 警告行=$(grep -c 'over budget' "$OUT/r6.dbg" 2>/dev/null)"
info 6 "內建技能：ommd 目前無內建技能（skill_catalog/sources.rs:30），清單中無內建來源列 → 「內建技能描述都保留」子條件無對象"
if [ "$NN6" = 60 ] && [ "$NB6" -ge 1 ] && [ "$NOTB" -ge 1 ] && [ "$NONBULK" = 0 ] && grep -qF 'over budget' "$OUT/r6.dbg" 2>/dev/null && ! grep -qF 'over budget' "$OUT/r6.out" && [ "$RC" = 0 ]; then
  ok 6 "60 個名稱皆在；至少一列僅名稱；非 bulk（內建／其他來源）列皆保留描述；debug 有 over budget 警告；stdout 無警告"
else ng 6 "名稱=$NN6 僅名稱列=$NB6 非bulk=$NOTB 無描述非bulk=$NONBULK debug警告=$(grep -c 'over budget' "$OUT/r6.dbg" 2>/dev/null) stdout警告=$(grep -c 'over budget' "$OUT/r6.out")"; fi
run r7 "$SC6" "SLASH_COMMAND_TOOL_CHAR_BUDGET=5000" "$ROOT/bulk/proj" -p hi
F7=$(SKF "$OUT/r7.req"); L7=$(LISTING "$F7")
ND7=$(printf '%s\n' "$L7" | grep -cE '^- bulk-[0-9]+: ')
info 7 "有描述的 bulk 列：預設預算=$ND6，SLASH_COMMAND_TOOL_CHAR_BUDGET=5000 → $ND7"
if [ "$ND7" -lt "$ND6" ] && [ "$ND7" -ge 0 ]; then ok 7 "SLASH_COMMAND_TOOL_CHAR_BUDGET=5000 時有描述的技能數 $ND7 < AC-291-06 的 $ND6"
else ng 7 "有描述技能數 $ND7 未少於 $ND6"; fi

# ================= AC-291-08：skillOverrides =================
echo "== AC-291-08 skillOverrides"
run r8 '{"calls":[{"name":"Skill","input":{"skill":"ovr-uio"}},{"name":"Skill","input":{"skill":"ovr-off"}}]}' "" "$ROOT/proj" --settings "$CFG/ovr.json" -p hi
F8=$(SKF "$OUT/r8.req"); L8=$(LISTING "$F8"); T8=$(TRES "$(PFN "$OUT/r8.req" '$')")
if hasline "$L8" "- ovr-name" && ! printf '%s\n' "$L8" | grep -qE '^- ovr-(uio|off)' \
   && printf '%s' "$T8" | grep -qF 'Skill ovr-uio is disabled for model invocation in skillOverrides settings' \
   && printf '%s' "$T8" | grep -qF 'Skill ovr-off is disabled for model invocation in skillOverrides settings'; then
  ok 8 "name-only 的 ovr-name 只列名稱；user-invocable-only 與 off 的技能不列；對兩者呼叫 Skill 皆回 skillOverrides 錯誤"
else ng 8 "清單 ovr 列=「$(printf '%s\n' "$L8" | grep -F -- '- ovr-')」；tool_result=「$(printf '%s' "$T8" | head -c 400 | tr '\n' '|')」"; fi

# ================= AC-291-10、11、12、15：呼叫結果 =================
echo "== AC-291-10 Skill 成功呼叫（參數展開／ARGUMENTS 附加）"
run r10a '{"calls":[{"name":"Skill","input":{"skill":"arg-skill","args":"A1 B2"}}]}' "" "$ROOT/proj" -p hi
A10=$(ALLS "$(PFN "$OUT/r10a.req" 2)")
run r10b '{"calls":[{"name":"Skill","input":{"skill":"noph-skill","args":"A1 B2"}}]}' "" "$ROOT/proj" -p hi
B10=$(ALLS "$(PFN "$OUT/r10b.req" 2)")
if printf '%s' "$A10" | grep -qF 'Launching skill: arg-skill' && printf '%s' "$A10" | grep -qF 'Base directory for this skill:' \
   && printf '%s' "$A10" | grep -qF 'arg-skill' && printf '%s' "$A10" | grep -qF 'ARG-BODY start A1 B2 end' \
   && printf '%s' "$B10" | grep -qF 'Launching skill: noph-skill' && printf '%s' "$B10" | grep -qF 'ARGUMENTS: A1 B2'; then
  ok 10 "下一請求含 Launching skill、技能目錄、展開後 ARG-BODY start A1 B2 end；無占位符技能末尾為 ARGUMENTS: A1 B2"
else ng 10 "arg 請求含結果=$(printf '%s' "$A10" | grep -c 'Launching skill: arg-skill')；noph 末尾=$(printf '%s' "$B10" | grep -o 'ARGUMENTS: [^\"]*' | head -1)"; fi

echo "== AC-291-11 重複呼叫"
run r11 '{"calls":[{"name":"Skill","input":{"skill":"arg-skill","args":"A1 B2"}},{"name":"Skill","input":{"skill":"arg-skill","args":"A1 B2"}}]}' "" "$ROOT/proj" -p hi
FIN11=$(PF "$OUT/r11.req" | tail -1)
BODYN=$(ALLS "$FIN11" | grep -o 'ARG-BODY start' | wc -l)
T11=$(TRES "$FIN11" | sed -n 2p)
if ALLS "$FIN11" | grep -qF 'already loaded' && [ "$BODYN" = 1 ]; then
  ok 11 "第二次呼叫只回 already loaded 提示；內文在請求中僅出現 1 次"
else ng 11 "第二次結果=「$T11」；內文出現次數=$BODYN"; fi

echo "== AC-291-12 錯誤結果（不存在／compact／disable-model-invocation）"
run r12 '{"calls":[{"name":"Skill","input":{"skill":"nonexist-x"}},{"name":"Skill","input":{"skill":"compact"}},{"name":"Skill","input":{"skill":"dis-skill"}}]}' "" "$ROOT/proj" -p hi
FIN12=$(PF "$OUT/r12.req" | tail -1); T12=$(TRES "$FIN12")
if printf '%s' "$T12" | grep -qF 'Unknown skill: nonexist-x' && printf '%s' "$T12" | grep -qF 'compact is a built-in CLI command' \
   && printf '%s' "$T12" | grep -qF 'Skill dis-skill cannot be used with Skill tool due to disable-model-invocation' \
   && [ "$(printf '%s\n' "$T12" | grep -c '^true')" = 3 ] && [ "$RC" = 0 ] && grep -qF 'DONE-TURN' "$OUT/r12.out"; then
  ok 12 "三個錯誤各回表列文字且 is_error=true；之後該輪仍完成（DONE-TURN，rc=0）"
else ng 12 "rc=$RC；is_error=true 數=$(printf '%s\n' "$T12" | grep -c '^true')；結果=「$(printf '%s' "$T12" | head -c 500 | tr '\n' '|')」"; fi

echo "== AC-291-15 不自動執行腳本"
run r15 '{"calls":[{"name":"Skill","input":{"skill":"marker-skill"}}]}' "" "$ROOT/proj" -p hi
if [ ! -e "$ROOT/MARKER-AC15" ] && printf '%s' "$(TRES "$(PF "$OUT/r15.req" | tail -1)")" | grep -qF 'Launching skill: marker-skill'; then
  ok 15 "模型呼叫 Skill 後（已 Launching）標記檔 MARKER-AC15 不存在；run.sh 未被執行"
else ng 15 "標記檔存在=$([ -e "$ROOT/MARKER-AC15" ] && echo 是 || echo 否)；Skill 是否載入=$(TRES "$(PF "$OUT/r15.req" | tail -1)" | grep -c 'Launching skill: marker-skill')"; fi

# ================= AC-291-13：deny／--tools =================
echo "== AC-291-13 權限與 --tools"
run r13a "$SC_NONE" "" "$ROOT/proj" --settings "$CFG/deny-skill.json" -p hi
F13a=$(PFN "$OUT/r13a.req" 1); L13a=$(LISTING "$F13a")
run r13b '{"calls":[{"name":"Skill","input":{"skill":"usr-skill"}}]}' "" "$ROOT/proj" --settings "$CFG/deny-named.json" -p hi
F13b=$(SKF "$OUT/r13b.req"); L13b=$(LISTING "$F13b"); T13b=$(TRES "$(PF "$OUT/r13b.req" | tail -1)")
run r13c "$SC_NONE" "" "$ROOT/proj" --tools Bash,Read -p hi
F13c=$(PFN "$OUT/r13c.req" 1); L13c=$(LISTING "$F13c")
NOSK_A=$(hasskill "$F13a" && echo n || echo y); NOSK_C=$(hasskill "$F13c" && echo n || echo y)
if [ "$NOSK_A" = y ] && [ -z "$L13a" ] && [ "$NOSK_C" = y ] && [ -z "$L13c" ] \
   && hasline "$L13b" "- usr-skill: 用戶技能描述" && printf '%s' "$T13b" | grep -qF 'Skill execution blocked by permission rules'; then
  ok 13 "deny Skill：tools 無 Skill、無清單；deny Skill(usr-skill)：清單仍列且呼叫回 blocked by permission rules；--tools Bash,Read：無 Skill、無清單"
else ng 13 "a: 無Skill=$NOSK_A 無清單=$([ -z "$L13a" ] && echo y || echo n)；b: 列=$(printf '%s\n' "$L13b" | grep -c '^- usr-skill') 結果=「$(printf '%s' "$T13b" | head -c 200)」；c: 無Skill=$NOSK_C 無清單=$([ -z "$L13c" ] && echo y || echo n)"; fi

# ================= AC-291-14：allowed-tools 與 --allowedTools =================
echo "== AC-291-14 allowed-tools 權限核准"
run r14a '{"calls":[{"name":"Skill","input":{"skill":"ask-skill"}}]}' "" "$ROOT/proj" -p hi
T14a=$(TRES "$(PF "$OUT/r14a.req" | tail -1)")
run r14b '{"calls":[{"name":"Skill","input":{"skill":"ask-skill"}}]}' "" "$ROOT/proj" --allowedTools "Skill(ask-skill)" -p hi
T14b=$(TRES "$(PF "$OUT/r14b.req" | tail -1)")
if printf '%s' "$T14a" | grep -qF 'Execute skill: ask-skill' && printf '%s' "$T14a" | grep -q '^true' \
   && printf '%s' "$T14b" | grep -qF 'Launching skill: ask-skill' && ALLS "$(PF "$OUT/r14b.req" | tail -1)" | grep -qF 'ASK-BODY'; then
  ok 14 "宣告 allowed-tools 且無 allow 規則：回需核准錯誤（Execute skill）；加 --allowedTools Skill(ask-skill) 後成功載入"
else ng 14 "無allow結果=「$(printf '%s' "$T14a" | head -c 250 | tr '\n' '|')」；有allow結果=「$(printf '%s' "$T14b" | head -c 250 | tr '\n' '|')」"; fi

# ================= AC-291-16：同名優先序 =================
echo "== AC-291-16 同名"
if [ "$(printf '%s\n' "$L1" | grep -c '^- dup-skill')" = 1 ] && hasline "$L1" "- dup-skill: USER-VER" \
   && hasline "$L1" "- plug:dup-skill: PLUG-DUP" && ! printf '%s\n' "$L1" | grep -qF 'PROJ-VER' \
   && hasline "$L1" "- samecmd: SKILL-VER" && [ "$(printf '%s\n' "$L1" | grep -c '^- samecmd')" = 1 ] \
   && ! printf '%s\n' "$L1" | grep -qF 'CMD-VER'; then
  ok 16 "使用者與專案同名：一列且為使用者版本；專案技能與命令同名：一列為技能版本；外掛同名另列 plug:dup-skill"
else ng 16 "dup 列=「$(printf '%s\n' "$L1" | grep -F -- 'dup-skill')」 samecmd 列=「$(printf '%s\n' "$L1" | grep -F -- 'samecmd')」"; fi

# ================= AC-291-17：損壞 frontmatter =================
echo "== AC-291-17 損壞 frontmatter"
mkdir -p "$U/broken-skill"; printf -- '---\nname: [oops\ndescription: : :\n  - bad\n---\nBROKEN-BODY\n' > "$U/broken-skill/SKILL.md"
run r17 "$SC_NONE" "" "$ROOT/proj" -p hi
F17=$(SKF "$OUT/r17.req"); L17=$(LISTING "$F17")
rm -rf "$U/broken-skill"
if [ "$RC" = 0 ] && hasline "$L17" "- usr-skill: 用戶技能描述" && hasline "$L17" "- proj-skill: 專案技能描述" && hasline "$L17" "- cmd-x: 命令描述"; then
  ok 17 "損壞 SKILL.md 的其他技能照列，rc=0"
else ng 17 "rc=$RC；其他技能列=$(printf '%s\n' "$L17" | grep -c '^- ')"; fi

# ================= AC-291-18：subagent =================
echo "== AC-291-18 subagent"
run r18 '{"calls":[{"name":"Agent","input":{"description":"sub","prompt":"SUBAGENT-PROBE-ZZ 請回覆","subagent_type":"general-purpose"}}]}' "" "$ROOT/proj" -p hi
F18=$(PFN "$OUT/r18.req" 2); L18=$(LISTING "$F18")
if [ -n "$F18" ] && ALLS "$F18" | grep -qF 'SUBAGENT-PROBE-ZZ' && hasskill "$F18" && [ -n "$L18" ]; then
  ok 18 "Agent 啟動的 subagent 請求含 Skill 工具與技能清單"
else ng 18 "subagent POST 數=$(pcount "$OUT/r18.req")；含 Skill=$(hasskill "$F18" && echo y || echo n)；清單長度=${#L18}；Agent 結果=「$(TRES "$(PF "$OUT/r18.req" | tail -1)" | head -c 200 | tr '\n' '|')」"; fi

# ================= AC-291-19：兩輪清單逐位元相同 =================
echo "== AC-291-19 清單穩定"
run r19 '{"calls":[{"name":"Skill","input":{"skill":"usr-skill"}}]}' "" "$ROOT/proj" -p hi
A19=$(LISTING "$(PFN "$OUT/r19.req" 1)"); B19=$(LISTING "$(PFN "$OUT/r19.req" 2)")
if [ -n "$A19" ] && [ "$(pcount "$OUT/r19.req")" -ge 2 ] && [ "$A19" = "$B19" ]; then
  ok 19 "連續兩輪（技能未變）兩次請求的清單文字逐位元相同（${#A19} 字元）"
else ng 19 "POST 數=$(pcount "$OUT/r19.req")；兩輪相同=$([ "$A19" = "$B19" ] && echo 是 || echo 否)"; fi

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT；每案請求紀錄：$OUT/<案>.req/"
exit $fail
