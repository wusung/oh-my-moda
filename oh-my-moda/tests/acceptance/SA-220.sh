#!/usr/bin/env bash
# 驗收腳本 SA-220（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-219-session.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# `ommd session` 的 9 個子命令逐一黑箱驗證：每個子命令都是獨立行程，除結束碼外也驗實際效果
#   （create 的 ID 可被 list／attach 使用、logs 有內容、stop／kill 後行程結束、rm 後不再列出、respawn 後有新會話）。
# 另以 `--background -p` 起一個背景會話，stub 模型延遲 60 秒回覆使其保持執行中，確認 session 看得到並能停止它。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ROOT=$(mktemp -d "$SB/acc-sa220-XXXXXX") || exit 2
export HOME="$ROOT/home"; mkdir -p "$HOME" "$ROOT/proj"; cd "$ROOT/proj" || exit 2
export OMMD_AUTH_TOKEN="sa220-fake-key" OMMD_MODEL=stub-model
cat > "$ROOT/stub.py" <<'PY'
import http.server, json, sys, time
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "stub-model", "type": "model"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0)); open(sys.argv[2], "a").write("POST\n"); time.sleep(60)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(sys.argv[1], "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/posts"; timeout 200 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/posts" & SP=$!
BG=""; trap 'kill $SP $BG 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"; export OMMD_BASE_URL
echo "=== SA-220（$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)；$ROOT）==="

# s <子命令…>：OUT（stdout＋stderr）、RC
s() { OUT=$(timeout 60 "$BIN" session "$@" </dev/null 2>&1 | head -200; exit "${PIPESTATUS[0]}"); RC=$?; echo "  session $*：rc=$RC；$(tr '\n' '|' <<<"$OUT" | cut -c1-260)"; }
uuid() { grep -oE '[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}' <<<"$OUT" | head -1; }
mk() { s create "$1"; ID=$(uuid); }   # 建立並取得 ID
# 本次測試起的 ommd 行程（工作目錄在 $ROOT 下、非 stub）
procs() { python3 -I - "$ROOT/proj" "$(readlink -f "$(command -v "$BIN")")" <<'PY'
import os, sys
hit = []
for p in filter(str.isdigit, os.listdir("/proc")):
    try:
        if os.readlink(f"/proc/{p}/cwd") == sys.argv[1] and os.readlink(f"/proc/{p}/exe") == sys.argv[2]: hit.append(p)
    except OSError: pass
print(" ".join(sorted(hit)))
PY
}

# 8 AC-219-08：create 建立並返回 ID；ID 可被 list、attach 使用
mk qa-one; ID1=$ID; RC8=$RC; echo "  create 之後的 ommd 行程：$(procs)"
s list; L8=0; [ -n "$ID1" ] && grep -q "$ID1" <<<"$OUT" && L8=1; OUTL=$OUT; RCL=$RC
s attach "$ID1"; A8=$RC
if [ "$RC8" = 0 ] && [ -n "$ID1" ] && [ $L8 = 1 ] && [ "$A8" = 0 ]; then ok 8 "create 返回 $ID1，list 看得到、attach 可用"
else ng 8 "create rc=$RC8、返回 ID=${ID1:-無}；list 列出=$L8；attach rc=$A8（$(head -1 <<<"$OUT")）"; fi

# 1 AC-219-01：list 返回所有背景會話；包含 --background 建立、正在執行的會話
( timeout 80 "$BIN" --background --name qa-running "long task" </dev/null >"$ROOT/bg.out" 2>&1 ) & BG=$!
for _ in $(seq 1 40); do [ -s "$ROOT/posts" ] && break; sleep 0.25; done
BGID=$(grep -oE 'backgrounded · [0-9a-f]{8}' "$ROOT/bg.out" | grep -oE '[0-9a-f]{8}$' | head -1); P0=$(procs)
echo "  --background 會話：ID=${BGID:-無}；模型請求 $(wc -l < "$ROOT/posts") 筆（stub 尚未回覆）；行程 ${P0:-無}；輸出：$(tr '\n' '|' < "$ROOT/bg.out" | cut -c1-200)"
s list; LB=0; { [ -n "$BGID" ] && grep -q "$BGID" <<<"$OUT"; } || grep -q qa-running <<<"$OUT" && LB=1
if [ "$RCL" = 0 ] && [ $L8 = 1 ] && [ $LB = 1 ]; then ok 1 "list 列出 create 與 --background 建立的會話"
else ng 1 "list rc=$RCL；列出 create 的會話=$L8、列出執行中的 --background 會話=$LB；輸出「$(head -1 <<<"$OUT")」"; fi

# 2 AC-219-02：attach（ID 與名稱）並顯示互動
s attach "$ID1"; R2=$RC; s attach qa-one; R2N=$RC; s attach qa-running; R2B=$RC; O2B=$(head -1 <<<"$OUT")
if [ "$R2" = 0 ] && [ "$R2N" = 0 ] && [ "$R2B" = 0 ] && grep -q 'long task' <<<"$OUT"; then ok 2 "attach 以 ID、名稱皆可，並顯示會話互動"
else ng 2 "attach：ID rc=$R2、名稱 rc=$R2N、執行中會話 rc=$R2B（$O2B）"; fi

# 3 AC-219-03：logs 有會話內容
s logs "$ID1"; R3=$RC; s logs qa-running; R3B=$RC
if [ "$R3" = 0 ] && [ "$R3B" = 0 ] && grep -q 'long task' <<<"$OUT"; then ok 3 "logs 返回會話內容"
else ng 3 "logs：ID rc=$R3、執行中會話 rc=$R3B（$(head -1 <<<"$OUT")）"; fi

# 4 AC-219-04：stop、kill。執行中的會話停止後行程要結束
s stop "$ID1"; R4=$RC; s stop "${BGID:-qa-running}"; R4B=$RC; sleep 2; P1=$(procs); echo "  stop 後的 ommd 行程：${P1:-無}"
mk qa-kill; s kill "$ID"; R4K=$RC
if [ "$R4" = 0 ] && [ "$R4B" = 0 ] && [ "$R4K" = 0 ] && [ -n "$P0" ] && [ -z "$P1" ]; then ok 4 "stop／kill 成功，執行中會話的行程已結束"
else ng 4 "stop：ID rc=$R4、執行中會話 rc=$R4B；kill rc=$R4K（$(head -1 <<<"$OUT")）；行程 前「$P0」後「$P1」"; fi

# 5 AC-219-05：rm 後不再列出
mk qa-rm; IDR=$ID; s rm "$IDR"; R5=$RC; O5=$(head -1 <<<"$OUT"); s list
if [ "$R5" = 0 ] && ! grep -q "$IDR" <<<"$OUT"; then ok 5 "rm 後不再列出"; else ng 5 "rm rc=$R5（$O5）"; fi

# 6 AC-219-06：respawn 指定 ID；不給 ID 時重新生成最近的會話
mk qa-respawn; s respawn "$ID"; R6=$RC; O6=$(head -1 <<<"$OUT"); s respawn; R6N=$RC; O6N=$(head -1 <<<"$OUT"); s list
if [ "$R6" = 0 ] && [ "$R6N" = 0 ] && grep -qi 'respawned' <<<"$O6N" && grep -q qa-respawn <<<"$OUT"; then ok 6 "respawn 指定與不指定 ID 都成功，list 有重新生成的會話"
else ng 6 "respawn <ID> rc=$R6（$O6）；respawn rc=$R6N（$O6N）"; fi

# 7 AC-219-07：respawn-one（先有一個已停止的會話）
mk qa-one-more; s stop "$ID"; s respawn-one; R7=$RC; O7=$(head -1 <<<"$OUT")
if [ "$R7" = 0 ] && grep -q '^Respawned' <<<"$O7"; then ok 7 "respawn-one 重新生成一個會話"; else ng 7 "respawn-one rc=$R7（$O7）"; fi

# NFR-219-02：不存在的會話要有明確錯誤與非零結束碼
s logs no-such-session; [ "$RC" != 0 ] && grep -qi 'not found' <<<"$OUT" && ok N "不存在的會話：rc=$RC、$(head -1 <<<"$OUT")" || ng N "不存在的會話：rc=$RC、$(head -1 <<<"$OUT")"
exit $fail
