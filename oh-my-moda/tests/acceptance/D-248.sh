#!/usr/bin/env bash
# 驗收腳本 D-248（ommd --background --worktree 的背景工作要真的執行；worktree 只建立一次）。
# 依據：backlog D-248 列 Notes（驗收正本）＋ handoff/D-248-swe-20262372.md 的 L1～L7（L4、L5、L7 本腳本未涵蓋，見驗收檔）。
# 用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 方式：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000（真實 moda 代理，http）。模型請求數以腳本內正向代理（HTTP_PROXY）
#   計算：每次請求的 POST /v1/messages 筆數。背景行程繼承同一 HTTP_PROXY。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
MOE=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py
REAL_HOME=$HOME                                    # moda_env 以真 HOME 讀金鑰；子行程換成假 HOME
ROOT=$(mktemp -d "$SB/acc-D-248-XXXXXX") || exit 2
FH="$ROOT/home"; mkdir -p "$FH/.ommd" || exit 2
export OMMD_TRUST_WORKSPACE=1   # REQ-293 FR-293-14／FR-293-04：未受信任資料夾的 --background 在沒有終端機時拒絕啟動
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

cat > "$ROOT/proxy.py" <<'PY'
import http.server, http.client, sys, urllib.parse
PORTF, LOGF = sys.argv[1], sys.argv[2]
class PX(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def _fwd(self):
        with open(LOGF, "a") as f: f.write(self.command + " " + self.path + "\n")
        u = urllib.parse.urlsplit(self.path)
        n = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(n) if n else None
        hd = {k: v for k, v in self.headers.items() if k.lower() not in ("proxy-authorization", "proxy-connection", "connection")}
        c = http.client.HTTPConnection(u.hostname, u.port or 80, timeout=120)
        c.request(self.command, (u.path or "/") + ("?" + u.query if u.query else ""), body=body, headers=hd)
        r = c.getresponse(); data = r.read()
        self.send_response(r.status)
        for k, v in r.getheaders():
            if k.lower() not in ("transfer-encoding", "connection", "content-length"): self.send_header(k, v)
        self.send_header("content-length", str(len(data))); self.end_headers(); self.wfile.write(data)
    do_GET = do_POST = _fwd
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), PX)
open(PORTF, "w").write(str(srv.server_address[1])); srv.serve_forever()
PY
PLOG="$ROOT/proxy.log"; : > "$PLOG"
python3 -I "$ROOT/proxy.py" "$ROOT/px.port" "$PLOG" </dev/null >/dev/null 2>&1 & PXP=$!
trap 'kill $PXP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/px.port" ] && break; sleep 0.2; done
PX="127.0.0.1:$(cat "$ROOT/px.port")"

pxpost() { grep -c '^POST http://127.0.0.1:4000/v1/messages' "$PLOG" 2>/dev/null || true; }
# mo <tag> <args…>：在目前目錄以 moda_env 執行 ommd，HTTP_PROXY 指向腳本代理；輸出寫入 $ROOT/<tag>.out，結束碼 RC
mo() { local tag=$1; shift
  env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY -u NO_PROXY -u http_proxy -u https_proxy -u all_proxy -u no_proxy \
      HTTP_PROXY="$PX" HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 240 python3 -I "$MOE" "$BIN" "$@" \
      </dev/null >"$ROOT/$tag.out" 2>&1
  RC=$?; }
mkrepo() { rm -rf "$1"; mkdir -p "$1" && git -C "$1" init -q -b main && git -C "$1" config user.name qa \
  && git -C "$1" config user.email qa@example.invalid && git -C "$1" commit -q --allow-empty -m init; }
# bg_wait <id> <project_dir>：等待背景會話 Status 變為 exited（最多 240 秒）
bg_wait() { local id=$1 dir=$2 i; for i in $(seq 1 120); do
    (cd "$dir" && env HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 60 python3 -I "$MOE" "$BIN" agents </dev/null 2>/dev/null) > "$ROOT/agents.out"
    grep "ID: $id" "$ROOT/agents.out" | grep -q 'Status: exited' && return 0; sleep 2; done; return 1; }
