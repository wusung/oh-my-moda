#!/usr/bin/env bash
# 出版現況（唯讀）：列出各版號線與正式版條件，不打 tag、不改任何檔案。
# 用途：查「為什麼還沒出正式版」時用這支，不要用 release.sh --promote（條件成立時會真的打 tag）。
# 判斷邏輯只在 release.sh（--lines、--promote-check）；本檔只排版並補上各任務的驗收摘要。
# 最後一行：STATUS READY v<X.Y.Z> | STATUS WAIT <原因> | STATUS NONE <說明>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
. "$(dirname "$0")/lib-release.sh"
CAD=$ROOT/docs/releases/cadence.md
GAP=$(plan_field 候選版最短間隔（分鐘） "$CAD" | grep -oP '^\d+' || echo 120); AFTER=$(plan_field 正式版時間（每天幾點後） "$CAD" | grep -oP '^\d+' || echo 18)
MAXP=$(plan_field 每天正式版上限 "$CAD" | grep -oP '^\d+' || echo 0); OPENA=$(plan_field 整合開始時間（每天幾點後） "$CAD" | grep -oP '^\d+' || echo 0)   # bash-ok: 同上一行既有欄位讀法，加讀整合開始時間
echo "主執行檔：$(jq -r '.semver // "無"' "$MAIN_STAMP" 2>/dev/null) @ $(jq -r '.hash // "?"' "$MAIN_STAMP" 2>/dev/null)｜cadence：候選版間隔 ${GAP} 分、新版號 $([ "$OPENA" = 0 ] && echo 不限時段 || echo "${OPENA} 點後開始整合（每天一次）")、正式版 ${AFTER} 點後、每天上限 $([ "$MAXP" = 0 ] && echo 不限 || echo "$MAXP")"   # bash-ok: 既有輸出行加整合開始時間
[ -f "$RFLAGS/hold" ] && echo "⚠ 出版暫停中：$RFLAGS/hold（$(head -1 "$RFLAGS/hold")）"
echo "版號線："; bash "$ROOT/scripts/release.sh" --lines 2>/dev/null | sed 's/^/  /'
# 計畫以 main 上已 commit 的版本為準（release.sh 同樣只讀它）；工作樹有未提交的改動時提醒
# shellcheck disable=SC2034  # PLAN_TEXT 由 lib-release.sh plan_field 讀
if PLAN_TEXT=$(git -C $ROOT show main:docs/releases/next.md 2>/dev/null); then
  echo "計畫檔（main）：版號 $(plan_field 版號)｜排除 $(plan_field 排除)｜納入 $(plan_field 納入)｜略過 $(plan_field 略過)｜放棄 $(plan_field 放棄)｜Hotfix $(plan_all Hotfix | wc -l) 行"
  [ -f "$PLAN" ] && ! git -C $ROOT diff --quiet main -- docs/releases/next.md 2>/dev/null && echo "  ⚠ 工作樹的 docs/releases/next.md 有未提交的改動，出版不會採用（用 release-plan.sh 改）"
else unset PLAN_TEXT; echo "計畫檔：無（開放線自動升 MINOR）"; fi
echo "正式版條件（主線依序，只看最舊的待正式線；hotfix 各自）："
pc=$(bash "$ROOT/scripts/release.sh" --promote-check 2>/dev/null)
ready=""; why=""
while read -r _ v kind r; do
  [ -n "$v" ] || continue
  case "$r" in OK*) echo "  ✅ v$v（$kind）條件全部成立：候選版 v$(awk '{print $2}' <<<"$r")"; ready+="v$v " ;;
               *)   echo "  ❌ v$v（$kind）${r#* }"; [ -n "$why" ] || why="v$v ${r#* }" ;; esac
  rc=$(git -C $ROOT tag -l "v$v-rc.*" | sort -V | tail -1)
  for i in $(grep -oP '^- 任務：\K.*' "$ROOT/docs/releases/$rc.md" 2>/dev/null | grep -oP "$TASK_RE" | sort -u); do
    acc="無驗收檔"; [ -f "$RSDIR/docs/acceptance/$i.md" ] && acc=$(tail -1 "$RSDIR/docs/acceptance/$i.md" | grep -oP 'ACCEPTANCE (PASS|FAIL)|QA 實測：\w+' || echo 驗收中)
    echo "      $i $(task_status "$i" || true)（$acc）"; done
done <<<"$pc"
r=$(bash "$ROOT/scripts/backlog-check.sh" | tail -1); [[ $r == "BACKLOG OK"* ]] || echo "  ⚠ backlog 損壞（$r），推進器讀到的狀態不可信"
ls "$HANDOFF_DIR"/RELEASE-fail-*-triage.md "$HANDOFF_DIR"/REGRESS-*-triage.md 2>/dev/null | sed 's#.*/#  ⚠ 未結的出版阻斷單：#'
if [ -n "$ready" ]; then echo "STATUS READY ${ready% }（推進器規則 1b 下一輪會打正式版）"
elif [ -n "$why" ]; then echo "STATUS WAIT $why"; else echo "STATUS NONE 沒有待正式的版號"; fi
