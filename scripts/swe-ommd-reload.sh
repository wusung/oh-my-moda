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
reload_fail() { echo "$new $(( ${fn:-0} + 1 ))" > "$FF"; log swe-ommd "reload 失敗（第 $(( ${fn:-0} + 1 )) 次）：$P $1"; echo "SWE-OMMD-RELOAD SKIP $1"; exit 1; }
has_draft() { python3 -I "$ROOT/scripts/py/ommd_screen.py" draft <<<"$(command herdr pane read "$P" --source recent --lines 40 2>/dev/null)"; }   # exit 0＝輸入列有未送出文字
st=$(ommd_status "$P")
if [ "$st" != none ] && [ "$st" != idle ]; then
  was_busy=1; command herdr pane send-keys "$P" ctrl+c >/dev/null   # 只送一次：中斷回合
  for _ in $(seq 1 30); do st=$(ommd_status "$P"); [ "$st" = working ] || break; sleep 2; done   # 上限約 60 秒
  [ "$st" = none ] || [ "$st" = idle ] || reload_fail "中斷後為 $st（未回到閒置），未送 /exit"
fi
if [ "$st" = idle ]; then
  for _ in 1 2 3; do has_draft || break; command herdr pane send-keys "$P" ctrl+u >/dev/null; sleep 1; done
  has_draft && reload_fail "輸入列清除後仍有未送出文字，未送 /exit"
  [ "$(ommd_status "$P")" = idle ] || reload_fail "送 /exit 前狀態已變為 $(ommd_status "$P")，未送 /exit"   # 核准詢問不送 /exit
  command herdr pane send-text "$P" "/exit" >/dev/null; command herdr pane send-keys "$P" enter >/dev/null
fi
for _ in $(seq 1 15); do [ "$(ommd_status "$P")" = none ] && break; sleep 1; done
[ "$(ommd_status "$P")" = none ] || reload_fail "/exit 後未回到 shell"
S=$(get session); C=$(get cwd); M=$(get perm); TASK=$(get task); SESS_TASK=$TASK
if [ -z "$TASK" ]; then
    # cwd 可能是 <worktree>/oh-my-moda：先去掉子目錄再取 Task ID，避免 session task 與 cwd/worktree 不一致（swe-ommd task-mismatch 缺陷）
    TASK=$(basename "${C%/oh-my-moda}")
fi
case "$(timeout 10 ommd-moda --help </dev/null 2>&1 | head -200)" in *' --task '*) TA=" --task '$TASK'" ;; *) TA= ;; esac   # D-031：與 start.sh 同；部署中的 ommd 支援 --task 才傳
command herdr pane run "$P" "cd $C && OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} OMMD_TRUST_WORKSPACE=1 ommd-moda --session-id $S $(ommd_perm_flags "$M") --name '$TASK'$TA" >/dev/null
rm -f "$FF"
for _ in $(seq 1 30); do [ "$(ommd_status "$P")" = idle ] && break; sleep 2; done
[ "$(ommd_status "$P")" = idle ] || log swe-ommd "reload：$P 重啟後未就緒（$(ommd_status "$P")），已以新版啟動仍記 bin（2026-12-14：原本 exit 不記 bin → 每輪重啟、閒置計時永遠歸零）"
sed -i "s/^bin=.*/bin=$new/" "$ST"
IFS=$'\t' read -r stage id _ <<<"$(swe_facts swe-ommd)"   # swe_facts 已優先取 session 任務的交接單（swe_facts.py session_task）
if [ -n "$SESS_TASK" ] && [ "${id%-swe-ommd}" != "${SESS_TASK%-swe-ommd}" ]; then
  stage=mismatch; id=${SESS_TASK%-swe-ommd}   # 選到別的任務（session 任務沒有交接單）：其階段不沿用，不提示
elif [ -n "$SESS_TASK" ]; then id=${SESS_TASK%-swe-ommd}
fi
hf=$HANDOFF_DIR/${id%-swe-ommd}-swe-ommd.md; [ -f "$hf" ] || [ ! -f "$HANDOFF_DIR/$id.md" ] || hf=$HANDOFF_DIR/$id.md   # 任務名可能已含 -swe-ommd（SA-079-swe-ommd）：不重複加後綴；優先用實際存在的檔（2026-12-16 提示成 SA-079-swe-ommd-swe-ommd.md）
case "$stage" in
  dev|fix|handoff|start) command herdr pane send-text "$P" "已換上新版 ommd（部署 $new），session 已還原${was_busy:+；換版時你正在工作，被中斷的最後一個工具呼叫可能沒有完成，請先用 git status 等確認}。請從中斷前的步驟繼續原任務 $id（交接單 $hf）。" >/dev/null
                         command herdr pane send-keys "$P" enter >/dev/null; note="，已提示繼續 $id（$stage）" ;;
  mismatch) note="（$id：找不到交接單，不提示繼續）" ;;
  *) note="（$id：$stage，不需繼續）" ;;
esac
log swe-ommd "reload 完成：$P 換上 $new，session $S 已還原$note"
echo "SWE-OMMD-RELOAD DONE $P → $new session $S$note"
