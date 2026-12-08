#!/usr/bin/env bash
# 開 review tab 審查批次 PR（非常駐、單一實例、不佔 swe 名額；判定寫回後由推進器規則 10c 關 tab，不重啟）。
# 由推進器規則 10b 在批次 PR 為 WAIT、且目前 PR head 沒有成立的判定時呼叫。
# 用法：review-start.sh <batch id> <PR 編號> <PR head 40 位>
# 做法：
#   ① 開工紀錄 REVIEW_REC（<n> <head> <pane|-> <epoch> <batch id>）在建立 tab 之前寫入；判定只在 review 單比紀錄新、且 n／head 相符時成立
#   ② 產生審查資料到中立目錄 $COORD/.review/PR-<n>/：files.txt（改動檔案）、checks.md（自動檢查）、<TaskID>.diff（任務完整 diff，含 crates 以外；
#      超過 REVIEW_SPLIT 行切成 <TaskID>.part-NN.diff）；重產 review 單 handoff/PR-<n>-review.md
#   ③ 以中立目錄為 cwd 開 tab（不載入批次分支的 .claude／CLAUDE.md），啟動
#      `env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools …`：沒有 Bash；hooks 在使用者設定，照常生效；
#      環境變數 OMMD_AGENT_ROLE=review 供 edit-guard／git-guard／path-typo-guard 辨識角色（只能寫開工紀錄那個 PR 的 review 單）
# 最後一行：REVIEW STARTED <pane> PR #<n> | REVIEW SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
bid=${1:-}; n=${2:-}; H=${3:-}
[[ $bid =~ ^[0-9]{8}-[0-9]{4}$ && $n =~ ^[0-9]+$ && $H =~ ^[0-9a-f]{40}$ ]] || { echo "REVIEW SKIP 用法：review-start.sh <batch id> <PR 編號> <PR head 40 位>"; exit 1; }
exec 7>"$COORD/.review-start.lock"; flock -n 7 || { echo "REVIEW SKIP 另一個 review-start 執行中"; exit 0; }
B=batch-$bid; F=$HANDOFF_DIR/PR-$n-review.md; RD=$COORD/.review/PR-$n; cd "$ROOT" || exit 1
git cat-file -e "$H^{commit}" 2>/dev/null || { echo "REVIEW SKIP 本機沒有 PR head $H"; exit 1; }
[ -n "$(pr_review_verdict "$n" "$H")" ] && { echo "REVIEW SKIP PR #$n head ${H:0:7} 已有判定"; exit 0; }
review_running && { echo "REVIEW SKIP review tab 已存在（審查進行中）"; exit 0; }
printf '%s %s - %s %s\n' "$n" "$H" "$(date +%s)" "$bid" > "$REVIEW_REC"   # 先寫紀錄再建 tab（10c 以紀錄的 pane 辨識 review tab）

# ② 審查資料
rm -rf "$RD"; mkdir -p "$RD"
mapfile -t merges < <(git log --merges --first-parent --format='%H%x09%s' "main..$H" | grep -P "\tMerge branch '$TASK_RE-")
ALL=$(git diff --name-only "main...$H")
{ echo "# PR #$n（$B，head $H）改動檔案"; echo; git diff --stat=200 "main...$H" | tail -n +1; echo; echo "## 逐任務"
  for m in "${merges[@]}"; do M=${m%%$'\t'*}; id=$(grep -oP "Merge branch '\K$TASK_RE" <<<"$m")
    echo; echo "### $id"; git diff --name-status "$M^1" "$M"; done; } > "$RD/files.txt"
taskfiles=""
for m in "${merges[@]}"; do M=${m%%$'\t'*}; id=$(grep -oP "Merge branch '\K$TASK_RE" <<<"$m")
  git diff "$M^1" "$M" > "$RD/$id.diff"
  if [ "$(wc -l < "$RD/$id.diff")" -gt "${REVIEW_SPLIT:-1500}" ]; then
    split -l "${REVIEW_SPLIT:-1500}" -d -a 2 --additional-suffix=.diff "$RD/$id.diff" "$RD/$id.part-"; rm -f "$RD/$id.diff"; fi
  taskfiles+="| $id | $HANDOFF_DIR/$id-merge-platform.md | $(cd "$RD" && ls "$id".diff "$id".part-*.diff 2>/dev/null | sed "s#^#$RD/#" | paste -sd' ') | $(git diff --numstat "$M^1" "$M" | awk '{a+=$1; d+=$2} END{print a+0 "／" d+0}') |"$'\n'
