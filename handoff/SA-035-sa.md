*** Begin File ***
**Task ID:** SA-035
**From:** lead (wD:pT)
**To:** SA
**Assignee:** sa (wD:p18)
**Background:** SA-035 需求為「Agent specification」：撰寫 REQ-035-agent.md，說明新 agent 的功能、介面、配置、測試條件與驗收標準。
**Scope:**
- 於 `docs/requirements/sa/REQ-035-agent.md` 建立或更新文件，包含以下章節：功能描述、功能需求 (FR)、非功能需求 (NFR)、驗收條件、測試條件。
- 依據既有 agent 框架 (`crates/oh-my-omda-agent/`) 描述如何註冊新 tool、如何在 `moda` CLI 中啟用。
- 若需範例程式碼，新增於 `examples/agent_example.rs`，並於 CI 中加入相應測試。
**Acceptance Criteria:**
- REQ 文件格式正確，所有欄位完整。
- 文件已 commit 至 `main`，`git log -1 --format=%h` 可取得新 hash。
- 在 CI 中 `cargo test --doc` 針對新範例執行成功。
**Artifact Location:** handoff/SA-035-sa.md
*** End File ***