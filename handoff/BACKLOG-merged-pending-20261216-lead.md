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

逐項結論與 `git log main --oneline --grep <ID>` 證據（已於 Bash 實執並貼輸出）：

- D-020 — Deployed。PR #156 (950d264b Merge) 已合入 main；AC 完成，Status Pending → Deployed（合併待出版中介態，PM 判定 PASS 才標 Done）。
- D-022 — Deployed。PR #157 (97d8c720 Merge) 已合入 main；Status Pending → Deployed。
- SA-058 — Deployed。PR #162 (35f56920 Merge) 已合入 main；--no-chrome 驗收通過；Status Pending → Deployed。
- SA-065 — Deployed。PR #143 (62fae8c4 Merge) 已合入 main；ommd doctor 子命令實作完成；Status Pending → Deployed。
- SA-066 — Deployed。PR #145 (68a262e9 Merge) 已合入 main；mcp add/add-json --client-secret 缺陷修正；Status Pending → Deployed。
- SA-211 — Deployed。PR #142 (01d7a8fd Merge) 已合入 main；--project 選項實作；Status Pending → Deployed。
- SA-213 — Deployed。PR #171 (b472180c Merge) 已合入 main；Status Pending → Deployed。
- SA-215 — Deployed。PR #140 (4d92d5d8 Merge) 已合入 main；兩項修正已併入 main；Status Pending → Deployed。
- SA-217 — Deployed。PR #117 (8460aa6d Merge) 已合入 main；agent-prompt 子命令實作；Status Pending → Deployed。
- SA-238 — Deployed。PR #119 (a37a49d6 Merge) 已合入 main；Status Pending → Deployed。（lead 曾輪數上限裁決保持 Pending，但 PR 已合入，故改 Deployed；回歸 lifecycle §5 C 流程，PM 判定 PASS 才標 Done。）
- SA-242 — Deployed。PR #120 (26b5750e Merge) 已合入 main；Status Pending → Deployed。
- SA-250 — Deployed。PR #149 (2e33a1e4 Merge) 已合入 main；Status Pending → Deployed。
- SA-255 — Deployed。PR #154 (23aa7bfe Merge) 已合入 main；啟動畫面歡迎框對齊；Status Pending → Deployed。
- SA-258 — Deployed。PR #189 (0273ed75 Merge) 已合入 main；Status Pending → Deployed。
- SA-070 — 保持 Pending。main 僅有 release-plan 0.7.0 排除紀錄（ee04ac73 等），無 merge commit；PR #152 已退回輪數上限、未合併；不改 Status。

不動：SA-212 已 Done（acceptance ACCEPTANCE PASS + 已部署，不在本單 15 項內，不動）；8 列重複殘列待 PM 刪除（lead 勿碰）。以上 14 項已在同一個 commit 以 Edit 逐列改 Status（backlog.md 只提交這一檔，禁止 git add -A / commit -a）。不派 swe 做已合入項目。

**Done：** BACKLOG-merged-pending-20261216 已結案 — 14 項 Pending→Deployed（commit c34890d3：D-020 D-022 SA-058 SA-065 SA-066 SA-211 SA-213 SA-215 SA-217 SA-238 SA-242 SA-250 SA-255 SA-258），SA-070 保持 Pending（無 merge commit，PR #152 已退回輪數上限），不派 swe 做已合入項目。衍生 swe 單 REBRAND-oh-my-jet-1-swe-20261454.md 已執行完畢（PR #155 9ed54c8d 合入 main，docs/test-reports/REBRAND-oh-my-jet-1.md 存在）。
