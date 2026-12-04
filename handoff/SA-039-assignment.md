*** Begin File ***
**Task ID:** SA-039
**From:** lead (wD:pT)
**To:** SA
**Assignee:** sa (wD:p18)
**Background:** 將 "Forward subagent text" 功能加入 Claude Code CLI，允許在子代理回傳文字時自動轉發至上一層代理或指定流水線。
**Scope:**
- 在 `crates/oh-my-moda-agent/src/tool/mod.rs` 加入 `forward_subagent_text` 方法，接受子代理訊息字串並依設定轉發至父代理或外部介面。
- 定義 CLI 選項 `--forward-subagent`，允許使用者在執行 `moda` 時指定接收子代理輸出之目標（例如 `--forward-subagent=reviewer`）。
- 將功能寫入 `REQ-039-forward-subagent-text.md`，說明使用方式、限制、測試案例。
- 在 CI 中加入測試 `cargo test --test forward_subagent`，驗證文字正確傳遞且不影響主流程。
**Acceptance Criteria:**
- REQ 文件 `REQ-039-forward-subagent-text.md` 完整且符合格式（標題、功能說明、FR、NFR、驗收條件、測試條件）。
- `moda --forward-subagent=<agent>` 能成功將子代理回傳文字轉發至指定代理，並在 `moda --help` 中列出說明。
- 測試 `cargo test --workspace` 以及子代理轉發測試全通。
**Artifact Location:** handoff/SA-039-assignment.md
*** End File ***