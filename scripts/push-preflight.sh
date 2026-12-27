#!/usr/bin/env bash
# push 前預檢（使用者 2026-12-07：「三個都加」）：對「尚未推送」的範圍（main＋v* tag，排除 origin 已有的）跑 gitleaks 與大檔檢查，
# 有問題立刻交 triage，不要等到出版後 push 才被擋（2026-12-07：c150279 憑證、903921d 107MB 建置產物，都到 push 才發現，只能改寫歷史）。
# 觸發：推進器每輪（事件帶動 pump：herdr／handoff／分支 refs 事件，600 秒定時備援）；同一個「main＋tag」狀態只檢查一次。
# 最後一行：PREPUSH OK|FAIL|SKIP <說明>
set -uo pipefail
. "$(dirname "$0")/lib-roles.sh"
exec 7>"$COORD/.prepush.lock"; flock -n 7 || { echo "PREPUSH SKIP 另一個預檢執行中"; exit 0; }
revs=(main $(git -C $ROOT tag -l 'v*'))
fp=$(git -C $ROOT rev-parse "${revs[@]}" | sha1sum | cut -c1-12)
[ "$(cat "$COORD/.prepush-last" 2>/dev/null)" = "$fp" ] && { echo "PREPUSH SKIP 狀態未變（$fp）"; exit 0; }
n=$(git -C $ROOT rev-list --count "${revs[@]}" --not --remotes=origin)
[ "$n" -gt 0 ] || { echo "$fp" > "$COORD/.prepush-last"; echo "PREPUSH OK 沒有未推送的 commit"; exit 0; }
probs=""
if command -v gitleaks >/dev/null; then
  out=$(gitleaks git --log-opts="${revs[*]} --not --remotes=origin" --redact --no-banner -v "$ROOT" 2>&1) \
    || probs+="疑似憑證：$(grep -oP '^(File|Commit):\s*\K\S+' <<<"$out" | paste -sd' ' | cut -c1-400)"$'\n'
fi
big=$(git -C $ROOT rev-list --objects "${revs[@]}" --not --remotes=origin | git -C $ROOT cat-file --batch-check='%(objecttype) %(objectsize) %(rest)' \
      | awk '$1=="blob" && $2>52428800 {printf "%dMB %s\n", $2/1048576, $3}' | head -5)
[ -n "$big" ] && probs+="超過 50MB 的檔案（GitHub 上限 100MB）：$(tr '\n' ';' <<<"$big")"$'\n'
echo "$fp" > "$COORD/.prepush-last"
[ -z "$probs" ] && { echo "PREPUSH OK $n 個未推送的 commit 無憑證、無大檔"; exit 0; }
h=$(git -C $ROOT rev-parse --short main); f=$HANDOFF_DIR/PREPUSH-$h-triage.md
{ echo "**Task ID:** PREPUSH-$h（push 前預檢失敗：未推送的歷史會被 GitHub／gitleaks 擋下）"
  echo "**From:** push-preflight.sh（自動）"; echo "**To:** triage（wD:pF8）"
  echo "**Background:** 尚未推送的 $n 個 commit（main＋v* tag，排除 origin 已有）中發現："; echo; printf '%s' "$probs"; echo
  echo "**Scope:** 找出寫入的 commit 與角色。憑證：先從 main 移除該內容（新 commit），改寫歷史屬破壞性操作——以【上報使用者】送 coordinator，由使用者決定（不得 push、不得自行改寫）。大檔：同樣上報；並查明為何未被 .gitignore／pre-commit 擋下。"
  echo "**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；交接單與回覆不得貼出憑證內容（gitleaks 已遮蔽）。"; echo; echo "## Reply"; } > "$f"
command herdr agent prompt "${RESIDENT[triage]}" "請執行 $f（push 前預檢失敗：未推送的歷史含疑似憑證或大檔）$NS" >/dev/null 2>&1
log prepush "FAIL $h → $f"; echo "PREPUSH FAIL $(head -c 200 <<<"$probs" | tr '\n' ' ')"; exit 1
