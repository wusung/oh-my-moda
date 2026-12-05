#!/usr/bin/env bash
# Coordinator 監聽腳本共用設定。只叫醒，不決定工作順序（順序由 pm 的 backlog.md 決定）。
WS=wD
ROOT=/home/ubuntu/Workspace/oh-my-moda
# Rust workspace 目錄：2026-12 起由 oh-my-moda 改名為 oh-my-moda；改名期間兩者皆可
RS=oh-my-moda; [ -d "$ROOT/$RS/crates" ] || RS=oh-my-moda
RSDIR=$ROOT/$RS
BACKLOG=$RSDIR/docs/requirements/backlog.md
SA_DIR=$RSDIR/docs/requirements/sa
HANDOFF_DIR=$ROOT/handoff
COORD=$ROOT/docs/coordination
DEV=$ROOT-wt/develop   # 整合分支 develop 的常駐 worktree（2026-12-05 起 swe 合入這裡，整合通過才合回 main）
LOG=$COORD/patrol.log
NS="不要載入任何 skill。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。交接單一律用絕對路徑。寫 <bash>/<read>/<edit> 標籤＝沒執行；Edit 前先 Read，old_string 從 Read 輸出逐字複製。派工與執行寫法依 AGENTS.md §4.1。"
mkdir -p "$COORD"

# 常駐角色 label → pane（由事件層 watch-idle 負責）
declare -A RESIDENT=( [lead]=wD:pT [pm]=wD:pW [sa]=wD:p18 )
CAP=2   # swe 同時存在上限（AGENTS.md）；2026-12-03 起不再建立 test-N/qa-N，swe 自行 開發＋測試＋QA

ts()  { date '+%F %T'; }
log() { echo "$(ts) [$1] ${*:2}" >> "$LOG"; }

msg_for() { # label -> idle nudge text
  case "$1" in
    lead)   lead_msg ;;
    pm)     echo "巡檢：你已 idle。核對 $BACKLOG 與 $HANDOFF_DIR/、git log、$SA_DIR/ 是否一致；有新交付就更新排序，並 herdr agent prompt lead（wD:pT）。無事可做回覆「backlog 已最新」。$NS" ;;
    sa)     echo "巡檢：你已 idle。不用等指派，繼續 study Claude Code 功能：Read $SA_DIR/README.md，挑尚未有 REQ 檔或標「待確認」的功能區（也可新增總表未列的功能），評估哪些可加到 oh-my-moda，寫成下一份 REQ-0NN-<slug>.md（格式同 T-012）並更新 README 總表；每完成一份就 herdr agent prompt wD:pW 通知 pm 吸收進 backlog。$NS" ;;
    *)      return 1 ;;
  esac
}
owner_for() { # ephemeral label -> owning lead pane
  case "$1" in swe-*|test-*|qa-*) echo wD:pT ;; *) return 1 ;; esac
}
status_of() { herdr agent get "$1" 2>/dev/null | jq -r '.result.agent.agent_status // "none"'; }

