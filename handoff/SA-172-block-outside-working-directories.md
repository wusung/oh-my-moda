**Task ID:** SA-172
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢（回應「繼續 study Claude Code 功能」指派）發現 CC 兩個 settings 鍵自 v2.1.257（reads）／v2.1.314（writes）起提供：`permissions.blockReadsOutsideWorkingDirectories`／`permissions.blockWritesOutsideWorkingDirectories`——在所有 permission mode（含 bypassPermissions）下，檔案工具拒絕 working directories 外的路徑；any-true-wins（repo 可開不可關）；allow 規則不穿透；settings 檔永久拒寫。ommd 現況全無 working-directory 圍欄（Read/Write/Edit/Grep/Glob 對絕對路徑無限制；`path_within` 僅用於 Bash 引數與 deny 規則，且不處理 symlink）。已寫成 REQ-172（commit faa19e4）。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-172-block-outside-working-directories，並裁決里程碑（SA 建議 M3，不插 M2；依賴 REQ-011 已交付、REQ-015 未實作但不阻塞、REQ-153 已落地）。
**Acceptance Criteria:**
1. PM 將 SA-172 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md`）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（同一 commit faa19e4；REQ-171 列里程碑欄一併修正為 PM 裁決結果）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-172 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與 OQ-1～OQ-8（特別關注 OQ-2「.claude/settings.local.json git-untracked 例外是否照抄」、OQ-3「REQ-015 優先級」、OQ-6「拒絕訊息是否逐字對齊 CC」、OQ-7「ommd 自用檔案寫入例外」）
**Notes:**
- 來源：CC settings reference（blockWrites v2.1.314／blockReads v2.1.257）、permissions 文件（working directories 定義）、changelog；2026-12-05 讀取，逐字引用見 REQ「Claude Code 行為（來源）」。
- FR-172-13（sandbox 互動）與 FR-172-12（EnterWorktree）為文件性／保留條款，不構成本 REQ 驗收項目；ommd 無 LSP／NotebookEdit／EnterWorktree 工具。
- 紅線傾向（供 PM 裁決參考）：any-true-wins 不解除；allow 不穿透；settings 檔寫入永久拒絕；canonicalize fail-closed；零新增請求／零網路 I/O；未設鍵時行為與現行逐位元一致。
- 本 REQ 僅為規格，不構成實作授權；登錄後由 Lead 排程。
