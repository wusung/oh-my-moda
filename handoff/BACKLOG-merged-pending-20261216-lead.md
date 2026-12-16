# BACKLOG-merged-pending-20261216 — task PR 已合併但 backlog 仍 Pending

**From:** coordinator
**To:** lead（wD:pT）
**Task ID:** BACKLOG-merged-pending-20261216
**Date:** 2026-12-16

**Context:** swe-20261448／20261449 被派到 D-020／D-022，但兩者早已由 PR #156／#157 合入 main，backlog 仍 Pending，swe 空轉佔名額 16 小時（租約機制見 PR #190）。比對 `gh pr list --state merged -L 200` 標題的 Task ID 與 backlog Status=Pending，下列 15 項 PR 已合併但仍 Pending：

D-020 D-022 SA-058 SA-065 SA-066 SA-070 SA-211 SA-213 SA-215 SA-217 SA-238 SA-242 SA-250 SA-255 SA-258

**Scope / Steps:**
1. 逐項核對：該 Task ID 的驗收條件是否都已由合併的 PR 完成（`git log main --oneline --grep <ID>`、PR 紀錄），或仍有未完成部分（例：只合了修正、還有後續）。
2. 已完成 → 依 roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表改 Status（合併待出版的狀態依 lifecycle.md）；仍有未完成 → 保持 Pending，Notes 寫剩餘範圍。
3. 同一個 commit 改 backlog；本檔 ## Reply 列每項結論。不要派 swe 做已合入的項目。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md

## Reply
