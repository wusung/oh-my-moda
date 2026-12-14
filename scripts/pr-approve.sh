#!/usr/bin/env bash
# 已停用（2026-12-09 coordinator 裁決，依使用者核准的原則「作者、審查者、合併者分開」）：coordinator 不再自行登記核准。
# pr/<slug> PR 的核准只剩 review tab 判定 PASS 且分級 auto（推進器規則 10b-pr → pr-merge.sh → PRLAND_REVIEW=1 pr-land.sh）；
#   敏感路徑只等使用者在 GitHub 按 Merge（skill reference/lifecycle.md §3.10）。舊登記檔 pr-land.sh 一律忽略（記一行 log，不刪）。
# 最後一行：PR FAIL pr-approve.sh 已停用，改由 review tab（exit 1）
echo "PR FAIL pr-approve.sh 已停用，改由 review tab 審查（推進器規則 10b-pr）；敏感路徑等使用者在 GitHub 按 Merge"
exit 1
