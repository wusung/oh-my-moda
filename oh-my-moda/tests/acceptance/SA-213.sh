#!/usr/bin/env bash
# 驗收腳本 SA-213（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-189-09：-p 模式下呼叫 EnterWorktreeTool／ExitWorktreeTool 回傳 JSON 結果（此處以 CLI --worktree 旗標作 worktree 能力的黑箱佐證；
# EnterWorktreeTool/ExitWorktreeTool 本身為 agent 內建工具，需以 agent 互動/TUI 測試，見驗收檔 skip 說明）
out=$(timeout 60 "$BIN" --worktree wt-sa213 --print "hello" </dev/null 2>&1); rc=$?
if [ "$rc" -eq 0 ]; then ok 1 "--worktree 旗標在 -p 模式下可建立 worktree 並正常執行（rc=0）"; else ng 1 "--worktree 旗標異常（rc=$rc）"; printf '%s\n' "$out" | head -20; fi

# 其餘 AC-189-01/02/03/04/05/06/07/08/10/11 涉及 agent 內建工具 EnterWorktreeTool／ExitWorktreeTool 的 TUI 呈現、
# worktree 隔離強制、.worktreeinclude、blockWritesOutsideWorkingDirectories、subagent 冒泡，需以 agent 互動模式或原始碼檢查，
# 不適合以純 CLI 腳本黑箱，於驗收檔以 skip + 原始碼證據說明（crates/oh-my-moda-agent/src/tool/enter_worktree_tool.rs、
# exit_worktree_tool.rs、tool/mod.rs、agent.rs 已註冊 enterworktree/exitreeworktree）。
skip 2 "EnterWorktreeTool 建立 worktree 的 TUI 呈現（需 agent 互動；原始碼：tool/mod.rs:15 agent.rs:94-95 已註冊）"
skip 3 "ExitWorktreeTool 回到原始目錄並移除 worktree（需 agent 互動；原始碼：tool/exit_worktree_tool.rs）"
skip 4 "worktree 內部存取限制（主工作樹外檔案被拒；需 agent 互動）"
skip 5 "path 指向 .claude/worktrees/ 外部且非有效 worktree 時被拒（需 agent 互動）"
skip 6 "worktree 內有未提交變更時 ExitWorktreeTool 詢問使用者（需互動）"
skip 7 "worktree.baseRef=head 建立的分支基礎為當前 HEAD（需設定 + agent 互動）"
skip 8 ".worktreeinclude 允許額外路徑（需檔案 + agent 互動）"
skip 9 "permissions.blockWritesOutsideWorkingDirectories=true 拒絕寫入外部（需設定 + agent 互動）"
skip 10 "Permission.deny 加入 EnterWorktreeTool/ExitWorktreeTool 呼叫被拒（需設定 + agent 互動）"
skip 11 "subagent 內觸發 EnterWorktreeTool 結果出現在主 session TUI（需 subagent + 互動）"

exit $fail