bg_cwd() { grep "ID: $1" "$ROOT/agents.out" | grep -o 'CWD: .*' | sed 's/^CWD: //' | head -1; }
bg_id()  { grep -oE 'backgrounded · [0-9a-f]{8}|^[0-9a-f]{8}$' "$1" | grep -oE '[0-9a-f]{8}$' | head -1; }
wt_count() { git -C "$1" worktree list | wc -l | tr -d ' '; }
nested() { [ -e "$1/.ommd-worktrees/$2/.ommd-worktrees" ] && echo yes || echo no; }

# L1a：有名稱 --background --worktree w1 → 端點收到 1 筆 POST /v1/messages，worktree 只多一筆，無巢狀目錄，agents 的 CWD 即 worktree
R1="$ROOT/r1"; mkrepo "$R1" || { echo "mkrepo 失敗"; exit 2; }
cd "$R1" || exit 2; b=$(pxpost); mo L1a --background --worktree w1 hi; RC1=$RC; ID1=$(bg_id "$ROOT/L1a.out")
W1="$R1/.ommd-worktrees/w1"
if [ -n "$ID1" ] && bg_wait "$ID1" "$R1"; then BG=ok; else BG=no; fi
A=$(( $(pxpost) - b )); WC=$(wt_count "$R1"); NS=$(nested "$R1" w1); CW=$(bg_cwd "$ID1")
if [ "$RC1" = 0 ] && [ "$BG" = ok ] && [ "$A" = 1 ] && [ "$WC" = 2 ] && [ "$NS" = no ] && [ "$CW" = "$W1" ]; then
  ok L1a "有名稱：前景 rc=0，背景完成；POST /v1/messages=$A；worktree 清單=$WC 筆（只多 w1）；無巢狀 .ommd-worktrees；agents CWD=$CW"
else ng L1a "前景 rc=$RC1 背景完成=$BG POST=$A worktree 筆數=$WC 巢狀=$NS CWD=$CW（期望 CWD=$W1）；輸出見 $ROOT/L1a.out，agents 見 $ROOT/agents.out"; fi

# L2：respawn 後仍只有一筆 worktree，沿用同一目錄；該目錄刪除後 respawn 報錯且結束碼非 0，不另建新的
cd "$R1" || exit 2; b=$(pxpost); mo L2a respawn "$ID1"; RC2=$RC; sleep 1
RS=""; [ -n "$ID1" ] && bg_wait "$ID1" "$R1" && RS=ok
A2=$(( $(pxpost) - b )); WC2=$(wt_count "$R1"); NS2=$(nested "$R1" w1); CW2=$(bg_cwd "$ID1")
if [ "$RC2" = 0 ] && [ "$WC2" = 2 ] && [ "$NS2" = no ] && [ "$CW2" = "$W1" ] && [ "$A2" -ge 1 ]; then
  ok L2a "respawn：rc=0、worktree 仍 $WC2 筆、無巢狀、CWD 仍為 $W1、模型請求 $A2 筆"
else ng L2a "respawn rc=$RC2 worktree 筆數=$WC2 巢狀=$NS2 CWD=$CW2 POST=$A2（輸出 $ROOT/L2a.out）"; fi
python3 -I -c 'import shutil,sys; shutil.rmtree(sys.argv[1])' "$W1" 2>/dev/null
cd "$R1" || exit 2; mo L2b respawn "$ID1"; RC3=$RC
[ -e "$R1/.ommd-worktrees/w1" ] && LEFT=yes || LEFT=no
if [ "$RC3" != 0 ] && [ "$LEFT" = no ]; then ok L2b "worktree 目錄已刪除時 respawn 報錯（rc=$RC3）且未重建目錄"
else ng L2b "rc=$RC3 目錄重建=$LEFT（輸出 $ROOT/L2b.out）"; fi

# L1b：沒有名稱的 --worktree 自動產生名稱；前景與背景使用同一個 worktree
R2="$ROOT/r2"; mkrepo "$R2" || exit 2; cd "$R2" || exit 2; b=$(pxpost); mo L1b --background hi --worktree; RC4=$RC; ID4=$(bg_id "$ROOT/L1b.out")
if [ -n "$ID4" ] && bg_wait "$ID4" "$R2"; then BG4=ok; else BG4=no; fi
A4=$(( $(pxpost) - b )); WC4=$(wt_count "$R2"); NEWP=$(git -C "$R2" worktree list --porcelain | sed -n 's/^worktree //p' | grep -v "^$R2\$" | head -1)
NS4=no; [ -n "$NEWP" ] && [ -e "$NEWP/.ommd-worktrees" ] && NS4=yes; CW4=$(bg_cwd "$ID4")
if [ "$RC4" = 0 ] && [ "$BG4" = ok ] && [ "$A4" = 1 ] && [ "$WC4" = 2 ] && [ "$NS4" = no ] && [ -n "$NEWP" ] && [ "$CW4" = "$NEWP" ]; then
  ok L1b "無名稱：rc=0、背景完成、POST=$A4、worktree 只多一筆（$NEWP）、無巢狀、agents CWD 相同"
