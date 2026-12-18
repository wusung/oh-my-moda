#!/usr/bin/env bash
# 驗收腳本 SA-215（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-213-agents-file.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

AGENTS_DIR="${SB}/agents-sa215"; rm -rf "$AGENTS_DIR"; mkdir -p "$AGENTS_DIR"
# 現行實作將代理類型反序列化為含 `prompt` 欄位的 AgentType，故有效定義須含 prompt（REQ-213 AC-213-01「有效自定義代理定義」）。
printf '[{"name":"test-agent","description":"a test agent","prompt":"You are a test agent."}]' > "$AGENTS_DIR/valid.json"
printf '{ invalid' > "$AGENTS_DIR/invalid.json"

# AC-213-01：--agents-file 指向合法 JSON 檔案，--print 正常執行
out=$(timeout 60 "$BIN" --agents-file --agents "$AGENTS_DIR/valid.json" --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 1 "--agents-file 指向合法檔案，--print 正常執行（rc=0）"; else ng 1 "--agents-file 合法檔案失敗（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

# AC-213-02：指定不存在檔案路徑，應顯示明確錯誤訊息
out=$(timeout 60 "$BIN" --agents-file --agents "$AGENTS_DIR/no-such.json" --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qi 'no such file or directory'; then
  ok 2 "不存在檔案顯示明確錯誤（rc=$rc）"
else
  ng 2 "不存在檔案未顯示明確錯誤（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-213-03：檔案含無效 JSON，應顯示 JSON 解析錯誤
out=$(timeout 60 "$BIN" --agents-file --agents "$AGENTS_DIR/invalid.json" --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -qiE 'JSON|parse|invalid'; then
  ok 3 "無效 JSON 顯示解析錯誤（rc=$rc）"
else
  ng 3 "無效 JSON 未顯示解析錯誤（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-213-04：未指定 --agents-file 但提供 --agents JSON 字串，仍能直接載入
out=$(timeout 60 "$BIN" --agents '[{"name":"direct","description":"direct agent","prompt":"direct."}]' --print "test" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 4 "未 --agents-file 時 --agents JSON 字串直接載入（rc=0）"; else ng 4 "--agents JSON 字串直接載入失敗（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

exit $fail
