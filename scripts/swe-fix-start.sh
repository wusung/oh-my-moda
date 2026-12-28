#!/usr/bin/env bash
# task PR 檢查沒過（merge-guard／CI／review FAIL，PR-PER-TASK 2026-12-09；回退用的批次：合併後測試沒過）→ 開新的 dev-N 修（使用者 2026-12-06：「dev-N 開發完工/交接後，無需等回報，就直接關 tab。如果合併後測試有問題。再開 dev-N 修改。」）
# 由推進器規則 10 在合併單判為 fail（verify-fail 比合併單新）且沒有 swe tab 在處理該任務時呼叫。
# 用法：swe-fix-start.sh <TaskID> [--rel|--no-overflow]
# 出版線修正（Task ID 為 RELEASE-v*／REGRESS-*／*-backport-*，或帶 --rel；使用者 2026-12-10 出版資源獨立）：tab label rel-swe-<next_n swe>、名額 REL_CAP（不佔 swe CAP，swe 也不佔它）
# MAIN-CI-fail-<sha>（main CI 壞了，2026-12-16）：沒有 worktree → scripts/py/main_broken.py fix-worktree 從 origin/main 開 <ROOT>-wt/<ID>-<label>；名額 CAP+1（main 擋住所有 PR，優先）；帶 --no-overflow（main_broken.py fix-dispatch：單有「**偶發：**」且 main 不是紅的）→ 一般 CAP，不超額。
# 做法：沿用原分支與 worktree（不另開分支）；開 swe-<下一個編號> tab（cwd＝原 worktree），寫修正交接單 handoff/<TaskID>-swe-N.md，派工。
# 最後一行：SWE-FIX STARTED <label> <pane> | SWE-FIX SKIP <原因>（暫停：SWE-FIX SKIP <ID> 暫停中（…）；停放：SWE-FIX SKIP <ID> 等前置 PR #N（停放中））
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
id=${1:?用法：swe-fix-start.sh <TaskID> [--rel]}
rel=""; case "$id" in RELEASE-v*|REGRESS-*|*-backport-*) rel=rel- ;; esac; [ "${2:-}" = --rel ] && rel=rel-; [ -n "$REL_ON" ] || rel=""
exec 7>"$COORD/.swe-fix.lock"; flock -w 60 7 || { echo "SWE-FIX SKIP 另一個 swe-fix-start 執行中"; exit 0; }
mr=$HANDOFF_DIR/$id-merge-platform.md; vf=$HANDOFF_DIR/$id-verify-fail.md
[ -f "$vf" ] || { echo "SWE-FIX SKIP 沒有 $vf"; exit 0; }
# 暫停（2026-12-07 SA-203：根因在主幹本身，再開 dev-N 只會重複無效修正）：verify-fail 有「**暫停：**」行就不開，由 triage 移除該行後恢復
grep -q '^\*\*暫停：\*\*' "$vf" && { echo "SWE-FIX SKIP $id 暫停中（$(grep -m1 '^\*\*暫停：\*\*' "$vf")）"; exit 0; }
# 停放（TLA+ 缺陷 1，2026-12-24）：該任務最新的 swe 派工單有「**等前置 PR：** #N」且 #N 仍 OPEN → 不開（原 tab 是停放邏輯關的；#N 合入／關閉後由規則 2b 通知 lead）
pk=$(python3 -I "$(dirname "$0")/py/park_wait.py" --root "$ROOT" parked "$id") && { echo "SWE-FIX SKIP $id 等前置 PR #$pk（停放中）"; exit 0; }   # pk＝N 或「N 狀態查不到」（gh 失敗也不重派，PR #776 review）
python3 -I "$(dirname "$0")/py/swe_facts.py" --root "$ROOT" held "$id" && { echo "SWE-FIX SKIP $id 停放中（lead 裁決，SWE-hold）"; exit 0; }   # lead 寫 **停放（lead 裁決）：** 的任務：退回也不由推進器重開（PR #827 review）
wt=$(mr_wt "$mr" "$id"); mf=""; [[ $id == MAIN-CI-fail-* ]] && mf=1   # main CI 壞了：沒有 worktree 就從 origin/main 新開、名額可超過 CAP 1 個
[ -n "$wt$mf" ] || { echo "SWE-FIX SKIP 找不到 $id 的 worktree（交 lead）"; exit 1; }
# worktree 佔用檢查（swe-ommd 或其他 pane agent 正在用同一 worktree）→ 不重開
# wt_in_use.py 契約：rc 0＝被佔用（印原因）、rc 1＝可用
ui=$(python3 -I "$(dirname "$0")/py/wt_in_use.py" --root "$ROOT" "$wt" "$id"); rc=$?
if [ "$rc" -eq 0 ]; then
  # rc 0＝被佔用 → SKIP，由 swe-ommd 佔用時把退回檔通知到其 pane（一次一份）
  echo "SWE-FIX SKIP $ui"; [ "${ui#*swe-ommd}" != "$ui" ] && python3 -I "$(dirname "$0")/py/swe_fix_notify_ommd.py" --root "$ROOT" --id "$id" --vf "$vf" >/dev/null 2>&1 || true; exit 0; fi
