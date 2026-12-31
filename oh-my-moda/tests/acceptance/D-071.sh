#!/usr/bin/env bash
# 驗收腳本 D-071（無 REQ，Source=defect；條件依 /home/ubuntu/Workspace/oh-my-moda/handoff/RC3-v0.9.0-accept-qa.md「要驗的點」1～4
# 與 backlog D-071 列 PM 裁決）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 背景會話 stop／respawn 送訊號前核對程序身分（防 pid 重用誤殺）。以 `--bg` 建真實背景會話，模型請求只打 127.0.0.1 stub
# （隨機假金鑰；OMMD_MODEL=qa-d071；最後一則 user 訊息含 D071-SLOW 時延遲 90 秒，讓會話維持 running）。
# 「無關程序」以 setsid sleep 模擬（自成程序群組，pgid＝pid），紀錄檔由腳本改寫 pid／pgid／pid_start／status。
# 有 strace 時另以 `strace -e trace=kill,tgkill`（只追主程序，不跟 respawn 起的 daemon） 記錄 ommd 送出的訊號（只印 INFO，判定以程序存活為準）。
# HOME＝沙盒隔離 HOME。約 40～80 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
[ -r /proc/self/stat ] || { echo "需要 Linux /proc"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-071-home"; mkdir -p "$HOME"
export OMMD_TRUST_WORKSPACE=1   # REQ-293 FR-293-14／FR-293-04：未受信任資料夾的 --bg 在沒有終端機時拒絕啟動；須在清除 OMMD_* 之後設
ROOT="$SB/acc-d071-$$"; mkdir -p "$ROOT/proj" || exit 2
export OMMD_API_KEY="d071-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=qa-d071
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
BGDIR="$HOME/.moda/background-sessions"
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
STRACE=$(command -v strace || true)
# LD_PRELOAD nodump：D-187 讓 ommd 為 non-dumpable，prctl(PR_SET_DUMPABLE) 被攔截後 other process 仍能讀 /proc/<pid>/exe
NODUMP_SO="$ROOT/nodump.so"; NODUMP_CC=""
if command -v cc >/dev/null 2>&1; then
  cc -shared -fPIC "$HERE/nodump.c" -o "$NODUMP_SO" 2>"$ROOT/nodump-compile.err" && NODUMP_CC="$NODUMP_SO"
elif command -v gcc >/dev/null 2>&1; then
  gcc -shared -fPIC "$HERE/nodump.c" -o "$NODUMP_SO" 2>"$ROOT/nodump-compile.err" && NODUMP_CC="$NODUMP_SO"
fi
if [ -n "$NODUMP_CC" ]; then echo "  nodump.so=$NODUMP_CC"; else echo "  nodump.so=<編譯失敗：$(cat "$ROOT/nodump-compile.err" 2>/dev/null | head -1)，4b 將 SKIP>"; fi

cat > "$ROOT/stub.py" <<'PY'
import json, sys, time, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
n = [0]
def last_user(msgs):
    for m in reversed(msgs or []):
        if m.get("role") == "user":
            c = m.get("content")
            return c if isinstance(c, str) else json.dumps(c)
    return ""
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-d071", "type": "model", "display_name": "qa-d071"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        n[0] += 1; k = n[0]
        with open(LOG, "a") as f: f.write(json.dumps({"n": k, "path": self.path}) + "\n")
        if "D071-SLOW" in last_user(req.get("messages")): time.sleep(90)
        model = req.get("model", "qa-d071"); txt = "D071-REPLY-%d" % k
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                               "content": [{"type": "text", "text": txt}], "stop_reason": "end_turn", "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

LOG="$ROOT/req.log"; : > "$LOG"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" & SP=$!
PIDF="$ROOT/qa-pids"; : > "$PIDF"   # 本腳本建立的無關程序（命令替換子 shell 內也能記錄）
cleanup() {
  # 收尾：先結束本腳本建立的 sleep，再停止假 HOME 下所有背景會話，最後關 stub
  for p in $(cat "$PIDF"); do kill "$p" 2>/dev/null; done
  for f in "$BGDIR"/*.json; do [ -f "$f" ] || continue; sid=$(jq -r .short_id "$f"); (cd "$ROOT/proj" && timeout 15 "$BIN" stop "$sid" </dev/null >/dev/null 2>&1); done
  pkill -f -- 'D071-SLOW' 2>/dev/null
  kill $SP 2>/dev/null
}
trap cleanup EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；bin=$BINP；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)；strace=${STRACE:-無}"

# ---- 共用函式 ----
bg() { local ldp=""; [ -n "${RUN_LD_PRELOAD:-}" ] && ldp="env LD_PRELOAD=$RUN_LD_PRELOAD"; (timeout 30 $ldp "$BIN" --bg --name "$2" "$3" </dev/null >"$ROOT/$1.out" 2>"$ROOT/$1.err"); sed -n 's/^backgrounded · \([0-9a-f]\{8\}\).*/\1/p' "$ROOT/$1.out" | head -1; }
rec() { ls "$BGDIR"/*.json 2>/dev/null | while read -r f; do [ "$(jq -r .short_id "$f")" = "$1" ] && echo "$f"; done | head -1; }
field() { local f; f=$(rec "$1"); [ -n "$f" ] && jq -r ".$2 // empty" "$f"; }
agline() { timeout 20 "$BIN" agents </dev/null 2>&1 | head -200 | grep -m1 "ID: $1"; }
wait_status() { for _ in $(seq 1 ${3:-60}); do agline "$1" | grep -q "Status: $2" && return 0; sleep 0.5; done; return 1; }
starttime() { sed 's/.*) //' "/proc/$1/stat" 2>/dev/null | awk '{print $20}'; }
alive() { kill -0 "$1" 2>/dev/null; }
pgid_of() { ps -o pgid= -p "$1" 2>/dev/null | tr -d ' '; }
# 無關程序：setsid sleep（自成群組 leader）；印出 pid
mksleep() { setsid sleep 300 </dev/null >/dev/null 2>&1 & local p=$!; echo "$p" >> "$PIDF"; sleep 0.3; echo "$p"; }
# 無關程序群組：setsid sh（leader）＋兩個 sleep 成員；印出 leader pid
mkgroup() { setsid sh -c 'sleep 300 & sleep 300 & wait' </dev/null >/dev/null 2>&1 & local p=$!; sleep 0.5; pgrep -g "$p" >> "$PIDF"; echo "$p"; }
members() { pgrep -g "$1" | grep -vx "$1" | tr '\n' ' '; }
allalive() { local p; for p in "$@"; do alive "$p" || return 1; done; }
# 造紀錄：mkrec <tag> <jq 運算式（套在範本上）>；範本取自真實會話 $TPL；印出 short id
mkrec() {
  local uuid sid; uuid=$(python3 -I -c 'import uuid; print(uuid.uuid4())'); sid=$(tr -d '-' <<<"$uuid" | cut -c1-8)
  jq --arg id "$uuid" --arg sid "$sid" --arg name "qa071$1" ".id=\$id | .short_id=\$sid | .name=\$name | .log_path=null | $2" "$TPL" > "$BGDIR/$uuid.json"
  echo "$sid"
}
# 執行 ommd 子命令；有 strace 時記錄 kill/tgkill 系統呼叫到 $ROOT/<tag>.strace
# RUN_LD_PRELOAD 設定時以 LD_PRELOAD 執行（D-071 4b 用 nodump 讓 strace 可讀 /proc/pid/exe）
run() {
  local tag=$1; shift
  local ldp=""
  [ -n "${RUN_LD_PRELOAD:-}" ] && ldp="env LD_PRELOAD=$RUN_LD_PRELOAD"
  if [ -n "$STRACE" ]; then timeout 40 $ldp "$STRACE" -qq -e trace=kill,tgkill -e signal=none -o "$ROOT/$tag.strace" "$BINP" "$@" </dev/null 2>&1 | head -20
  else timeout 40 $ldp "$BIN" "$@" </dev/null 2>&1 | head -20; fi
}
# strace 內實際送出的 SIGTERM/SIGKILL（排除 kill(…,0) 探測）
sigs() { [ -f "$ROOT/$1.strace" ] && grep -E 'kill\(' "$ROOT/$1.strace" | grep -E 'SIGTERM|SIGKILL' | sed 's/^[0-9]* *//' | sort -u | tr -s ' ' | tr '\n' ';' | grep . || echo "無 SIGTERM/SIGKILL"; } 

# ===== 1 正常路徑：stop 結束該會話（supervisor＋worker 整個群組）；respawn 能重啟 =====
S=$(bg s1 qa071stop "D071-SLOW-STOP"); wait_status "$S" running 20
SPID=$(field "$S" pid); SPS=$(field "$S" pid_start); SPG=$(field "$S" pgid); W1=$(pgrep -f -- 'D071-SLOW-STOP' | grep -vx "$SPID" | tr '\n' ' ')
echo "  會話 $S：pid=$SPID pid_start=$SPS（/proc starttime=$(starttime "$SPID")）pgid=$SPG（實際 $(pgid_of "$SPID")）；worker=[$W1]"
[ -n "$SPS" ] && [ "$SPS" = "$(starttime "$SPID")" ] && ok 1a "新紀錄寫入 pid_start=$SPS，等於 /proc/$SPID/stat starttime" || ng 1a "紀錄 pid_start=${SPS:-缺} 與 /proc starttime=$(starttime "$SPID") 不符"
O1=$(run stop1 stop "$S"); sleep 0.5
W1b=$(pgrep -f -- 'D071-SLOW-STOP' | tr '\n' ' ')
echo "  stop $S：$O1；supervisor alive=$(alive "$SPID" && echo yes || echo no)；殘留 worker=[$W1b]；訊號：$(sigs stop1)；agents：$(agline "$S")"
if grep -q "^Stopped session $S$" <<<"$O1" && ! alive "$SPID" && [ -z "$W1b" ] && [ -n "$W1" ] && agline "$S" | grep -q "Status: stopped"; then
  ok 1b "stop $S 輸出「$O1」，supervisor $SPID 與 worker [$W1] 皆終止（非 leader supervisor 仍停整個群組），agents 顯示 stopped"
else ng 1b "stop 未正確結束會話（supervisor／worker 殘留或輸出不符）"; fi
# respawn：對 running 會話重啟 → 舊程序終止、新 supervisor 啟動並寫新 pid_start
R=$(bg r1 qa071resp "D071-SLOW-RESP"); wait_status "$R" running 20
RPID=$(field "$R" pid); RW=$(pgrep -f -- 'D071-SLOW-RESP' | grep -vx "$RPID" | tr '\n' ' ')
O1c=$(run resp1 respawn "$R"); sleep 1
RPID2=$(field "$R" pid); RPS2=$(field "$R" pid_start)
OLDW=$(for w in $RW; do alive "$w" && echo "$w"; done | tr '\n' ' ')
echo "  respawn $R：$O1c；舊 pid=$RPID alive=$(alive "$RPID" && echo yes || echo no) 舊 worker 殘留=[$OLDW]；新 pid=$RPID2 alive=$(alive "$RPID2" && echo yes || echo no) pid_start=$RPS2（/proc=$(starttime "$RPID2")）；agents：$(agline "$R")"
if grep -q "^Respawned session $R (pid $RPID2)" <<<"$O1c" && [ "$RPID2" != "$RPID" ] && ! alive "$RPID" && [ -z "$OLDW" ] && alive "$RPID2" && [ "$RPS2" = "$(starttime "$RPID2")" ]; then
  ok 1c "respawn $R 輸出「$O1c」，舊 supervisor $RPID／worker 終止，新 supervisor $RPID2 執行中且 pid_start 相符"
else ng 1c "respawn 未正確重啟"; fi
timeout 30 "$BIN" stop "$R" </dev/null >/dev/null 2>&1
TPL=$(rec "$S"); cp "$TPL" "$ROOT/template.json"; TPL="$ROOT/template.json"
echo "  紀錄範本（取自 $S）：$(jq -c '{status,pid,pid_start,pgid,argv,exit_code}' "$TPL")"

# ===== 2 pid 重用：紀錄 pid 指向無關 sleep（pid_start 不符），stop／respawn 不送訊號、sleep 存活 =====
U=$(mkgroup); UM=$(members "$U"); UST=$(starttime "$U")
echo "  無關程序群組：leader sh pid=$U pgid=$(pgid_of "$U") starttime=$UST；同群組 sleep=[$UM]"
P2=$(mkrec reuse ".status=\"running\" | .exit_code=null | .pid=$U | .pgid=$U | .pid_start=$((UST+1))")
A2=$(agline "$P2"); O2=$(run stop2 stop "$P2"); sleep 0.5
echo "  agents（stop 前）：$A2；stop $P2：$O2；訊號：$(sigs stop2)；leader $U alive=$(alive "$U" && echo yes || echo no)、成員 [$UM] alive=$(allalive $UM && echo yes || echo no)"
if grep -q "Status: exited" <<<"$A2" && grep -q "^Stopped session $P2 (process was not running)$" <<<"$O2" && alive "$U" && [ -n "$UM" ] && allalive $UM; then
  ok 2a "pid_start 不符：agents 顯示 exited、stop 回報「$O2」，無關程序 $U 與同群組成員 [$UM] 皆存活"
else ng 2a "pid 重用時 stop 仍視為執行中或誤殺無關程序"; fi
P2b=$(mkrec reuse2 ".status=\"running\" | .exit_code=null | .pid=$U | .pgid=$U | .pid_start=$((UST+1))")
O2b=$(run resp2 respawn "$P2b"); sleep 1; NP=$(field "$P2b" pid)
echo "  respawn $P2b：$O2b；訊號：$(sigs resp2)；leader $U alive=$(alive "$U" && echo yes || echo no)、成員 [$UM] alive=$(allalive $UM && echo yes || echo no)；紀錄新 pid=$NP"
if alive "$U" && [ -n "$UM" ] && allalive $UM && grep -q "^Respawned session $P2b" <<<"$O2b"; then
  ok 2b "respawn（pid_start 不符）不送訊號給無關程序 $U／[$UM]，照常重啟新程序 pid $NP"
else ng 2b "respawn 在 pid 重用時誤殺無關程序或失敗"; fi
timeout 30 "$BIN" stop "$P2b" </dev/null >/dev/null 2>&1
# 2c pgid 指向另一個無關群組（pid 已不存在）
G=$(mksleep); DEAD=$(python3 -I -c 'import subprocess; p=subprocess.Popen(["true"]); p.wait(); print(p.pid)')
P2c=$(mkrec reusepg ".status=\"running\" | .exit_code=null | .pid=$DEAD | .pgid=$G | .pid_start=1")
O2c=$(run stop2c stop "$P2c"); sleep 0.5
if grep -q "(process was not running)" <<<"$O2c" && alive "$G"; then ok 2c "pid 已不存在、pgid 指向無關群組 $G：stop 回報「$O2c」，群組未被 killpg"
else ng 2c "pgid 指向無關群組時誤送訊號（$O2c；sleep $G alive=$(alive "$G" && echo yes || echo no)）"; fi

# ===== 3 非 running 紀錄（stopped／exited／已有 exit_code）：即使 pid 身分相符也不送訊號、不崩潰 =====
V=$(mksleep); VST=$(starttime "$V")
for st in stopped exited; do
  P3=$(mkrec "$st" ".status=\"$st\" | .exit_code=null | .pid=$V | .pgid=$V | .pid_start=$VST")
  O3=$(run "stop3$st" stop "$P3"); rc=$?; sleep 0.5
  echo "  status=$st 紀錄 $P3（pid=$V 身分相符）stop：$O3；訊號：$(sigs "stop3$st")；sleep alive=$(alive "$V" && echo yes || echo no)"
  if grep -q "^Stopped session $P3 (process was not running)$" <<<"$O3" && ! grep -qiE 'panic|thread .main.' <<<"$O3" && alive "$V"; then
    ok "3-$st" "status=$st：stop 回報「$O3」，未送訊號（sleep $V 存活），無 panic"
  else ng "3-$st" "status=$st 紀錄 stop 異常或誤殺"; fi
done
P3e=$(mkrec exitcode ".status=\"running\" | .exit_code=0 | .pid=$V | .pgid=$V | .pid_start=$VST")
O3e=$(run stop3e stop "$P3e"); sleep 0.5
if grep -q "(process was not running)" <<<"$O3e" && alive "$V"; then ok 3-exitcode "status=running 但已有 exit_code=0：stop 回報「$O3e」，sleep $V 存活"
else ng 3-exitcode "已有 exit_code 的紀錄仍送訊號（$O3e；alive=$(alive "$V" && echo yes || echo no)）"; fi

# ===== 4 舊格式紀錄（無 pid_start）：退回比對 exe；exe 不符不送訊號，exe 相符才終止 =====
X=$(mksleep)
P4=$(mkrec legacy ".status=\"running\" | .exit_code=null | .pid=$X | .pgid=$X | del(.pid_start)")
jq -e 'has("pid_start")|not' "$(rec "$P4")" >/dev/null && echo "  舊格式紀錄 $P4：無 pid_start 欄；pid=$X exe=$(readlink /proc/$X/exe)"
A4=$(agline "$P4"); O4=$(run stop4 stop "$P4"); sleep 0.5
echo "  agents：$A4；stop $P4：$O4；訊號：$(sigs stop4)；sleep alive=$(alive "$X" && echo yes || echo no)"
if grep -q "Status: exited" <<<"$A4" && grep -q "^Stopped session $P4 (process was not running)$" <<<"$O4" && alive "$X"; then
  ok 4a "無 pid_start、exe（$(readlink /proc/$X/exe)）≠ ommd：agents 顯示 exited、stop 不送訊號，sleep $X 存活"
else ng 4a "舊格式紀錄 exe 不符仍送訊號或誤判 running"; fi
# 4b 正向：真實執行中會話刪掉 pid_start（模擬升級前紀錄）→ exe 相符 → stop 能終止
# D-187 non-dumpable：須以 LD_PRELOAD nodump 讓 strace 與 /proc/pid/exe 可用；無 cc 則 SKIP
if [ -z "$NODUMP_CC" ]; then
  skip 4b "無 cc，nodump.so 未編譯，D-187 non-dumpable 環境下 4b 無法重現"
else
  RUN_LD_PRELOAD="$NODUMP_CC"
  L=$(bg l1 qa071legacy "D071-SLOW-LEGACY"); wait_status "$L" running 20
  LF=$(rec "$L"); LPID=$(field "$L" pid); LW=$(pgrep -f -- 'D071-SLOW-LEGACY' | grep -vx "$LPID" | tr '\n' ' ')
  LEXE=$(readlink /proc/$LPID/exe); jq 'del(.pid_start)' "$LF" > "$ROOT/l.json" && cat "$ROOT/l.json" > "$LF"
  A4b=$(agline "$L"); O4b=$(run stop4b stop "$L"); sleep 0.5
  RUN_LD_PRELOAD=""
  LWb=$(pgrep -f -- 'D071-SLOW-LEGACY' | tr '\n' ' ')
  echo "  舊格式真實會話 $L（pid=$LPID exe=$LEXE）agents：$A4b；stop：$O4b；訊號：$(sigs stop4b)；supervisor alive=$(alive "$LPID" && echo yes || echo no)；殘留 worker=[$LWb]"
  if grep -q "Status: running" <<<"$A4b" && grep -q "^Stopped session $L$" <<<"$O4b" && ! alive "$LPID" && [ -z "$LWb" ]; then
    ok 4b "無 pid_start 但 exe＝ommd：agents 顯示 running、stop 終止 supervisor $LPID 與 worker [$LW]"
  else ng 4b "舊格式且 exe 相符的會話未被終止"; fi
fi

exit $fail
