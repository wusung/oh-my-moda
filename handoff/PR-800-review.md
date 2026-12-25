**Task ID:** PR-800-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-283-arrow-keys 的 PR #800（swe 分支 `D-283-arrow-keys-swe-20262403`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7f7edef093cddc22d23019ecc04e8985adcd86d5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-800/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-283-arrow-keys | /home/ubuntu/Workspace/oh-my-moda/handoff/D-283-arrow-keys-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-800/PR.diff | 141／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-800/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-800/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7f7edef093cddc22d23019ecc04e8985adcd86d5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-800-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7f7edef093cddc22d23019ecc04e8985adcd86d5
**Review：** FAIL
- D-283-arrow-keys｜需求待釐清｜PTY 驗收未完成：D-218.sh a4 未在修正後建置上執行（PR 說明「未完成」，本機 cargo build 被 cargo-gate 擋下）。派工驗收要求 a4 通過且 AC-316-06 結果不變，目前無證據。

審查範圍：checks.md 自動檢查全部無命中；files.txt 所列 5 檔（141 新增／6 刪除）與 PR.diff 逐段讀完；核對 REQ-316 FR-316-02／03／05、AC-316-04／06 與 D-218 triage §2.1。Head 取自 PR 說明與 files.txt，本角色無 Bash，未能以 git 獨立核對。

實作判斷：CSI、SS3、Alt 去除規則，不完整尾端保留，括號貼上標記保留，均與 triage §2.1 一致。`ask_line` 回傳值改為原始位元組數，呼叫端（approval_prompt.rs、purge.rs、import.rs、input.rs 等）只以 0 判 EOF 或看 Err，不受影響。`ESC` 常數為 u8，`use super::ESC` 與模組可見性無誤。未發現實作缺陷。

非阻擋觀察：answer.rs 文件寫「只取可見字元」，實作只去除 ESC 序列，`\r`、`\x7f` 等控制字元仍保留（與修改前相同，FR-316-03 不受影響）。SS3 規則下 Alt+O 後緊接可列印字元會被整段吞掉，屬 `ESC O` 與 SS3 的固有歧義。回顯殘留 `^[[A` 未清除，PR 已依 triage §2.2 寫明原因，不在本次判定範圍。

需 lead 裁決：補跑 a4 與 AC-316-06（CI release-bin 產物，或 lead 書面豁免）後再判 PASS。
