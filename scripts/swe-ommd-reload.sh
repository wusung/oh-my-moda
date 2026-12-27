#!/usr/bin/env bash
# 新版 ommd 部署後，讓常駐的 swe-ommd 換上新版並還原 session（使用者 2026-12-05：
# 「release 新版本時，直接幫 swe-ommd 換上使用新版本並還原 session」→「以後換 swe-ommd 就直接換版再還原狀態」：不等完工）。
# 做法：deployed.json 的部署 hash ≠ swe-ommd 啟動時的 hash →
#   閒置就 /exit；正在工作就送一次 Ctrl+C 中斷回合、等到閒置再 /exit（不等完工）→
#   以同一個 --session-id、同一個 cwd／權限模式重新啟動（還原對話）→ 任務未交合併單時提示「從中斷前的步驟繼續」。
#   任務以 .swe-ommd-session 的 task= 為準（2026-12-24 SWE-OMMD-reload-busy-task：不以交接單修改時間挑任務）。
# 狀態檔 $COORD/.swe-ommd-session：session=<uuid> cwd=<dir> perm=<user|auto> bin=<部署 hash>（由 swe-ommd-start.sh 寫入）。
# 呼叫：deploy-ommd.sh 部署 PASS 後（背景）；pump 規則 12（備援）；scripts/py/install_release.py 換上正式版後（背景，SWE_OMMD_RELOAD_FORCE=1：
#   正式版與 rc 同一 commit、部署 hash 不變，仍要換版）。同一時間只跑一個。
# 最後一行：SWE-OMMD-RELOAD DONE|SKIP <原因>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
ST=$COORD/.swe-ommd-session
was_busy=""
exec 8>"$COORD/.swe-ommd-reload.lock"; flock -n 8 || { echo "SWE-OMMD-RELOAD SKIP 已有一個在等待／執行"; exit 0; }
[ -f "$ST" ] || { echo "SWE-OMMD-RELOAD SKIP 沒有 $ST"; exit 0; }
get() { sed -n "s/^$1=//p" "$ST" | head -1; }
new=$(jq -r '.hash // empty' "$HOME/.local/state/oh-my-moda/deployed.json" 2>/dev/null)
[ -n "$new" ] && { [ "$new" != "$(get bin)" ] || [ -n "${SWE_OMMD_RELOAD_FORCE:-}" ]; } || { echo "SWE-OMMD-RELOAD SKIP 已是部署版 ${new:-?}"; exit 0; }
FF=$COORD/.swe-ommd-reload-fail; fv=""; fn=0; [ -f "$FF" ] && read -r fv fn < "$FF"; [ "$fv" = "$new" ] || fn=0   # 同一目標版本連續失敗上限（2026-12-14 迴圈 1645 次）
[ "${fn:-0}" -ge "${SWE_OMMD_RELOAD_MAX:-3}" ] && { echo "SWE-OMMD-RELOAD SKIP $new 已連續失敗 $fn 次（停用到下一個部署；刪 $FF 重試）"; exit 0; }
pane_now() { local t; t=$(command herdr tab list --workspace $WS | jq -r '.result.tabs[]|select(.label=="swe-ommd")|.tab_id')
  [ -n "$t" ] && command herdr pane list --workspace $WS | jq -r --arg t "$t" '[.result.panes[]|select(.tab_id==$t)][0].pane_id'; }
