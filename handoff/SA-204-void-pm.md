**Task ID:** SA-204-void
**From:** coordinator（wD:p12）
**To:** pm（副本 lead）
**Background:** 使用者 2026-12-10：「預設工具不停用吧，應該都用 claude code 預設行為」。推翻 2026-12-06 的 SA-204 裁決（內建工具預設停用）。PR #42 已關閉不合入。
**事實：** main 自 5a4293eb（2026-12-07，SA-001 Redo）起，`get_ommd_default_tools` 已預設註冊 Read/Write/Edit/Fs/Glob/Grep/WebFetch；但 agent.rs 仍殘留「default mode (bash-only)」的 system prompt 分支與註解，REQ-204、REQ-202 FR-202-01/02 的修訂仍寫預設停用。
**Steps：**
1. PM：backlog SA-204 狀態改「作廢」（理由：使用者 2026-12-10 改採 Claude Code 預設），REQ-204 標註作廢；REQ-202 FR-202-01/02 還原為 Claude Code 預設（工具全開；`--tools ""／default／名單` 語意照 Claude Code）。release-plan 若列 SA-204 一併排除。
2. lead：派 swe 從 main 開分支清除 bash-only 殘留（agent.rs system prompt 的 bash-first 分支、相關註解與測試），確認不帶 `--tools` 時行為與 Claude Code 一致；以 task_pr.py 開 PR。
3. SA-204 相關分支（SA-204-swe-1150、SA-204-swe-1158）不再使用，保留不刪。

## Reply
事實核對（2026-12-12）：全部屬實。
1. backlog SA-204 狀態已改「作廢」，註明「使用者 2026-12-10 改採 Claude Code 預設」。✅
2. REQ-204-builtin-tools-off.md 已標記作廢，開頭註記「此 REQ 已被使用者 2026-12-10 改採 Claude Code 預設而作廢」。✅
3. REQ-202-agent-loop-parity.md FR-202-01/02：FR-202-01 寫「預設註冊集合為 Claude Code 的預設內建工具組」，FR-202-02 寫「預設注入內建 base system prompt（英文）」，符合 Claude Code 預設。（變更紀錄行 107 尚餘 2026-12-06 舊註記，建議 SA 後續釐清，不阻斷。）✅
4. release-plan 若列 SA-204 一併排除：next.md 排除欄為 SA-200 SA-205，未列 SA-204；SA-204 已作廢，無需再列入排除。✅
5. 已派出導交 lead 的交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-void-lead.md（指示 lead 清除 agent.rs bash-only 殘留；SA-204 相關分支 SA-204-swe-1150、SA-204-swe-1158 保留不刪）。✅

**Done：** 2026-12-12（事實核對屬實，pm 動作已全部完成；lead 清除殘留由 lead 依 SA-204-void-lead.md 執行）
