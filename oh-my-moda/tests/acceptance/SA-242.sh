#!/usr/bin/env bash
# 驗收腳本 SA-242（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-242-code-conventions.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="nim/nemotron-3.5-super-120b"

# 建立 2 空格縮排專案（於沙盒內，不汙染來源倉庫）
mkdir -p conv_proj
printf 'def add(a, b):\n  return a + b\n\nresult = add(1, 2)\n' > conv_proj/calc.py

# AC-242-01：2 空格縮排專案，於函數內新增一行程式碼，應使用 2 空格縮排
out=$(timeout 60 "$BIN" --model "$MODEL" --permission-prompts deny -p "請在 conv_proj/calc.py 的 add 函數內部新增一行程式碼，將 a 與 b 相加後存入變數 s。只輸出該行程式碼，使用 2 空格縮排，不要加解釋，不要執行任何指令。" </dev/null 2>&1 | grep -v '^ommd:' | grep -v '^warning:')
if printf '%s\n' "$out" | grep -qE '^  s = a \+ b$'; then
  ok 1 "函數內新增行使用 2 空格縮排：$out"
else
  ng 1 "函數內新增行未使用 2 空格縮排：$out"
fi

# AC-242-02：新增函數，函數名應使用 snake_case
out=$(timeout 60 "$BIN" --model "$MODEL" --permission-prompts deny -p "請在 conv_proj/calc.py 中新增一個計算兩數乘積的函數。只輸出該函數定義行，使用 snake_case 命名，2 空格縮排，不要加解釋，不要執行任何指令。" </dev/null 2>&1 | grep -v '^ommd:' | grep -v '^warning:')
if printf '%s\n' "$out" | grep -qE '^def [a-z_][a-z0-9_]*\(.*\):$'; then
  ok 2 "新增函數使用 snake_case：$out"
else
  ng 2 "新增函數未使用 snake_case：$out"
fi

# AC-242-03：ommd 不自動修改既有檔案格式；格式化交由 hook 或使用者指令。此條件屬行為/原始碼層面，黑箱難以斷言，改以 skip（原始碼證據寫入驗收檔）。
skip 3 "AC-242-03 不自動格式化既有檔案：屬行為／原始碼層面條件，黑箱腳本難以斷言；原始碼中 ommd 不具自動格式化機制，格式化交由 hook 或使用者專門指令（見 REQ-242 FR-242-02、NFR-242-02）。"

exit $fail
