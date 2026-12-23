**Task ID:** PR-716-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-093 的 PR #716（swe 分支 `SA-093-swe-20262300`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d6e36e74c5287200f0d07220f084864b51a87a14
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-093 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/PR.part-02.diff | 2786／498 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-716/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d6e36e74c5287200f0d07220f084864b51a87a14`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-716-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d6e36e74c5287200f0d07220f084864b51a87a14
**Review：** PASS

審查方式：讀完三個 diff 檔、REQ-073、退回單與相關原始碼。只讀碼，沒有執行測試；測試數字（真實沙箱 23 passed、workspace 3580 passed）引自 PR 說明。CI 由腳本另外判定。

上輪四個退回項都已修正。(1) `denyRead`、`denyWrite` 途中每一層連結都記錄並還原，本次啟動期間曾指向的位置持續受限（`sandbox/session.rs`、`policy.rs`）。(2) `allowWrite` 與附加目錄在載入設定時解析一次並固定，主會話與子代理共用；上層目錄也掛載固定，不能搬走。(3) 管線右側的 shell 與直譯器一律留在沙箱，帶前綴或完整路徑也一樣。(4) 測試的跳過條件已與產品相同，都要求 `bwrap` 與 `socat`。四項都有對應的真實沙箱測試或單元測試。

範圍核對：D-212 的白名單比對與 AC-073-05 相符，反斜線與前綴選項的例子除外，lead 已裁定歸 SA-358。沒有改到 scripts、hooks 或 `.github`。自動檢查列出的 aws-key 是 AWS 官方文件的範例值，為既有測試內容，不是憑證。

合入條件提醒：PR 說明寫明只能在出版 hold 期間合入，請合併前確認。

不擋合入，建議另行處理：
其一，`EnterWorktree` 只以路徑文字判斷是否在 `.claude/worktrees/` 內。命令若在該處放置指向其他 git repo 的連結，切換後該 repo 會成為可寫的工作目錄。這項檢查在本 PR 之前就存在，PR 說明也已揭露，建議優先立案。
其二，`--remote-control` 直接呼叫 `load_with_report`，不經 `collect_startup_warnings`，所以沙箱不可用時不會印 AC-073-08 的警告。改動前就是如此。路徑仍會在第一個命令執行前固定。
其三，沙箱命令執行期間若同時執行 `/permissions add`，`writable_settings_path()` 可能選到佔位的 `ommd.json`，把規則寫進專案檔，而不是使用者設定檔。這是讀碼推論，未實測。
其四，直譯器清單沒有 `deno`、`Rscript`、`luajit` 等，模式為 `*` 時，`deno eval` 這類行內程式碼會離開沙箱。REQ-073 註明其他直譯器未逐一量測，可併入 SA-358。
