**Task ID:** PR-740-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-226 的 PR #740（swe 分支 `D-226-swe-20262345`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 08edb32c261e170ebd75e7a52cc188a9e5f8e591
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-226 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-226-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-02.diff | 2839／219 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `08edb32c261e170ebd75e7a52cc188a9e5f8e591`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-740-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 08edb32c261e170ebd75e7a52cc188a9e5f8e591
**Review：** PASS

審查方式：讀完三份 diff，並對照 REQ-073 FR-073-21～23、AC-073-41～44、修正輪 1～3 的裁決與 worktree 原始碼。只讀，沒有執行測試；測試數字引用 swe 的回報。

上輪退回項目已修正：`mounts.rs` 的 `expect()` 不再以 `is_writable()` 為條件，`Writable`、`Pin`、`Visible`、`Hidden`、`ReadOnly` 與佔位檔都會記錄；`bwrap.rs` 每個命令都帶 `--block-fd`，核對通過才放行，不符則終止沙箱並回報「命令未執行」。`mount_check.rs` 由同一次開啟取得 inode 與掛載編號，再對照 `mountinfo` 的掛載點；遮蓋另外核對主機上的原處。`d226_mount_race.rs` 的 16 例涵蓋工作目錄及其上層、`allowWrite`、附加目錄、`denyRead`、唯讀與佔位檔，另有不誤擋的對照。

前幾輪項目仍成立：無法解析的可寫路徑會拒絕執行；還原時讀取失敗會保留登記；受保護位置的存在判斷以登記目標為準。managed 設定檔讀不到時，`link_registry` 的替代路徑得到 `NotADirectory`，`managed_path::is_absent` 不視為不存在，仍會 fail-closed。

不影響判定的事項：NFR-073-01 尚未量測，依修正輪 3 裁決由 qa 於 rc.1 執行。REQ-073 中 D-237 的新條文（AC-073-45～47）依裁決不在本 PR，現行的「拒絕執行」與該條文不同，須由後續 PR 處理。`mcp/session_load/local_choices.rs` 清除舊紀錄時仍直接讀寫現在的連結，屬 PR 已列的「寫入設定檔走現在的連結」限制。`pidfd_open` 或 `--info-fd` 讀取失敗時命令不會放行，但會停到逾時才結束，且沒有說明原因，可另行改善。
