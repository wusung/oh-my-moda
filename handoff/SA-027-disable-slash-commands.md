**Task ID:** SA-027
**From:** SA
**To:** swe-N (assign to swe-1)
**Assignee:** swe-1
**Background:** 完成 禁用 Slash 指令 (--disable-slash-commands) 功能實作，已在 `ommd` CLI 中添加 `disable_slash_commands` 參數並在輸出中增加占位訊息。
**Scope:** 在 `crates/oh-my-moda-cli/src/main.rs` 添加 `disable_slash_commands` 引數並在 `if processed_input.trim().starts_with('/')` 的模組内作為對應輸入語言臨振，完成后的清晰輸出，非 Slash 命令處理。
**Acceptance Criteria:**
- 執行 `ommd --disable-slash-commands` 後，確定處理 `/test` 出生是純文字輸出，而不會請 SlashCommandHandler 處理
- 不會擴集其他 REQ 文件， README 中對應已符合
**Artifact Location:**
- 代碼更改： `crates/oh-my-moda-cli/src/main.rs`
- 需求文件： `docs/requirements/sa/REQ-027-disable-slash-commands.md`
**Notes:** 有其他祝曙、實驗對屬山公設置應永例，請下次合成剛同版