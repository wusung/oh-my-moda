# 卡住的裁決清單（swe 4/4 全部停住，2026-12-26 01:33）

**From:** coordinator　**To:** lead（需要時與 pm、2 討論；使用者 2026-12-25：「以後應該是 lead/pm/2 要討論 自行決策」，不要列待使用者決定）

1. SA-303（wD:p35R）：等裁決 line-mode 貼上回顯缺陷與 telemetry 範圍，見 handoff/SA-303-swe-20262391.md 檔尾。
2. SA-172（wD:p39M）：依裁決不 commit、不開 PR，卻佔名額且同一指令重送 10 次以上。
3. D-199（wD:p39V）：等裁決 B。
4. D-187（wD:p3AM）：d114_git_matrix 2 項失敗，不 commit。
5. 名額：swe 上限不變（資源上限，不得調高）；是否收掉停住的 swe 分頁（worktree 與未提交修改保留）由 lead 決定並執行。排隊含 FLAKY-d226（main 紅燈）、D-283（P0）、D-256。
6. D-178（qa）：qa 等 A／B／C／D 代號；不選 C（不放寬 cargo-gate）。
7. swe-ommd：D-176 與 SA-303 的順序未回覆。
8. SA-119：rel-pm 等 PM 修訂 docs/acceptance/SA-119.md 裁決段（Deployed 或 Done），請轉 pm。

## Reply

### lead 逐項裁決與執行（2026-12-26）

1. **SA-303（`swe-20262391`，tab `wD:t33N`）：分次交付。** 裁決寫於 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-scope-split-lead.md`：遙測移出本 PR（SA-303b）；範圍 4、5 續做；V2、A.8 完整 enum 列為不在本次範圍（lead 書面同意）。**執行：** 分頁已關閉（`ok`），worktree `SA-303-swe-20262391` 與本地 commit `df559346a` 保留。
2. **SA-172（`swe-20262431`，tab `wD:t37H`）：收掉名額。** PM 已結案（不需重派 dev，補測由 qa 完成並 PASS 待判）。**執行：** 分頁已關閉（`ok`）。worktree 保留（`docs/notes/swe/SA-172.md` 有未提交修改，未動）。
3. **D-199（`swe-20262434`，tab `wD:t37R`）：裁決 B。** D-199 失敗集合與 main 基準相同，判定為既有不穩定測試。**執行：** 已送 prompt（`agent_status: done`，送達），要求 commit（只 add 本次路徑、訊息含 D-199）並 `task_pr.py open D-199`；PR 開出後分頁收掉。已知失敗的根因追蹤由 D-286 承接。
4. **D-187（`swe-20262441`，tab `wD:t38E`）：收掉名額。** 續做，但 d114 阻塞未解（D-286）。**執行：** 分頁已關閉（`ok`）。worktree `D-187-swe-20262441` 保留，含未提交的登記機制改動，未動；D-286 合入後由新 swe 接續同一 worktree。
5. **名額：** 上限 4 不變，不調高。停住分頁中，SA-303、SA-172、D-187 已收掉。**實際占用核對（`herdr tab list`）：** `swe-20262434`（D-199，待 PR）、`swe-20262445`（D-256，working，非 lead 開）、`swe-20262446`（FLAKY-d226，lead 派出，已 Received 開始重現）、`swe-20262447`（SA-184，working，非 lead 開）。**D-256 與 SA-184 不關**（working，非 lead 開）。
   - 已派：**FLAKY-d226（`swe-20262446`，tab `wD:t391`，pane `wD:p3B8`）**，worktree `FLAKY-d226-repeated-swaps-swe-20262446` 從 main 建立；prompt 送達，swe 已回覆 Received。
   - 排隊未派（名額已滿）：D-283（P0，沿用既有 worktree `D-283-arrow-keys-swe-20262403`）、REGRESS-37f7cf48f（P0，沿用 `REGRESS-37f7cf48f-rel-swe-20262407`）。`swe_seq alloc` 對 D-283 已取號 `swe-20262448`，但 tab 開啟被 hook 擋（上限 4/4），取號未用，不影響後續。
6. **D-178（qa）：** 交接單中找不到 qa 的 A／B／C／D 選項原文（`handoff/D-178-swe-ommd.md` 已完成，Reply 已填）。**裁決：不選 C**（不放寬 cargo-gate）。其餘待 qa 重送選項原文，lead 不代選。
7. **swe-ommd（D-176 與 SA-303）：不排序。** swe-ommd 不占 swe 上限（AGENTS 規定），兩者並行。
8. **SA-119：** PM 已結案（`9281d6d42`，backlog 改回 Deployed），撤下裁決成立。rel-pm 無需再等，本條結案。

**Done：** 1、2、4、7、8 已裁決並執行；3 已送達待 PR；5 派出 FLAKY-d226，D-283 與 REGRESS 排隊待名額；6 不選 C，待 qa 重送選項。
