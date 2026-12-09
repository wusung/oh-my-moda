#!/usr/bin/env bash
# 把 scripts/git-hooks/ 的 hook 以符號連結裝到 repo 共用的 .git/hooks（所有 worktree 共用）
set -eu
R=$(git -C "$(dirname "$0")" rev-parse --path-format=absolute --git-common-dir); D=$(cd "$(dirname "$0")" && pwd)
for h in reference-transaction pre-push pre-commit commit-msg; do ln -sfn "$D/$h" "$R/hooks/$h"; echo "installed $R/hooks/$h"; done
