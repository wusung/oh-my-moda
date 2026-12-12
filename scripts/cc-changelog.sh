#!/usr/bin/env bash
# cc-changelog.sh — 抓 Claude Code 上游 CHANGELOG，列出比 SA 總表比對標記新的版本（推進器規則 5、sa 每輪第一步）。
#
# 用法：bash scripts/cc-changelog.sh [--force]
#   --force  忽略 1 小時快取與失敗冷卻，一律重抓
# 流程：
#   1. 快取 $COORD/cc-changelog.md（gitignore）。mtime 在 CC_CACHE_TTL（3600）秒內就不重抓；
#      上次抓取失敗後 CC_FAIL_TTL（600）秒內不重試（推進器每輪都呼叫，網路掛掉時不讓每輪都卡 30 秒）。
#   2. 抓取：curl --max-time 30 CC_CHANGELOG_URL（預設上游 raw CHANGELOG.md；測試用 file://）→ 暫存檔，
#      只允許 https（file:// URL 只允許 file，供測試）、轉址只允許 https、檔案上限 5 MB（2026-12-09 審查 S4）；
#      格式檢查（至少一個 `## X.Y.Z` 標題）通過才原子換入快取；失敗不動舊快取。
#   3. 讀 SA 總表的比對標記行 `**已比對到 Claude Code：** vX.Y.Z`（v 可省略、大小寫不分，審查 C9），以 sort -V 列出 changelog 中比它新的版本（由舊到新）。
# 環境：CC_COORD（快取目錄，預設 <repo>/docs/coordination）、CC_SA_README（預設 <repo>/oh-my-moda/docs/requirements/sa/README.md）、
#       CC_CHANGELOG_URL、CC_CACHE_TTL、CC_FAIL_TTL。
# 輸出：資訊行 `FETCH OK <n> 個版本`／`CACHE <秒>s`；最後一行（契約）
#   CC-CHANGELOG NEW <v1,v2,…>      （由舊到新，不帶 v）
#   CC-CHANGELOG UPTODATE v<標記版本>
#   CC-CHANGELOG FAIL <原因>        （抓取失敗、標記缺失、格式不符）
# exit：NEW／UPTODATE 0、FAIL 1。
set -u
export LC_ALL=C
ROOT=$(cd "$(dirname "$0")/.." && pwd)
COORD=${CC_COORD:-$ROOT/docs/coordination}
README=${CC_SA_README:-$ROOT/oh-my-moda/docs/requirements/sa/README.md}
URL=${CC_CHANGELOG_URL:-https://raw.githubusercontent.com/anthropics/claude-code/main/CHANGELOG.md}
TTL=${CC_CACHE_TTL:-3600}; FTTL=${CC_FAIL_TTL:-600}
CACHE=$COORD/cc-changelog.md; FAILST=$COORD/.cc-changelog-fail
HEAD_RE='^## v?[0-9]+\.[0-9]+\.[0-9]+([^0-9.]|$)'

fail() { echo "CC-CHANGELOG FAIL $*"; exit 1; }
force=0
case "${1:-}" in --force) force=1 ;; "") ;; *) echo "用法：bash scripts/cc-changelog.sh [--force]" >&2; fail "未知參數 $1" ;; esac
mkdir -p "$COORD" || fail "無法建立快取目錄 $COORD"
age() { echo $(( $(date +%s) - $(stat -c %Y "$1" 2>/dev/null || echo 0) )); }

if [ "$force" = 0 ] && [ -s "$CACHE" ] && [ "$(age "$CACHE")" -lt "$TTL" ]; then
  echo "CACHE $(age "$CACHE")s $CACHE"
else
  if [ "$force" = 0 ] && [ -f "$FAILST" ] && [ "$(age "$FAILST")" -lt "$FTTL" ]; then
    fail "抓取失敗（冷卻中，$(age "$FAILST")s 前：$(head -1 "$FAILST")）"
  fi
  tmp=$(mktemp "$COORD/.cc-changelog.XXXXXX") || fail "mktemp 失敗"
  trap 'rm -f "$tmp"' EXIT
  proto='=https'; case $URL in file://*) proto='=file' ;; esac
  if ! err=$(curl -fsSL --max-time 30 --proto "$proto" --proto-redir '=https' --max-filesize 5M -o "$tmp" "$URL" 2>&1); then
    echo "${err:-curl exit≠0}" > "$FAILST"; fail "抓取失敗 $URL（${err:-curl exit≠0}）"
  fi
  if ! grep -qE "$HEAD_RE" "$tmp"; then
    echo "格式不符" > "$FAILST"; fail "格式不符：$URL 沒有 \`## X.Y.Z\` 版本標題"
  fi
  mv -f "$tmp" "$CACHE" || fail "無法寫入 $CACHE"
  rm -f "$FAILST"
  echo "FETCH OK $(grep -cE "$HEAD_RE" "$CACHE") 個版本 → $CACHE"
fi

[ -f "$README" ] || fail "標記缺失：找不到 $README"
mark=$(grep -oP '^\*\*已比對到 Claude Code：\*\*\s*[vV]?\K[0-9]+\.[0-9]+\.[0-9]+(?=\s*$)' "$README" | head -1)
[ -n "$mark" ] || fail "標記缺失：$README 沒有「**已比對到 Claude Code：** vX.Y.Z」行（v 可省略）"
vers=$(grep -oE "$HEAD_RE" "$CACHE" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | sort -uV)
[ -n "$vers" ] || fail "格式不符：快取 $CACHE 沒有 \`## X.Y.Z\` 版本標題"
# 標記加入後排序，取標記之後的（＝比標記新的）
new=$(printf '%s\n' "$mark" $vers | sort -uV | awk -v m="$mark" 'f{print} $0==m{f=1}' | paste -sd,)
if [ -n "$new" ]; then echo "CC-CHANGELOG NEW $new"; else echo "CC-CHANGELOG UPTODATE v$mark"; fi
