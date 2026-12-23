**Task ID:** PR-529-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-092 的 PR #529（swe 分支 `D-092-swe-20262051`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d09831bcecfb846749e93b6b5b2f9828aa13eeef
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-529/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-092 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-092-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-529/PR.diff | 340／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-529/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-529/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d09831bcecfb846749e93b6b5b2f9828aa13eeef`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-529-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d09831bcecfb846749e93b6b5b2f9828aa13eeef
**Review：** PASS

判定摘要：D-092（PR #529）全部驗收條件已滿足；CI 中的 7 個失敗皆非本單造成（d060 ×5 為 main 既有，由 PR #514（D-060 Redo）負責；plugin_url_test ×2 為測試間連接埠競態，本機重跑通過，且本單未改動 oh-my-moda-agent），故不阻斷合入。

逐項核對：已安裝且 enabled 的外掛於新會話（互動與 `-p`）自動載入，session_plugins.rs 讀 ~/.ommd/plugins/registry.json，對 enabled 條目呼叫 Agent::load_plugin_dir；互動端已在 --plugin-dir/--plugin-url 載入區塊之後呼叫，技能撞名時 registry 外掛整個略過並警告，明確指定者優先；`-p` 插點位於 commands/default.rs。disabled 不載入，safe mode／--bare 不載入，load_installed_plugins 早期回傳，符合 REQ-051 FR-051-02／AC-051-02，單元與整合測試皆有斷言。registry 壞檔／缺路徑／目錄不見／載入失敗皆只印 stderr Warning，會話照常，registry 不存在視為空。InstalledPlugin 新增 path: Option<String>（serde(default)，舊檔相容），plugin install 於本機/git 安裝記錄 canonicalize 後的絕對路徑，URL 安裝的下載暫存檔不記錄（persistent_path），state/tests.rs 已補 path: None，apply_plugin_redirects 亦補 path: None。load_registry 改用不建立目錄的 registry_file()，避免每次會話在 HOME 建目錄，registry_path() 寫入行為不變。測試方面 session_plugins/tests.rs 有 4 個單元測試，tests/d092_session_plugins.rs 有 7 個整合測試，符合驗收條件（--bin ommd session_plugins 4 passed；--test d092_session_plugins 7 passed），本機 cargo check --workspace --tests Finished，d092 測試通過。範圍純淨，未碰 scripts／hooks／.claude／.github／AGENTS.md，無 crates/ 外的 .rs、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證；docs/notes/swe/D-092.md 僅為 sweep 筆記，記載 CI FAIL 實查與既有缺口。

既知缺點（已於筆記與交接單說明，非本單缺陷，不阻斷合入）：`-p` 不載入 --plugin-dir/--plugin-url；互動 SlashCommandHandler 以新 Agent 執行斜線命令，外掛技能於 /skill list 不可見；既有 registry 條目無 path 時每次會話警告一次。建議 lead 另排 D-096 / 後續任務處理。
