**Task ID:** PR-481-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-104 的 PR #481（swe 分支 `SA-104-swe-20261947`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d4c96e4efc961082d1b787bc291e339b9c122178
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-481/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-481/PR.diff | 729／318 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-481/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-481/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d4c96e4efc961082d1b787bc291e339b9c122178`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-481-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d4c96e4efc961082d1b787bc291e339b9c122178
**Review：** PASS

SA-104 改動符合 REQ-104 AC-104-01～06，也逐條對到 PM 退回原因：`--bg` 由 daemon.rs 先 daemonize 再當 supervisor，以 OMMD_BG_WORKER 重新執行 worker，紀錄存 pid、pgid、log_path、conversation_id、argv、exit_code；`logs` 印出日誌檔最後 200 行；`attach` 重播並跟隨輸出，結束後以 `--resume <conversation>` 前景恢復對話；`stop`/`kill` 對程序群組送 SIGTERM，3 秒後送 SIGKILL，並保留 SA-118 的 request_stop 中斷路徑；`rm` 在程序執行中拒絕，否則連同日誌刪除；`respawn` 先終止舊程序，再以紀錄的 argv 前置 `--resume` 重啟，並回報新 pid。daemonize 會 setsid，所以 pgid＝supervisor pid，killpg 能同時終止 supervisor 與 worker。新欄位都標 `#[serde(default)]`，舊紀錄可相容讀取。整合測試改驗真實程序：pid 存活／終止、日誌內容、resume 輸出。scripts/module-baseline.json 只刪除 main.rs 兩項基準（main.rs 已降到門檻內），interactive_loop 取 main 的 241，屬於只下修，不構成策略面改動。舊的 cwd/logs/ommd.log 與 pid 檔改為每個會話一個日誌檔（放在背景會話目錄），符合 REQ-036「logs/ommd.log 或等價位置」；repo 內已沒有其他程式碼引用舊路徑或 register_bg_session。以下兩點不阻擋合併，建議另開單追蹤：(1) `respawn` 與 `stop` 對已結束的紀錄仍會依舊 pid／pgid 呼叫 terminate；若該 pid 已被系統重用，可能誤送訊號給無關的程序群組，建議 supervisor 結束時清掉 pid／pgid，或比對程序啟動時間。(2) attach 跟隨輸出時的提示寫「Ctrl-C detaches」，但 Ctrl-C 會直接結束 attach，不會進入 resume，提示文字與行為不一致。
