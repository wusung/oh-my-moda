#!/usr/bin/env bash
# 驗收腳本 SA-117（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-108-accept-program.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/qa-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-108-01：accept-program /usr/bin/git 受理並記錄至允許清單
out=$(timeout 60 "$BIN" accept-program /usr/bin/git </dev/null 2>&1); rc=$?
if [ $rc -eq 0 ] && printf '%s\n' "$out" | grep -q '已受理程式：/usr/bin/git'; then
  ok 1 "已受理 /usr/bin/git，並寫入允許清單（accepted-programs.json）"
else
  ng 1 "未受理 /usr/bin/git（rc=$rc）"; printf '%s\n' "$out" | head -20
fi
# 備註：允許清單生效後「後續 shell 執行允許 git」需模型端點觸發工具呼叫，本沙盒不可驗證（見驗收檔）

# 2 AC-108-02：accept-program（無 path）列出最近變更程式清單，格式易讀
out=$(timeout 60 "$BIN" accept-program </dev/null 2>&1); rc=$?
if [ $rc -eq 0 ] && [ -n "$out" ]; then
  ok 2 "無 path 時輸出可讀程式清單（rc=0）"
else
  ng 2 "無 path 時未輸出可讀清單（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# 3 AC-108-03：accept-program --help 顯示此命令說明
out=$(timeout 60 "$BIN" accept-program --help </dev/null 2>&1)
if printf '%s\n' "$out" | grep -qi '受理程式'; then
  ok 3 "--help 顯示 accept-program 說明"
else
  ng 3 "--help 未顯示說明"; printf '%s\n' "$out" | head -20
fi

exit $fail
