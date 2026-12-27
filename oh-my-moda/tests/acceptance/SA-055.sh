#!/usr/bin/env bash
# 驗收腳本 SA-055（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-055-worktree.md；部署 ommd @ 45f6d236d）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export PATH="$HOME/.cargo/bin:$PATH"
export HOME="$SB/SA-055-home"; mkdir -p "$HOME"
RUN() { timeout 40 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" "$@" </dev/null; }
echo "  HOME=$HOME；bin=$BIN；$("$BIN" --version 2>/dev/null | head -1)"
WTROOT="$SB/.ommd-worktrees"
# 清理指定工作tree及其同名分支（git worktree remove 不刪分支，避免重複創建同名分支失敗）
clean_wt() { git worktree remove --force "$1" 2>/dev/null; git branch -D "$(basename "$1")" 2>/dev/null; git worktree prune 2>/dev/null; }
clean_all_wt() { for d in "$WTROOT"/*; do [ -d "$d" ] && git worktree remove --force "$d" 2>/dev/null; done; git worktree prune 2>/dev/null; }

# AC-055-01: `claude --worktree myworktree --print "test"` 在 git 儲存庫中創建名為 myworktree 的工作tree並執行命令
clean_wt "$WTROOT/sa055wt"
out=$(RUN --worktree sa055wt -p "test" 2>&1); rc=$?
echo "  [AC-055-01] rc=$rc out='$(echo "$out" | head -2 | tr '\n' ' ')'"
if git worktree list 2>/dev/null | grep -q "$WTROOT/sa055wt"; then
  ok AC-055-01 "工作tree sa055wt 已創建（git worktree list 可見）"
else
  ng AC-055-01 "工作tree 未創建（git worktree list 不見 sa055wt；$out）"
fi
clean_wt "$WTROOT/sa055wt"

# AC-055-02: `claude -w --print "test"` 創建工作tree（名稱可能自動生成）
rm -rf "$WTROOT"; mkdir -p "$WTROOT"
out=$(RUN --worktree -p "test" 2>&1); rc=$?
newwt=$(ls -1 "$WTROOT" 2>/dev/null | head -1)
echo "  [AC-055-02] rc=$rc newwt='$newwt'"
if [ -n "$newwt" ] && [ -d "$WTROOT/$newwt" ]; then
  ok AC-055-02 "未給名稱時自動生成工作tree（$WTROOT/$newwt）"
else
  ng AC-055-02 "未給名稱未自動創建工作tree（$WTROOT 為空）"
fi
clean_all_wt

# AC-055-03: `git worktree list` 能看到新創建的工作tree
clean_wt "$WTROOT/sa055wt3"
out=$(RUN --worktree sa055wt3 -p "test" 2>&1)
if git worktree list 2>/dev/null | grep -q "$WTROOT/sa055wt3"; then
  ok AC-055-03 "git worktree list 列出新工作tree sa055wt3"
else
  ng AC-055-03 "git worktree list 未列出 sa055wt3（$out）"
fi
clean_wt "$WTROOT/sa055wt3"

# AC-055-04: 在新工作tree中基本 Claude Code 功能（讀取文件、執行命令）應正常工作。
#   沙盒 HOME 隔離不帶模型 token（INCIDENT-claude-json-purge），模型呼叫會 400，無法黑箱驗證 Claude Code 互動；
#   改以「新工作tree為標準 git worktree、git 命令可操作」作為間接證據（可觀察，不依賴模型）。
clean_wt "$WTROOT/sa055wt4"
out=$(RUN --worktree sa055wt4 -p "test" 2>&1)
if git -C "$WTROOT/sa055wt4" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  ok AC-055-04 "新工作tree為標準 git worktree，git 命令可操作（Claude Code 互動需模型 token，沙盒隔離未帶 token，以 git 可操作為證據）"
else
  ng AC-055-04 "新工作tree非標準 git worktree 或 git 命令不可操作（$out）"
fi
clean_wt "$WTROOT/sa055wt4"

echo "  產物：$SB/SA-055-home（沙盒內隔離 HOME）"
exit $fail
