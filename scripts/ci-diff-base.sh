#!/usr/bin/env bash
# CI 用：算出本次事件的比較基準 commit（scripts-e2e 變動判斷、gitleaks 增量掃描共用）。需要 fetch-depth: 0。
# 用法：EVENT=<github.event_name> REF=<github.ref> BEFORE=<github.event.before> bash scripts/ci-diff-base.sh
# 規則：workflow_dispatch／schedule → 空（全部：一律跑、全歷史掃描）
#       push 到 main → BEFORE（無效或不在本機 → 空）
#       其他（push batch-*、pull_request）→ git merge-base HEAD origin/main（不用 event.before：新分支、重建後強推都會失真）
# 輸出：一行，40 位 hash 或空字串
set -uo pipefail
case "${EVENT:-}" in workflow_dispatch|schedule|"") echo ""; exit 0 ;; esac
valid() { [[ ${1:-} =~ ^[0-9a-f]{40}$ ]] && [ "$1" != 0000000000000000000000000000000000000000 ] && git cat-file -e "$1^{commit}" 2>/dev/null; }
if [ "$EVENT" = push ] && [ "${REF:-}" = refs/heads/main ]; then
  if valid "${BEFORE:-}"; then echo "$BEFORE"; else echo ""; fi; exit 0
fi
b=$(git merge-base HEAD origin/main 2>/dev/null) && valid "$b" && { echo "$b"; exit 0; }
echo ""
