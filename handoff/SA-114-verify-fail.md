**Task ID:** SA-114
**暫停：** lead 撤回（2026-12-31）：f6b02cfa8 重跑未重現產品缺陷，見 docs/qa/REGRESS-summary-20261231.md；不開修正 swe。
**來源：** REGRESS-8d0049338-triage.md（驗收回歸，部署 8d0049338）
**失敗項目：** 驗收回歸 PASS→FAIL（baseline regress-2d50520f7.md 為 PASS，當 regress-8d0049338.md 為 FAIL）

**原因（腳本實測）：**
- AC-095-01～04（/copy 剪貼簿、/copy 2、/copy 99、SSH 無剪貼簿提示 w）：PASS
- AC-095-05（回應進行中輸入 /copy → 回合結束後執行，複製剛完成的回應）：FAIL 5「未觀察到佇列，或剪貼簿非剛完成的回應」。剪貼簿內容為 MARK-114-Q 快取說明文字（非剛完成的回應），未觀察到「Queued」佇列訊息。

**根因：** PR #1059 (SA-347, commit 83c4396fa / bd50e722e / ffdb766fb) 在 2d50520f7→8d0049338 間變更了 `loop_/auto_compact.rs`、`agent.rs`（子代理自有對話紀錄、auto_compact 行為調整），影響互動模式下模型回應生成與 /copy 佇列機制的時序。

**建議修正點：** 在原分支修正，本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit。只修本任務的問題。

**分類：** 實作缺陷

**依據：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-8d0049338-triage.md`
