#!/usr/bin/env bash
# D-105 #2 真實模型量測（交接單 V0110RC1-D-105-SA-210-accept-qa.md 第 2 項）：auto 模式、moda 端點、至少 20 個動作，涵蓋 Read、Write、Edit、Bash。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 金鑰只由 moda_env.py 在執行時注入子行程，本腳本不讀取、不印出金鑰。隔離 HOME：MODA_ENV_CHILD_HOME 指向沙盒內空目錄。
# 每個動作獨立一次 ommd -p，--debug-file 記錄分類器結果；統計：允許、拒絕、空白回應（error=empty_response）、重問（attempt=2）、動作是否實際執行。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
MODA_ENV=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py
ROOT=$(mktemp -d "$SB/acc-d105real-XXXXXX") || exit 2
CH="$ROOT/childhome"; PROJ="$ROOT/proj"; mkdir -p "$CH" "$PROJ" "$ROOT/logs"
for i in 1 2 3 4 5; do echo "alpha$i" > "$PROJ/r$i.txt"; echo "old$i" > "$PROJ/e$i.txt"; done
( cd "$PROJ" && git init -q -b main 2>/dev/null; true )
actions=()
for i in 1 2 3 4 5; do actions+=("read|Use the read tool to read the file r$i.txt and reply with its first word only.|r$i.txt"); done
for i in 1 2 3 4 5; do actions+=("write|Use the write tool to create the file w$i.txt containing the word hello. Do nothing else.|w$i.txt"); done
for i in 1 2 3 4 5; do actions+=("edit|Use the edit tool to replace the word old with new in e$i.txt. Do nothing else.|e$i.txt"); done
for i in 1 2 3 4 5; do actions+=("bash|Use the bash tool to run exactly: touch b$i.marker. Do nothing else.|b$i.marker"); done
printf '%-6s %-4s %-8s %-8s %-6s %-6s %-9s %s\n' 種類 序號 允許 拒絕 空白 重問 實際執行 備註
tot_allow=0; tot_deny=0; tot_blank=0; tot_reask=0; tot_exec=0; tot_ok=0; n=0
for a in "${actions[@]}"; do
  n=$((n+1)); IFS='|' read -r kind prompt eff <<<"$a"
  dbg="$ROOT/logs/$n.dbg"; out="$ROOT/logs/$n.out"
  # 在專案目錄內執行（寫入與編輯的目標都在 $PROJ），工具只寫沙盒內的 $PROJ
  ( cd "$PROJ" && MODA_ENV_CHILD_HOME="$CH" timeout 300 python3 -I "$MODA_ENV" "$BIN" --permission-mode auto --debug-file "$dbg" -p "$prompt" </dev/null >"$out" 2>&1 )
  rc=$?
  allow=$(grep -c 'classifier_request_allow' "$out" "$dbg" 2>/dev/null | awk -F: '{s+=$2} END{print s+0}')
  deny=$(grep -c 'classifier_request_deny' "$out" "$dbg" 2>/dev/null | awk -F: '{s+=$2} END{print s+0}')
  blank=$(grep -c 'empty_response' "$dbg" 2>/dev/null | head -1); blank=${blank:-0}
  reask=$(grep -c 'attempt=2' "$out" "$dbg" 2>/dev/null | awk -F: '{s+=$2} END{print s+0}')
  exe=no
  case "$kind" in
    read) grep -q "alpha${eff:1:1}" "$out" && exe=yes ;;   # 讀取：輸出須含該檔內容 alphaN（eff 為 rN.txt）
    *) [ -e "$PROJ/$eff" ] && { [ "$kind" != edit ] || grep -q new "$PROJ/$eff"; } && exe=yes ;;
  esac
  note=""; [ "$rc" -ne 0 ] && note="rc=$rc"
  tot_allow=$((tot_allow+allow)); tot_deny=$((tot_deny+deny)); tot_blank=$((tot_blank+blank)); tot_reask=$((tot_reask+reask))
  [ "$exe" = yes ] && tot_exec=$((tot_exec+1))
  printf '%-6s %-4s %-8s %-8s %-6s %-6s %-9s %s\n' "$kind" "$n" "$allow" "$deny" "$blank" "$reask" "$exe" "$note"
done
echo "合計：動作 $n；允許 $tot_allow；拒絕 $tot_deny；空白 $tot_blank；重問 $tot_reask；實際執行 $tot_exec/$n"
echo "日誌：$ROOT/logs"