P=$(pane_now); [ -n "$P" ] && [ "$P" != null ] || { echo "SWE-OMMD-RELOAD SKIP 沒有 swe-ommd tab"; exit 0; }
log swe-ommd "reload 待執行：$(get bin) → $new（$P 目前 $(ommd_status "$P")）"
# 換版流程（SWE-OMMD-reload-busy-task，2026-12-24）：ommd 的 Ctrl-C 第一次只中斷回合（畫面顯示 `Press Ctrl-C again to exit`），
#   隔一段時間再按不算連按、不會離開。所以不連按、不靠時間差：工作中送一次 Ctrl+C → 等到閒置（有上限）→ 送 /exit → 等到 none。
#   中斷後停在核准詢問／選單（blocked）、或等不到閒置 → 不送 /exit（/exit 不可當成對詢問的答案），照失敗流程記錄。
#   輸入列有未送出文字 → 先清除（ctrl+u，最多 3 次），仍有 → 記失敗；否則 /exit 會接在草稿後面。
# 2026-12-05 實測：中斷時已完成的工具步驟已寫入 session；同一 session id 重啟後從最後完成的步驟接續（不重做）。
#   中斷當下正在跑的那一個工具呼叫會被打斷，重啟後由模型重做。
case "$(ommd_status "$P")" in none|idle) ;; *) was_busy=1 ;; esac
q=$(python3 -I "$ROOT/scripts/py/swe_ommd_quiesce.py" --root "$ROOT" --pane "$P") || { echo "$new $(( ${fn:-0} + 1 ))" > "$FF"; log swe-ommd "reload 失敗（第 $(( ${fn:-0} + 1 )) 次）：$P $q"; echo "SWE-OMMD-RELOAD SKIP $q"; exit 1; }
for _ in $(seq 1 15); do [ "$(ommd_status "$P")" = none ] && break; sleep 1; done
[ "$(ommd_status "$P")" = none ] || { echo "$new $(( ${fn:-0} + 1 ))" > "$FF"; log swe-ommd "reload 失敗（第 $(( ${fn:-0} + 1 )) 次）：$P /exit 後未回到 shell"; echo "SWE-OMMD-RELOAD SKIP /exit 後未回到 shell"; exit 1; }
S=$(get session); C=$(get cwd); M=$(get perm); TASK=$(get task); SESS_TASK=$TASK
if [ -z "$TASK" ]; then
    # cwd 可能是 <worktree>/oh-my-moda：先去掉子目錄再取 Task ID，避免 session task 與 cwd/worktree 不一致（swe-ommd task-mismatch 缺陷）
    TASK=$(basename "${C%/oh-my-moda}")
fi
case "$(timeout 10 ommd-moda --help </dev/null 2>&1 | head -200)" in *' --task '*) TA=" --task '$TASK'" ;; *) TA= ;; esac   # D-031：與 start.sh 同；部署中的 ommd 支援 --task 才傳
command herdr pane run "$P" "cd $C && $OMMD_LIVE_ENV ommd-moda --session-id $S $(ommd_perm_flags "$M") --name '$TASK'$TA" >/dev/null
rm -f "$FF"
for _ in $(seq 1 30); do [ "$(ommd_status "$P")" = idle ] && break; sleep 2; done
[ "$(ommd_status "$P")" = idle ] || log swe-ommd "reload：$P 重啟後未就緒（$(ommd_status "$P")），已以新版啟動仍記 bin（2026-12-14：原本 exit 不記 bin → 每輪重啟、閒置計時永遠歸零）"
sed -i "s/^bin=.*/bin=$new/" "$ST"
IFS=$'\t' read -r stage id _ <<<"$(swe_facts swe-ommd)"   # swe_facts 已優先取 session 任務的交接單（swe_facts.py session_task）
SESS_ID=${SESS_TASK%-swe-*}   # 正式任務 <TaskID>-swe-<n>／試跑 <TaskID>-swe-ommd：去掉最後一段 -swe-…，與 ${id%-swe-*} 對稱（修正 review 指出的 mismatch：正式任務換版不得誤判為 mismatch）
if [ -n "$SESS_TASK" ] && [ "${id%-swe-*}" != "$SESS_ID" ]; then
  stage=mismatch; id=$SESS_ID   # 選到別的任務（session 任務沒有交接單）：其階段不沿用，不提示
elif [ -n "$SESS_TASK" ]; then id=$SESS_ID
fi
hf=$HANDOFF_DIR/${id%-swe-ommd}-swe-ommd.md; [ -f "$hf" ] || [ ! -f "$HANDOFF_DIR/$id.md" ] || hf=$HANDOFF_DIR/$id.md   # 任務名可能已含 -swe-ommd（SA-079-swe-ommd）：不重複加後綴；優先用實際存在的檔（2026-12-16 提示成 SA-079-swe-ommd-swe-ommd.md）
[[ "$SESS_TASK" =~ -swe-[0-9]+$ ]] && hf=$HANDOFF_DIR/$SESS_TASK.md   # 正式任務的單
case "$stage" in
  dev|fix|handoff|start) command herdr pane send-text "$P" "已換上新版 ommd（部署 $new），session 已還原${was_busy:+；換版時你正在工作，被中斷的最後一個工具呼叫可能沒有完成，請先用 git status 等確認}。請從中斷前的步驟繼續原任務 $id（交接單 $hf）。" >/dev/null
                         command herdr pane send-keys "$P" enter >/dev/null; note="，已提示繼續 $id（$stage）" ;;
  mismatch) note="（$id：找不到交接單，不提示繼續）" ;;
  *) note="（$id：$stage，不需繼續）" ;;
esac
log swe-ommd "reload 完成：$P 換上 $new，session $S 已還原$note"
echo "SWE-OMMD-RELOAD DONE $P → $new session $S$note"
