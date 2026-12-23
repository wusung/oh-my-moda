#!/usr/bin/env bash
# 驗收腳本 SA-271（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-265-code-review-stack.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 測試資料：沙盒內自建堆疊分支 repo（main → feat-a → feat-b），每個分支各一個明顯缺陷，供審查產生發現
R="$SB/.qa-SA-271-$$"; rm -rf "$R"; mkdir -p "$R"; trap 'rm -rf "$R"' EXIT
G() { git -C "$R" -c user.name=qa -c user.email=qa@example.invalid "$@" >/dev/null 2>&1; }
G init -q -b main; echo '# stack' > "$R/README.md"; G add README.md; G commit -qm base
G checkout -qb feat-a; printf 'fn divide() -> i32 {\n    let d = 0;\n    10 / d\n}\n' > "$R/a.rs"; G add a.rs; G commit -qm 'feat-a: divide'
G checkout -qb feat-b; printf 'fn write_null() {\n    unsafe { *(0 as *mut i32) = 1; }\n}\n' > "$R/b.rs"; G add b.rs; G commit -qm 'feat-b: write_null'
cd "$R" || exit 2
echo "INFO stack: $(git -C "$R" log --oneline --all | tr '\n' ' ')"

# 互動執行 slash 指令（pty；先等啟動，再送指令，等待後 /exit；timeout 兜底）
run_tty() {  # $1=指令 $2=等待秒數
  ( sleep 3; printf '%s\n' "$1"; sleep "$2"; printf '/exit\n'; sleep 2 ) \
    | script -qec "timeout 60 $BIN --permission-prompts deny" /dev/null 2>&1 | tr -d '\r' | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' | head -200
}

# 1 AC-265-01：`/code-review --stack` 能一次處理多個堆疊分支並按分支分組顯示發現
out1=$(run_tty '/code-review --stack' 25)
echo "---- AC-265-01 輸出（節錄）"; printf '%s\n' "$out1" | grep -v '^\s*$' | tail -25
if printf '%s\n' "$out1" | grep -qiE 'Unknown (slash )?command: */code-review'; then
  ng 1 "/code-review --stack 回 Unknown command，指令未接上 REPL"
elif printf '%s\n' "$out1" | grep -q 'feat-a' && printf '%s\n' "$out1" | grep -q 'feat-b'; then
  ok 1 "/code-review --stack 輸出含 feat-a 與 feat-b 兩個分支分組"
else
  ng 1 "/code-review --stack 輸出未見 feat-a／feat-b 分支分組"
fi

# 2 AC-265-02：搭配 `--comment` 時，每個發現能發送到對應分支的 pull request
# 沙盒 repo 無 GitHub remote／PR；黑箱只能確認指令是否被受理並產生「每分支對應 PR」的發布結果或規劃
out2=$(run_tty '/code-review --stack --comment' 25)
echo "---- AC-265-02 輸出（節錄）"; printf '%s\n' "$out2" | grep -v '^\s*$' | tail -25
if printf '%s\n' "$out2" | grep -qiE 'Unknown (slash )?command: */code-review'; then
  ng 2 "/code-review --stack --comment 回 Unknown command，指令未接上 REPL"
elif printf '%s\n' "$out2" | grep -qiE '(pull request|PR|#[0-9]+).*feat-(a|b)|feat-(a|b).*(pull request|PR|#[0-9]+)'; then
  ok 2 "/code-review --stack --comment 輸出含分支對應 PR 的發布資訊"
else
  ng 2 "/code-review --stack --comment 輸出未見分支對應 PR 的發布資訊"
fi

exit $fail
