#!/usr/bin/env bash
# 後端額度監看：每 QUOTA_INTERVAL 秒經本機 litellm proxy 送 1-token 試探請求（與 moda 同路徑；key 只在本程序內讀取，不輸出）。
#   402 / InsufficientQuotaError → 記錄「額度中斷」（$COORD/.quota-down）
#   之前中斷、現在 200          → 清除標記與 lib-roles 的略過狀態，通知所有 moda tab 接續工作（swe 附事實核對的下一步）
# 其他錯誤（proxy 未啟動、5xx、逾時）不改變狀態。用法：quota-watch.sh [--once]
set -u
. "$(dirname "$0")/lib-roles.sh"
INTERVAL=${QUOTA_INTERVAL:-300}
DOWN=$COORD/.quota-down
MODEL=${CLAUDE_MODA_MODEL:-nim/nemotron-3.5-super-120b}   # 2026-12-12 改 NVIDIA NIM（與 ~/.local/bin/moda 預設一致）

probe() { # 輸出 ok | quota | err
  local key body code
  key=$(cat ~/.config/litellm-moda/master_key 2>/dev/null) || { echo err; return; }
  body=$(mktemp)
  code=$(curl -s -m 60 -o "$body" -w '%{http_code}' http://127.0.0.1:4000/v1/messages \
    -H "x-api-key: $key" -H 'anthropic-version: 2023-06-01' -H 'content-type: application/json' \
    -d "{\"model\":\"$MODEL\",\"max_tokens\":1,\"messages\":[{\"role\":\"user\",\"content\":\"ping\"}]}")
  if [ "$code" = 200 ]; then echo ok
  elif [ "$code" = 402 ] || grep -q InsufficientQuotaError "$body"; then echo quota
  else echo err; fi
  rm -f "$body"
}

notify_all() {
  local tab label pane msg facts
  command herdr tab list --workspace $WS | jq -r '.result.tabs[] | "\(.tab_id)\t\(.label)"' |
  while IFS=$'\t' read -r tab label; do
    case "$label" in lead|architect|pm|sa|platform|swe-*) ;; *) continue ;; esac
    pane=$(command herdr pane list --workspace $WS | jq -r --arg t "$tab" '[.result.panes[]|select(.tab_id==$t)][0].pane_id')
    msg="後端額度已恢復（先前 402 錢包餘額不足，之前的請求都沒有執行）。AGENTS.md 已更新至 $(git -C $ROOT log -1 --format=%h -- AGENTS.md)，先 Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md 與 /home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/roles.md 自己角色那一節（platform 看 platform 節「部署」），再 Read 你最近的交接單，從尚未完成的步驟繼續。"
    if [[ "$label" == swe-* ]]; then
      IFS=$'\t' read -r _ _ facts <<<"$(swe_facts "$label")"
      msg+=" 事實核對（git/檔案）的下一步：$facts"
    fi
    command herdr agent prompt "$pane" "$msg $NS" >/dev/null 2>&1 \
      && log quota "額度恢復 → 通知 $label $pane" || log quota "額度恢復 → 通知 $label $pane 失敗"
  done
}

while :; do
  s=$(probe)
  case "$s" in
    quota) [ -f "$DOWN" ] || { touch "$DOWN"; log quota "後端額度不足（402），標記中斷"; } ;;
    ok)    if [ -f "$DOWN" ]; then
             log quota "後端額度恢復（中斷起 $(stat -c '%y' "$DOWN" | cut -d. -f1)）"
             rm -f "$DOWN" "$COORD"/.quota-wD_*
             notify_all
           fi ;;
  esac
  [ "${1:-}" = --once ] && { echo "$s"; exit 0; }
  sleep "$INTERVAL"
done
