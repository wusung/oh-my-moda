**Task ID:** PR-111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #111（swe 分支 `SA-201-swe-20261286`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e8ab2730c4689a8c0572cf24609afd99ffa8fdbc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/PR.diff | 1008／114 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e8ab2730c4689a8c0572cf24609afd99ffa8fdbc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e8ab2730c4689a8c0572cf24609afd99ffa8fdbc
**Review：** PASS

本輪 SA-201（PR #111，head e8ab2730c4689a8c0572cf24609afd99ffa8fdbc）只修建構失敗：`interactive.rs` `process_stdin_line` 改用 `paste_session.as_mut()` 借用，`*paste_session = None;` 於借用結束後執行，排除 Rust E0382「use of moved value」，`cargo build --workspace` 編譯錯誤預期排除（以 GitHub Actions 判定；本輪不跑 cargo test，依 handoff 說明）。

其餘退回項目（與 main 衝突、review agent FR-201-02／AC-201-03／AC-201-05、CI 49165548308）已於既往 commit（0edb5101、727b695a、3c8a54ed）處理並已在分支上；依範圍規則本輪不重複實作。files.txt 與 checks.md 確認：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略面路徑、無憑證；`docs/notes/swe/SA-201.md` 為預期的非編譯 sweep 筆記，與任務相關。

REQ-201 對齊：FR-201-01（800 字元／3 行折疊、`[Pasted text #N +M lines]`）、FR-201-02（bracketed paste DECSET 2004 優先；≥2 換行 stdin 資料塊視為一次貼上；多行貼上不拆分提交）、FR-201-03（佔位符永不送給模型）、FR-201-05（paste-cache `~/.moda/paste-cache/<sha256>`，檔 0600／目錄 0700，寫入／權限失敗改為印出通知而非 `let _ =` 靜默忽略）、FR-201-06（快取遺失移除佔位符並通知；`/` 指令情境不送出）、FR-201-07（提交前移除零寬字元）；NFR-201-01／03、NFR-201-04（非 TTY 不啟用 bracketed paste 與 stdin drain，行為與現版一致）。AC-201-01／05／06 由 `tests/sa201_paste_collapse.rs` 三項 pty 整合測試覆蓋（AC-201-10 `cargo test --workspace` 全綠以 GitHub Actions 判定）。全部 commit 訊息含 Task ID SA-201。

小項（不阻塞合併，建議後續改進）：`paste/tests.rs` 單元測試以 `default_cache_dir()` 寫入真實 HOME 下的 `~/.moda/paste-cache`，未改用隔離臨時目錄；FR-201-04「貼上於 transcript 的標記形式」由實作者定義並文件化，本 diff 未涉及，可留待後續 REQ 補齊。
