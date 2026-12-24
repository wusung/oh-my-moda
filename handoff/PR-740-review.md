**Task ID:** PR-740-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-226 的 PR #740（swe 分支 `D-226-swe-20262345`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e6256226e53860e2e6b24baee37576147c8e63a5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-226 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-226-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-02.diff | 2385／200 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e6256226e53860e2e6b24baee37576147c8e63a5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-740-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e6256226e53860e2e6b24baee37576147c8e63a5
**Review：** FAIL

- D-226｜實作缺陷｜`tool/sandbox/mounts.rs:103-108` 的 `expect()` 只核對「位於本命令其他可寫目錄內」的掛載，最外層的可寫目錄（工作目錄，或專案外的 `allowWrite`、附加目錄）沒有核對。另一個會話的可寫範圍若涵蓋該目錄，就能在檢查之後、`bwrap` 掛載之前把它換成連結，使外部目標變成可寫。不符合交接單「修正輪 2」A.3（此時必須拒絕執行或仍受保護）。情境與修正方向見下文。

以下為讀碼結論，本 tab 只能讀檔，沒有實際重現。

### 情境

會話 A 的工作目錄是 `~/repo`，會話 B 的工作目錄是 `~/repo/sub`（例如 monorepo 的子目錄，或 repo 內的 worktree）。B 改為在別處啟動、`allowWrite` 列出 `~/repo/sub` 時也相同。

1. B 執行命令。`session.rs:50` 的 `intact` 確認 `~/repo/sub` 是原來的目錄，`Mounts::build` 產生 `--bind ~/repo/sub ~/repo/sub`。
2. 處理這個掛載時，B 自己還沒有涵蓋它的可寫掛載，`is_writable()` 為 false，所以 `expect()` 不記錄。B 沒有其他巢狀的可寫掛載或 Pin 時，`checks` 是空的，`bwrap.rs:104` 連 `--block-fd` 都不加，`verify()` 直接回 `Ok`。
3. A 的沙箱命令對 `~/repo` 有寫入權，`sub` 在 A 的沙箱內只是一般目錄，沒有固定。A 在步驟 1 之後、`bwrap` 掛載之前執行 `mv sub sub.old; ln -s <外部目錄的相對路徑> sub`。A 可以在迴圈中反覆換掉再換回，增加命中的機會。
4. `bwrap` 跟隨連結，把外部目錄掛成可寫，B 的命令照常執行。

登記也擋不住：A 沒有登記 `sub`；B 的 `watch()` 只登記 B 自己能改寫的位置，`sub` 本身與它的上層都不在內。

外部目錄缺少 B 要掛載的來源（例如 `.claude`）時，`bwrap` 會碰巧失敗；連結指向家目錄這類本來就有 `.claude` 的位置時，不能依賴這一點。這與本輪測試註解「不會碰巧失敗」的說明相同。

現有的 `a_directory_replaced_just_before_mounting_stops_the_command` 三例（`build`、`a/b`、`.git`）都位於 B 自己的工作目錄內，所以測不到。swe 回報的 A.2 表中，`session.rs` 一列寫「檢查後才換，由掛載核對擋下」，對最外層的可寫目錄不成立。

### 修正方向

`Kind::Writable` 一律記錄並核對，不以 `is_writable()` 為條件；`Pin` 維持現在的條件。`mount_check.rs` 已核對掛載點與 inode，可以直接沿用。這會讓每個命令都經過 `--block-fd`，NFR-073-01 仍由 qa 於 rc.1 量測。

補測試：沿用 PATH 中的 `bwrap` 包裝程式，在掛載前換掉「工作目錄本身」與「工作目錄外的 `allowWrite` 目錄」，各一例，並先在 `e6256226e` 上確認失敗。附加目錄走同一段程式，可一併加入。

### 其他核對結果

上一輪退回的 `protected()` 缺陷已修正：`EXISTING` 各項與 `.git` 都先以登記取得目標再判斷，讀不到時當成存在；六種位置各有直接寫入、換掉連結、三個命令重疊的測試。前一輪的 `policy.rs` 略過無法解析的路徑、`restore.rs` 吞掉讀取錯誤，也都已修正。

登記檔的權限、原子寫入、鎖、最早目標優先、擁有者判斷與還原順序，讀碼沒有發現問題。沒有改到 scripts 或 hooks，沒有備份檔、巢狀重複目錄或憑證；`crates/` 外只有文件。

D-237（經過連結或無法解析的 `allowWrite` 不開放）依 lead 裁決不在本 PR，沒有列為缺陷。NFR-073-01 尚未以 release 建置重量，PR 說明已註明，也沒有列為缺陷。
