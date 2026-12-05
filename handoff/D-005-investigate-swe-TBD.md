**Task ID:** D-005（調查，非修復）
**From:** Lead（wD:pT）→ **To:** swe（slot 釋出後派工；優先序：SA-010 → SA-012 → 本單）
**派工依據：** PM 2026-12-05 裁決（BOOT-PROBE 3c27af4 複核）：登記 D-005（defect, High），請指派調查。Backlog 見 commit 3337714。

**背景（probe 實測證據）：** `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/probe-3c27af4.md`
- S8：`--session-id <uuid>` 兩輪（created／loaded），模型在「只需回憶一個數字」的任務上自主探索檔案系統（`ls /`、`cat /home/ubuntu/.claude/CLAUDE.md` 等）直至 `ommd: Agentic loop exceeded maximum iterations`；`--session-id` 當時歷史完全不注入。
- S9：小型自舉任務（加函式＋測試→cargo test→commit），ommd 完成改碼但**未跑 test、未 commit** 即耗盡迭代；人工覆核測試通過（30 passed）。
- S1/S3/S4/S5（單步工具任務）PASS。

**已知程式事實（lead 實測確認，2026-12-05）：** `crates/oh-my-moda-agent/src/loop_.rs` 第 267／482 行 `let max_iterations = 10;` 硬上限；第 454／683 行耗盡即 `Err("Agentic loop exceeded maximum iterations")`；`check_permission` 與 deny 規則無關（BOOT-3 補）；迴圈無重複呼叫偵測、無部分進度輸出。

**調查範圍（本單只做到方案，不改碼）：**
1. 複現：假端點 mock 重現「無工具需求卻連續探索／重複相同 tool_call／耗盡 10 次」的軌跡；記錄每次 tool_call 序列。
2. 根因分析：歷史未注入（SA-010 範圍）對模型行為的影響程度；loop 本身的缺陷（無 no-progress 偵測、無重複呼叫偵測、硬上限非可設定、耗盡時無部分進度輸出、錯誤訊息對使用者不友善）各佔多少成因；區分「模型行為」與「迴圈設計缺陷」。
3. 提出修復方案（供 lead/PM 裁決後另派），至少覆蓋：(a) 重複 tool_call／無進度偵測（連續 N 次相同或無狀態變更 → 提前終止並輸出摘要）；(b) 迭代上限可設定（env 或旗標，預設值建議）且達上限時**優雅收尾**——輸出已完成步驟、未完成項與最後工具結果，而非裸 Err；(c) 與 SA-010（歷史注入）落地後的交互驗證計畫——以原 probe S8 題目（「記住數字 42」兩輪）與 S9 小型自舉題複測，列 S9 驗收參考：「能自行跑 cargo test 且 git commit 成功」。
4. 評估「上限提高」是否治本（預期：否，僅緩解）並說明。

**交付物：** `docs/defects/D-005-investigation.md`（mkdir -p docs/defects）：複現步驟＋假端點 fixture、tool_call 序列證據、根因結論、方案（含工作量估計與風險）、重測計畫。**不改任何程式碼、不合入、不關單。**

**與其他任務的關係：** SA-010（歷史注入）落地並部署後，須以原 probe prompt 複測；D-005 修復與否、何時派工由 lead／PM 依本調查結論裁決。不與 BOOT-3 捆綁。
