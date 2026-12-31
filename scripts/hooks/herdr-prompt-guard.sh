#!/bin/bash
# PreToolUse(Bash) hook：在 herdr agent prompt 送出「之前」擋下兩類錯誤（只在 moda 工作階段生效）：
#   1. prompt 自己（目標 = $HERDR_PANE_ID）：等於沒派工。
#   2. 交接單路徑不可解析：用相對路徑 handoff/...，或絕對路徑指向不存在的檔案。
#      交接單可能在 worktree 內，接收方 cwd 不同，相對路徑必定找錯地方。
set -u
. "${BASH_SOURCE[0]%/*}/lib-hook.sh" 2>/dev/null || { echo "herdr-prompt-guard：lib-hook.sh 載入失敗（檔案或 /usr/bin/perl 缺少），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }   # 固定 PATH／jq（2026-12-08 審查 H4）
hook_is_agent_session || exit 0   # 先判斷工作階段：非 moda／ommd-moda 直接放行（不讀 stdin、不跑 fail-closed 外殼；2026-12-09 審查 Q2）
hook_failclosed herdr-prompt "$0" "$@"   # 內層崩潰（rc 非 0／2）→ exit 2 擋下
in=$(cat)
# jq 缺少、損壞或輸入非 JSON → fail-closed（exit 2＝擋下，stderr 給 agent 看）；不得因 jq 失敗靜默放行（2026-12-08）
jq -e 'type=="object"' >/dev/null 2>&1 <<<"$in" || { echo "herdr-prompt-guard：jq 無法解析 hook 輸入（jq 缺少／損壞或輸入非 JSON），為安全起見擋下；請回報 coordinator 修 hook" >&2; exit 2; }
cmd=$(jq -r '.tool_input.command // empty' <<<"$in")
[[ "$cmd" == *herdr* ]] || exit 0

deny() { hook_deny herdr-prompt "$1" "$cmd" "$2"; }   # <類別> <理由>

# -1. tab 命名（使用者 2026-12-08；2026-12-09 補：FIX-LOOP-TEST-FAILURES-001 tab 跑 swe 未被擋）：
#     moda agent 建立（tab create）或改名（tab rename）tab 時，label 只能是 swe-<數字>、swe-ommd 或常駐角色（lib-roles.sh RESIDENT 與 platform、review、qa、watchdog）；
#     不得 workspace create（另開 workspace 不受 swe 名額管控）；在 tab 內以 pane run／send-text 啟動 moda／claude／codex／ommd，或 agent start，該 tab 的 label 也須符合。
#     swe-<數字> 另受上限 CAP（非數字命名也算、swe-ommd 不算）。依 lib-hook.sh 詞法逐個簡單指令判斷。
#     出版專用臨時 tab（使用者 2026-12-10：獨立資源、用完即關）：rel-swe-<數字>（上限 REL_CAP，與 swe CAP 互不計入）、rel-triage、rel-pm（各最多 1 個）。
. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh
TABOK=" ${!RESIDENT[*]} platform review qa watchdog swe-ommd rel-triage rel-pm "
tab_ok() { [[ $1 =~ ^(rel-)?swe-[0-9]+$ || $TABOK == *" $1 "* ]]; }
# worktree 佔用檢查（共用函式，與 scripts/py/wt_in_use.py 同一套判準）：tab create --cwd 指向一個已有 agent 在使用的 worktree 時擋下，避免兩個 agent 同時改同一個 worktree（SWE-FIX-ommd-worktree）
check_wt_in_use() { # <cwd>：worktree 已有 agent 在用 → 擋 tab create；錯誤時 fail-closed
  local cw=$1 ui rc
  [ -n "$cw" ] || return 0
  case "$cw" in "$ROOT-wt"/*|"$ROOT-wt") ;; *) return 0 ;; esac
  ui=$(python3 -I "$ROOT/scripts/py/wt_in_use.py" --root "$ROOT" "$cw" "" 2>&1); rc=$?
  # wt_in_use.py 契約：rc 0＝被佔用（印原因）、rc 1＝可用
  if [ "$rc" -eq 0 ]; then
    deny wt-in-use "已攔截：worktree $cw 已有 agent 在使用（原因：${ui:-unknown}），請改用現有 tab 或等待釋放。"
  fi
  return 0
}
TABMSG="tab label 只能是 swe-<數字>（用 lib-roles.sh next_n swe 取號）、rel-swe-<數字>（出版線修正，同樣 next_n swe 取號）、swe-ommd 或常駐／臨時角色（${TABOK# }）——skill reference/roles.md「swe 開 tab」；非規定命名的 tab 不計入名額、推進器也無法核對事實。"
tab_of_pane() { local t; t=$(command herdr pane list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg p "$1" '[.result.panes[]|select(.pane_id==$p)][0].tab_id // empty'); [ -n "$t" ] && command herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "$t" '[.result.tabs[]|select(.tab_id==$t)][0].label // empty'; }
check_cap() { # <label>：在同一把鎖內檢查並預約名額（swe_slot.py），推進器同時開 tab 也不會超過上限
  local n r
  # 先以 CAP-1 預約名額：成功則允許，最後一格保留給待處理的 Redo，無需調用 redo_next（避免 herdr tab create 超過 hook 10s 上限；redo_next 僅於最後一格已滿時才調用）
  n=$(swe_slot "$1" $((CAP - 1))) && return
  [[ $n == "SWE-SLOT FULL "* ]] || deny swe-slot-fail "已攔截：swe 名額檢查失敗：$n（不是名額已滿）。請回報 coordinator 修正，不要當成名額已滿而等待。"
  # CAP-1 已滿：最後一格可能仍可使用。優先讀取推進器巡檢快取（幾分鐘內），避免每次 tab create 都呼叫 redo_next（16.9 s > hook 10s）；
  #   快取沒有或過期時才呼叫 redo_next（HOOK-tab-create-last-slot）。
  r=""; hit=""
  if [ -f "$COORD/.pump/redo-next.ts" ]; then
    read -r ts rn < "$COORD/.pump/redo-next.ts" 2>/dev/null || true
    ts=${ts:-0}; rn=${rn:-}
    now=$(date +%s)
    case "$ts" in
      ''|*[!0-9]*) ;;   # 時間欄不是數字：快取無效，重算
      *) [ $((now - ts)) -le 300 ] 2>/dev/null && { r=$rn; hit=1; } ;;
    esac
  fi
  [ -z "$hit" ] && r=$(redo_next 2>/dev/null)
  if [ -n "$r" ] && [ -z "$(redo_active 2>/dev/null)" ]; then
    deny swe-redo "已攔截：最後一個 swe 名額（使用中 $((CAP - 1))/$CAP）保留給待處理的 Redo $r，由推進器自動派工（skill reference/roles.md swe-N）。"
  fi
  # 沒有待處理 Redo → 可以用最後一格，嘗試預約 CAP
  n=$(swe_slot "$1" "$CAP") && return
  [[ $n == "SWE-SLOT FULL "* ]] || deny swe-slot-fail "已攔截：swe 名額檢查失敗：$n（不是名額已滿）。請回報 coordinator 修正，不要當成名額已滿而等待。"
  deny swe-cap "已攔截：swe 已達上限 ${n#SWE-SLOT FULL }（skill reference/roles.md swe-N），排隊等現有 swe 交合併單後由推進器關 tab 再開。"
}
check_rel_cap() { local n; [ -n "$REL_ON" ] || deny rel-swe-off "已攔截：rel-swe 臨時 tab 已停用（使用者 2026-12-14「移除 rel-* 相關的 agent」）：出版線修正改開一般 swe-<n>（swe-fix-start.sh 不帶 --rel），佔一般 swe 名額；需要時建 docs/coordination/.pump/rel-tabs-on 恢復。"; n=$(swe_slot "$1" "$REL_CAP") || { [[ $n == "SWE-SLOT FULL "* ]] || deny rel-swe-fail "已攔截：rel-swe 名額檢查失敗：$n（不是名額已滿）。請回報 coordinator 修正，不要當成名額已滿而等待。"; deny rel-swe-cap "已攔截：rel-swe 已達上限 ${n#SWE-SLOT FULL }（skill reference/roles.md rel-swe-N；與功能 swe 名額互不計入），排隊等現有 rel-swe 開出 PR 後由推進器關 tab 再開。"; }; }
check_rel_one() { herdr tab list --workspace $WS 2>/dev/null | jq -e --arg l "$1" '.result.tabs[]|select(.label==$l)' >/dev/null && deny rel-dup "已攔截：$1 tab 已存在（出版專用臨時角色各最多 1 個）；要派工請 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/rel_start.py --root /home/ubuntu/Workspace/oh-my-moda push $1 --msg <訊息>（tab 已存在就推到該 tab）。"; return 0; }
check_slot() { # <label>：其他檢查都通過後才預約，被擋的呼叫不佔名額
  [[ $1 =~ ^swe-[0-9]+$ ]] && check_cap "$1"
  [[ $1 =~ ^rel-swe-[0-9]+$ ]] && check_rel_cap "$1"
  return 0
}
check_label() { # <label> <動作>
  [ -n "$1" ] || deny tab-label "已攔截：herdr $2 沒有指定 --label。$TABMSG"
  [[ $1 == swe-* && $1 != swe-ommd && ! $1 =~ ^swe-[0-9]+$ ]] && deny swe-label "已攔截：swe tab 一律命名 swe-<數字>（用 lib-roles.sh next_n swe 取號），$1 不符。非數字命名也佔 swe 名額且推進器無法核對事實。"
  tab_ok "$1" || deny tab-label "已攔截：herdr $2 的 label「$1」不符規定。$TABMSG"
  [[ $1 == rel-triage || $1 == rel-pm ]] && [ "$2" = "tab create" ] && check_rel_one "$1"
  return 0
}
# 例外（使用者 2026-12-31 token b 期間）：~/.local/state/oh-my-moda/agent-model 是 Claude 模型時，放行 `[cd <路徑> &&] claude --model sonnet [--dangerously-skip-permissions] [--resume <id>]`。
#   整段比對：env 前綴、--settings、--bare 等可關掉 hook 的寫法不放行。刪掉旗標檔即回到只准 moda。
swe_sonnet_ok() {
  local s=$1 am
  am=$(cat "$HOME/.local/state/oh-my-moda/agent-model" 2>/dev/null); [[ $am == claude-* ]] || return 1
  s=${s%% enter }; s=${s% }; s=${s# }; s=${s%'\n'}
  [[ $s =~ ^(cd\ [A-Za-z0-9_./-]+\ \&\&\ )?claude\ --model\ (sonnet|claude-sonnet-[0-9-]+)(\ --dangerously-skip-permissions)?(\ --resume\ [0-9a-f-]+)?$ ]]
}
# swe 只能用 NIM（使用者 2026-12-27）：一律以 moda 啟動。起因：lead 以 agent start --kind claude 開 swe，跳過 moda，用了 Opus 且防護 hook 不生效
swe_nim() { [[ $1 =~ ^(rel-)?swe-[0-9]+$ ]] && deny swe-model "已攔截：$1 只能用 NIM，不得以 $2 啟動。請改用 herdr pane run <pane> moda（cwd 先在 worktree）。"; return 0; }
hook_lex "$cmd"
for ((k = 0; k < HCN; k++)); do
  hook_words "$k"; [ ${#HW[@]} -gt 0 ] || continue
  hook_head; [ "${HW[HH]:-}" ] && [ "${HW[HH]##*/}" = herdr ] || continue
  a=("${HW[@]:HH+1}"); s1=${a[0]:-}; s2=${a[1]:-}
  case $s1:$s2 in
    tab:create|workspace:create)
      lb="" cw=""; for ((j = 2; j < ${#a[@]}; j++)); do case ${a[j]} in --label) lb=${a[j+1]:-} ;; --label=*) lb=${a[j]#--label=} ;; --cwd) cw=${a[j+1]:-} ;; --cwd=*) cw=${a[j]#--cwd=} ;; esac; done
      [ "$s1" = workspace ] && deny workspace "已攔截：moda agent 不得另開 herdr workspace（所有角色都在 wD；另開 workspace 不受 swe 名額管控）。$TABMSG"
      check_label "$lb" "tab create"
      # 編號撞號（2026-12-19 triage 手開 swe-20261768 撞 SA-089 → ORPHAN）：開著的 tab 或其他 worktree 的分支已用同號 → 擋；判斷在 swe_tab_label.py（失敗 fail-closed）
      [[ $lb =~ ^(rel-)?swe-[0-9]+$ ]] && { r=$(herdr tab list --workspace $WS 2>/dev/null | python3 -I "$ROOT/scripts/py/swe_tab_label.py" --root "$ROOT" "$lb" "$cw" 2>&1) || deny swe-dup "${r:-已攔截：swe_tab_label.py 執行失敗，為安全起見擋下；請回報 coordinator 修 hook}"; }
      check_slot "$lb"
      check_wt_in_use "$cw" ;;
    tab:rename)
      lb="${a[*]:3}"; check_label "$lb" "tab rename"; check_slot "$lb" ;;
    pane:run|pane:send-text)
      p=${a[2]:-}; rest=" ${a[*]:3} "
      if [[ $rest =~ (^|[[:space:]\"\'/])(moda|claude|codex|ommd|omd)([[:space:]\"\']|\\n|$) ]]; then
        lb=$(tab_of_pane "$p"); tab_ok "$lb" || deny tab-label "已攔截：在 pane $p（tab「${lb:-查不到}」）啟動 agent，該 tab 的 label 不符規定。$TABMSG"
      fi
      [[ $rest =~ (^|[[:space:]\"\'/])(claude|moda-opus|codex)([[:space:]\"\']|\\n|$) ]] && { k2=${BASH_REMATCH[2]}; swe_sonnet_ok "$rest" || swe_nim "$(tab_of_pane "$p")" "$k2"; } ;;
    agent:start)
      p=""; for ((j = 2; j < ${#a[@]}; j++)); do case ${a[j]} in --pane) p=${a[j+1]:-} ;; --pane=*) p=${a[j]#--pane=} ;; esac; done
      lb=$(tab_of_pane "$p"); tab_ok "$lb" || deny tab-label "已攔截：agent start 到 pane ${p:-（未指定）}（tab「${lb:-查不到}」），該 tab 的 label 不符規定。$TABMSG"; swe_nim "$lb" "agent start" ;;
  esac
done
if [[ "$cmd" == *"herdr tab create"* ]]; then exit 0; fi

# 0b. 派工單 Task ID／REQ 核對（2026-12-20 TASKID-REQID-mismatch：SA-121／SA-122 派工單把 REQ 編號當 Task ID）：agent prompt／pane send-text（swe-ommd）帶的
#     絕對路徑交接單，To 或檔名為 (rel-)swe-<n>／swe-ommd 者，Task ID 須在 backlog、引用 REQ 須屬該列；判斷在 dispatch_check.py（失敗 fail-closed）
r=$(python3 -I "$ROOT/scripts/py/dispatch_check.py" --root "$ROOT" hook <<<"$cmd" 2>&1) || deny dispatch-taskid "$(tail -1 <<<"${r:-已攔截：dispatch_check.py 執行失敗，為安全起見擋下；請回報 coordinator 修 hook}")"

# 0. swe-ommd 的第一個 pane 只能跑 ommd（使用者 2026-12-06：「swe-ommd 還是要用 ommd 跑」；2026-12-07：「左邊固定要開 ommd 相關的操作」）。
#    起因 2026-12-07 06:30 監控 pane 因 ommd 回 HTTP 400，對左邊 pane 送 Ctrl+C 後輸入 moda 繞過。
#    擋：對該 pane 以 pane run／send-text 送出 moda／claude，或 agent start 到該 pane。ommd 出錯 → 回報 triage，不換 agent。
if [[ "$cmd" == *"herdr pane run"* || "$cmd" == *"herdr pane send-text"* || "$cmd" == *"herdr agent start"* ]]; then
  ot=$(command herdr tab list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r '.result.tabs[]|select(.label=="swe-ommd")|.tab_id')
  op=$( [ -n "$ot" ] && command herdr pane list --workspace "${HERDR_WORKSPACE_ID:-wD}" 2>/dev/null | jq -r --arg t "$ot" '[.result.panes[]|select(.tab_id==$t)][0].pane_id')
  if [ -n "$op" ] && [ "$op" != null ] && grep -qF -- "$op" <<<"$cmd"; then
    seg=$(grep -oP -- "herdr (pane (run|send-text)|agent start)[^;&|]*" <<<"$cmd" | grep -F -- "$op")
    if grep -qP '\bagent start\b' <<<"$seg" || grep -qP "(^|[\s\"'])(moda|claude|codex)([\s\"']|$)" <<<"${seg#*$op}"; then
      deny ommd-pane "已攔截：swe-ommd 的第一個 pane（$op）只能跑 ommd（使用者：「swe-ommd 還是要用 ommd 跑。那個 tab 為的是驗證 ommd 的結果」「左邊固定要開 ommd 相關的操作」）。ommd 出錯請記錄並回報 triage；要重啟 ommd 用 bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-ensure.sh 或 swe-ommd-reload.sh。要用 moda 的任務另開 swe-N。"
    fi
  fi
  exit 0
fi

# 3. 關閉未完工的 swe tab：agent 狀態 done ≠ 任務完工。以推進器同一套事實核對（lib-roles.sh swe_facts）判斷，
#    2026-12-05 起 swe 完工＝已 commit 並交合併單給 platform（worktree 留給 platform，不算 swe 持有），或已合入 main。
#    舊版以「交接單內容提到 worktree 名稱」判斷，交接單幾乎都寫到 develop，把共用 develop worktree 誤判為 swe 持有（swe-1067、swe-1075 誤擋）。
. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh
# backup_fresh <TaskID> <worktree>：handoff/backup/<TaskID>/ 最新的 *.diff／*.patch 比工作樹還新——
#   比 worktree 內未 commit 檔案的最新 mtime、也比分支在 main 之後最新的 commit 時間新（handoff／fix 階段已有 commit，2026-12-09 審查 C4）
backup_fresh() {
  local d=$HANDOFF_DIR/backup/$1 wt=$2 b=0 w=0 m f
  [ -d "$d" ] && [ -n "$wt" ] && [ -d "$wt" ] || return 1
  for f in "$d"/*.diff "$d"/*.patch; do [ -f "$f" ] || continue; m=$(stat -c %Y "$f"); [ "$m" -gt "$b" ] && b=$m; done
  [ "$b" -gt 0 ] || return 1
  while IFS= read -r f; do f=${f:3}; f=${f#*-> }; [ -e "$wt/$f" ] || continue; m=$(stat -c %Y "$wt/$f"); [ "$m" -gt "$w" ] && w=$m; done < <(git -C "$wt" status --porcelain -uno 2>/dev/null)
  m=$(git -C "$wt" log -1 --format=%ct main..HEAD 2>/dev/null); [ -n "$m" ] && [ "$m" -gt "$w" ] && w=$m
  [ "$b" -gt "$w" ]
}
while read -r tab; do
  [ -n "$tab" ] || continue
  lbl=$(herdr tab list --workspace "${tab%%:*}" 2>/dev/null | jq -r --arg t "$tab" '.result.tabs[]|select(.tab_id==$t)|.label')
  [[ "$lbl" =~ ^(rel-)?swe-.+$ ]] || continue   # rel-swe 同 swe：未完工不得關
  IFS=$'\t' read -r st id fact <<<"$(swe_facts "$lbl")"
  # 出版阻斷單搶佔／中斷 swe（roles.md）：半成品已存到 handoff/backup/<TaskID>/（*.diff／*.patch 比工作樹還新）→ 放行關 tab（2026-12-08）；
  #   搶佔對象可在 dev、handoff、fix 階段（lib-roles.sh preempt_pick），三者一律比照（2026-12-09 審查 C4）；backport 的 seal 同 handoff（2026-12-22）
  #   出版準備分支的 prep 同 seal（PR-664 review）
  case "$st" in dev|handoff|fix|seal|prep) backup_fresh "$id" "$(swe_wt "$lbl" "$id")" && continue ;; esac
  # 等前置 PR 停放（PROC-park-waiting-swe 2026-12-24）：handoff 階段、派工單有「**等前置 PR：** #N」（``` 區塊／引用內不算）、前置 PR 仍 OPEN、
  #   worktree 無未提交改動（含未追蹤檔）、沒有執行中的程序用到 worktree → 放行關 tab（worktree／分支保留）；判斷在 park_wait.py（失敗 → 照常擋）
  pk=""; [ "$st" = handoff ] && { pk=$(herdr pane list --workspace "${tab%%:*}" 2>/dev/null | python3 -I "$ROOT/scripts/py/park_wait.py" --root "$ROOT" check "$lbl" "$tab" "$(swe_wt "$lbl" "$id")" 2>&1) && continue; }
  case "$st" in
    done|decide|wait|held) ;;   # held：lead 派單內 **停放（lead 裁決）：**（2026-12-26 SWE-hold）→ 不催、可關 tab 釋放名額，worktree 保留
    # wait：已開 task PR＝完工（推進器規則 2 同樣關 tab，2026-12-20 SWEFACTS-wait-stage-tabclose）；decide：swe 回報無變更、請 lead 裁決（0 commit、無未提交改動，沒有可遺失的改動）→ lead 結案後可關 tab 釋放名額（2026-12-14）
    unknown|start) ;;   # 找不到交接單，或尚未開工（沒有 worktree、沒有改動可遺失）：不擋，派工與否由 lead 負責
    seal) deny tabclose "已攔截：$tab（$lbl，$id）backport 分支尚未完工（階段 seal）：$fact agent 狀態 done 只代表閒置。請用 herdr agent prompt 催它完成這一步再關。" ;;   # backport 不開 task PR、不交合併單（2026-12-22 PR-606 review）
    prep) deny tabclose "已攔截：$tab（$lbl，$id）出版準備分支尚未完工（階段 prep）：$fact agent 狀態 done 只代表閒置。完工＝有自有 commit（從出版線基底算）、改動全部 commit 且派工單 ## Reply 在最後一個 commit 之後寫過（不開 task PR）；請用 herdr agent prompt 催它完成這一步再關，或先把半成品備份到 handoff/backup/$id/。" ;;   # PR-664 review
    *) deny tabclose "已攔截：$tab（$lbl，$id）事實核對尚未完工（階段 $st）：$fact agent 狀態 done 只代表閒置。swe 完工＝已 commit 並交合併單 handoff/<TaskID>-merge-platform.md，或已合入 main。請用 herdr agent prompt 催它完成這一步再關。${pk:+（等前置 PR 停放核對：${pk#PARK * }）}" ;;
  esac
done < <(grep -oP 'herdr tab close\s+\K[^\s;&|]+' <<<"$cmd" | tr -d "\"'")

me=${HERDR_PANE_ID:-}
if [ -n "$me" ]; then
  while read -r tgt; do
    tgt=${tgt//\"/}; tgt=${tgt//\'/}
    [ "$tgt" = "$me" ] && deny self "已攔截：這個 herdr agent prompt 的目標 $tgt 就是你自己的 pane，送了等於沒派工。請改送給真正的接收方（swe-N/test-N/qa-N/platform 等，用 herdr pane list --workspace wD 查 pane_id），或者自己直接處理，不要轉給自己。"
  done < <(grep -oP 'herdr agent prompt\s+\K\S+' <<<"$cmd")
fi

# 4. 一般進度通知不送 coordinator（使用者 2026-12-04：「通知 lead 的，就不要再通知 coordinator」）。
#    使用者：「coordinator 應該只收到他自己問題，與需要做決策/資源方面的事」。只放行兩種開頭：
#    「【回覆 coordinator】」＝回答 coordinator 本人提出的問題；「【上報使用者】」＝需使用者決策／資源（權限、破壞性操作、實例上限）。起因：lead 迴圈重送「SA-040 完成」到 wD:p12 共 37 次。
# 【版本更新】只能由 scripts/py/announce.py 送（使用者 2026-12-09：PM 在 Bash 自組 herdr prompt，changelog 的反引號在雙引號內被 shell 執行而吃掉）；
#   announce.py 以 subprocess 陣列參數呼叫 herdr，不經 Bash 工具，hook 看不到——所以 Bash 指令中出現的一律擋。
if grep -qP 'herdr agent prompt\s+["'"'"']?wD:p12\b' <<<"$cmd" && grep -qF '【版本更新】' <<<"$cmd"; then
  deny announce "已攔截：【版本更新】不得自己用 herdr agent prompt 組字串送（changelog 的反引號、\$() 會被 shell 執行而吃掉，也是注入風險）。一律改用：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py <tag>（先加 --dry-run 檢查全文；內容自動取 main 的 changelog、deployed.json、usage.md）。"
fi
if grep -qP 'herdr agent prompt\s+["'"'"']?wD:p12\b' <<<"$cmd" && ! grep -qE '【(上報使用者|回覆 coordinator)】' <<<"$cmd" \
   && ! { grep -qF '【chat 派工】' <<<"$cmd" && [ -n "$me" ] && [ "$(tab_of_pane "$me")" = chat ]; }; then   # chat 分頁派工（2026-12-31 wD Claude 分頁套用防護後需放行）
  deny coord "已攔截：不要把進度／完工通知送給 coordinator（wD:p12）。完工通知只送 lead（wD:pT）一次即可；coordinator 會以事實核對自行掌握進度。coordinator 只收兩種訊息：回答 coordinator 本人提出的問題（訊息以「【回覆 coordinator】」開頭），或需要使用者決策／資源（權限、破壞性操作、實例上限，以「【上報使用者】」開頭）；【版本更新】只能用 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py <tag> 送。這則不用重送，直接結束本輪。"
fi

rel=$(grep -oP '(?<![\w./-])handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
[ -n "$rel" ] && deny relpath "已攔截：交接單用了相對路徑（$(tr '\n' ' ' <<<"$rel")）。接收方的 cwd 和你不同，交接單也可能在你的 worktree 裡，相對路徑會找不到。請改用絕對路徑，例如 /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-<label>/handoff/<file>.md 或 /home/ubuntu/Workspace/oh-my-moda/handoff/<file>.md，先 ls 確認檔案存在再送。"

while read -r p; do
  [ -n "$p" ] && [ ! -f "$p" ] && deny missing "已攔截：交接單 $p 不存在。請先用 Write 寫好該檔（ls 確認），再送 prompt。"
done < <(grep -oP '/[^\s"'"'"'`，。）]*handoff/[^\s"'"'"'`，。）]+\.md' <<<"$cmd" | sort -u)
exit 0
