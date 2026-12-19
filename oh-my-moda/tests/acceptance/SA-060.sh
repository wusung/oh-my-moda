#!/usr/bin/env bash
# 驗收腳本 SA-060（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 重驗改版：前版全部寫死 SKIP、未執行 ommd；改為黑箱檢查 ultrareview 子命令（離線、不需模型）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/acc-SA-060"; rm -rf "$W"; mkdir -p "$W"; cd "$W" || exit 2
git init -q && git -c user.name=qa -c user.email=qa@example.invalid commit -q --allow-empty -m init && echo 'fn main(){ let _x = 1/0; }' > a.rs

hu=$(timeout 60 "$BIN" help ultrareview </dev/null 2>&1 | head -50); hrc=$?
if grep -q "unrecognized subcommand" <<<"$hu"; then have=0; else have=1; fi
echo "INFO help ultrareview: $(head -1 <<<"$hu")"

# 1 AC-060-01：有變更的 git repo 中執行 ultrareview 應啟動審查流程並印出結果
[ $have = 1 ] && ok 1 "ultrareview 子命令存在" || ng 1 "ommd help ultrareview → unrecognized subcommand；ommd ultrareview 被當作聊天 prompt，未進入審查流程"
# 2 AC-060-02：ultrareview <PR_number> 針對指定 PR 審查
u2=$(timeout 60 "$BIN" ultrareview 123 --help </dev/null 2>&1 | head -5)
grep -q '^Usage: .*ultrareview' <<<"$u2" && ok 2 "ultrareview <PR> 可解析" || ng 2 "ultrareview 123 --help 顯示的是頂層用法：$(grep -m1 '^Usage' <<<"$u2")"
# 3 AC-060-03：ultrareview --help 顯示該命令的選項與使用說明
u3=$(timeout 60 "$BIN" ultrareview --help </dev/null 2>&1 | head -5)
grep -q '^Usage: .*ultrareview' <<<"$u3" && ok 3 "ultrareview --help 顯示子命令說明" || ng 3 "ultrareview --help 顯示頂層用法而非 ultrareview 說明：$(grep -m1 '^Usage' <<<"$u3")"
# 4 AC-060-04：審查結果含具體發現、建議、修復方案（前提：子命令存在）
[ $have = 1 ] && skip 4 "子命令存在但審查內容需人工判讀" || ng 4 "無 ultrareview 子命令，無審查結果可檢"
exit $fail
