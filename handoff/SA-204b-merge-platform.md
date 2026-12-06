**Task ID:** SA-204b
**From:** lead → **To:** swe-1082
**Assignee:** swe-1082
**Background:** 修復 SA-204 的 boot1b_model 測試失敗，因為 ANTHROPIC_MODEL 環境變數干擾了模型解析，導致測試期望的模型與實際模型不符。這是 SA-204 的後續修正。
**Scope:** 在 boot1b_model 測試的 base_command 中移除 ANTHROPIC_MODEL 環境變數，以避免遺留環境變數影響模型名稱解析，使測試在乾淨的環境中運行。
**Acceptance Criteria:** cargo test -p oh-my-moda-cli --test boot1b_model 全數通過（7/7 測試通過）。此修正對應 docs/batches/20261206-0450.md 的 INTEGRATE-a41b55d 模型切換測試失敗。
**Artifact Location:** 
- 變更的檔案：/home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-cli/tests/boot1b_model.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082/oh-my-moda/crates/oh-my-moda-cli/tests/boot1b_model.rs
2. Edit 同檔：在 base_command 函式中添加 `.env_remove("ANTHROPIC_MODEL")` 以移除遺留環境變 ANTHROPIC_MODEL。
3. 執行 `cargo check --workspace` 並記錄最後 5 行輸出：
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   help: consider removing the dependency on `markdown`
   warning: `oh-my-moda-ui` (manifest) generated 4 warnings
   Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s
4. （已執行）驗證：`cargo test -p oh-my-moda-cli --test boot1b_model` 全數通過。
**Notes:** 此修正僅影響測試環境，不影響生產環境。原 SA-204 的變更保持不變。
**Branch:** SA-204-swe-1082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1082
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md
**Git log (develop..HEAD):**
d47343c SA-204: Fix boot1b_model tests by removing interfering ANTHROPIC_MODEL env var The ANTHROPIC_MODEL environment variable was interfering with the test by setting the default model to 'NVIDIA-Nemotron-3-Super-120B-A12B' instead of 'moda'. This caused the test assertions to fail when checking that the model remained 'moda' after a failed /model command.
**Changed files:**
- crates/oh-my-moda-cli/tests/boot1b_model.rs: 添加 `.env_remove("ANTHROPIC_MODEL")` 以移除遺留環境變數 ANTHROPIC_MODEL，防止其干擾模型名稱解析。