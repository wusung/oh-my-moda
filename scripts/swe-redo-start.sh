#!/usr/bin/env bash
# Redo 專用 dev（使用者 2026-12-06：「有 redo 時，有 redo 要獨佔一個 dev，要保證 redo 要有人處理」）。
# 推進器規則 3 在「backlog 有待處理的 Redo、且目前沒有 swe 在做 Redo」時呼叫：取 backlog 順序（PM 排序）第一個待處理的 Redo，
# 從 main 開 worktree 與 swe-<下一個編號> tab，寫交接單（含退回原因）並派工。一次只有一個 Redo dev；交出合併單關 tab 後，下一輪再開下一個。
# 名額：Redo 保留一個 swe 名額（lead 派 Pending 最多用到 CAP-1）；本腳本只在 swe 數 < CAP 時開。
# CAP＝2（2026-12-12 改 1（NIM 限流）、同日改 2、改回 1，2026-12-13 再改 2（使用者：「把 swe 改為2個。以免遇到類似問題」：單一 swe 卡住占滿名額））時 CAP-1＝1：有 Redo 時保留 1 個名額給 Redo，lead 的 Pending 最多 1 個 swe；不會死鎖（Pending swe 照常完工釋出名額）。
# 用法：swe-redo-start.sh [--dry-run]　最後一行：SWE-REDO STARTED <label> <TaskID> | SWE-REDO SKIP <原因> | SWE-REDO NEXT <TaskID>（dry-run）
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 7>"$COORD/.swe-fix.lock"; flock -w 60 7 || { echo "SWE-REDO SKIP 另一個 swe-fix／redo 啟動中"; exit 0; }
id=$(redo_next) || true
[ -n "$id" ] || { echo "SWE-REDO SKIP 沒有待處理的 Redo"; exit 0; }
[ "${1:-}" = --dry-run ] && { echo "SWE-REDO NEXT $id"; exit 0; }
s=$(role_count swe); [ "$s" -lt "$CAP" ] || { echo "SWE-REDO SKIP swe 已達上限 $s/$CAP（等名額；lead 派 Pending 只到 CAP-1）"; exit 0; }
L=$(next_n swe); sl=$(swe_slot "$L" "$CAP") || { case $sl in "SWE-SLOT FULL "*) echo "SWE-REDO SKIP swe 已達上限 ${sl#SWE-SLOT FULL }（等名額）" ;; *) echo "SWE-REDO SKIP 名額檢查失敗：$sl" ;; esac; exit 0; }   # 原子預約（TLA+ CapRespected）
WT=$ROOT-wt/$id-$L; H=$HANDOFF_DIR/$id-$L.md
git -C $ROOT worktree add -b "$id-$L" "$WT" main >/dev/null 2>&1 || { echo "SWE-REDO SKIP 建 worktree 失敗（$WT）"; exit 1; }
row=$(rg -m1 "^\|\s*$id\s*\|" "$BACKLOG" | cut -c1-1500)
req=$(grep -oP 'REQ-[0-9]+' <<<"$row" | head -1)
reqf=$(python3 -I "$ROOT/scripts/py/dispatch_check.py" --root "$ROOT" req-file "$id")   # 該列記載的 REQ 檔（sa/ 有同號不同檔，舊 ls|head -1 把 SA-013 Redo 派成 REQ-013-model-selection；2026-12-20）
acc=""; for d in "" "$RS/"; do [ -f "$ROOT/${d}docs/acceptance/$id.md" ] && acc=$ROOT/${d}docs/acceptance/$id.md && break; done
aud=""; for d in "" "$RS/"; do [ -f "$ROOT/${d}docs/qa/audit/$id.md" ] && aud=$ROOT/${d}docs/qa/audit/$id.md && break; done
cn=$(clarify_note "$acc")
cat > "$H" <<EOF
**Task ID:** $id（Redo：驗收失敗退回）
**From:** 推進器（swe-redo-start.sh，自動；Redo 專用 dev）
**To:** $L
**Background:** $id 在 backlog 為 Redo（驗收或稽核未通過）。使用者 2026-12-06：「有 redo 要獨佔一個 dev，要保證 redo 要有人處理」。
**退回原因（先讀）：**
- 驗收檔：${acc:-（無）}
- 稽核紀錄：${aud:-（無）}
- backlog 該列 Notes：\`rg -n "^\\| $id \\|" $BACKLOG\`
- REQ：${reqf:-（backlog 列內未標 REQ，依 Notes）}
**分支／worktree：** $id-$L ／ $WT（已從 main 建好）
**需求釐清結論（PM，有則以此為準）：** ${cn:-（無：失敗分類為實作缺陷，依退回檔修正）}
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. 讀上方退回原因，列出每一條不符合的驗收條件（附原文）；Read REQ 對應段落。
2b. 寫筆記（使用者 2026-12-13：學生看結果時自己寫）：Read $WT/docs/notes/swe/$id.md（worktree 根目錄的外層 docs/，不是 $WT/oh-my-moda/docs/；有就讀，之前各輪的筆記），在同一個檔（$WT/docs/notes/swe/$id.md）檔尾加一節 \`## $(date +%F) $L Redo\`：**結果**（QA／驗收退回項目，引用原文一兩行）、**根因**、**教訓**，各 1～3 行、只寫事實。
3. 在 $WT 修正（用 Edit／Write 工具改 $WT 底下的絕對路徑，先 Read 再 Edit；編譯檢查在 $WT 內跑 \`python3 -I $ROOT/scripts/py/quick_test.py check <crate>\`，可未 commit，本機名額有空用本機、滿了改用 GitHub）；改完先 commit：\`git -C $WT commit -m "$id: Redo <修正說明>" -- <檔案…> $WT/docs/notes/swe/$id.md\`（筆記與修正同一個 commit）；再於 $WT 內跑 \`python3 -I $ROOT/scripts/py/quick_test.py test <crate> [--lib] <測試名>\`（GitHub 執行，約 2 分鐘，Bash timeout 600000；只跑相關測試，全套由 CI 跑，本機不跑 cargo），最後一行 QUICK PASS 才往下，FAIL 就修正後再 commit 重跑。
4. 開 task PR：\`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open $id --title "Redo <一句摘要>" --body-file - <<'EOF'\` …PR 說明… \`EOF\`（Task ID、分支 $id-$L、**Worktree:** $WT、本交接單路徑、\`git -C $WT log --oneline main..HEAD\`、逐條對應退回原因的修正、驗收條件），看最後一行 TASKPR OPEN（腳本推分支、開 PR、寫 PR 紀錄 $HANDOFF_DIR/$id-merge-platform.md）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator；不改 backlog（狀態由 lead／PM 改）。
EOF
python3 -I "$ROOT/scripts/py/dispatch_check.py" --root "$ROOT" check "$H" >&2 || { date +%s > "$COORD/.redo-$id"; log pump "Redo $id 派工單 Task ID／REQ 與 backlog 不符，未派（$H；更正後刪 .redo-$id）"; echo "SWE-REDO SKIP $id 派工單 Task ID／REQ 與 backlog 不符（$H）"; exit 1; }
pane=$(herdr tab create --workspace $WS --label "$L" --cwd "$WT/$RS" --no-focus | jq -r .result.root_pane.pane_id)
[ -n "$pane" ] && [ "$pane" != null ] || { echo "SWE-REDO SKIP 建立 tab 失敗"; exit 1; }
herdr pane run "$pane" moda >/dev/null
for _ in $(seq 1 40); do [ "$(status_of "$pane")" = idle ] && break; sleep 3; done
herdr agent prompt "$pane" "請執行 $H" >/dev/null || { echo "SWE-REDO SKIP 派工失敗（$L $pane）"; exit 1; }
date +%s > "$COORD/.redo-$id"   # 已派：同一個 Redo 在出現新的驗收／稽核結果前不重派
log pump "Redo $id → 開 $L（$pane）專責處理"
echo "SWE-REDO STARTED $L $id"
