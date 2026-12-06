#!/usr/bin/env bash
# 自舉測試用沙盒：從本機 main 複製一份獨立的 repo（獨立 .git、移除 remote），
# 讓 ommd 在裡面改檔、跑 cargo、commit，不會碰到主 working tree、release 或其他 worktree。
# 用法：boot-sandbox.sh            → 先清舊沙盒（訊息印到 stderr），再建立新沙盒，最後一行印出路徑
#       boot-sandbox.sh --clean    → 只清舊沙盒
# 清理規則（使用者 2026-12-06：「回歸和沙盒清理一起做」；當時 18 個沙盒共 17G、從未清過）：
#   超過 SANDBOX_KEEP_HOURS（預設 24）小時的沙盒刪除，但永遠保留最新 SANDBOX_KEEP_MIN（預設 5）個；保留下來且超過 SANDBOX_TARGET_HOURS（預設 6）小時者只刪 cargo 產物 target/（可重建），
#   且任何 herdr pane 的 cwd 在該沙盒內就不刪（qa／swe-ommd 可能正在用）。
set -euo pipefail
ROOT=/home/ubuntu/Workspace/oh-my-moda
BASE=/home/ubuntu/Workspace/ommd-sandbox
KEEP_H=${SANDBOX_KEEP_HOURS:-24}; TGT_H=${SANDBOX_TARGET_HOURS:-6}; KEEP_N=${SANDBOX_KEEP_MIN:-5}
mkdir -p "$BASE"

clean() {
  local inuse d n=0 freed=0
  inuse=$(herdr pane list --workspace "${HERDR_WORKSPACE:-wD}" 2>/dev/null | jq -r '.result.panes[].cwd // empty' || true)
  # 依名稱（時間戳）新到舊；只處理 BASE 下一層、名稱為 YYYYMMDD-HHMMSS 的目錄
  for d in $(find "$BASE" -mindepth 1 -maxdepth 1 -type d -regextype posix-extended -regex '.*/[0-9]{8}-[0-9]{6}' | sort -r); do
    grep -qxF -e "$d" <<<"$inuse" && continue
    grep -q "^$d/" <<<"$inuse" && continue
    n=$((n+1))
    if [ "$n" -le "$KEEP_N" ] || [ -z "$(find "$d" -maxdepth 0 -mmin +$((KEEP_H*60)))" ]; then
      [ -n "$(find "$d" -maxdepth 0 -mmin +$((TGT_H*60)))" ] && for t in "$d/target" "$d/oh-my-moda/target"; do [ -d "$t" ] && rm -rf -- "$t" && echo "sandbox clean: 刪除 $t" >&2; done
      continue
    fi
    case "$d" in "$BASE"/[0-9]*) rm -rf -- "$d"; freed=$((freed+1)); echo "sandbox clean: 刪除 $d" >&2 ;; esac
  done
  echo "sandbox clean: 刪除 $freed 個（保留最新 $KEEP_N 個、$KEEP_H 小時內、使用中者）" >&2
}

if [ "${1:-}" = --clean ]; then clean; exit 0; fi
clean || echo "sandbox clean 失敗（不影響建立）" >&2
d=$BASE/$(date +%Y%m%d-%H%M%S)
git clone -q --no-hardlinks --branch main "$ROOT" "$d"
git -C "$d" remote remove origin          # 沙盒內 push/fetch 無處可去
git -C "$d" switch -q -c probe
echo "SANDBOX $d（main @ $(git -C "$d" rev-parse --short HEAD)）"
