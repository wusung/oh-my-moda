#!/usr/bin/env bash
# 驗收腳本 D-187-deploy-stderr（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md Acceptance Criteria；部署 ommd @ e88564be6）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-187-deploy-stderr-home"; mkdir -p "$HOME"

# 條件 1：無 HOME --version → stderr 為空、stdout 恰一行版號、exit 0
#（deploy bwrap 環境不帶 HOME 但保留 PATH；此處以 env -u HOME 模擬）
stdout=$(timeout 60 env -u HOME PATH="$PATH" "$BIN" --version </dev/null 2>/dev/null); rc=$?
stderr=$(timeout 60 env -u HOME PATH="$PATH" "$BIN" --version </dev/null 2>&1 1>/dev/null);
if [ "$rc" -eq 0 ] && [ "$(printf '%s\n' "$stdout" | grep -c .)" -eq 1 ] \
   && printf '%s\n' "$stdout" | grep -q '^0\.0\.0-main\.ge88564be6 (oh my jet)$' \
   && [ -z "$stderr" ]; then
  ok 1 "無 HOME --version：stdout 一行版號，stderr 為空，exit 0"
else
  ng 1 "無 HOME --version 失敗：rc=$rc stdout=[$stdout] stderr=[$stderr]"
fi

# 條件 2a：有 HOME --version → stderr 為空、exit 0
stdout=$(timeout 60 "$BIN" --version </dev/null 2>/dev/null); rc=$?
stderr=$(timeout 60 "$BIN" --version </dev/null 2>&1 1>/dev/null);
if [ "$rc" -eq 0 ] && [ "$(printf '%s\n' "$stdout" | grep -c .)" -eq 1 ] \
   && printf '%s\n' "$stdout" | grep -q '^0\.0\.0-main\.ge88564be6 (oh my jet)$' \
   && [ -z "$stderr" ]; then
  ok 2a "有 HOME --version：stderr 為空，exit 0"
else
  ng 2a "有 HOME --version 失敗：rc=$rc stdout=[$stdout] stderr=[$stderr]"
fi

# 條件 2b：有 HOME --help → stderr 為空、exit 0
stdout=$(timeout 60 "$BIN" --help </dev/null 2>/dev/null); rc=$?
stderr=$(timeout 60 "$BIN" --help </dev/null 2>&1 1>/dev/null);
if [ "$rc" -eq 0 ] && [ -z "$stderr" ] && printf '%s\n' "$stdout" | grep -q 'Usage:'; then
  ok 2b "有 HOME --help：stderr 為空，exit 0"
else
  ng 2b "有 HOME --help 失敗：rc=$rc stdout_head=[$(printf '%s\n' "$stdout" | head -3)] stderr=[$stderr]"
fi

# 條件 3：bwrap 合併輸出（deploy 同條件）只剩一行版號
B=$(command -v "$BIN")
out=$(timeout 60 bwrap --unshare-all --die-with-parent --ro-bind /usr /usr --ro-bind /lib /lib --ro-bind /lib64 /lib64 --ro-bind "$B" /ommd --tmpfs /tmp /ommd --version 2>&1 </dev/null); rc=$?
lines=$(printf '%s\n' "$out" | grep -c .)
if [ "$rc" -eq 0 ] && [ "$lines" -eq 1 ] \
   && printf '%s\n' "$out" | grep -q '^0\.0\.0-main\.ge88564be6 (oh my jet)$'; then
  ok 3 "bwrap --version：合併輸出只剩一行版號"
else
  ng 3 "bwrap --version 失敗：rc=$rc 行數=$lines 輸出=[$out]"
fi

exit $fail
