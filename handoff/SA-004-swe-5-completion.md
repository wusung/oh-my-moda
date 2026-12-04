**任務 ID:** SA-004
**從:** swe-5
**到:** Lead
**背景:** 實現了 REQ-004-hooks.md 中的 hooks。
**範圍:** 在 agentic 迴圈中添加了 session_start、pre-tool-use、post-tool-use 和 tool-error hooks 的執行。
**artefact 位置:** 修改了 crates/oh-my-moda-agent/src/loop_.rs
**注意事項:** 實作完成。測試由 test-N 或 qa-N 進行。