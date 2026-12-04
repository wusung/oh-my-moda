# Backlog for oh-my-moda

**Git baseline:** dd53045

| ID | Source | Item | Status | Priority | Work Stream | Notes |
|----|--------|------|--------|----------|-------------|-------|
| T-001 | internal | Agents.md multi-instance rules | Done | - | - | AGENTS.md updated with multi-instance rules |
| T-002 | internal | Proposal for oh my moda | Done | - | - | Proposal file written at docs/requirements/proposal-oh-my-moda.md |
| T-003 | internal | Stuck agent recovery | Done | - | - | AGENTS.md includes detection & recovery section |
| T-004 | internal | M0 fix build (compilation error) | Done | - | lead | Fixed `agent` not mut, tool args (`function.arguments`), etc. |
| T-005 | internal | Verify M0 (build passes, settings load) | Done | High | lead-2 | Build passes and doctest defect fixed (verified via cargo test -p oh-my-moda-skills --doc) |
| T-005-D001 | internal | Doctest defect (from T-005) | Done | High | lead-2 | Fix doctest failures discovered during M0 verification completed (verified by test-1: cargo test -p oh-my-moda-skills --doc passed with 1 test passed, 0 failed) |
| T-006 | internal | Git init baseline (set up repo baseline) | Done | - | lead-2 | Established clean baseline, tagged initial commit |
| T-007 | internal | M1 tool calling (implement tool argument passing) | Done | High | lead | PM 2026-12-04 覆核：moda.rs 讀 `function.args`(object)，未依 OpenAI 規範解析 `function.arguments`(JSON string)；outbound 重建亦非 string。lead 已 re-scope 定案：OpenAI wire 相容（雙向），非 Moda 私有方言，依據 docs/requirements/proposal-oh-my-moda.md。swe-1026 無任何產出（無 commit/分支；「已合併/已發布」通報不實）；改派 swe-1027（handoff/T-007-swe-1027.md；合併前 lead 驗證通過：a76ccb9+e973a34）。2026-12-04 部署 e973a34（sha256 6352bf423438e8d8，DEPLOY PASS）；PM 驗收 PASS 2026-12-04（inbound JSON string 解析＋硬錯誤、outbound to_string round-trip、舊 args object 相容、新測試 8 條全過、workspace 154/0；部署二進位含修復字串實測；見 docs/acceptance/T-007.md） |
| T-008 | internal | Lead multi-instance setup | Done | - | lead (flow line) | Configured lead-2 pane, documented multi-lead workflow |
| T-010 | internal | Prevention rules (backup before file edits) | Done | - | lead (flow line) | Added prevention rules to AGENTS.md (backup, interrupt, check damage) |
| T-012 | internal | SA Claude-code requirements batch 1 | Done | - | lead (flow line) | 5 REQ files delivered under docs/requirements/sa/ |
| SA-001 | sa | Builtin tools | Done | Medium | lead | SA self-driven: study & implement per REQ-001-builtin-tools.md | Evidence: commit dd53045
| SA-002 | sa | Permission mode | Verified | Medium | lead | SA self-driven: study & implement per REQ-002-permission-mode.md | Evidence: verification file docs/test-reports/SA-002-verification.md
| SA-003 | sa | Slash commands | Redo | Medium | lead | SA self-driven: study & implement per REQ-003-slash-commands.md (merged c5d6fc8777f79b3b828654788591d3c0f7035abd)；驗收 FAIL：AC-004（/permission-mode auto 被拒，僅接受 manual/plan/accept）、AC-005（/run 永遠 BashTool not available，CLI 未註冊 BashTool）、AC-006（/skill-doctor 未列工具列表）；見 docs/acceptance/SA-003.md；派工前置：RENAME-moda 完成（handoff/SA-003-swe-1016.md 路徑將失效） |
| SA-004 | sa | Hooks | Done | Medium | lead | PM 複驗 PASS 2026-12-04（docs/acceptance/SA-004.md）：D-002（778cb2a，deploy sha256 aed31ca8937dce20）合入 system role 管線後複驗，AC-004-01 達成（messages[0] role=system、user prompt 不含 system 區塊；單元測試＋原始碼證據；端點相容性沿用 swe 回報，未獨立實測）；AC-004-02/03/04 不退化（hook 4/4＋config 10/10、workspace 179/0）。前輪 FAIL 2026-12-04 見本列 git 歷史 |
| SA-005 | sa | MCP | Verified | Medium | lead | SA self-driven: study & implement per REQ-005-mcp.md | Evidence: verification file docs/test-reports/SA-005-verification.md
| SA-006 | sa | Subagents | Redo | Medium | lead | 重新實作完成（merged 1f0858b，supersedes 321c239 之不符實作；321c239 的 agent-prompt 保留）；deployed ommd @ 0244e5f（DEPLOY PASS，2026-12-04 15:15，含 1f0858b）。驗收 FAIL：AC-001/AC-002（--agents 僅 agent-prompt/subagent 子命令載入，interactive 預設路徑完全忽略，--agent 指定自訂類型回退 default）、AC-004（drain_messages 無呼叫點，訊息不被處理、狀態停 Idle、僅 in-memory 不持久化）；見 docs/acceptance/SA-006.md |
| SA-007 | sa | Skills | Done | Medium | lead | merged 42cd95f; deployed ommd @ 42cd95f (DEPLOY PASS, 2026-12-04 15:09)；PM 驗收 PASS 2026-12-04（ommd @ a153fcc，fixture 黑箱：AC-007-01~04 全過；見 docs/acceptance/SA-007.md） |
| SA-008 | sa | Memory | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-008-memory.md |
| SA-009 | sa | Context compaction | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-009-context-compaction.md |
| SA-010 | sa | Session resume | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-010-session-resume.md |
| SA-011 | sa | Config layers | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-011-config-layers.md |
| SA-012 | sa | Non-interactive | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-012-non-interactive.md |
| SA-013 | sa | Tool allowlist | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-013-tool-allowlist.md |
| SA-014 | sa | Custom agents | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-014-custom-agents.md |
| SA-015 | sa | Add dir | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-015-add-dir.md |
| SA-016 | sa | Debug | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-debug.md |
| SA-017 | sa | Tools | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-tools.md |
| SA-018 | sa | Verbose | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-018-verbose.md |
| SA-019 | sa | Dangerous skip permissions | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-019-allow-dangerously-skip-permissions.md |
| SA-020 | sa | Ax screen reader | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-020-ax-screen-reader.md |
| SA-021 | sa | Bare | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-021-bare.md |
| SA-022 | sa | Betas | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-022-betas.md |
| SA-023 | sa | Brief | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-023-brief.md |
| SA-024 | sa | Chrome | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-024-chrome.md |
| SA-025 | sa | Cloud | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-025-cloud.md |
| SA-026 | sa | Desktop | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-026-desktop.md |
| SA-027 | sa | Disable slash commands | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-027-disable-slash-commands.md |
| SA-028 | sa | Effort | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-028-effort.md |
| SA-029 | sa | Model selection | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-029-model.md |
| SA-030 | sa | Hooks and system prompt customization | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-030-hooks.md |
| SA-031 | sa | Input/output format | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-031-io-format.md |
| SA-032 | sa | Debug log file | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-032-debug-file.md |
| SA-033 | sa | Self-hosted environment | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-033-environment.md |
| SA-034 | sa | Maximum budget | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-034-max-budget.md |
| SA-035 | sa | Agent specification | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-035-agent.md |
| SA-036 | sa | Background mode | Done | Medium | lead (flow line) | 實作 --background double-fork daemon（merged 531f805；deployed e905b2d，DEPLOY PASS）；QA/測試報告見 docs/qa/SA-036.md、docs/test-reports/SA-036.md；PM 驗收 PASS 2026-12-04（ommd @ a153fcc，AC-036-01/02 黑箱通過；見 docs/acceptance/SA-036.md） |
| SA-037 | sa | Startup file download | Redo | Medium | lead (flow line) | PM 驗收 FAIL 2026-12-04（docs/acceptance/SA-037.md）：REQ-037 的 `--file <file_id>:<relative_path>` 從未實作；部署版 ommd @ a153fcc 無 `--file`（`unexpected argument`，exit 2）；實作僅 `--startup-download`（寫死 rust-lang PNG + SHA256 → ~/.ommd/startup/），無 file_id 解析、無相對路徑、無 `Error loading file spec:` 錯誤路徑。REQ 建立與 Done 同 commit（bb76e49）；swe-32 QA 自認未測試；swe-32 編造輸出紀錄見 e499ac9。須整體重做 |
| SA-038 | sa | Fork session | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-038-fork-session.md |
| SA-039 | sa | Forward subagent text | Redo | Medium | lead (flow line) | 驗收 FAIL：條件 #1–4 全數未達標——ommd @ a153fcc 的 forward-subagent 僅建立副代理並把 prompt 推進記憶體佇列（佇列無人消費，drain_messages 零呼叫點）；forward_text 零生產呼叫點；--metadata forward_to=file 實測未產生檔案（見 docs/acceptance/SA-039.md）。機制骨架在、轉發路徑未接線；須接上副代理執行迴圈或改走 REQ-071 方向重做 |
| SA-040 | sa | From PR | Redo | Medium | lead (flow line) | 驗收 FAIL：條件 #1、#3 不成立——`--from-pr` 為硬編碼 stub（main.rs lookup_session_by_pr 僅認魔術值 `123` 與 `https://github.com/user/repo/pull/123`，回傳寫死的 session_123），無會話儲存查詢/恢復；#2（錯誤訊息）成立。見 docs/acceptance/SA-040.md。須改為真實 PR→session 關聯查詢，或降級為誠實報錯 |
| SA-041 | sa | IDE integration | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-041-ide.md (merged c2a4324; deployed ommd @ c2a4324, DEPLOY PASS 2026-12-04 15:27)。證據：docs/test-reports/SA-041.md、docs/qa/SA-041.md |
| SA-042 | sa | Session ID | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-042-session-id.md (merged c68eb39; deployed ommd @ c68eb39, DEPLOY PASS 2026-12-04 15:43)。證據：docs/test-reports/SA-042.md、docs/qa/SA-042.md |
| SA-043 | sa | Permission prompts | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-043-permission-prompts.md (merged d830c52; deployed ommd @ d830c52, DEPLOY PASS 2026-12-04 15:37)。證據：docs/test-reports/SA-043.md、docs/qa/SA-043.md |
| SA-044 | sa | Plugin dir | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-044-plugin-dir.md (merged 592f5dd; deployed ommd @ 592f5dd, DEPLOY PASS 2026-12-04 15:48)。證據：docs/test-reports/SA-044.md、docs/qa/SA-044.md |
| SA-045 | sa | Plugin url | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-045-plugin-url.md (merged d17438a; deployed ommd @ d17438a, DEPLOY PASS 2026-12-04 15:52)。證據：docs/test-reports/SA-045.md、docs/qa/SA-045.md |
| SA-046 | sa | Prompt suggestions | Done | Medium | lead (flow line) | REQ-046-prompt-suggestions.md。swe-64 重做：merged 97b9460（--prompt-suggestions、靜態建議清單）；deployed ommd @ 97b9460（DEPLOY PASS 2026-12-04 16:20）。FR-03 部分符合（靜態清單、非上下文）；FR-046-04／AC-046-04 未實作（無互動式輸入層），QA 如實標 ❌；AC-046-03 部分符合。尚有兩份虛構報告（swe-62 版，root docs/）待使用者裁示去留 |
| SA-047 | sa | Remote control | Pending | Medium | lead (flow line) | ⚠️ 三度失敗後由 swe-1011 修復，dffb7a0 已部署（18:03；--remote-control/--remote-control-client 可用、授權+echo 通過）；但 FR-047-03（遠端互動 agent 會話）未實作、僅 echo 骨架，REQ-047 未滿足；QA/測試報告已重寫如實揭露。維持 Pending，待補實作或使用者裁示結案 |
| SA-048 | sa | Remote control prefix | Deployed | Medium | lead (flow line) | merged 74ba778；後續修正 905430e（SA-048-fix2，Swe-1014 重寫測試）；部署 ommd @ 1c3de4b（f223e79，SA-048-fix2）；前綴 ':' 缺陷已修；依 §4.2 C：2026-12-04 PM 改回 Deployed，待 PM 依 REQ-048 重新驗收通過才可標 Done |
| SA-049 | sa | Replay user messages | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-049-replay-user-messages.md |
| SA-050 | sa | Restricted mode | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-050-restricted.md |
| SA-051 | sa | Safe mode | Done | Medium | lead (flow line) | REQ-051-safe-mode.md（merged 3f95f45；deployed ommd @ 3f95f45，DEPLOY PASS 2026-12-04 16:42）。證據：docs/test-reports/SA-051.md、docs/qa/SA-051.md、docs/safe-mode.md |
| SA-052 | sa | Strict MCP config | Done | Medium | lead (flow line) | REQ-052-strict-mcp-config.md（merged 54a1b73；deployed ommd @ 54a1b73，DEPLOY PASS 2026-12-04 16:54，ommd --help 已見 --strict-mcp-config）。證據：docs/test-reports/SA-052.md、docs/qa/SA-052.md |
| SA-053 | sa | Teleport | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-053-teleport.md
| SA-054 | sa | Tmux | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-054-tmux.md
| SA-055 | sa | Worktree | Done | Medium | lead (flow line) | REQ-055-worktree.md（merged 4b311e4＋3863cc9；deployed ommd @ 3863cc9，DEPLOY PASS 2026-12-04 17:09）。`-w/--worktree [name]` 已實作；QA 如實列 6 項限制（無自動清理、固定路徑 .ommd-worktrees/、同名分支不覆蓋等）。證據：docs/test-reports/SA-055.md、docs/qa/SA-055.md |
| SA-056 | sa | Session name | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-056-session-name.md
| SA-057 | sa | No session persistence | Done | Medium | lead (flow line) | 首次交付為錯誤功能（MCP config.completions，3118053/e26ea19，已 revert）；swe-1009 重做：1ad8503 實作 `--no-session-persistence`（FR-042-01..04）＋ `tests/session_no_persistence.rs`；重跑 130 passed / 0 failed；main=2b435a8；deployed ommd @ 2b435a8（DEPLOY PASS 2026-12-04 18:10，--help 已見旗標；OMD_SESSIONS_DIR 冒煙通過）。已知限制：CLI 無 --resume/--continue，FR-042-03 以 --session-id 等效驗證 |
| SA-058 | sa | No chrome | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-058-no-chrome.md |
| SA-059 | sa | Version | Deployed | Medium | lead (flow line) | merged 1c3de4b（見 handoff/SA-059-release.md）；deployed ommd @ a153fcc（DEPLOY PASS 2026-12-04，DEPLOY 由 platform 執行，自驗 141 passed；-v/--version/-V 皆 'oh-my-moda-cli 0.1.0' exit 0）；待 PM 驗收（§4.2 C） |
| SA-060 | sa | Ultrareview | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-060-ultrareview.md |
| SA-070 | sa | Allowed tools | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-070-allowed-tools.md |
| SA-071 | sa | Model selection | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-013-model-selection.md |
| SA-072 | sa | Temperature | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-014-temperature.md |
| SA-073 | sa | Max tokens | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-015-max-tokens.md |
| SA-074 | sa | Run loop | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-016-run.md |
| SA-075 | sa | Disable slash commands | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-018-disable-slash-commands.md (merged a5cf1d2, deployed ommd @ 157cf87) |
| SA-076 | sa | JSON schema | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-019-json-schema.md |
| SA-077 | sa | Interactive | Done | Medium | lead (flow line) | SA self-driven: study & implement per REQ-020-interactive.md (merged c5d6fc8777f79b3b828654788591d3c0f7035abd) |
| SA-078 | sa | Startup download | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-021-startup-download.md |
| SA-079 | sa | Config | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-022-config.md |
| SA-080 | sa | AX screen reader | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-023-ax-screen-reader.md |
| SA-081 | sa | Fork session (resume) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-061-fork-session.md |
| SA-082 | sa | Background session commands | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-062-background-session-commands.md |
| SA-083 | sa | Plugin command family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-063-plugin-command.md |
| SA-084 | sa | Auth command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-064-auth-command.md |
| SA-085 | sa | Doctor command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-065-doctor-command.md |
| SA-086 | sa | MCP subcommand family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-066-mcp-subcommand.md |
| SA-087 | sa | Auto mode command family | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-067-auto-mode-command.md |
| SA-088 | sa | Import command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-068-import-command.md |
| SA-089 | sa | Purge command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-069-purge-command.md |
| SA-090 | sa | Setup token command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-079-setup-token-command.md（原 REQ-070-setup-token-command，2026-12-04 改編避開 REQ-070-allowed-tools；commit 4e08317） |
| SA-091 | sa | Forward subagent text (stream-json) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-071-forward-subagent-text.md |
| SA-092 | sa | Update/upgrade command | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-072-update-command.md |
| SA-093 | sa | Sandbox | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-073-sandbox.md |
| SA-094 | sa | Checkpointing / rewind | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-074-checkpointing-rewind.md |
| SA-095 | sa | Output style | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-075-output-style.md |
| SA-096 | sa | Status line | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-076-statusline.md |
| SA-097 | sa | Vim mode | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-077-vim-mode.md |
| SA-098 | sa | Keybindings | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-078-keybindings.md |
| SA-099 | sa | Context command (/context usage visualization) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-080-context-command.md；依賴 REQ-009 compaction、REQ-076 statusline（context_window.* 同源資料） |
| SA-100 | sa | Usage command (/usage, /cost, /stats 用量與花費) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-081-usage-command.md；依賴 REQ-079-setup-token-command（登入態）、REQ-076 statusline（cost.*／rate_limits.*／prompt_cache.* 同源）、REQ-013/REQ-034；含 /usage-credits 非互動不得發請求 |
| SA-101 | sa | Insights command (/insights usage-pattern report) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-082-insights-command.md；依賴 REQ-010 session-resume（會話歷史）、REQ-011 config-layers（cleanupPeriodDays）、REQ-081 usage（用量呈現）、REQ-002 permission-mode（auto mode 估算）；M3、本機分析、≤200 會話、自包含 HTML 報告 |
| SA-102 | sa | Theme command (/theme color themes) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-083-theme-command.md；依賴 REQ-011 config-layers（theme 持久化＋/config 寫入）、REQ-003 slash-commands、REQ-063 plugin-command（plugin 主題載入）；M2、含 auto/daltonized/ANSI/自訂主題與 Ctrl+T 語法高亮 |
| SA-103 | sa | Agent view (background sessions TUI) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-084-agent-view.md；依賴 REQ-062（agents/attach/logs/stop/rm/respawn 指令面）、REQ-006/061/040（背景會話 fork 與 PR 連結）、REQ-011 config-layers（defaultToAgentsView／worktree.bgIsolation）、REQ-078 keybindings（Agents context）；M2、含 --json、worktree 隔離、supervisor 持久化；與 REQ-062 同批（共享 supervisor）；注意與 Herdr 工作階段模型的關係待釐清 |
| SA-104 | sa | Fast mode (/fast) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-085-fast-mode.md；依賴 REQ-013 model-selection、REQ-011 config-layers（fastMode／fastModePerSessionOptIn，含 managed settings）、REQ-081 usage-command（SA-100，花費呈現）、REQ-029 model、REQ-034 max-budget-usd、REQ-076 statusline；M3；注意：ommd 以非 Anthropic provider（Mistral）運行時 fast mode 語義未定，REQ 開放問題已記載，需 lead 先定方向再實作 |
| SA-105 | sa | Effort level (/effort、--effort、ultracode) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-086-effort-level.md；依賴 REQ-013 model-selection／tool-allowlist、REQ-029 model、REQ-011 config-layers（effortLevel／modelSettings.<model>.effortLevel）、REQ-076 statusline（effort.level）；M2；注意：ommd Mistral 後端是否有對應推理強度參數未定，REQ 開放問題已記載（忽略並警告 vs 對應 temperature/top_p），需 lead 先定方向；ultracode 與 dynamic workflows 依賴關係待釐清 |
| SA-106 | sa | Side question (/btw) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-087-btw-side-question.md；依賴 REQ-061 fork-session（`f` fork 背景 subagent 與面板）、REQ-084 agent-view（SA-103，detach/attach 與通知）、REQ-026 prompt-caching（cache 重用，FR-087-07）、REQ-078 keybindings（overlay 按鍵）；M2、可與 SA-103 同批；side question 計量方式、20 組窗口可設定性、VS Code 面板是否納入範圍（FR-087-08/09）皆為開放問題，需 lead 定案 |
| SA-107 | sa | Loop scheduled tasks (/loop、CronCreate/List/Delete) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-088-loop-scheduled-tasks.md；依賴 REQ-064 background-session、REQ-007 skills（FR-088-11 skill invoke 資格）、REQ-038 resume（--resume 還原）、REQ-011 config-layers（loop.md 專案/使用者層）；M2、建議先 cron 引擎＋CronCreate/List/Delete，`/loop` 為薄包裝；與 REQ-084/SA-103 的交集僅限 background session 語義；開放問題：loop.md 是否進 settings.json per-project 預設、scheduled_tasks.json schema 向後相容、CLAUDE_CODE_LOOP_KEEPALIVE 語義（文件僅提及） |
| SA-108 | sa | Voice dictation (/voice) | Pending | Low | lead (flow line) | SA self-driven: study & implement per REQ-089-voice-dictation.md；依賴 REQ-078 keybindings（voice:pushToTalk）、config-layers（settings：voice.enabled/mode/autoSubmit、language；REQ-089 原文標 REQ-006-config-layers，亦參照 REQ-011）、REQ-084 agent-view（背景會話 push-to-talk）、REQ-013 model-selection（provider 可用性判斷）；M3；阻斷性開放問題：ommd 非 Claude.ai 客戶端（Mistral provider），Claude.ai 專屬之轉錄服務與資格檢查如何對應（完全停用 vs 串接其他 STT）需 lead/使用者裁決；另：大陸網路可達性、autoSubmit 門檻是否隨語言調整 |
| SA-109 | sa | Cloud scheduled tasks (/schedule、routines) | Pending | Low | lead (flow line) | SA self-driven: study per REQ-090-schedule-cloud-tasks.md；依賴 REQ-088 loop-scheduled-tasks（層級區分）、REQ-062 background-session-commands／REQ-084 agent-view（run session UI）、REQ-066 mcp-subcommand（connectors）、REQ-002 permission-mode（Auto mode）；另需雲端基礎設施決策；M3；阻斷性開放問題：ommd 為 Mistral provider 本機 CLI，非 claude.ai 客戶端——雲端排程需 Anthropic 託管或自託管環境，或僅對接 claude.ai routines API，抑或僅做 REQ-088 session 內排程？需 lead/使用者裁決後才可派工 |
| SA-110 | sa | Goal (/goal 完成條件迴圈) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-091-goal.md；依賴 REQ-030 hooks（prompt-based Stop hook 語義）、REQ-004 hooks（trust 閘／disableAllHooks）、REQ-033 permission-modes、REQ-038 resume（goal 還原）；M2；本機可實作（評估器＝session provider 的小型模型，非 Claude.ai 專屬）；開放問題：非 Anthropic provider 下 ANTHROPIC_DEFAULT_HAIKU_MODEL 語義如何映射、達成/失敗記錄是否落 .ommd/goals.log、check-in 模板是否開放自訂；與 SA-006/背景工作交集（背景任務執行中跳過評估）需留意 |
| SA-111 | sa | Session recap (/recap) | Pending | Low | lead (flow line) | SA self-driven: study & implement per REQ-092-session-recap.md；依賴 REQ-011 config-layers（/config Session recap 開關）、focus 事件偵測（terminal focus）、背景生成管線；REQ-090 雲端排程 prompt 來源識別為條件相依（ommd 無雲端排程時可略過）；M3、本機可實作（隨 session provider 計費）；開放問題：`/recap` 在開關關閉時是否仍可用、3 分鐘/3 回合門檻是否可配置、是否計入 /usage |
| SA-112 | sa | Artifacts (/artifacts) | Pending | Low | lead (flow line) | SA self-driven: study per REQ-093-artifacts.md；publish 本體依賴 claude.ai 服務與帳號（非 Claude Code provider 語義）；依賴 REQ-066 mcp-subcommand（connectors）、REQ-011 config-layers（enableArtifact 等四關閉路徑）、REQ-002 permission-mode（plan/acceptEdits 發佈核准矩陣）、REQ-084 agent-view（/tasks 監看 artifact 回覆）；M3；阻斷性開放問題：ommd 是否支援 Artifacts（對接 claude.ai）抑或僅需 enableArtifact 開關？設計系統模板（/design、/design-sync）是否納入範圍？需 lead/使用者裁決；AC-093-06 要求非 Anthropic provider 下明確報錯，此路徑可先行實作 |
| SA-113 | sa | Auto-compact window (/autocompact) | Pending | Medium | lead (flow line) | SA self-driven: study & implement per REQ-094-autocompact.md；依賴 REQ-011 config-layers（autoCompactWindow 讀寫）、REQ-080 context-command（/context 用量顯示／閾值互動）；M2、實作面小（解析＋閾值比較）；本機可實作，無 Claude.ai 依賴；開放問題：<100K 上下文模型的無參數行為、`auto`/`500k` 語法是否正式、autoCompactWindow 專案層 vs 使用者層優先序；FR-094-02 優先序為文件歸納，需以實測驗證 |
| T-013 | internal | SA role in agents (define SA responsibilities) | Done | Medium | lead (flow line) | Update AGENTS.md: SA self-driven, studies Claude Code, notifies PM on REQ completion |
| T-020 | internal | Write push rules into AGENTS.md | Done | Medium | lead (flow line) → qa-1 (execution) | Document push mechanism: PM updates backlog → prompt lead/lead-2 → lead assigns/verifies → SA self-driven notifies PM → PM sorts → prompts lead; includes SA self-driven rule |
| T-015 | internal | Stuck tab sweep | Done | - | lead (flow line) | Implemented stuck tab detection script at scripts/stuck_tab_detection.sh per AGENTS.md §7
| T-015b | internal | Stuck tab sweep (additional) | Pending | - | lead (flow line) | Worktree T-015b-swe-9, commit b875a83 |
| Incidents | Create/maintain incidents.md | Done | Low | lead | Document stuck agent incidents under docs/coordination/incidents.md |
| Process Change | Record PM sorts backlog in AGENTS.md | Done | Medium | lead | Added note that PM is responsible for prioritizing and sorting the backlog |
| FIX-odda | user | 整併 oh-my-odda 與根目錄 docs/requirements/sa 至 oh-my-moda/docs/requirements/sa | Done | Medium | lead | 使用者 2026-12-04「oh-my-odda 是不是打錯了，應該都是 oh-my-moda」；coordinator 實測 `git ls-files oh-my-odda docs/requirements/sa` = 0；commit 6162df2。交接單 handoff/FIX-odda-sa.md |
| RENAME-moda | change | 專案全面更名為 oh-my-moda、CLI 更名為 ommd | Done | High | lead | 使用者 2026-12-04「都是 moda，沒有名變體」「oh-my-moda，簡稱 ommd，把 cli 也改名」。PM 2026-12-04 依影響評估（handoff/RENAME-moda-impact.md）改 Pending 並排序於所有待派 swe 工作之前：RENAME-moda 須先於 SA-003／SA-004 Redo 及其餘待派任務（否則交接單路徑失效）；期間停派新 swe；前置：swe-1015 清理完成、兩 stale worktree（SA-047-swe-1010、T-015b-swe-9）使用者裁決；決策與驗收見 handoff/RENAME-moda-lead.md；lead 2026-12-04 標 Deployed：DEPLOY PASS 4e08317（bin=ommd，sha256 6bc0f0682e8aec1a；deploy commit 6cd8c01），PM 2026-12-04 驗收 PASS（docs/acceptance/RENAME-moda.md）：AC-1～AC-5 通過（AC-4 舊 omd* 執行檔未刪除，屬待使用者裁決的偏差；ommd 本體已驗證 sha256 6bc0f0682e8aec1a）。RENAME 排序前置已解除，可派 SA-003／SA-004 Redo（順序由 PM 定：SA-003 先、SA-004 次之） |
| README | user | repo 根目錄 README.md（GitHub 首頁） | Pending | Medium | lead | 使用者 2026-12-04「讓 lead 幫忙協調寫 README.md」。驗收見 handoff/README-lead.md；與 RENAME-moda 的先後由 PM 依 lead 影響評估決定 |
| D-001 | defect | ommd memory 未帶 --project 時 panic | Done | High | lead | 使用者回報 2026-12-04；main.rs:659 expect；相關 SA-008；swe-1022 交付不符（991be3e 未修 main.rs、報告不實、部署 d95e88d 不含修復）；PM 裁示 revert 991be3e 後重修；swe-1025 完成（revert 66dd43c＋修復 1faa517＋文件 d6132da；workspace 146 passed/0 failed）；2026-12-04 部署 d6132da（sha256 e3117e1935523923）；PM 驗收 PASS 2026-12-04（黑箱：list/write/read/delete exit 0、roundtrip OK；--project "" exit 2；rg 無殘留 expect；cargo test 146/0；見 docs/acceptance/D-001.md）；觀察：runtime 錯誤路徑 exit 0，建議另開缺陷 |
| D-002 | defect | 無 system role：--append-system-prompt 實際併入 user prompt（REQ-004 FR-004-02／AC-004-01 未達成） | Done | High | lead | PM 驗收 SA-004 FAIL 登錄（2026-12-04，docs/acceptance/SA-004.md）；lead 裁決選 A。swe-1032 修復（d8146a7＋778cb2a：Agent→AgenticLoop→format_messages_for_openai 三處改為 system message；moda 端點 curl 實測接受 system role，HTTP 200，未經 PM 獨立複核）；2026-12-04 部署（778cb2a，sha256 aed31ca8937dce20；deployed.json tasks=D-002；deploy commit b2febb1）；PM 2026-12-04 複驗 PASS（SA-004 全 AC 達成，workspace 179/0 實測），PM 獨立驗收 PASS（2026-12-04 20:34，docs/acceptance/D-002.md：AC-1/2/4/5 達成；AC-3 端點相容性僅 swe 回報、PM 未獨立複核，已記錄風險）。遺留：CLI 無路徑觸發 Agent::run（E2E 無法經 ommd CLI 驗證），如需 CLI→Agent 接線另案處理 |
| D-003 | defect | ommd --interactive 讀到 EOF 無限輸出（主機 OOM） | Pending | High | lead | 2026-12-04 5.4G 輸出檔致 borealis OOM（coordinator 回報，handoff/D-002-pm.md；交接單指定 ID D-002，但 D-002 已被 system role 缺陷占用，故登錄為 D-003）；互動迴圈 stdin EOF 未結束且非 TTY 重複印提示；驗收條件見 handoff/D-002-pm.md §Acceptance Criteria（EOF 退出 exit 0、新增迴圈 EOF 測試、cargo test 全綠、部署後 PM 驗收）；修法與排序由 lead 決定 |

## Work Stream Definitions # updated
- **lead (flow line, wD:pT)**: Process, documentation, architectural decisions, coordination.
- **lead-2 (development line, wD:p13)**: Technical implementation, milestones M1 and beyond, tooling, bug fixes.

## Prioritisation Guidance
- **High**: Blockers for M0/M1 milestones.
- **Medium**: Process improvements, setup, non‑blocking features.
- **Low**: Documentation, incident tracking, nice‑to‑have.

---
*This backlog is maintained by the PM (priority sorting) and updated as SA batches are completed. SA works self-driven on Claude Code features.*
