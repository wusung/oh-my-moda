#!/usr/bin/env bash
# 驗收腳本 D-187-deploy-stderr（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md Acceptance Criteria；部署 ommd @ e88564be6）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 期望版號取部署紀錄（原本寫死 ge88564be6，換版即過時）；QA_EXPECT_VER 可覆寫（未指定且讀不到紀錄 → FAIL）
WANT=${QA_EXPECT_VER:-$(jq -r '.semver // empty' /home/ubuntu/.local/state/oh-my-moda/deployed.json 2>/dev/null)}
[ -n "$WANT" ] || { ng 0 "讀不到部署版號"; exit 1; }
ver_line() { [ "$1" = "$WANT (oh my jet)" ]; }

export HOME="$SB/D-187-deploy-stderr-home"; mkdir -p "$HOME"

# 條件 1：無 HOME --version → stderr 為空、stdout 恰一行版號、exit 0
#（deploy bwrap 環境不帶 HOME 但保留 PATH；此處以 env -u HOME 模擬）
stdout=$(timeout 60 env -u HOME PATH="$PATH" "$BIN" --version </dev/null 2>/dev/null); rc=$?
stderr=$(timeout 60 env -u HOME PATH="$PATH" "$BIN" --version </dev/null 2>&1 1>/dev/null);
if [ "$rc" -eq 0 ] && [ "$(printf '%s\n' "$stdout" | grep -c .)" -eq 1 ] \
   && ver_line "$stdout" \
   && [ -z "$stderr" ]; then
  ok 1 "無 HOME --version：stdout 一行版號，stderr 為空，exit 0"
else
  ng 1 "無 HOME --version 失敗：rc=$rc stdout=[$stdout] stderr=[$stderr]"
fi

# 條件 2a：有 HOME --version → stderr 為空、exit 0
stdout=$(timeout 60 "$BIN" --version </dev/null 2>/dev/null); rc=$?
stderr=$(timeout 60 "$BIN" --version </dev/null 2>&1 1>/dev/null);
if [ "$rc" -eq 0 ] && [ "$(printf '%s\n' "$stdout" | grep -c .)" -eq 1 ] \
   && ver_line "$stdout" \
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
   && ver_line "$out"; then
  ok 3 "bwrap --version：合併輸出只剩一行版號"
else
  ng 3 "bwrap --version 失敗：rc=$rc 行數=$lines 輸出=[$out]"
fi

# 對照：同一套判定必須擋下別的版號；stderr 擷取方式必須抓得到東西
ver_line "0.0.0-main.g000000000 (oh my jet)" && ng 4a "對照失效：別的版號仍判通過" || ok 4a "對照：版號不是 $WANT 時判定不通過"
e=$(timeout 60 "$BIN" --no-such-flag-d187 </dev/null 2>&1 1>/dev/null | head -5)
[ -n "$e" ] && ok 4b "對照：錯誤旗標的 stderr 抓得到（擷取方式有效）" || ng 4b "對照失效：錯誤旗標沒有擷取到 stderr"

# 條件 5：有 HOME 但登記目錄寫不進去（~/.local 是一般檔案）→ Warning 保留（交接單 (B)）
# --version／--help 本版不登記工作目錄，須用會登記的子命令（mcp list，無伺服器、不連網）
bad=$(mktemp -d "$SB/D-187-badhome-XXXX"); : > "$bad/.local"
e=$(HOME="$bad" XDG_STATE_HOME= timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200)
grep -q 'Warning: could not register' <<<"$e" && ok 5 "有 HOME 寫入失敗：Warning 保留" || ng 5 "有 HOME 寫入失敗：沒有 Warning，輸出=[$e]"
e=$(timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200)
grep -q 'Warning: could not register' <<<"$e" && ng 5c "對照失效：可寫的 HOME 也印 Warning：[$e]" || ok 5c "對照：可寫的 HOME 不印 Warning"

exit $fail
