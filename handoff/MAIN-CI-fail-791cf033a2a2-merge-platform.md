**Task ID:** MAIN-CI-fail-791cf033a2a2
**PR:** #815 https://github.com/wusung/oh-my-moda/pull/815
**分支：** MAIN-CI-fail-791cf033a2a2-swe-20262429
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-791cf033a2a2-swe-20262429
**Head：** 6a5e70dd650b328bdb42e519c190227eded75ff3
**標題：** MAIN-CI-fail-791cf033a2a2: 設定檔 env 不得啟用受限模式
**開立：** task_pr.py 2026-12-25 08:01:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-791cf033a2a2（PR 檢查沒過，修正）
**分支：** MAIN-CI-fail-791cf033a2a2-swe-20262429
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-791cf033a2a2-swe-20262429
**退回檔：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-verify-fail.md

## 本次修正與原因

- 失敗：`sa050_restricted::ac050_05_settings_env_does_not_enable_restricted`。設定檔 `env` 的 `OMMD_RESTRICTED=1` 寫入行程環境，`apply_config()` 讀到後啟用受限模式。
- 根因：`crates/oh-my-moda-config/src/settings_env/blocked.rs` 的 ommd 清單缺 `RESTRICTED`；CC 清單已有 `CLAUDE_CODE_RESTRICTED`。
- 修正：ommd 清單加 `RESTRICTED`（依字母序），`OMMD_RESTRICTED` 不再由設定檔套用；shell 的值保留（既有 blocked 行為）。`CLAUDE_CODE_SAFE_MODE` 未列入，照 REQ-051 AC-051-18 生效。
- 測試清單：`tests/d145_env_blocked.rs` 補 `OMMD_RESTRICTED`（與產品清單分開寫，符合該檔註解）。
- 未改 `sa050_restricted.rs` 的斷言，未使用 `#[ignore]`。

## 退回檔條件逐條

- 修正 AC-050-05（設定檔 `env` 不啟用受限模式）：已做。
- 其他 D-145 env 行為不變：其他鍵仍照 D-145 套用；D-145 測試全部通過。
- PM 補測試「設定檔 `env` 的 `CLAUDE_CODE_SAFE_MODE=1` 照 AC-051-18 生效」：未新增重複測試，既有 `d145_env_layers.rs::settings_can_enable_safe_mode`（同一情境）已覆蓋且通過。
- 無屬於其他任務、阻塞於其他 REQ 或需等部署的項目，本次不需逐條說明未做原因。

## 驗證

- `cargo check --workspace --tests`：Finished，exit 0。
- `cargo test --workspace --no-fail-fast`：exit 0，合計 passed=4632 failed=0（日誌 `/home/ubuntu/Workspace/ommd-sandbox/swe-20262429/test.log`）。
- `sa050_restricted`：3/3 通過（含 `ac050_05_settings_env_does_not_enable_restricted`）。
- 合併 main（854bc1c2d）後無 `.rs`／Cargo 變更，測試結果沿用。

## Commits（main..HEAD）

```
6a5e70dd6 MAIN-CI-fail-791cf033a2a2: merge main
435d2a2b2 MAIN-CI-fail-791cf033a2a2: 設定檔 env 不得啟用受限模式（排除 OMMD_RESTRICTED）
```

## 驗收條件

- AC-050-05：設定檔 `env` 的 `OMMD_RESTRICTED`、`CLAUDE_CODE_RESTRICTED` 不啟用受限模式（工具清單仍含 `bash`）。
- AC-050-05 既有其他子項（環境變數、旗標優先）維持通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #815 c307e67e67a8362bf3554fce611c89b5239b3b3d（pr_merge.py）
