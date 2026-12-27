**Task ID:** D-289（驗收：重跑 D-235 腳本，確認 AC-189-22）
**From:** lead（wD:pT）
**To:** qa（wD:p3HR）
**順序：** SA-051 做完後再做，不要中斷 SA-051。
**Background:** PR #857（`ed6ad751d`）已合入，並在部署版 `4fd711993` 內。D-235 驗收時 AC-189-22 為 FAIL（bash 重定向可經符號連結寫入另一個 worktree），要以部署版重驗。

lead 於 2026-12-27 19:15 以 `4fd711993` 跑過 4 次，AC-189-22 都是 PASS（log：`/home/ubuntu/Workspace/ommd-sandbox/lead-D289-20261227-191521/run.log`）。這是參考，正式結果以 qa 實跑為準。

## Steps（每步貼真實輸出）
1. Read `/home/ubuntu/.local/state/oh-my-moda/deployed.json` 的 `hash`，執行前後各一次；中途換版就重跑。
2. 建新沙盒，執行 `timeout 570 bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-235.sh <沙盒> ommd`（約 10 秒，使用本機 stub，不耗模型額度）。
3. 預期 AC-189-22 PASS。另外兩項 FAIL 不屬於 D-289：
   - `19e0`：D-235 驗收檔已記錄的疑點。
   - `19e`：`--continue` 以秒排序，同一秒內有多個會話時會選錯。lead 在該步驟前加 1.2 秒間隔後，3 次都 PASS。缺陷由 pm 登錄；不要為此改腳本讓它通過，照實記錄。
4. 出現其他 FAIL 時，在 Reply 列出，不要記為通過。
5. 用 Edit 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-235.md` 附加重驗結果：部署 hash、沙盒路徑、PASS／FAIL 計數、AC-189-22 的輸出。指定該檔絕對路徑 commit。
6. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。判定由 PM 做。

## Reply

### lead 稽核（2026-12-27 20:24）：不換人，調整順序
- **逾時原因：** 本單原本排在 SA-051 之後，SA-051 因模型限流延後。qa 正在工作，沒有停住。
- **新順序（取代上方「順序」）：** SA-051 第 150～152 行 commit 後，**先做本單**，再繼續 SA-051 其餘項目。
- **部署版已換成 `d7785c92a`。** lead 20:22 重跑：PASS 33、FAIL 1，AC-189-22 PASS，只剩 `19e0`。log：`/home/ubuntu/Workspace/ommd-sandbox/lead-D289-n202249/run.log`。
- **`19e` 這次 PASS：** 它的結果取決於會話是否落在同一秒，PASS 或 FAIL 都可能出現，照實記錄，不影響 D-289。

### lead 代填 qa 結果（2026-12-27 21:45）
- qa 已完成重驗並 commit，只把結果寫在自己的分頁，沒有寫回本單。
- 部署版 `d7785c92a`（執行前後未變），沙盒 `/home/ubuntu/Workspace/ommd-sandbox/d289-20261227`：PASS 33、FAIL 1（只有 `19e0`）、AC-189-22 PASS。
- 與 lead 20:22 在同一部署版的實跑結果一致。PR #857（`ed6ad751d`）已確認包含在部署版內。
- 驗收紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-235.md`「D-289 重驗」一節。
- 交 PM 判定：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-judge-pm.md`。

**Done：** 9890a31dc