role_count() { # role -> 目前 tab 數
  herdr tab list --workspace $WS | jq -r '.result.tabs[].label' | rg -c "^$1-[0-9]+\$" || echo 0
}
next_n() { # role -> 下一個未用過的編號（掃 tab、分支、handoff、docs）
  local m
  m=$( { herdr tab list --workspace $WS | jq -r '.result.tabs[].label'; git -C $ROOT branch -a --format='%(refname:short)'; git -C $ROOT log --all --format=%s;
         rg -oN --no-filename "\b$1-[0-9]+\b" $HANDOFF_DIR $ROOT/docs $ROOT/oh-my-moda/docs $ROOT/oh-my-moda/docs 2>/dev/null; } |
       rg -o "\b$1-([0-9]+)\b" -r '$1' | sort -n | tail -1)
  echo "$1-$(( ${m:-0} + 1 ))"
}
pending_count() { rg -c '\|\s*Pending\s*\|' "$BACKLOG" 2>/dev/null || echo 0; }
lead_msg() {
  local s p
  s=$(role_count swe); p=$(pending_count)
  if [ "$s" -lt "$CAP" ] && [ "$p" -gt 0 ]; then
    echo "巡檢（實測）：swe=$s/$CAP，backlog Pending=$p。swe 有空位：Read $BACKLOG，取最高優先且需寫 code 的項目，依 AGENTS.md 建新實例 $(next_n swe)（先 git -C $ROOT worktree add -b <TaskID>-$(next_n swe) $ROOT-wt/<TaskID>-$(next_n swe) develop，再 herdr tab create --workspace wD --label $(next_n swe) --cwd $ROOT-wt/<TaskID>-$(next_n swe)/$RS，取 JSON 的 root_pane.pane_id 後 herdr pane run <pane_id> moda），用 Write 寫交接單 $ROOT/handoff/<TaskID>-$(next_n swe).md，ls 確認後 herdr agent prompt 它並在訊息中附交接單**絕對路徑**。交接單須寫明：worktree 從 develop 開（git -C $ROOT worktree add -b <TaskID>-<label> $ROOT-wt/<TaskID>-<label> develop）；swe 只改程式碼→cargo check --workspace 通過→commit→寫合併單 $ROOT/handoff/<TaskID>-merge-platform.md 並 prompt platform（wD:pZ）；swe 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree（platform 合併驗證後 ff 合入 develop，整合腳本再批次合回 main 並部署）；先建 worktree 再以其為 cwd 開 tab（--cwd $ROOT-wt/<TaskID>-<label>/$RS）；commit 訊息必含 Task ID；Steps 依 AGENTS.md §4.1 A.2 每步寫「tool＋絕對路徑＋動作＋證據」。完成後回覆 herdr tab list 實際輸出與交接單路徑（ls 為證）。不要 prompt 自己。$NS"
  else
    echo "巡檢（實測）：swe=$s/$CAP，backlog Pending=$p。swe 已滿或無待辦：檢查執行中的 swe-N 是否卡住或已完工待關 tab；swe 完工＝已 commit 且已交合併單 handoff/<TaskID>-merge-platform.md（推進器會關 tab）；agent 狀態 done/idle 只代表閒置、不代表完工，閒置但未完工者用 herdr agent prompt 催它繼續 改 code→cargo check→commit→交合併單；platform 驗證 FAIL 的 handoff/*-verify-fail.md 由你派 swe 接續同一分支。不要 prompt 自己。$NS"
  fi
}

# swe-N 事實核對：不採信 agent 回報，只看 git／檔案／platform 收件紀錄。
# 輸出一行：<stage>\t<TaskID>\t<事實與下一步>；stage ∈ unknown|start|dev|test|qa|merge|cleanup|release|done
# moda agent 的對話紀錄目錄（cwd 為 oh-my-moda 下任一目錄，含改名前後）
transcript_dirs() { compgen -G "$HOME/.claude/projects/-home-ubuntu-Workspace-oh-my-moda*" ; }
# 報告可能在 repo 根目錄 docs/ 或 Rust workspace 目錄下 docs/（swe 的 cwd），皆接受
on_main() { local d; for d in "" oh-my-moda/ oh-my-moda/; do git -C $ROOT cat-file -e "main:$d$1" 2>/dev/null && return 0; done; return 1; }
on_dev()  { local d; for d in "" oh-my-moda/; do git -C $ROOT cat-file -e "develop:$d$1" 2>/dev/null && return 0; done; on_main "$1"; }
in_wt()   { [ -f "$1/$2" ] || [ -f "$1/oh-my-moda/$2" ] || [ -f "$1/oh-my-moda/$2" ]; }
# platform 是否真的收到某張交接單（以 platform 對話紀錄中的使用者訊息為準）
release_received() {
  rg -l --fixed-strings "請執行 $1" $(transcript_dirs) -g '*.jsonl' 2>/dev/null \
    | xargs -r jq -c --arg r "請執行 $1" 'select(.type=="user" and (.message.content|type)=="string" and (.message.content|contains($r)))' 2>/dev/null | grep -q .
}
# §4.2 C/D：驗收與抽審的事實
STAMP=$HOME/.local/state/oh-my-moda/deployed.json
swe_task_ids() { # 新流程（2026-12-03 起）有 swe 交接單的 Task ID
  fdfind -t f --newer 2026-12-03 -e md . "$HANDOFF_DIR" --max-depth 1 -x basename {} .md \
    | grep -oP '^[A-Z]+-[0-9]+[a-z]?(?=-.*swe-[0-9]+$)' | sort -u; }
