#!/usr/bin/env bash
# Coordinator 監聽腳本共用設定。只叫醒，不決定工作順序（順序由 pm 的 backlog.md 決定）。
WS=wD
ROOT=/home/ubuntu/Workspace/oh-my-moda
BACKLOG=$ROOT/oh-my-omda/docs/requirements/backlog.md
SA_DIR=$ROOT/oh-my-omda/docs/requirements/sa
HANDOFF_DIR=$ROOT/handoff
COORD=$ROOT/docs/coordination
LOG=$COORD/patrol.log
NS="不要載入任何 skill。"
mkdir -p "$COORD"

# 常駐角色 label → pane（由事件層 watch-idle 負責）
declare -A RESIDENT=( [lead]=wD:pT [lead-2]=wD:p13 [pm]=wD:pW [sa]=wD:p18 )

ts()  { date '+%F %T'; }
log() { echo "$(ts) [$1] ${*:2}" >> "$LOG"; }

msg_for() { # label -> idle nudge text
  case "$1" in
    lead)   echo "巡檢：你已 idle。Read $BACKLOG，取流程線下一項並派工（你只決策/指派/驗收）；無項目則 herdr agent prompt wD:pW 向 pm 要工作。$NS" ;;
    lead-2) echo "巡檢：你已 idle。Read $BACKLOG，取開發線下一項並派工（你只決策/指派/驗收，不得改 code）；檢查你派出的 swe-N/test-N 是否待驗收；無項目則 herdr agent prompt wD:pW 向 pm 要工作。$NS" ;;
    pm)     echo "巡檢：你已 idle。核對 $BACKLOG 與 $HANDOFF_DIR/、git log、$SA_DIR/ 是否一致；有新交付就更新排序，並 herdr agent prompt 受影響的 lead（wD:pT／wD:p13）。無事可做回覆「backlog 已最新」。$NS" ;;
    sa)     echo "巡檢：你已 idle。不用等指派，繼續 study Claude Code 功能：Read $SA_DIR/README.md，挑尚未有 REQ 檔或標「待確認」的功能區（也可新增總表未列的功能），評估哪些可加到 oh-my-moda，寫成下一份 REQ-0NN-<slug>.md（格式同 T-012）並更新 README 總表；每完成一份就 herdr agent prompt wD:pW 通知 pm 吸收進 backlog。$NS" ;;
    *)      return 1 ;;
  esac
}
owner_for() { # ephemeral label -> owning lead pane
  case "$1" in swe-*|test-*) echo wD:p13 ;; qa-*) echo wD:pT ;; *) return 1 ;; esac
}
status_of() { herdr agent get "$1" 2>/dev/null | jq -r '.result.agent.agent_status // "none"'; }
