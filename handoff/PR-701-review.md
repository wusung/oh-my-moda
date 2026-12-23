**Task ID:** PR-701-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-341 的 PR #701（swe 分支 `SA-341-swe-20262308`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 048ce70881b635a481709d0241a606569a67c7ba
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-341 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-341-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/PR.part-02.diff | 2739／85 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-701/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `048ce70881b635a481709d0241a606569a67c7ba`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-701-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 048ce70881b635a481709d0241a606569a67c7ba
**Review：** PASS

範圍：讀完三個 diff 檔、REQ-305、swe 交接單，並對照 worktree 的 hook.rs、layer_merge.rs、timeout.rs、SENSITIVE_ENV_VARS。本次只讀碼，沒有執行測試；測試結果以 CI 為準。

符合需求：FR-305-01～15 都有對應實作，AC-305-01～08、10 與 AC-305-11 的 Stop 一例都有測試；AC-305-09 靠既有測試，由 CI 判定。執行順序為設定檢查、白名單、位址檢查、連線，前一步沒通過就沒有網路動作。直接連線使用檢查過的同一組位址；經 proxy 時名稱以 CONNECT 交給 proxy，失敗不會改為直連。憑證變數一律不展開，伺服器回傳的文字先過濾控制字元再遮蔽。白名單型別錯誤時視為全部擋下，不會變成不限制。

既有行為：command hook 的執行與重複執行不變。Interrupt 改用共用的 matching_hooks()，該函式只對 PreToolUse 套用 matcher，因此行為相同。三處既有測試把 http 換成 agent 或 prompt，是因為 http 已支援，斷言沒有減少。

自動檢查項目：crates/ 以外只有 docs/usage.md 與 docs/notes/swe/SA-341.md，都與任務相關。Cargo.lock 列在 .gitignore，所以 diff 沒有它屬正常。沒有發現使用者輸入可觸發的 panic、憑證或無關改動。

不擋合併的備註：
（1）較高層設定檔把 allowedHttpHookUrls 或 httpHookAllowedEnvVars 寫成 null 時，deep_merge() 會用 null 蓋掉低層清單，結果變成不限制。依 FR-305-08 各層本來就能加入 `*` 放寬網址清單，網址限制沒有因此多出新的繞過能力；建議後續讓這兩個鍵忽略 null，並補測試。
（2）短於 6 個字元的標頭值不遮蔽（text.rs 的 MIN_SECRET），伺服器原樣送回時會出現在訊息中。這是為了避免破壞一般文字的取捨，建議在 usage.md 註明。
（3）30 秒心跳與 Ctrl+C 中止沒有專屬測試，PR 已載明。讀碼確認 future 被丟棄時 JoinSet 會中止連線工作。
（4）PreToolUse 頂層 decision: "block" 不會擋下工具，與 command hook 相同，符合 FR-305-04，usage.md 已註明；swe 已請 lead／pm 裁決是否另開單。