backlog_status() { rg -oP "^\|\s*$1\s*\|(?:[^|]*\|){1,2}?\s*\K(Pending-Impact|Pending|In Progress|Deployed|Done|Redo|Verified)(?=\s*\|)" "$BACKLOG" | head -1; }
last_code_commit() { git -C $ROOT log main -1 --format=%h --grep "$1" -- oh-my-moda/crates oh-my-moda/crates; }
is_deployed() { local d l; d=$(jq -r .hash "$STAMP" 2>/dev/null); l=$(last_code_commit "$1")
  [ -n "$d" ] && [ -n "$l" ] && git -C $ROOT merge-base --is-ancestor "$l" "$d" 2>/dev/null; }
accepted()   { on_main "docs/acceptance/$1.md"; }
qa_audited() { on_main "docs/qa/audit/$1.md"; }
swe_facts() {   # 2026-12-05 起：swe 只改 code＋cargo check → 寫合併單交 platform 即完工；合併／測試／QA 由 platform 做（merge_facts）
  local lbl=$1 h id wt wts br n dirty mr
  h=$(ls -t "$HANDOFF_DIR"/*-"$lbl".md 2>/dev/null | head -1)
  [ -n "$h" ] || { printf 'unknown\t?\t找不到交接單 %s/*-%s.md\n' "$HANDOFF_DIR" "$lbl"; return; }
  id=$(grep -m1 -oP 'Task ID:\**\s*\K[A-Z]+-[0-9]+[a-z]?' "$h"); [ -n "$id" ] || { id=$(basename "$h" .md); id=${id%-"$lbl"}; }
  mr=$HANDOFF_DIR/$id-merge-platform.md
  handed() { [ -f "$mr" ] && [ "$(stat -c %Y "$mr")" -gt "$(stat -c %Y "$h")" ]; }
  wts=$(git -C $ROOT worktree list --porcelain | sed -n 's#^worktree ##p')
  wt=$(grep -E -- "/$id-$lbl(/[^/]+)?\$" <<<"$wts" | head -1); [ -n "$wt" ] || wt=$(grep -E -- "/$id-[^/]+(/[^/]+)?\$" <<<"$wts" | head -1)
  if [ -n "$wt" ]; then
    br=$(git -C "$wt" branch --show-current); n=$(git -C "$wt" rev-list --count develop..HEAD); dirty=$(git -C "$wt" status --porcelain -uno | wc -l)
    if [ "$dirty" -gt 0 ]; then
      printf 'dev\t%s\t%s 有 %s 個未 commit 的改動。下一步：改完後 cd %s/oh-my-moda && cargo check --workspace，通過後 git -C %s commit（訊息含 %s）。\n' "$id" "$wt" "$dirty" "$wt" "$wt" "$id"
    elif [ "$n" -eq 0 ]; then
      printf 'dev\t%s\t%s（分支 %s）尚無 commit。下一步：依交接單 %s 改程式碼，cargo check --workspace 通過後 commit（訊息含 %s）。\n' "$id" "$wt" "$br" "$h" "$id"
    elif handed; then
      printf 'done\t%s\t已 commit（%s 個）並交合併單 %s；由 platform 合併驗證。\n' "$id" "$n" "$mr"
    else
      printf 'handoff\t%s\t分支 %s 已有 %s 個 commit，但沒有比交接單新的合併單。下一步：cd %s/oh-my-moda && cargo check --workspace 通過 → Write %s（Task ID、分支、worktree、交接單路徑、check 最後 5 行輸出、git log --oneline develop..HEAD、驗收條件）→ herdr agent prompt wD:pZ "請執行 %s"。不跑 cargo test、不合併、不移除 worktree。\n' "$id" "$br" "$n" "$wt" "$mr" "$mr"
    fi
  elif handed; then
    printf 'done\t%s\t合併單 %s 已交，worktree 已由 platform 處理。\n' "$id" "$mr"
  elif git -C $ROOT log develop --since="@$(stat -c %Y "$h")" --grep "$id" --format=%h -- "$RS/crates" | grep -q .; then
    printf 'done\t%s\tdevelop 已有本交接單之後的 %s 程式碼 commit、worktree 已清理（舊流程完工或已由 platform 合入）。\n' "$id" "$id"
  else
    printf 'start\t%s\t沒有 %s 的 worktree。下一步：git -C %s worktree add -b %s-%s /home/ubuntu/Workspace/oh-my-moda-wt/%s-%s develop，貼輸出後依交接單 %s 開發（之後一律用該 worktree 的絕對路徑）。\n' "$id" "$id" "$ROOT" "$id" "$lbl" "$id" "$lbl" "$h"
  fi
}

merge_facts() {   # platform 合併驗證：輸入合併單路徑 → 階段 test/qa/merge/cleanup/fail/done
  local mr=$1 id wt br n tr qa vf t
  id=$(basename "$mr" -merge-platform.md); t=$(stat -c %Y "$mr")
  tr=docs/test-reports/$id.md; qa=docs/qa/$id.md; vf=$HANDOFF_DIR/$id-verify-fail.md
  [ -f "$vf" ] && [ "$(stat -c %Y "$vf")" -gt "$t" ] && { printf 'fail\t%s\t驗證 FAIL（%s），等 lead 派 swe 修正後重交合併單。\n' "$id" "$vf"; return; }
  wt=$(git -C $ROOT worktree list --porcelain | sed -n 's#^worktree ##p' | grep -E -- "/$id-[^/]+(/[^/]+)?\$" | head -1)
  if git -C $ROOT log develop --since="@$t" --grep "$id" --format=%h -- "$RS/crates" | grep -q . && [ -z "$wt" ]; then
    git -C $ROOT branch --list "$id-*" | grep -q . && { printf 'cleanup\t%s\t已合入 develop，但分支仍在。下一步：git -C %s branch -d %s。\n' "$id" "$DEV" "$(git -C $ROOT branch --list "$id-*" | tr -d ' *+' | head -1)"; return; }
    printf 'done\t%s\t已驗證並合入 develop、已清理。\n' "$id"; return
  fi
  [ -n "$wt" ] || { printf 'unknown\t%s\t合併單 %s 存在，但找不到 %s-* 的 worktree，develop 上也沒有合併單之後的 %s commit。\n' "$id" "$mr" "$id" "$id"; return; }
  br=$(git -C "$wt" branch --show-current); n=$(git -C "$wt" rev-list --count develop..HEAD)
  fresh() { local f; for f in "$wt/$1" "$wt/oh-my-moda/$1"; do [ -f "$f" ] && [ "$(stat -c %Y "$f")" -gt "$t" ] && return 0; done; return 1; }
  if [ "$n" -eq 0 ]; then
    printf 'cleanup\t%s\t分支 %s 已在 develop 中，worktree %s 未移除。下一步：git -C %s worktree remove %s && git -C %s branch -d %s。\n' "$id" "$br" "$wt" "$ROOT" "$wt" "$DEV" "$br"
  elif ! fresh "$tr"; then
    printf 'test\t%s\t下一步：Read %s；git -C %s rebase develop；cd %s/oh-my-moda && cargo build --workspace && cargo test --workspace；依驗收條件逐項實測；Write %s/%s（指令＋真實輸出＋PASS/FAIL）並 commit。FAIL → Write %s 通知 lead，不合併。\n' "$id" "$mr" "$wt" "$wt" "$wt" "$tr" "$vf"
  elif ! fresh "$qa"; then
    printf 'qa\t%s\t下一步：對照 REQ／交接單逐項 ✅/❌，Write %s/%s 並 commit。有 ❌ → Write %s 通知 lead，不合併。\n' "$id" "$wt" "$qa" "$vf"
  else
    printf 'merge\t%s\t報告齊全。下一步：git -C %s merge --ff-only %s（失敗則先 git -C %s rebase develop 並重跑 cargo build --workspace）→ git -C %s worktree remove %s → git -C %s branch -d %s → 一行通知 lead（wD:pT）。\n' "$id" "$DEV" "$br" "$wt" "$ROOT" "$wt" "$DEV" "$br"
  fi
}

# 後端額度不足（402 InsufficientQuotaError）時不再催促：目標 pane 最後輸出是額度錯誤就略過，
# 但每 pane 每小時放行一次作為試探，加值後最慢 1 小時自動恢復。只影響本腳本集，不影響手動 herdr。
herdr() {
  if [ "${1:-} ${2:-}" = "agent prompt" ] && [ -n "${3:-}" ] \
     && command herdr agent read "$3" --source recent-unwrapped --lines 15 2>/dev/null | tail -10 | grep -q InsufficientQuotaError; then
    local st=$COORD/.quota-${3//[^A-Za-z0-9]/_} now; now=$(date +%s)
    if [ $(( now - $(stat -c %Y "$st" 2>/dev/null || echo 0) )) -lt 3600 ]; then
      echo "$(ts) [quota] $3 後端額度不足（402），略過 prompt" >> "$LOG"; return 1
    fi
    touch "$st"; echo "$(ts) [quota] $3 額度不足，每小時試探一次" >> "$LOG"
  fi
  command herdr "$@"
}
