**Task ID:** SA-204
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-204 內建工具預設停用（沿用 Claude Code `--tools`；ommd 預設不註冊專用工具（Read/Write/Edit/Fs/Glob/Grep/WebFetch 等），僅留 `bash`＋非重疊內建（agent 家族、memory、MCP）；`--tools ""／default／名單`（語意、名稱、名單寫法與 CC 一致，二次裁決「沿用 --tools」）；settings `tools` 鍵、`--tools` ＞ settings ＞ 內建預設；預設模式 system prompt 依實際註冊工具生成（bash-first）；`OMD_DEBUG=1` 印實際 tools 清單；stream-json init `tools` 不再硬編碼；**修訂 REQ-202 FR-202-01/02 預設行為**）。
**Acceptance Criteria:** 參考 REQ-204 檔案內容（docs/requirements/sa/REQ-204-builtin-tools-off.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-204-builtin-tools-off.md
2. Edit 檔案：依 REQ-204 實作功能（主要涉及 agent.rs、loop_.rs、hook.rs、main.rs 等）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-204:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。
