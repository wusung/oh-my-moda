# Backlog for oh-my-omda

**Git baseline:** dd53045

| ID | Item | Status | Priority | Work Stream | Notes |
|----|------|--------|----------|-------------|-------|
| T-001 | Agents.md multi-instance rules | Done | - | - | AGENTS.md updated with multi-instance rules |
| T-002 | Proposal for oh my moda | Done | - | - | Proposal file written at docs/requirements/proposal-oh-my-moda.md |
| T-003 | Stuck agent recovery | Done | - | - | AGENTS.md includes detection & recovery section |
| T-004 | M0 fix build (compilation error) | Done | - | lead | Fixed `agent` not mut, tool args (`function.arguments`), etc. |
| T-005 | Verify M0 (build passes, settings load) | Done | High | lead-2 | Build passes and doctest defect fixed (verified via cargo test -p oh-my-omda-skills --doc) |
| T-005-D001 | Doctest defect (from T-005) | Done | High | lead-2 | Fix doctest failures discovered during M0 verification completed (verified by test-1: cargo test -p oh-my-omda-skills --doc passed with 1 test passed, 0 failed) |
| T-006 | Git init baseline (set up repo baseline) | Done | - | lead-2 | Established clean baseline, tagged initial commit |
| T-007 | M1 tool calling (implement tool argument passing) | Redo | High | lead | Pass tool definitions to model, use `function.arguments` JSON string |
| T-008 | Lead multi-instance setup | Done | - | lead (flow line) | Configured lead-2 pane, documented multi-lead workflow |
| T-010 | Prevention rules (backup before file edits) | Done | - | lead (flow line) | Added prevention rules to AGENTS.md (backup, interrupt, check damage) |
| T-012 | SA Claude-code requirements batch 1 | Done | - | lead (flow line) | 5 REQ files delivered under docs/requirements/sa/ |
| SA-001 | Builtin tools | Done | Medium | lead | SA self-driven: study & implement per REQ-001-builtin-tools.md | Evidence: commit dd53045
| SA-002 | Permission mode | Verified | Medium | lead | SA self-driven: study & implement per REQ-002-permission-mode.md | Evidence: verification file docs/test-reports/SA-002-verification.md
| SA-003 | Slash commands | Done | Medium | lead | SA self-driven: study & implement per REQ-003-slash-commands.md (merged c5d6fc8777f79b3b828654788591d3c0f7035abd) |
| SA-004 | Hooks | Done | Medium | lead | SA self-driven: study & implement per REQ-004-hooks.md (merged 7708bec, deployed 7708bec) |
| SA-005 | MCP | Verified | Medium | lead | SA self-driven: study & implement per REQ-005-mcp.md | Evidence: verification file docs/test-reports/SA-005-verification.md
| SA-006 | Subagents | Done | Medium | lead | 重新實作完成（merged 1f0858b，supersedes 321c239 之不符實作；321c239 的 agent-prompt 保留）；deployed omd @ 0244e5f（DEPLOY PASS，2026-12-04 15:15，含 1f0858b）。證據：docs/test-reports/SA-006.md、docs/qa/SA-006.md |
| SA-007 | Skills | Done | Medium | lead | merged 42cd95f; deployed omd @ 42cd95f (DEPLOY PASS, 2026-12-04 15:09) |
| SA-008 | Memory | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-008-memory.md |
| SA-009 | Context compaction | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-009-context-compaction.md |
| SA-010 | Session resume | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-010-session-resume.md |
| SA-011 | Config layers | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-011-config-layers.md |
| SA-012 | Non-interactive | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-012-non-interactive.md |
| SA-013 | Tool allowlist | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-013-tool-allowlist.md |
| SA-014 | Custom agents | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-014-custom-agents.md |
| SA-015 | Add dir | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-015-add-dir.md |
| SA-016 | Debug | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-debug.md |
| SA-017 | Tools | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-tools.md |
| SA-018 | Verbose | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-018-verbose.md |
| SA-019 | Dangerous skip permissions | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-019-allow-dangerously-skip-permissions.md |
| SA-020 | Ax screen reader | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-020-ax-screen-reader.md |
| SA-021 | Bare | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-021-bare.md |
| SA-022 | Betas | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-022-betas.md |
| SA-023 | Brief | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-023-brief.md |
| SA-024 | Chrome | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-024-chrome.md |
| SA-025 | Cloud | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-025-cloud.md |
| SA-026 | Desktop | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-026-desktop.md |
| SA-027 | Disable slash commands | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-027-disable-slash-commands.md |
| SA-028 | Effort | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-028-effort.md |
| SA-029 | Model selection | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-029-model.md |
| SA-030 | Hooks and system prompt customization | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-030-hooks.md |
| SA-031 | Input/output format | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-031-io-format.md |
| SA-032 | Debug log file | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-032-debug-file.md |
| SA-033 | Self-hosted environment | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-033-environment.md |
| SA-034 | Maximum budget | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-034-max-budget.md |
| SA-035 | Agent specification | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-035-agent.md |
| SA-036 | Background mode | Done | Medium | lead (flow line) | 實作 --background double-fork daemon（merged 531f805；deployed e905b2d，DEPLOY PASS）；QA/測試報告見 docs/qa/SA-036.md、docs/test-reports/SA-036.md |
| SA-037 | Startup file download | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-037-file.md |
| SA-038 | Fork session | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-038-fork-session.md |
| SA-039 | Forward subagent text | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-039-forward-subagent-text.md |
| SA-040 | From PR | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-040-from-pr.md (merged 78e53cd；deployed omd @ df84a0a，2026-12-04 15:21) |
| SA-041 | IDE integration | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-041-ide.md (merged c2a4324; deployed omd @ c2a4324, DEPLOY PASS 2026-12-04 15:27)。證據：docs/test-reports/SA-041.md、docs/qa/SA-041.md |
| SA-042 | Session ID | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-042-session-id.md (merged c68eb39; deployed omd @ c68eb39, DEPLOY PASS 2026-12-04 15:43)。證據：docs/test-reports/SA-042.md、docs/qa/SA-042.md |
| SA-043 | Permission prompts | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-043-permission-prompts.md (merged d830c52; deployed omd @ d830c52, DEPLOY PASS 2026-12-04 15:37)。證據：docs/test-reports/SA-043.md、docs/qa/SA-043.md |
| SA-044 | Plugin dir | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-044-plugin-dir.md (merged 592f5dd; deployed omd @ 592f5dd, DEPLOY PASS 2026-12-04 15:48)。證據：docs/test-reports/SA-044.md、docs/qa/SA-044.md |
| SA-045 | Plugin url | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-045-plugin-url.md (merged d17438a; deployed omd @ d17438a, DEPLOY PASS 2026-12-04 15:52)。證據：docs/test-reports/SA-045.md、docs/qa/SA-045.md |
| SA-046 | Prompt suggestions | Done | Medium | lead (flow line) | REQ-046-prompt-suggestions.md。swe-64 重做：merged 97b9460（--prompt-suggestions、靜態建議清單）；deployed omd @ 97b9460（DEPLOY PASS 2026-12-04 16:20）。FR-03 部分符合（靜態清單、非上下文）；FR-046-04／AC-046-04 未實作（無互動式輸入層），QA 如實標 ❌；AC-046-03 部分符合。尚有兩份虛構報告（swe-62 版，root docs/）待使用者裁示去留 |
| SA-047 | Remote control | Pending | Medium | lead (flow line) | ⚠️ 三度失敗後由 swe-1011 修復，dffb7a0 已部署（18:03；--remote-control/--remote-control-client 可用、授權+echo 通過）；但 FR-047-03（遠端互動 agent 會話）未實作、僅 echo 骨架，REQ-047 未滿足；QA/測試報告已重寫如實揭露。維持 Pending，待補實作或使用者裁示結案 |
| SA-048 | Remote control prefix | Done | Medium | lead (flow line) | merged 74ba778；deployed omd @ 74ba778（DEPLOY PASS 2026-12-04 18:15，sha256 73f30393…）；--remote-control-session-name-prefix 已生效（<prefix><ts>-<rand8>）；自驗 135 passed；冒煙（授權連線 echo、錯誤前綴 exit 1）通過。已知未擋小缺陷：前綴驗證誤允許 ':'（與錯誤訊息 [A-Za-z0-9._-] 不一致），已指派修正 |
| SA-049 | Replay user messages | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-049-replay-user-messages.md |
| SA-050 | Restricted mode | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-050-restricted.md |
| SA-051 | Safe mode | Done | Medium | lead (flow line) | REQ-051-safe-mode.md（merged 3f95f45；deployed omd @ 3f95f45，DEPLOY PASS 2026-12-04 16:42）。證據：docs/test-reports/SA-051.md、docs/qa/SA-051.md、docs/safe-mode.md |
| SA-052 | Strict MCP config | Done | Medium | lead (flow line) | REQ-052-strict-mcp-config.md（merged 54a1b73；deployed omd @ 54a1b73，DEPLOY PASS 2026-12-04 16:54，omd --help 已見 --strict-mcp-config）。證據：docs/test-reports/SA-052.md、docs/qa/SA-052.md |
| SA-053 | Teleport | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-053-teleport.md
| SA-054 | Tmux | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-054-tmux.md
| SA-055 | Worktree | Done | Medium | lead (flow line) | REQ-055-worktree.md（merged 4b311e4＋3863cc9；deployed omd @ 3863cc9，DEPLOY PASS 2026-12-04 17:09）。`-w/--worktree [name]` 已實作；QA 如實列 6 項限制（無自動清理、固定路徑 .omd-worktrees/、同名分支不覆蓋等）。證據：docs/test-reports/SA-055.md、docs/qa/SA-055.md |
| SA-056 | Session name | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-056-session-name.md
| SA-057 | No session persistence | Done | Medium | lead (flow line) | 首次交付為錯誤功能（MCP config.completions，3118053/e26ea19，已 revert）；swe-1009 重做：1ad8503 實作 `--no-session-persistence`（FR-042-01..04）＋ `tests/session_no_persistence.rs`；重跑 130 passed / 0 failed；main=2b435a8；deployed omd @ 2b435a8（DEPLOY PASS 2026-12-04 18:10，--help 已見旗標；OMD_SESSIONS_DIR 冒煙通過）。已知限制：CLI 無 --resume/--continue，FR-042-03 以 --session-id 等效驗證 |
| SA-058 | No chrome | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-058-no-chrome.md |
| SA-059 | Version | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-059-version.md |
| SA-060 | Ultrareview | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-060-ultrareview.md |
| SA-070 | Allowed tools | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-070-allowed-tools.md |
| SA-071 | Model selection | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-013-model-selection.md |
| SA-072 | Temperature | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-014-temperature.md |
| SA-073 | Max tokens | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-015-max-tokens.md |
| SA-074 | Run loop | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-run.md |
| SA-075 | Disable slash commands | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-018-disable-slash-commands.md (merged a5cf1d2, deployed omd @ 157cf87) |
| SA-076 | JSON schema | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-019-json-schema.md |
| SA-077 | Interactive | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-020-interactive.md (merged c5d6fc8777f79b3b828654788591d3c0f7035abd) |
| SA-078 | Startup download | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-021-startup-download.md |
| SA-079 | Config | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-022-config.md |
| SA-080 | AX screen reader | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-023-ax-screen-reader.md |
| SA-081 | Fork session (resume) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-061-fork-session.md |
| SA-082 | Background session commands | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-062-background-session-commands.md |
| SA-083 | Plugin command family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-063-plugin-command.md |
| SA-084 | Auth command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-064-auth-command.md |
| SA-085 | Doctor command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-065-doctor-command.md |
| SA-086 | MCP subcommand family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-066-mcp-subcommand.md |
| SA-087 | Auto mode command family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-067-auto-mode-command.md |
| SA-088 | Import command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-068-import-command.md |
| SA-089 | Purge command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-069-purge-command.md |
| SA-090 | Setup token command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-070-setup-token-command.md |
| SA-091 | Forward subagent text (stream-json) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-071-forward-subagent-text.md |
| SA-092 | Update/upgrade command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-072-update-command.md |
| SA-093 | Sandbox | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-073-sandbox.md |
| SA-094 | Checkpointing / rewind | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-074-checkpointing-rewind.md |
| SA-095 | Output style | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-075-output-style.md |
| SA-096 | Status line | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-076-statusline.md |
| SA-097 | Vim mode | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-077-vim-mode.md |
| T-013 | SA role in agents (define SA responsibilities) | Done | Medium | lead (flow line) | Update AGENTS.md: SA self-driven, studies Claude Code, notifies PM on REQ completion |
| T-020 | Write push rules into AGENTS.md | Done | Medium | lead (flow line) → qa-1 (execution) | Document push mechanism: PM updates backlog → prompt lead/lead-2 → lead assigns/verifies → SA self-driven notifies PM → PM sorts → prompts lead; includes SA self-driven rule |
| T-015 | Stuck tab sweep | Done | - | lead (flow line) | Implemented stuck tab detection script at scripts/stuck_tab_detection.sh per AGENTS.md §7
| T-015b | Stuck tab sweep (additional) | Pending | - | lead (flow line) | Worktree T-015b-swe-9, commit b875a83 |
| Incidents | Create/maintain incidents.md | Done | Low | lead | Document stuck agent incidents under docs/coordination/incidents.md |
| Process Change | Record PM sorts backlog in AGENTS.md | Done | Medium | lead | Added note that PM is responsible for prioritizing and sorting the backlog |

## Work Stream Definitions # updated
- **lead (flow line, wD:pT)**: Process, documentation, architectural decisions, coordination.
- **lead-2 (development line, wD:p13)**: Technical implementation, milestones M1 and beyond, tooling, bug fixes.

## Prioritisation Guidance
- **High**: Blockers for M0/M1 milestones.
- **Medium**: Process improvements, setup, non‑blocking features.
- **Low**: Documentation, incident tracking, nice‑to‑have.

---
*This backlog is maintained by the PM (priority sorting) and updated as SA batches are completed. SA works self-driven on Claude Code features.*
