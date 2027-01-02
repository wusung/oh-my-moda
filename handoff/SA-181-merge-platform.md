**Task ID:** SA-181
**PR:** #1234 https://github.com/wusung/oh-my-moda/pull/1234
**分支：** SA-181-swe-20263046
**暫緩合併：** lead 審查中（回報含自身新增測試失敗），見 SA-181-swe-20263046.md 最後一節（2027-01-02）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-181-swe-20263046
**Head：** 76a9c2efc2ad8379a4146f20f97ba337a65d252e
**標題：** SA-181: apiKeyHelper
**開立：** task_pr.py 2027-01-02 08:10:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-181: apiKeyHelper（PR 1）

### 摘要
實作 REQ-181 `apiKeyHelper` 設定鍵，PR 1 範圍（FR-181-01～03、05～09）：設定鍵解析、來源限制、執行與快取、優先序。

### 變更
- `crates/oh-my-moda-config/src/api_key_helper.rs`（新）：ApiKeyHelper 結構，記憶體快取＋TTL、single-flight、3 次重試（固定 100ms 間隔）、30s 逾時、失敗回明確錯誤不落回、debug log 記錄原因／耗時／結果（不含憑證）
- `crates/oh-my-moda-config/src/settings.rs`：新增 `api_key_helper: Option<String>`（serde rename `apiKeyHelper`）、`api_key_helper_runner: Option<Arc<ApiKeyHelper>>`、`api_key_helper_source: Option<String>`（皆 #[serde(skip)]）
- `crates/oh-my-moda-config/src/settings/from_file.rs`：從設定檔讀取 `apiKeyHelper`
- `crates/oh-my-moda-config/src/settings/layer_merge/model_origins.rs`：ModelOrigins 新增 `api_key_helper` 欄位（slots 4→5）
- `crates/oh-my-moda-config/src/lib.rs`：宣告 `pub mod api_key_helper`
- `crates/oh-my-moda-config/src/credentials.rs`：`resolve_with` 新增 `run_helper` 參數，段 B 執行 apiKeyHelper，失敗不落回 MODA_API_KEY（FR-181-05）
- `crates/oh-my-moda-config/src/settings/model_access.rs`：`AccessDenied` 新增 `Other(String)` 變體，`resolve_key` 傳 `run_helper=true`
- 測試：`credentials/tests.rs` 新增 4 支 sa181_ 單元測試；`tests/it/sa181_api_key_helper.rs` 新增 10 支整合測試；均僅用假值與本機 stub

### 測試
- `cargo test -p oh-my-moda-config --lib sa181_`: 4/4 通過
- `cargo test -p oh-my-moda-config --test it sa181_`: 10/10 通過
- `quick_test.py test oh-my-moda-config sa181_`: QUICK PASS
- `module_lint.py`: OK

### PR 2（後續）
401／403／JWT 重跑邏輯（FR-181-04），不在本 PR 範圍內。

### 文件
docs/usage.md 標示「v0.12.0 起，尚未出版」。

Co-Authored-By: Claude Code <noreply@anthropic.com>
