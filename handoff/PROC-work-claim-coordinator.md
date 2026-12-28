# 提案：工作認領、逾時收回、閒置警示

**From:** chat（使用者 2026-12-28：「用 inbox 或是 queue 機制通知其他 agent 能解決常常有人沒做事的問題嗎」「查 opencode, claude code, codex 怎麼解決這個問題」）
**Task ID:** PROC-work-claim
**性質：** 流程提案，請 coordinator 定案；技術面徵詢 lead，需求面徵詢 pm。

## 事實
1. REGRESS-e88564be6-rel-swe-D-086／D-122／D-071／D-079／D-100／D-101 共 6 張，05:46～06:36 開立，到 11:01 沒有 worktree、分頁或 PR，稽核也沒有列出。
2. 稽核漏掉的原因：`scripts/py/work_audit.py` 的 `SUFFIX_RE` 只認 `rel-swe-<數字>.md`；這 6 張檔名是 `rel-swe-D-086.md`，認不出角色。
3. `swe_cap.py throttle-check` 在上限為 2 時一律停止派工（修正在 PR #916，未合併）。
4. PROC-msg-channel 已定案不另建 inbox；本提案不改這個決定。

## 其他工具的做法（2026-12-27 版原始碼與官方文件）
- Claude Code agent teams：共用工作清單、相依自動解除、做完自行認領下一件；停下或 API 錯誤會自動通知 lead；`TeammateIdle` hook 可退回閒置。文件自承狀態會落後、lead 會提早收工。
- Codex：父 agent 派工並等待；子 agent 結束時把最終狀態送進父 agent 的 mailbox；`followup_task` 會叫醒閒置者，`send_message` 不會。
- OpenCode：子 agent 結束必回報父 session；執行認領寫進資料庫，程式重啟後續跑，最多 10 次。

## 同一位使用者已在用的做法：issue-herdr（line-extension-study 的派工服務）
規格：`/home/ubuntu/Workspace/issue-herdr/docs/issue-herdr/spec.md`（「工作項狀態機」「同時處理數量」「作者行程」「監看」「補掃」）。只讀過規格，未實測。
- 工作項在 SQLite，狀態由程式轉移；作者是一次性 `claude -p`，行程活著＝執行中，結束＝停下，不需判斷分頁是否閒置。
- 每 30 秒監看；中斷以 `--resume` 接續；單次上限 4 小時；連續失敗 3 次標 `Failed` 並留言、釋出名額。
- 停下 10 分鐘釋出名額並遞補排隊；等人處理的立即釋出。
- 每 15 分鐘補掃所有開著的 issue，補上漏收的通知。
提案 2～5 可直接對照這些規則；「一次性行程取代長駐分頁」建議先用一個 swe 名額試行，結果好再擴大。

## 提案
1. **認不得就報錯**：稽核遇到認不出角色的新交接單要列出來，不可略過；同時修正上述檔名。
2. **認領**：派工單須對應真實存在的分頁；沒有分頁且有空名額 → 立即警示。
3. **逾時收回**：先叫醒；再無進展就放回待派，並設重試上限，超過交 lead。
4. **停下必回報**：分頁因模型錯誤停住時，由事件監看通知派工者並自動續跑。
5. **閒置警示**：有待派工作、有空名額且超過 10 分鐘無人領 → 視為故障。
6. 自動領下一件列第二階段，1～5 以本單事實 1～3 重放驗證後再做。

## Reply

