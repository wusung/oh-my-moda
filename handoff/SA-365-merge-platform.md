**Task ID:** SA-365
**PR:** #878 https://github.com/wusung/oh-my-moda/pull/878
**分支：** SA-365-swe-20262497
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262497
**Head：** 5d4bf372bd6a1f580d9caa5eb058815349f461ee
**標題：** SA-365 第 1a 批：供應商定義、名稱解析與金鑰隔離
**開立：** task_pr.py 2026-12-27 05:23:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-365
分支: SA-365-swe-20262497
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262497/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262503.md
退回檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-verify-fail.md

本次修正與原因：
- 退回項目：is_valid_provider_id 拒絕供應商 id 包含 `.`（如 wafer.ai 回 false），違反 REQ-323 FR-323-02 與 AC-41（SA-365-verify-fail.md 原文）。
- provider.rs 已放行非首字元的 `.`（f870002ef），使 wafer.ai/... 能正確解析；僅首字元不符（.acme、Acme）仍停用，符合 FR-323-02 與 AC-41。
- 本輪補上 wafer.ai / .acme 的驗證斷言（provider/tests.rs）與退回項目／根因／教訓筆記（docs/notes/swe/SA-365.md）。只修本任務的問題，不擴及其他模組。

git log --oneline main..HEAD:
5d4bf372b SA-365: 補上供應商 id 放行 `.`（wafer.ai）的驗證測試與筆記
f870002ef SA-365: 供應商 id 允許非首字元圓點（FR-323-02，AC-41）
d88897f02 SA-365: 供應商定義、名稱解析與金鑰隔離（第 1a 批）

驗收條件（AC-323-39~41）：
1. 供應商定義可正確解析 provider/model 格式，並對應到正確的端點與認證方式。
2. 名稱解析對自訂 OpenAI 相容端點、閘道、本機模型皆正確；未知供應商名稱報錯並說明。
3. 金鑰隔離：各供應商 API key 互不洩漏，僅在該供應商的請求中送出；環境只有 OPENAI_API_KEY、沒有定義 openai 時，openai/x 照現行方式送 moda，且請求不含該金鑰。

本機驗證：
- cargo test -p oh-my-moda-config --lib：920 passed；0 failed（含新增的 wafer.ai / .acme 斷言）
- cargo check --workspace --tests：通過（exit 0，僅既有 warnings）
- cargo test --workspace --no-fail-fast：先前全通過（CI 仍為最終判定）

TASKPR OPEN

**已合入：** PR #878 2287fbde6f39269d2a0305c6843b83510a0a03cc（pr_merge.py）
