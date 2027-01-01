**Task ID:** PR-1153-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-418 的 PR #1153（swe 分支 `D-418-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 18967599f0b6bf965ef4cc9f7865ede53b1eada4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-418 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/PR.diff | 310／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `18967599f0b6bf965ef4cc9f7865ede53b1eada4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1153-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 18967599f0b6bf965ef4cc9f7865ede53b1eada4
**Review：** PASS

任務 D-418（PR #1153）：外掛 SKILL.md 的 `install` 命令不再執行，改為在 stderr 列出並跳脫控制字元，`--json` 的 `commandPrinted`／`commandFailed` 保留並固定 `false`；刪除 `run_each_install_command`、`run_install_command`、`failed_install_commands`、`warn_failed_commands` 與所有呼叫；四來源（dir/zip/git/url）與 `plugin update` 皆經 `report_install_commands`；刪除舊 install 執行測試（install/tests.rs、d116、d145、d266、d276、d329、d330 相關項），新增 d418 驗收測試（dir/zip/git 不執行、update 不執行新命令、--json 單一物件 false/false、無欄位不印提示、控制字元跳脫）；docs/usage.md 與 docs/notes/swe/D-418.md 同步記錄。四項驗收條件均符合（與 main 無衝突、module_lint OK、d418_ QUICK PASS 5 項、未改 install 行為以外邏輯與「屬其他任務」條件）。

**備註：**
- SA-130（tests/acceptance/SA-130.sh、docs/acceptance/SA-130.md）驗收的是 REQ-121 舊版 AC-121-01/03/04（install 命令會執行、兩欄隨命令結果變動），已被本 PR 對 REQ-121 的 PM 修訂（2027-01-01、D-418；AC-121-01/03/04 移至日後 marketplace command 需求、兩欄固定 false）明確取代；SA-130 檔未隨本 PR 更新，屬「屬其他任務」條件，本 PR 未動（符合 D-418 AC #4），建議由 REQ-121 所屬任務或 PM 後續更新；不列為 FAIL。
- docs/usage.md:4845 的「private-key」自動檢查旗為預先存在的 env var 說明（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），非實際憑證，亦不在本次改動範圍（本次改動約行 716～727、5339～5354）；不列為 FAIL。
