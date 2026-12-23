**Task ID:** PR-681-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-131 的 PR #681（swe 分支 `D-131-swe-20262284`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d385811f2c177ea6f9643540e9f582442e3ca55a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-681/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-131 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-131-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-681/PR.diff | 854／80 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-681/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-681/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d385811f2c177ea6f9643540e9f582442e3ca55a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-681-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d385811f2c177ea6f9643540e9f582442e3ca55a
**Review：** PASS

審查方式：讀完整份 PR.diff，並對照 worktree 中的 `plugin.rs`、`plugin/loading.rs`、`slash_commands.rs`、`skills.rs`、`skill_catalog/sources.rs`、`session_plugins.rs`。沒有執行測試；測試結果以 CI 為準。

前一輪退回項目已修正：`load_plugin_from()` 不再把技能的上層目錄加入 `config.paths`，改用 `register_plugin_skill()` 登記通過檢查的技能；`/skill <名>`、`/skill load`、`/skill available` 都只查這份登記與使用者設定的路徑。`handle_command` 的暫存 agent 也同步 `plugin_skills`。`d131_plugin_skill_command.rs` 對三個入口都有斷言，並確認外掛外的 `run.sh` 未執行。

驗收對應：install、validate、details、載入會話共用 `layout::scan()`；四種結構的順序與 backlog 範圍 (1)～(4) 一致且各有測試；`..`、絕對路徑、符號連結（含 `SKILL.md` 本身）在安裝與驗證時失敗、載入時警告並略過；模型 `Skill` 與 `/skill` 由 `d131_plugin_entrypoints.rs` 涵蓋。改動檔案都屬本任務，未見 scripts／hooks、暫存檔或憑證。

不阻擋合併的觀察：同一外掛有兩個同名技能時，`discover()`（安裝、驗證）不報錯，載入會話時才警告並保留先列出的。根目錄單一技能與既有結構中，`SKILL.md` 檔案本身為向外符號連結時仍會載入；這是原行為，PR 說明已列為未改。`plugin.rs` 檔頭註解仍寫「findable through the normal skill search path」，與新做法不符，可於後續順手更正。
