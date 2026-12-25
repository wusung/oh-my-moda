# MAIN-CI-fail-791cf033a2a2 筆記

## 2026-12-25 swe-20262429

- **結果**：退回項目為 `sa050_restricted::ac050_05_settings_env_does_not_enable_restricted` 失敗（`/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md`：「設定檔 `env` 內的 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1` 不得啟用受限模式」）。
- **根因**：設定檔 `env` 的套用（`crates/oh-my-moda-config/src/settings_env.rs` `apply()`）只排除 `settings_env/blocked.rs` 清單內的鍵。清單的 CC 區塊已含 `CLAUDE_CODE_RESTRICTED`，ommd 區塊卻沒有 `RESTRICTED`，因此 `OMMD_RESTRICTED=1` 寫入行程環境，`setup.rs` `apply_config()` 的 `env_enables` 讀到後啟用受限模式。
- **教訓**：新增或改動會被設定檔 `env` 寫入行程環境的 `OMMD_*` 鍵時，先對照 REQ 的「設定檔不得設定」條文，並同時更新 `blocked.rs` 與 `tests/d145_env_blocked.rs` 兩份清單。`CLAUDE_CODE_RESTRICTED` 已在 CC 清單，`OMMD_RESTRICTED` 是 ommd 自有鍵，兩者都要列。
