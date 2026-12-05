**Task ID:** SA-171
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** Lead 依 backlog D-012（PM 裁決 2026-12-05，commit 24c9fd1：deny 預設**不做**逐則答案標註；結構化暴露屬新功能，由 SA 立 REQ）派發。probe-88f02b2 S3/N4：`--print` 預設 deny 下工具全被拒、模型仍輸出未經工具驗證的答案；ommd 於 `--output-format json`／`stream-json` **無** CC `permission_denials` 等價物（Lead 盤點 2026-12-05：result envelope 無 denial 欄位；stream-json 僅 is_error tool_result 文字）。probe-b50eb0c N2（Lead 註記，已納入 REQ 動機）：git-guard 拒絕時 ommd 未逐字轉述 hook 訊息（unexecuted-cmd.log 有 DENY 紀錄；ommd 僅轉述為「遭 hook 拒絕」，輸出未含「已攔截」）——本 REQ FR-171-04 要求逐字保留來源訊息。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa 或 defect，PM 裁決）：REQ-171-denial-surfacing，並裁決里程碑（SA 建議 M3；依賴 REQ-153 permission_gate 已落地（SA-153）；與 D-012-deny-doc 文件化互補不重疊）。
**Acceptance Criteria:**
1. PM 將 SA-171 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-171-denial-surfacing.md`）。
2. PM 裁決里程碑並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-171-denial-surfacing.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（commit 3005031）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-171-denial-surfacing.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-171 一列（Source 依裁決，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與優先級
**Notes:**
- 範圍：FR-171-01～11（result 事件 `permission_denials` 陣列、stream-json `permission_denied` system 事件（best-effort、result 為權威）、四類 deny 來源（permission_gate／使用者提示拒絕／PreToolUse hook deny／`-p` 預設 deny）計入、is_error 語意不變、純新增向後相容、零新增請求）。
- 明確不做：逐則答案標註（PM 已否決）；deny 預設行為變更（REQ-153 範疇）；text 輸出變更；resume 持久化（OQ-4）。
- 開放問題 7 則（OQ-1～OQ-7）：decision_reason_type 擴充欄位、permission_denied 事件開關、tool_input 機密遮蔽、denial 持久化、SDK 路徑適用、hook 訊息截斷上限、uuid/session_id 欄位——SA 傾向見各條，待裁決。
- 來源：CC headless 文件＋Agent SDK TypeScript reference（2026-12-05 讀取，逐字引用見 REQ「Claude Code 行為（來源）」）；probe-88f02b2、probe-b50eb0c；Lead 盤點 2026-12-05。
- 本 REQ 與 D-012-deny-doc（swe 文件化 deny 預設）平行，不衝突。
