#!/usr/bin/env bash
# 驗收腳本 D-178（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 第 492 行，d053_mcp_scope g_no_browser_only_prints_url）
# 驗收：該測試在 CPU 滿載下連續執行 50 次全部通過。
#   --no-browser：僅印「授權 URL：」，不得呼叫 xdg-open（marker 不得出現）
#   未帶 --no-browser：應以 xdg-open 呼叫授權 URL（marker 內容須含 /mcp/oauth/authorize?）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

N=50
i=0
while [ $i -lt $N ]; do
  i=$((i + 1))
  TD="$SB/d178-run-$i"
  mkdir -p "$TD/home" "$TD/fakebin" "$TD/proj"
  export HOME="$TD/home"
  export PATH="$TD/fakebin:$PATH"

  # 假 xdg-open：寫入 marker，供判斷是否啟動瀏覽器
  cat > "$TD/fakebin/xdg-open" <<'XD'
#!/bin/sh
echo "$1" > "$HOME/opened"
XD
  chmod 755 "$TD/fakebin/xdg-open"
  rm -f "$TD/home/opened"

  # HTTP stub：well-known 端點一律 404，觸發 OAuth discovery fallback
  cat > "$TD/stub.py" <<'PY'
import http.server, sys
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _any(self):
        b=b'{}'
        self.send_response(404); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    do_GET=do_POST=do_HEAD=_any
s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H)
open(sys.argv[1],"w").write(str(s.server_address[1])); s.serve_forever()
PY
  python3 "$TD/stub.py" "$TD/port" & SPPID=$!
  QA_PIDS+=($!)
  for _ in $(seq 1 20); do [ -s "$TD/port" ] && break; sleep 0.2; done
  STUB=http://127.0.0.1:$(cat "$TD/port")

  # 新增 HTTP MCP 伺服器（每次迴圈用不同名稱，避免 "已存在"）
  NAME="oa$i"
  timeout 60 "$BIN" mcp add --scope project --transport http --client-id cid "$NAME" "$STUB/mcp" </dev/null 2>&1 | head -5 >/dev/null

  # ---- 測試 1：--no-browser 僅印授權 URL，不呼叫 xdg-open ----
  timeout 60 "$BIN" mcp login "$NAME" --no-browser </dev/null 2>&1 > "$TD/out1.txt"; rc1=$?
  out1=$(cat "$TD/out1.txt")
  if echo "$out1" | grep -q "授權 URL：" && [ ! -e "$TD/home/opened" ]; then
    ok "run$i-no-browser" "stdout 含授權 URL、未呼叫 xdg-open（rc=$rc1）"
  else
    ng "run$i-no-browser" "stdout=[$out1] marker_exists=$([ -e "$TD/home/opened" ] && echo YES || echo NO) rc=$rc1"
  fi

  # ---- 測試 2：未帶 --no-browser，xdg-open 應被呼叫，marker 內含授權 URL ----
  rm -f "$TD/home/opened"
  timeout 60 "$BIN" mcp login "$NAME" </dev/null 2>&1 > "$TD/out2.txt"; rc2=$?
  if [ -e "$TD/home/opened" ]; then
    content=$(cat "$TD/home/opened" 2>/dev/null || true)
    if echo "$content" | grep -q "/mcp/oauth/authorize?"; then
      ok "run$i-browser" "xdg-open 已呼叫，URL 開頭=${content:0:80}"
    else
      ng "run$i-browser" "marker 內容不含授權 URL: $content"
    fi
  else
    ng "run$i-browser" "xdg-open 未被呼叫，marker 不存在（rc=$rc2）"
  fi

  # 收尾 stub
  kill $SPPID 2>/dev/null
  wait $SPPID 2>/dev/null || true
done

exit $fail
