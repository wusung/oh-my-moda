#!/usr/bin/env bash
# Coordinator 監聽腳本共用設定。只叫醒，不決定工作順序（順序由 pm 的 backlog.md 決定）。
WS=wD
ROOT=/home/ubuntu/Workspace/oh-my-moda
BACKLOG=$ROOT/oh-my-omda/docs/requirements/backlog.md
SA_DIR=$ROOT/oh-my-omda/docs/requirements/sa
HANDOFF_DIR=$ROOT/handoff
COORD=$ROOT/docs/coordination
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
         rg -oN --no-filename "\b$1-[0-9]+\b" $HANDOFF_DIR $ROOT/docs $ROOT/oh-my-omda/docs 2>/dev/null; } |
       rg -o "\b$1-([0-9]+)\b" -r '$1' | sort -n | tail -1)
  echo "$1-$(( ${m:-0} + 1 ))"
}
pending_count() { rg -c '\|\s*Pending\s*\|' "$BACKLOG" 2>/dev/null || echo 0; }
lead_msg() {
  local s t q p
  s=$(role_count swe); p=$(pending_count)
  if [ "$s" -lt "$CAP" ] && [ "$p" -gt 0 ]; then
    echo "巡檢（實測）：swe=$s/$CAP，backlog Pending=$p。swe 有空位：Read $BACKLOG，取最高優先且需寫 code 的項目，依 AGENTS.md 建新實例 $(next_n swe)（herdr tab create --workspace wD --label $(next_n swe) --cwd $ROOT/oh-my-omda，取 JSON 的 root_pane.pane_id 後 herdr pane run <pane_id> moda），用 Write 寫交接單 $ROOT/handoff/<TaskID>-$(next_n swe).md，ls 確認後 herdr agent prompt 它並在訊息中附交接單**絕對路徑**。交接單須寫明：swe 自行 開發→測試（docs/test-reports/<TaskID>.md）→QA 自審（docs/qa/<TaskID>.md）→merge＋清理 worktree→寫 release 交接單 prompt platform（wD:pZ）build/deploy/install；不得建立 test-N/qa-N；Steps 依 AGENTS.md §4.1 A.2 每步寫「tool＋絕對路徑＋動作＋證據」。完成後回覆 herdr tab list 實際輸出與交接單路徑（ls 為證）。不要 prompt 自己。$NS"
  else
    echo "巡檢（實測）：swe=$s/$CAP，backlog Pending=$p。swe 已滿或無待辦：檢查執行中的 swe-N 是否卡住或已完工待關 tab；完工＝分支已 merge 進 main 且 git worktree list 已無其 worktree，才可 herdr tab close；agent 狀態 done/idle 只代表閒置、不代表完工，閒置但未完工者用 herdr agent prompt 催它繼續 開發→自測→QA 自審→merge→release platform。不要 prompt 自己。$NS"
  fi
}
