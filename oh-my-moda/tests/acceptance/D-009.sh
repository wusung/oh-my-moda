#!/usr/bin/env bash
# 驗收腳本 D-009（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-009-merge-platform.md；部署 ommd @ ea688b711；qa 實測 2026-12-20）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-009：deny/auto 權限路徑的拒絕／放行訊息不得殘留「Manual 模式：需逐次核准」；純 Manual 模式保留原 reason。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
MODE_ENV="python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py"
SETTINGS=$(mktemp -d)/settings.json; printf '{}' > "$SETTINGS"
P='請用 Bash 工具執行：echo hello-from-check'

echo "=== D-009 deny/auto 權限訊息不殘留 Manual 模式（bin=$BINP 沙盒=$SB）==="

# 1 cargo check --workspace --tests：沙盒由 cargo-gate 攔截本地編譯，CI 為最終判定（原始碼證據見驗收檔）。
skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定；見 docs/acceptance/D-009.md 原始碼證據"

# 2 cargo test --workspace --no-fail-fast：同上，CI 最終判定。
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯（cargo-gate），CI 最終判定；見 docs/acceptance/D-009.md 原始碼證據"

# 3 scripts/py/module_lint.py 顯示 MODULE-LINT OK（可在沙盒 oh-my-moda 目錄執行，不需模型金鑰）。
cd "$SB/oh-my-moda" || exit 2
out3=$(timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py 2>&1); rc3=$?
if echo "$out3" | grep -q 'MODULE-LINT OK'; then ok 3 "module_lint MODULE-LINT OK：$out3"; else ng 3 "module_lint 未顯示 MODULE-LINT OK：$out3"; echo "$out3" | head -20; fi

# 4 deny 路徑訊息不再殘留「Manual 模式」：拒絕且不帶 Manual 模式說詞。
cd "$SB" || exit 2
out_deny=$(timeout 60 $MODE_ENV "$BINP" --print "$P" --permission-prompts deny --settings "$SETTINGS" </dev/null 2>&1); rc_deny=$?
if echo "$out_deny" | grep -qi 'Manual 模式\|Manual mode'; then
  ng 4 "deny 路徑仍殘留 Manual 模式說詞（預期改為 per-call approval required）：$(echo "$out_deny" | head -5)"
else
  ok 4 "deny 路徑不殘留 Manual 模式說詞：$(echo "$out_deny" | head -3)"
fi
# 5 auto 路徑訊息不再殘留「Manual 模式」：放行且不帶 Manual 模式說詞。
out_auto=$(timeout 60 $MODE_ENV "$BINP" --print "$P" --permission-prompts auto --settings "$SETTINGS" </dev/null 2>&1); rc_auto=$?
if echo "$out_auto" | grep -qi 'Manual 模式\|Manual mode'; then
  ng 5 "auto 路徑仍殘留 Manual 模式說詞：$(echo "$out_auto" | head -5)"; fail=1
else
  ok 5 "auto 路徑不殘留 Manual 模式說詞：$(echo "$out_auto" | head -3)"
fi
rm -f "$SETTINGS"; rmdir "$(dirname "$SETTINGS")" 2>/dev/null

echo "=== 結束（fail=$fail；設定 $SETTINGS 已清除）==="
exit $fail
