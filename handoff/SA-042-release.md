**Task ID:** SA-042
**From:** swe-57
**To:** platform
**Type:** release

**Main hash:** c68eb39（"SA-042: implement --session-id <uuid> option"，ff-only merged from SA-042-swe-57）

**變更摘要：**
- 新增 `--session-id <uuid>` CLI 選項（`crates/oh-my-omda-cli/src/main.rs`）
- 新增 `session` 模組（`crates/oh-my-omda-cli/src/session.rs`）：會話記錄存於 `$OMD_SESSIONS_DIR` 或 `~/.moda/sessions/<uuid>.json`；不存在則建立新會話沿用該 ID；非 UUID 格式回報驗證錯誤（exit 2）
- 新增整合測試 `crates/oh-my-omda-cli/tests/session_id.rs`（AC-042-01/02/03，3 tests PASS）
- `cargo build --workspace` PASS；`cargo test --workspace` 全綠（無 failed）

**測試報告:** /home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/test-reports/SA-042.md
**QA 報告:** /home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/qa/SA-042.md

**請執行：** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-042`

**注意：** 無資料遷移；無新增環境變數（`OMD_SESSIONS_DIR` 為選用覆寫，非必要）。
