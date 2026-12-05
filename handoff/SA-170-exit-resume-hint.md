**Task ID:** SA-170
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢新增需求文件。Claude Code 2.1.323（2026-11-12，GitHub releases API 取日）新增 `CLAUDE_CODE_RESUME_HINT_COMMAND`：本地互動 session 結束時印出 resume hint；wrapper script 設此變數為自身指令名（須符 `^\w[\w-]*$`），hint 即改印 `<name> --resume <session-id>`（原為 `claude --resume <session-id>`）；名稱不符正規式則忽略；settings `env` 區塊中的同名設定被忽略。ommd 現況：互動結束路徑僅印 `Goodbye!`，無任何 resume 提示（`crates/oh-my-moda-cli/src/main.rs` 之 EOF break 與 `/exit`、`/quit` 出口）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-170-exit-resume-hint，並裁決里程碑（SA 建議 M3 或搭車小型 parity 項；前置＝SA-010 Redo 落地——hint 指向 `--resume`，依賴 REQ-010；實作派工由 Lead 排程）。
**Acceptance Criteria:**
1. PM 將 SA-170 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-170-exit-resume-hint.md`）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-170-exit-resume-hint.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（commit 8033ece）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-170-exit-resume-hint.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-170 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與優先級
**Notes:**
- 依賴：REQ-010（SA-010 Redo 進行中）、REQ-011（settings env 判定）、REQ-012、REQ-154。
- 開放問題 5 則（OQ-1～OQ-5），CC 文件未載明處已列明，SA 傾向見各條；實作前可再裁決。
- 來源：changelog 2.1.323（2026-11-12）＋ env-vars 文件（2026-12-05 讀取），逐字引用見 REQ「Claude Code 行為（來源）」。
