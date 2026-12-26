**Task ID:** PR-772-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-245 的 PR #772（swe 分支 `D-245-swe-20262383`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2ffb1279c072885bc51a45c7cf8377e41a037116
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-772/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-245 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-772/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-772/PR.part-01.diff | 1416／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-772/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-772/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2ffb1279c072885bc51a45c7cf8377e41a037116`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-772-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2ffb1279c072885bc51a45c7cf8377e41a037116
**Review：** PASS

審查方式：讀完兩份 diff、REQ-327、派工單與 swe 的 Reply，並對照 worktree 原始碼及 `reqwest` 0.12.28、`hyper-util` 0.1.22 的代理解析。本次只讀，沒有執行測試；測試結果取自 swe 的 Reply，仍以 CI 為準。

D-244（FR-327-14、AC-327-13）：符合。`read_sse` 收到 `message_stop` 就返回，最後一行沒有換行也能完成；在此之前中斷仍由 `finish` 回報錯誤，重試規則未變。測試使用真正的 TLS stub，涵蓋不送 `close_notify`、保持連線與提前關閉。

D-245（FR-327-09，AC-327-09 的 P5、P6、K5、K5b、K5c）：符合。啟動檢查在信任對話框、建立 worktree 與背景化之前執行，子命令逐一分類，沒有 `_` 分支。`crates/*/src` 中非測試的 `reqwest` client 都經過 `tls::client_builder()`，唯一例外是標為測試與內部用的 `client_builder_with_roots`，在 `src` 內沒有呼叫者。無效代理的錯誤不是 `TransportError`，因此不重試；訊息只含變數名稱與正確格式。設定檔 `env` 只讀 managed、custom、user 三層，未信任的專案層不受影響。

範圍：crates/ 以外只改 docs/usage.md 與兩份 swe 筆記，都與任務相關；沒有修改既有測試檔。`Cargo.lock` 由 .gitignore 排除，新增相依套件而 diff 沒有 lock 檔屬正常。

不阻擋合入，建議併入 SA-376：協定為大寫的 `ALL_PROXY=SOCKS5://主機:連接埠`，依原始碼推論仍會直接連線（未實測）。`Url` 會把協定轉成小寫，`reqwest_reads` 因此判定 `reqwest` 讀得懂；但 `hyper-util` 以區分大小寫的方式比對 `socks5`，會略過該值。這是合入前就有的行為，屬 FR-327-10 不支援的協定，不在本單範圍。
