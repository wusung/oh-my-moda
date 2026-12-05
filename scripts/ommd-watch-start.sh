#!/usr/bin/env bash
# 在使用者手動開好的監控 pane 啟動 moda 並派 OMMD-WATCH（使用者 2026-12-05：監控 pane 回報 swe-ommd 遇到的問題給 pm／lead）。
# 用法：bash /home/ubuntu/Workspace/oh-my-moda/scripts/ommd-watch-start.sh <監控 pane id>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
P=${1:?用法：$0 <監控 pane id>}
[ "$(status_of "$P")" = none ] && command herdr pane run "$P" moda >/dev/null
for _ in $(seq 1 40); do case "$(status_of "$P")" in idle|done) break ;; esac; sleep 3; done
command herdr agent prompt "$P" "請執行 $HANDOFF_DIR/OMMD-WATCH-monitor.md" >/dev/null && log ommd-watch "start $P" && echo "OMMD-WATCH STARTED $P"
