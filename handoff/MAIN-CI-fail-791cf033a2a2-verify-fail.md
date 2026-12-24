**Task ID:** MAIN-CI-fail-791cf033a2a2
**From:** triage（wD:pF8）
**To:** swe（推進器 fix-dispatch 開 swe 於 origin/main）
**分類：** 實作缺陷
**來源：** `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-791cf033a2a2-triage.md`（run 51681504631，commit 791cf033a2a2）

## 失敗

- `oh-my-moda-cli` 測試 `sa050_restricted::ac050_05_settings_env_does_not_enable_restricted` 失敗（`crates/oh-my-moda-cli/tests/sa050_restricted.rs:136-140`）。
- 斷言：設定檔 `env` 內的 `OMMD_RESTRICTED=1`、`CLAUDE_CODE_RESTRICTED=1` 不得啟用受限模式（工具清單仍含 `bash`）。

## 肇事

- D-145 階段 A：設定檔 `env` 區段在啟動時套用（commit `7ed3426eb`，經 PR #783 合入，merge `cb9a864fe`）。`managed`、`--settings`、使用者層的 env 合併後寫入行程環境。
- 之後 `OMMD_RESTRICTED=1` 由設定檔寫入行程環境，受限模式判定讀到它，因此啟用。
- 上次綠的 main（`d94716231`）沒有此行為；此測試在 `dcf713dc3`（SA-017）加入時是綠的。

## 規格依據

- REQ-050 AC-050-05：「寫在使用者設定的 `env` → 仍有 `bash`」（`docs/requirements/sa/REQ-050*.md:78`）。條文明確要求設定檔 env 不啟用受限模式。
- D-145 的「設定檔優先於 shell」適用於一般環境變數；受限模式的啟用條件與 AC-050-05 衝突。

## 要求

1. 讓 AC-050-05 通過：設定檔 `env` 的 `OMMD_RESTRICTED` 與 `CLAUDE_CODE_RESTRICTED` 不得影響受限模式判定。受限模式只由旗標與行程環境（shell 或啟動者）決定。實作位置由 swe 依讀碼決定（例：D-145 的 env 套用處排除這兩個鍵，或受限模式判定改讀啟動時的原始環境）。
2. 其他 D-145 的 env 行為不變：其他鍵仍照 D-145 套用；D-145 相關測試不得退步。
3. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼真實輸出摘要；`sa050_restricted` 全檔通過。
4. 開 PR：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-791cf033a2a2`。
5. 不得修改 `sa050_restricted.rs` 的斷言來讓測試通過；不得 `#[ignore]`。

## PM 確認（2026-12-25，採納）

- AC-050-05 現行意圖不變，不需 SA 修訂（依據：REQ-050 FR-050-01、R5、AC-050-05）。
- 範圍只限 `OMMD_RESTRICTED`、`CLAUDE_CODE_RESTRICTED` 兩鍵。**不得誤排除 `CLAUDE_CODE_SAFE_MODE`**：REQ-051 AC-051-18 允許設定檔 `env` 的此鍵啟用安全模式。
- 補測試：設定檔 `env` 設 `CLAUDE_CODE_SAFE_MODE=1` → 照 REQ-051 AC-051-18 生效（確認未被排除）。既有 AC-050-05 測試（兩鍵 → 仍有 `bash`）保留。

## 限制

- AC-050-05 以現行條文為準；PM 已確認不改。
- 不得讀取或印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。
