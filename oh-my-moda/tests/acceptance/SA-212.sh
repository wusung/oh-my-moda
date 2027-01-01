#!/usr/bin/env bash
# 驗收腳本 SA-212（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-208-remote-control-client.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗 2026-12-20：改用沙盒內自產的假遠端控制伺服器（python3 -I，協定同 ommd --remote-control：
#   client→"AUTH <key>\n"；server→"OK <session>\n" 或 "UNAUTHORIZED\n"），實際驗證連線成功／驗證拒絕／指令往返；
#   舊版以 grep "error" 判定，會被無關的模型 HTTP 400 誤判為 PASS，已移除。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
unset OMMD_REMOTE_KEY OMD_REMOTE_KEY
W="$SB/.sa212"; rm -rf "$W"; mkdir -p "$W"
KEY="qa-sa212-test-key"   # 測試用假鑰，非任何真實金鑰

cat >"$W/fake_rc_server.py" <<'PY'
import socket, sys, threading
key, log, portfile = sys.argv[1], sys.argv[2], sys.argv[3]
want = int(sys.argv[4])
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
try: s.bind(("127.0.0.1", want))
except OSError: s.bind(("127.0.0.1", 0))
s.listen(8); open(portfile, "w").write(str(s.getsockname()[1]))
def w(msg):
    with open(log, "a") as f: f.write(msg + "\n")
def h(c):
    f = c.makefile("rwb", buffering=0)
    a = f.readline().decode().rstrip("\n"); w("RECV-AUTH " + ("<match>" if a == "AUTH " + key else repr(a)))
    if a != "AUTH " + key:
        f.write(b"UNAUTHORIZED\n"); c.close(); return
    f.write(b"OK qa-session\n")
    # 現行協定：每則回覆以一行 "\x04" 結束；互動（非 --print）用戶端先要求對話代號（REQ-395 FR-395-02：128 位元、32 個十六進位字元）。
    for line in f:
        t = line.decode().rstrip("\n")
        if t.split() and t.split()[0] == "\x04conversation":
            w("RECV-CONV"); f.write(b"\x04conversation new 0123456789abcdef0123456789abcdef\n"); continue
        w("RECV-CMD " + t)
        f.write(("STATE session=qa-session echo=" + t + "\n\x04\n").encode())
    c.close()
s.settimeout(120)
try:
    while True:
        c, _ = s.accept(); threading.Thread(target=h, args=(c,), daemon=True).start()
except Exception: pass
PY
python3 -I "$W/fake_rc_server.py" "$KEY" "$W/server.log" "$W/port" 15001 &
SRV=$!
trap 'kill $SRV 2>/dev/null' EXIT
for _ in $(seq 50); do [ -s "$W/port" ] && break; sleep 0.1; done
P=$(cat "$W/port" 2>/dev/null); [ -n "$P" ] || { echo "FAIL 0 假伺服器起不來"; exit 1; }
info 0 "假遠端控制伺服器 127.0.0.1:$P（15001 被占用時改隨機埠）"

# 1 AC-208-01 設置 $OMMD_REMOTE_KEY 後 --remote-control-client localhost:<port> --print "test" 應成功連接（伺服器運行中）
out=$(OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client "localhost:$P" --print "test" </dev/null 2>&1); rc=$?
if grep -q "Connected to remote control session: qa-session" <<<"$out" && [ $rc -eq 0 ] && grep -q "RECV-AUTH <match>" "$W/server.log"; then
  ok 1 "連線並以 OMMD_REMOTE_KEY 驗證成功（rc=$rc）"
else ng 1 "未成功連接（rc=$rc）"; echo "$out" | head -20; fi
echo "$out" | head -5 | sed 's/^/  | /'
if [ "$P" = 15001 ]; then
  out=$(OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client localhost --print "test" </dev/null 2>&1); rc=$?
  grep -q "Connected to remote control session" <<<"$out" && ok 1b "省略 port 時預設 15001 連線成功" || { ng 1b "省略 port 未連到 15001（rc=$rc）"; echo "$out" | head -5; }
else skip 1b "15001 被占用，未測預設 port"; fi

# 2 AC-208-02 invalid-host:15001 應返回連接失敗錯誤訊息
out=$(OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client invalid-host:15001 --print "test" </dev/null 2>&1); rc=$?
if [ $rc -ne 0 ] && grep -qi "failed to connect to invalid-host:15001" <<<"$out"; then ok 2 "連接失敗錯誤訊息（rc=$rc）"
else ng 2 "未回連接失敗訊息（rc=$rc）"; fi
echo "$out" | head -5 | sed 's/^/  | /'

# 3 AC-208-03 未設置 $OMMD_REMOTE_KEY 時應嘗試連接並因身份驗證失敗被拒
: >"$W/server.log"
out=$(timeout 20 "$BIN" --remote-control-client "localhost:$P" --print "test" </dev/null 2>&1); rc=$?
if [ $rc -ne 0 ] && grep -q "RECV-AUTH" "$W/server.log" && grep -qi "reject\|unauthorized\|authentication" <<<"$out"; then
  ok 3 "有嘗試連線（伺服器收到 AUTH）且顯示驗證被拒（rc=$rc）"
else ng 3 "未嘗試連線或未顯示驗證失敗（rc=$rc）"; fi
echo "$out" | head -5 | sed 's/^/  | /'; sed 's/^/  srv| /' "$W/server.log"
# 3b 錯鑰同樣被拒
out=$(OMMD_REMOTE_KEY=wrong-key timeout 20 "$BIN" --remote-control-client "localhost:$P" --print "test" </dev/null 2>&1); rc=$?
[ $rc -ne 0 ] && grep -qi "reject\|unauthorized\|authentication" <<<"$out" && ok 3b "錯誤金鑰被拒（rc=$rc）" || { ng 3b "錯誤金鑰未被拒（rc=$rc）"; echo "$out" | head -5; }

# 4 AC-208-04 連接成功後可透過 Remote 協議發送命令並觀察會話狀態（stdin 逐行送命令）
: >"$W/server.log"
out=$(printf 'status\nls\n' | OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client "localhost:$P" 2>&1); rc=$?
if grep -q "STATE session=qa-session echo=status" <<<"$out" && grep -q "STATE session=qa-session echo=ls" <<<"$out" && grep -q "RECV-CMD status" "$W/server.log"; then
  ok 4 "命令送達伺服器且回應（會話狀態）顯示於本地（rc=$rc）"
else ng 4 "命令往返失敗（rc=$rc）"; fi
echo "$out" | head -6 | sed 's/^/  | /'; sed 's/^/  srv| /' "$W/server.log"
# 4b（資訊，PR #417 新增行為，不計入判定）--print 的 prompt 是否作為第一筆命令送出
: >"$W/server.log"
out=$(OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client "localhost:$P" --print "hello-remote" </dev/null 2>&1); rc=$?
if grep -q "RECV-CMD hello-remote" "$W/server.log"; then info 4b "--print prompt 已送往伺服器（rc=$rc）"
else info 4b "--print prompt 未送往伺服器（rc=$rc；PR #417 修正前行為）"; fi
# 4c（資訊）不合法 port 的錯誤訊息
out=$(OMMD_REMOTE_KEY="$KEY" timeout 20 "$BIN" --remote-control-client "localhost:abc" --print "test" </dev/null 2>&1); rc=$?
info 4c "localhost:abc → rc=$rc：$(grep -iv '^warning' <<<"$out" | head -1)"

exit $fail
