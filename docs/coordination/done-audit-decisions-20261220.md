# Done 稽核裁決（lead，2026-12-20）

對象：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md（2026-12-20 09:35:42，main afa0e70c8），①～⑥ 不一致 47 項。⑦（驗收判定）依報告由推進器處理，本單不裁。

## 改回 In Progress（2 項，不派 swe：程式已完成，缺的是部署＋部署版驗收）

| ID | 事實 | 處置 |
|---|---|---|
| SA-064 | PR #413 合併 c67c0de19，`git tag --contains` 為空（未進任何 rc）；⑥⑦ ❌ | Done → In Progress；請 PM 排入出版，rc 部署 PASS 後 qa 驗收 |
| ~~SA-067~~ | **更正（同日，PM 指出）：** PR #410 只加測試（`git diff --stat` 117 行，全為 tests.rs＋swe 筆記）；驗收檔頭為「部署 ommd @ c5ad76799」，c5ad76799 在 rc.3～rc.6 內，行為已部署且部署版驗收 PASS。lead 原判「PASS 是 main 建置」錯誤 | 撤回，恢復 Done |
| SA-064 補充 | PR #413 同樣只加測試（tests/auth_status.rs 33 行），auth 行為已部署；但 docs/acceptance/SA-064.md 不存在（⑦ ❌），從未驗收 | 維持 In Progress；缺的是部署版驗收，不是出版 |

## 維持 Done（45 項）與理由

| 類別 | ID | 理由 |
|---|---|---|
| 只有 ⑤ ❌ | D-019 D-025 D-026 D-027 D-028 D-032 D-033 D-037 SA-064(已改) SA-067(已改) SA-081 SA-097 SA-107 SA-173 SA-197 SA-213 SA-238 SA-242 SA-248 SA-250 SA-272 SA-273 | ⑤ 檢查 `docs/integration/*.md`，那是 2026-12-05 後已停用的 platform 整合單流程；現行 task PR＋pr-merge.sh 不再寫 integration 檔，所以新任務必然 ❌。這些任務 ⑥ 已部署且 ⑦ 驗收 PASS，維持 Done。⑤ 的檢查條件過時，已請 coordinator 修 scripts/done-audit.sh（改查 PR 合併或 rc tag 含該任務）。 |
| ④ 殘留分支／worktree（＋⑤） | D-004 D-022 SA-008 SA-011 SA-090 SA-094 SA-095 SA-098 SA-099 SA-101 SA-103 SA-113 SA-172 SA-175 SA-206 SA-212 SA-215 SA-245 | 殘留的是已合入的 swe 分支、backport-v0.x 分支或稽核用 worktree，不是未完成的程式。屬清理問題，交 coordinator 跑 wt-cleanup；不影響 Done。SA-206 的 ⑦ ❌ 由推進器處理。 |
| ① ❌，舊流程或非 crates | D-014 SA-007 SA-059 | 2026-12-05 前舊流程（D-014 部署於 77406af、SA-007 於 42cd95f、SA-059 合併 1c3de4b），當時 commit 訊息不含任務 ID，① 的 grep 找不到；當時已部署並驗收 PASS。 |
| ① ❌，修的是流程腳本 | D-029 D-031 | 改的是 scripts／worktree 狀態，不在 crates，① 與 ⑥ 不適用；D-031 PM fdc19efc6 判 PASS。 |
| ① ❌，但已在部署版 | SA-048 SA-216 | v0.8.0-rc.6 部署紀錄 0e0a3a115（c01e74c31）列出兩者；程式碼進 main 的 commit 訊息沒有任務 ID，① 的 grep 漏抓。 |
| ①④ ❌ | SA-216 | 同上；殘留 SA-216-swe-20261316 交 wt-cleanup。 |
| ⑥ ❌ | SA-059 SA-064(已改) SA-067(已改) | SA-059 為舊流程（同上）。 |