done
flag() { if [ -n "$2" ]; then echo "- **$1**："; sed 's/^/  - /' <<<"$2" | head -40; else echo "- $1：無"; fi; }
EXIST=$(git diff --name-only --diff-filter=d "main...$H")
secrets() { local rule pat; while IFS='|' read -r rule pat; do
    [ -n "$EXIST" ] && git grep -nIE "$pat" "$H" -- $EXIST 2>/dev/null | awk -F: -v r="$rule" '{print $2 ":" $3 "（" r "）"}'; done <<'EOF'
openai-key|sk-[A-Za-z0-9_-]{20,}
github-token|(ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})
aws-key|AKIA[0-9A-Z]{16}
private-key|BEGIN [A-Z ]*PRIVATE KEY
moda-master-key|master_key
EOF
}
{ echo "# 自動檢查（review-start.sh 實測，供參考；仍需判斷是否屬於問題與歸屬哪個任務）"; echo
  flag "crates/ 以外的檔案（.rs 不會被編譯；其他檔案確認是否與任務相關）" "$(grep -vP "^$RS/crates/" <<<"$ALL" | grep -vP '^docs/(test-reports|qa)/')"
  flag "重複巢狀目錄（例：oh-my-moda/oh-my-moda/）" "$(grep -P '(^|/)([^/]+)/\2/' <<<"$ALL")"
  flag "備份／暫存檔" "$(grep -P '(\.(backup|bak|orig|rej|tmp|swp|current|fixed)[0-9]*$|~$|(^|/)tmp/)' <<<"$ALL")"
  flag "衝突標記（檔案:行）" "$([ -n "$EXIST" ] && git grep -nE '^(<<<<<<< |>>>>>>> |=======$)' "$H" -- $EXIST 2>/dev/null | cut -d: -f2,3 | head -20)"
  flag "改到 scripts／hooks／.claude／.github／AGENTS.md" "$(grep -P '^(scripts/|\.claude/|\.github/|AGENTS\.md$|.*/hooks/)' <<<"$ALL")"
  flag "疑似憑證（只列檔案:行與規則）" "$(secrets | head -20)"
  echo "- 預期會出現、不算問題：docs/test-reports/<TaskID>.md、docs/qa/<TaskID>.md（platform 寫的測試與 QA 報告）"; } > "$RD/checks.md"

{ echo "**Task ID:** PR-$n-review"
  echo "**From:** 推進器（review-start.sh，自動）"; echo "**To:** review（非常駐 tab）"
  echo "**Background:** 批次 \`$B\` 已在批次 worktree 通過 build＋test＋驗收，開了 GitHub PR #$n 等 review。你的判定決定是否合入 main：PASS → 腳本以 merge commit 合併；FAIL → 你列出的任務退回原分支修正，本批撤下。"
  echo "**PR head：** $H"
  echo "**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 $RD/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。"
  echo; echo "## 本批任務"; echo "| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |"; echo "|---|---|---|---|"
  printf '%s' "$taskfiles"
  echo; echo "**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）"
  echo "1. Read $RD/checks.md 與 $RD/files.txt：記下自動檢查列出的項目與各任務改了哪些檔。"
  echo "2. 對上表每個任務：Read 它的合併單，記下驗收條件與 REQ 編號；有 REQ 編號就用 Grep（pattern \`REQ-<編號>\`，path $SA_DIR，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。"
  echo "3. 對每個任務：Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。"
  echo "4. 逐任務核對：自動檢查的項目是否屬於該任務；改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、任務分支改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。"
  echo "5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：$REVIEW_FMT。Head 照抄 \`$H\`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。"
  echo "6. Read $F（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。"
  echo; echo "## Reply（review 判定寫在此行之後）"; } > "$F"

# ③ 開 tab
pane=$(herdr tab create --workspace $WS --label review --cwd "$RD" --no-focus | jq -r .result.root_pane.pane_id)
[ -n "$pane" ] && [ "$pane" != null ] || { echo "REVIEW SKIP 建立 tab 失敗"; exit 1; }
printf '%s %s %s %s %s\n' "$n" "$H" "$pane" "$(date +%s)" "$bid" > "$REVIEW_REC"
herdr pane run "$pane" "env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools 'Bash,NotebookEdit,WebFetch,WebSearch,Agent,Task'" >/dev/null
for _ in $(seq 1 40); do [ "$(status_of "$pane")" = idle ] && break; sleep 3; done
herdr agent prompt "$pane" "請執行 $F（批次 $B 的 PR #$n review；只讀，判定寫在該單 Reply 區）。不要載入任何 skill；交接單用絕對路徑；Edit 前先 Read，old_string 從 Read 輸出逐字複製。" >/dev/null || { echo "REVIEW SKIP 派工失敗（pane $pane）"; exit 1; }
log review "start $pane PR #$n（$B，head ${H:0:7}）"
echo "REVIEW STARTED $pane PR #$n"
