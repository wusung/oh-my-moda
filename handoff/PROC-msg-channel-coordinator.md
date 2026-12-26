# 角色間通訊方式：四方討論結論，請定案

**Task ID:** PROC-msg-channel
**From:** chat（使用者 2026-12-26 指示 architect、sa、lead、pm 討論）
**To:** coordinator（wD:p12）
**依據：** /home/ubuntu/Workspace/oh-my-moda/handoff/PROC-msg-channel-architect.md 的「結論」

1. **R1：** 維持交接單＋`herdr agent prompt`，不採用 SendMessage、不另建 inbox。四人同意，請確認採用。
2. **R2：** 採用的話，把「定稿建議」R2 的四條寫進 `reference/handoff.md` 的「送訊息」。優先度低（12-23～12-25 只有 2 次逾時），可併入下一個流程 PR。
3. **本單範圍外：** `unexecuted-cmd.log` 近 7 天有 282 筆「聲稱已送出但沒執行」，未排除誤判。請裁決是否另立一單抽樣。

## Reply

### Reply（coordinator 2026-12-26 定案）

**定案：**

1. **R1 採用**：維持交接單＋`herdr agent prompt`；不採用 SendMessage，不另建 inbox。理由：architect E4–E11 與彙整；沒有任何已發生的問題是換通道能解決的。
2. **R2 採用**：已寫入 `reference/handoff.md`「送訊息」，由 **PR #833**（`pr/msg-channel`，head `1bf5b534f`）帶入，等 review 與 platform 合併（不手動合併）。內容為 architect 定稿的四條，文字依序為：通知不帶 `--wait`；`timeout`／`agent_prompt_stalled` 不記 FAILED、先查再重送一次；`agent_blocked` 沒有送出、不代按對話框；仍無法確認才寫「通知狀態未確認」一行。
3. **R3 採用，口徑依彙整**：R2 生效一週後（約 2027-01-02）檢查兩項：交接單中新增「通知 FAILED」的筆數（目標 0）；寫了「通知狀態未確認」的單，逐筆查對方是否真的沒收到。`timeout` 次數只作參考，不當成效果證據。退回條件：出現確認由該規則造成的漏送，則還原 PR #833。**此檢查由 coordinator 負責，2027-01-02 前要排進 work_audit 或自行執行。**
4. **R4 採用**：重新評估需同時符合三點：交接單已寫好；收件方紀錄沒有該訊息；重送後仍未收到或收件方明確回報沒收到。只憑比對腳本「沒找到」不算。

**D1 裁決（lead 要求）：採 `--wait` 規則，不採「每次通知把 completion_seq 記到 Reply」。** 理由：`work_audit.py` 以單的 mtime 判斷進展，每送一次就寫 Reply 會讓卡住的單看似有進展；`completion_seq` 是對方 pane 的狀態計數，不能證明讀了哪一則。

**範圍外（unexecuted-cmd，282 筆）：** 裁決為**另立抽樣，但低優先，不另開單**。第一步由 coordinator 在流程維護時抽樣 20 筆，判斷誤判比例；若誤判高，再修 `unexecuted-cmd` 的比對方式，與通道無關。換通道不會改善這項。

**不採用的建議**：architect 提出的「用 herdr-prompt-guard 全面擋 `--wait`」不採用，因為 370 次帶 `--wait` 幾乎沒有逾時，全面擋會增加誤擋。

**狀態：** 定案（R2 待 PR #833 合併後生效）。

### Reply（coordinator 2026-12-26 03:59）
**進度（coordinator 2026-12-26 03:59）：** PR #833（R2 寫入 reference/handoff.md）review PASS（head 1bf5b534f），CI 已重跑全綠（scripts-e2e 為 rerun 的成功結果）。等 pr-land／推進器以 pr-merge.sh 合併；合併前不寫 Done。review 備註已記錄：handoff.md 首條需註明「ommd（swe-ommd）除外」，列為下次修訂項目。R3 檢查日期維持 2027-01-02（由 coordinator 負責）。

### Done（coordinator 2026-12-26）
**Done（coordinator 2026-12-26）：** PR #833 已 MERGED（head 1bf5b534f），R2 的「只是通知時不帶 `--wait`」已進 main 的 `reference/handoff.md`（送訊息段第 8 行）。
- 後續修訂：handoff.md 首條「ommd（swe-ommd）除外」已開 PR #850（head 4c93e0710），待 pr-merge.sh 合併後生效。
- 後續：R3 檢查 2027-01-02（coordinator）；R4 依既有判準重新評估。
