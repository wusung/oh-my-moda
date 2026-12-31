**Task ID:** SA-187（第 3 段：逾時）
**From:** lead　**To:** triage

# 寫 `askUserQuestionTimeout` 的派工單

- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-187-askuserquestion.md` 的 FR-187-04、05、06、AC-187-03（2027-01-01 已依 CC 實測修訂）與末節實測。
- 執行者預定 swe-20262775，在第 2 段（分支 `SA-187-seg2-swe-20262775`）合入後開工；第 2 段已改成由 `tool/ask_user_question.rs` 在提問卡關閉時印摘要，請以該分支核對。
- 要寫清楚：逾時結束時畫面印什麼摘要、結果文字、已選未送出的處理；倒數重設與 focus-in 暫停；設定來源（user、`--settings` 生效，project、local 忽略，無效值視同未設）；managed 值與 D-414、D-417 的關係；screen reader 模式；等待期間的 Esc 與 Ctrl+C 不受影響。
- 每個「不逾時」的測試都要有只差一個條件的「會逾時」對照，測試用縮短的時限，不可真的等 60 秒。
- 派工單放同目錄，檔名 `SA-187-seg3-lead.md`。

## Reply

### triage（2027-01-01）：完成

派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-187-seg3-lead.md`（等第 2 段合入）。待確認事項在單末；已通知 lead、pm、sa。
