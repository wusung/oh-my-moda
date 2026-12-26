**Task ID:** SA-365
**PR:** #878 https://github.com/wusung/oh-my-moda/pull/878
**分支：** SA-365-swe-20262497
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262497
**Head：** d88897f028e949beedeae55177dab1942eb53843
**標題：** SA-365 第 1a 批：供應商定義、名稱解析與金鑰隔離
**開立：** task_pr.py 2026-12-27 04:27:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-365
分支: SA-365-swe-20262497
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262497/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262497.md
pm 交接單（lead 裁決）: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-opencode-full-pm.md

git log --oneline main..HEAD:
d88897f02 SA-365: 供應商定義、名稱解析與金鑰隔離（第 1a 批）

改了哪些檔與原因：
- crates/oh-my-moda-config/src/credentials.rs：ProviderSettings 新增 base_url/name/env；config_key 的 model.api_key 僅供預設供應商 moda；resolve_with 對非預設供應商不退回 model.api_key/OMMD_*/ANTHROPIC_*/MODA_API_KEY/setup-token，改用 providers.<id>.env（FR-323-12 金鑰隔離）。
- crates/oh-my-moda-config/src/settings/provider.rs（新）：resolve_provider 以第一個 / 切開 provider/model；前段為已定義供應商 id 時視為供應商，後段整段為模型名稱；未定義則當作 moda 模型名稱（FR-323-07）；is_valid_provider_id 驗證 id 格式（FR-323-02）。
- crates/oh-my-moda-config/src/settings.rs：註冊 provider 模組並公開 ProviderRef / resolve_provider。
- crates/oh-my-moda-config/src/settings/provider/tests.rs（新）：名稱解析與 id 驗證測試（AC-323-39/40）。
- crates/oh-my-moda-config/src/credentials/tests.rs：金鑰隔離測試（AC-323-41）。
- 測試相容補丁（非行為改動，補 ..Default::default()）：settings/model_access/tests.rs、auth/tests.rs、model_access/tests.rs。
- docs/notes/swe/SA-365.md：做法與測試結果記錄。

驗收條件（AC-323-39~41）：
1. 供應商定義可正確解析 provider/model 格式，並對應到正確的端點與認證方式。
2. 名稱解析對自訂 OpenAI 相容端點、閘道、本機模型皆正確；未知供應商名稱報錯並說明。
3. 金鑰隔離：各供應商 API key 互不洩漏，僅在該供應商的請求中送出；環境只有 OPENAI_API_KEY、沒有定義 openai 時，openai/x 照現行方式送 moda，且請求不含該金鑰。

測試真實輸出：
- cargo test -p oh-my-moda-config --lib：920 passed；0 failed
- cargo test -p oh-my-moda-agent --lib：752 passed；0 failed
- cargo check --workspace --tests：通過（exit 0）
- cargo test --workspace --no-fail-fast：通過（exit 0，0 failures）
- module_lint：MODULE-LINT OK；唯一違規 tool_render.rs::inline 124 > 30 為 pre-existing（非本批檔，不在 baseline）

TASKPR OPEN
