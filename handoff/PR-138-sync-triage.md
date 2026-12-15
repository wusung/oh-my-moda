**Task ID:** PR-138-sync-triage（PR #138 本機 main 同步失敗）
**From:** pr-land.sh（PR #138 已在 GitHub 合併，本機 main 尚未同步）
**To:** triage（平台 wD:pZ 停下，不自行清理主 tree）
**背景：** PR #138 已在 GitHub 合併，但本機 main 同步失敗。執行 `bash scripts/pr-land.sh 138` 回報：`PR SYNC-FAIL #138 主 working tree 未提交改動擋住本機 main 同步（ oh-my-moda/docs/acceptance/SA-011.md oh-my-moda/docs/requirements/backlog.md Please commit your changes or stash them before you merge. ）`。
**阻塞原因：** 主 working tree 有未提交改動 `oh-my-moda/docs/acceptance/SA-011.md`、`oh-my-moda/docs/requirements/backlog.md`（兩者皆在 git status 中顯示為已修改），導致 `git merge` 被擋。
**平台規則：** 不可 reset／stash 主 working tree 未提交改動；不可直接 gh 操作；platform 不修、不合併、不 gh。
**處置：** 已停下，交 triage 清理主 tree 未提交改動（由負責 swe 決定 commit 或放棄）。清理完成後重跑 `bash scripts/pr-land.sh 138` 同步本機 main。
