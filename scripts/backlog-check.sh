#!/usr/bin/env bash
# backlog 完整性檢查（2026-12-07：PM 以 sed 改 backlog，兩次把整張表的 | 刪光並刪掉 SA-210 列，另一次把 env 輸出（含憑證）附加在檔尾）。
# 用法：backlog-check.sh [檔案]（預設 working copy）｜ backlog-check.sh --staged（pre-commit 用：檢查暫存區版本）
# 判準：①表格列（ID 開頭）都以 | 開頭（儲存格內容可能含 |，不比欄數） ②列數不比 HEAD 少超過 3（刪列要有理由，由人工確認）③沒有 KEY=VALUE 環境變數行、沒有 ANSI 控制碼
# 最後一行：BACKLOG OK <列數> | BACKLOG FAIL <原因>
set -uo pipefail
R=/home/ubuntu/Workspace/oh-my-moda; P=oh-my-moda/docs/requirements/backlog.md
if [ "${1:-}" = --staged ]; then txt=$(git -C $R show ":$P" 2>/dev/null); else txt=$(cat "${1:-$R/$P}" 2>/dev/null); fi
[ -n "$txt" ] || { echo "BACKLOG FAIL 讀不到 backlog"; exit 1; }
base=$(git -C $R show "HEAD:$P" 2>/dev/null | grep -cP '^\|\s*[A-Z]+-[0-9A-Za-z-]+\s*\|')
# 合併 commit：暫存版本與 MERGE_HEAD 完全相同時，刪列已在來源分支檢查過，不再與 HEAD 比列數
if [ "${1:-}" = --staged ] && theirs=$(git -C $R rev-parse -q --verify "MERGE_HEAD:$P" 2>/dev/null) && [ "$theirs" = "$(git -C $R rev-parse -q --verify ":$P" 2>/dev/null)" ]; then base=0; fi
rows=$(grep -cP '^\|\s*[A-Z]+-[0-9A-Za-z-]+\s*\|' <<<"$txt")
bad=$(grep -nP '^\s*(SA|D|CR|SEC|BOOT|INT|T|DOC)-[0-9A-Za-z-]+\s{2,}' <<<"$txt" | head -3 | cut -c1-60)
[ -z "$bad" ] || { echo "BACKLOG FAIL 表格列缺少 |（像是被 sed 刪掉）：$(tr '\n' ' ' <<<"$bad")"; exit 1; }
grep -qP '^[A-Z_][A-Z0-9_]{2,}=' <<<"$txt" && { echo "BACKLOG FAIL 有 KEY=VALUE 環境變數行（env 輸出不得寫進 backlog）"; exit 1; }
grep -qP '\x1b\[' <<<"$txt" && { echo "BACKLOG FAIL 有 ANSI 控制碼（終端機輸出被寫進 backlog）"; exit 1; }
[ "${base:-0}" -gt 0 ] && [ "$rows" -lt $((base-3)) ] && { echo "BACKLOG FAIL 列數 $rows 比 HEAD 的 $base 少超過 3（刪列請先確認）"; exit 1; }
echo "BACKLOG OK $rows"