# rc 1＝可用，繼續取號
c=$CAP; [ -n "$rel" ] && c=$REL_CAP; [ -n "$mf" ] && [ "${2:-}" != --no-overflow ] && c=$((CAP+1)); s=$(role_count "${rel}swe"); [ "$s" -lt "$c" ] || { echo "SWE-FIX SKIP ${rel}swe 已達上限 $s/$c，排隊"; exit 0; }
mg=$(python3 -I "$(dirname "$0")/py/mem_gate.py" --root "$ROOT" check swe-fix) || { echo "SWE-FIX SKIP $mg，排隊"; exit 0; }   # 可用記憶體不足不開新 tab（mem_gate.py）
# 同一任務已有修正交接單比 verify-fail 新、且該 tab 還在 → 不重開
for h in $(ls -t "$HANDOFF_DIR"/"$id"-swe-[0-9]*.md "$HANDOFF_DIR"/"$id"-rel-swe-[0-9]*.md 2>/dev/null); do
  l=$(basename "$h" .md); l=${l#"$id"-}
  [ "$(stat -c %Y "$h")" -gt "$(stat -c %Y "$vf")" ] && herdr tab list --workspace $WS | jq -e --arg l "$l" '.result.tabs[]|select(.label==$l)' >/dev/null \
    && { echo "SWE-FIX SKIP $l 已在修 $id"; exit 0; }
done
# 已由 lead 改派到本任務的 swe tab（交接單「執行者」／最近 prompt；swe_close.py holder，TLA+ 缺陷 5 2026-12-24）→ 不重開
hl=$(python3 -I "$ROOT/scripts/py/swe_close.py" --root "$ROOT" holder "$id") && { echo "SWE-FIX SKIP $hl 已在修 $id（改派）"; exit 0; }
L=$rel$(next_n swe); sl=$(swe_slot "$L" "$c") || { case $sl in "SWE-SLOT FULL "*) echo "SWE-FIX SKIP ${rel}swe 已達上限 ${sl#SWE-SLOT FULL }，排隊" ;; *) echo "SWE-FIX SKIP 名額檢查失敗：$sl" ;; esac; exit 0; }   # 原子預約：上面的檢查到建 tab 之間 lead 可能也在開（TLA+ CapRespected）
H=$HANDOFF_DIR/$id-$L.md; nw=""
[ -n "$wt" ] || { wt=$(python3 -I "$ROOT/scripts/py/main_broken.py" --root "$ROOT" fix-worktree "$id" "$L") && nw="（main CI 壞了，推進器已從 origin/main 新開；第一次開 PR 須帶 --title 與 --body-file）"; } || { echo "SWE-FIX SKIP $id 從 origin/main 開 worktree 失敗"; exit 1; }
br=$(git -C "$wt" branch --show-current)
cwd=$wt; [ -d "$wt/$RS" ] && cwd=$wt/$RS
cn=$(clarify_note "$vf")
cat > "$H" <<EOF
**Task ID:** $id（PR 檢查沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** $L
**Background:** $id 的 task PR 檢查沒過（merge-guard／CI／review，合入 main 前擋下）：$vf。原 dev-N 交接後已關 tab，由你接手修正；PR 保持開著，重推後同一張 PR 更新、重新 review。
**分支／worktree${nw:-（沿用，不另開）}：** $br ／ $wt
**需求釐清結論（PM，有則以此為準）：** ${cn:-（無：失敗分類為實作缺陷，依退回檔修正）}
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read $vf，找出失敗項目與建議修正點；Read PR 紀錄 $mr 的驗收條件。
2b. 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read $wt/docs/notes/swe/$id.md（worktree 根目錄的外層 docs/，不是 $wt/oh-my-moda/docs/；有就讀：之前各輪的筆記，不要重犯），再用 Edit／Write 在同一個檔（$wt/docs/notes/swe/$id.md）檔尾加一節 \`## $(date +%F) $L\`：**結果**（退回項目，引用 $vf 原文一兩行）、**根因**（為什麼前一輪會錯）、**教訓**（下一輪／其他任務該怎麼做）。各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
3. 在 $wt 修正（用 Edit／Write 工具改 $wt 底下的絕對路徑，先 Read 再 Edit；編譯檢查在 $wt 內跑 \`python3 -I $ROOT/scripts/py/quick_test.py check <crate>\`，可未 commit，本機名額有空用本機、滿了改用 GitHub）；改完先 commit：\`git -C $wt commit -m "$id: <修正說明>" -- <檔案…> $wt/docs/notes/swe/$id.md\`（筆記與修正同一個 commit）；再於 $wt 內跑 \`python3 -I $ROOT/scripts/py/quick_test.py test <crate> [--lib] <測試名>\`（GitHub 執行，約 2 分鐘，Bash timeout 600000；只跑相關測試，全套由 CI 跑，本機不跑 cargo），最後一行 QUICK PASS 才往下，FAIL 就修正後再 commit 重跑。
4. 重推：\`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open $id --body-file - <<'EOF'\` …PR 說明… \`EOF\`（Task ID、分支 $br、worktree $wt、本次修正與原因、\`git -C $wt log --oneline main..HEAD\`、驗收條件；不帶 --body-file 則沿用原說明），看最後一行 TASKPR OPEN（腳本推分支、更新同一張 PR、改寫 PR 紀錄 $mr）。與 main 衝突：先 \`git -C $wt merge main\` 解衝突（不要 rebase）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。
EOF
python3 -I "$ROOT/scripts/py/dispatch_check.py" --root "$ROOT" check --warn-only "$H" >&2   # 派工單 Task ID／REQ 核對（只警告：ID 沿用已派過的 PR，REQ 只可能出現在 PM 釐清結論；2026-12-20）
pane=$(herdr tab create --workspace $WS --label "$L" --cwd "$cwd" --no-focus | jq -r .result.root_pane.pane_id)
[ -n "$pane" ] && [ "$pane" != null ] || { echo "SWE-FIX SKIP 建立 tab 失敗"; exit 1; }
herdr pane run "$pane" moda-haiku >/dev/null
for _ in $(seq 1 40); do [ "$(status_of "$pane")" = idle ] && break; sleep 3; done
herdr agent prompt "$pane" "請執行 $H" >/dev/null || { echo "SWE-FIX SKIP 派工失敗（$L $pane）"; exit 1; }
log pump "$id 合併後測試沒過 → 開 $L（$pane）修正，沿用 $br"
echo "SWE-FIX STARTED $L $pane"