else ng L1b "rc=$RC4 背景完成=$BG4 POST=$A4 worktree 筆數=$WC4 巢狀=$NS4 新 worktree=$NEWP CWD=$CW4（輸出 $ROOT/L1b.out）"; fi

# L3：同名 worktree 已存在 → 前景報錯、結束碼非 0、不顯示已啟動、不留背景紀錄、不發出請求
R3="$ROOT/r3"; mkrepo "$R3" || exit 2; git -C "$R3" worktree add -q "$R3/.ommd-worktrees/w1" -b w1 || exit 2
cd "$R3" || exit 2; b=$(pxpost); mo L3 --background --worktree w1 hi; RC5=$RC
A5=$(( $(pxpost) - b )); STARTED=$(grep -c -E '已啟動|backgrounded ·' "$ROOT/L3.out" || true)
(cd "$R3" && env HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 60 python3 -I "$MOE" "$BIN" agents </dev/null 2>/dev/null) > "$ROOT/agents3.out"
NB5=$(grep -c "CWD: $R3\$" "$ROOT/agents3.out" || true)
if [ "$RC5" != 0 ] && [ "$STARTED" = 0 ] && [ "$A5" = 0 ] && [ "$NB5" = 0 ]; then
  ok L3 "同名 worktree 已存在：前景 rc=$RC5、無已啟動訊息、POST=0、背景紀錄 0 筆"
else ng L3 "rc=$RC5 已啟動訊息=$STARTED POST=$A5 背景紀錄=$NB5（輸出 $ROOT/L3.out）"; fi

# L6a：單獨 --background（無 worktree）→ 正常，不建立 worktree
R4="$ROOT/r4"; mkrepo "$R4" || exit 2; cd "$R4" || exit 2; b=$(pxpost); mo L6a --background hi; RC6=$RC; ID6=$(bg_id "$ROOT/L6a.out")
if [ -n "$ID6" ] && bg_wait "$ID6" "$R4"; then BG6=ok; else BG6=no; fi
A6=$(( $(pxpost) - b )); WC6=$(wt_count "$R4")
if [ "$RC6" = 0 ] && [ "$BG6" = ok ] && [ "$A6" = 1 ] && [ "$WC6" = 1 ]; then ok L6a "單獨 --background：rc=0、背景完成、POST=$A6、無 worktree 新增"
else ng L6a "rc=$RC6 背景完成=$BG6 POST=$A6 worktree 筆數=$WC6（輸出 $ROOT/L6a.out）"; fi

# L6b：單獨 --worktree（前景）→ 正常，worktree 建立一筆，無巢狀
R5="$ROOT/r5"; mkrepo "$R5" || exit 2; cd "$R5" || exit 2; b=$(pxpost); mo L6b --worktree w1 -p hi; RC7=$RC
A7=$(( $(pxpost) - b )); WC7=$(wt_count "$R5"); NS7=$(nested "$R5" w1)
if [ "$RC7" = 0 ] && [ "$A7" = 1 ] && [ "$WC7" = 2 ] && [ "$NS7" = no ]; then ok L6b "單獨 --worktree：rc=0、POST=$A7、worktree 只多一筆、無巢狀"
else ng L6b "rc=$RC7 POST=$A7 worktree 筆數=$WC7 巢狀=$NS7（輸出 $ROOT/L6b.out）"; fi

skip L4 "未涵蓋：恢復背景會話後離開並移除（需互動會話或模型呼叫 ExitWorktree；本輪未執行，不判定）"
skip L5 "未涵蓋：工具子行程環境不含新增變數（需模型呼叫 Bash 讀取 env；本輪未執行，不判定）"
skip L7 "未涵蓋：既有 Rust 測試套件（sa104_*、d113_* 等）屬原始碼／單元測試，非黑箱；本驗收不引用 swe 測試報告"

exit $fail
