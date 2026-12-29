**Task ID:** PR-982-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-320 的 PR #982（swe 分支 `D-320-swe-20262624`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 17c09f8e2e4898e0f8b7549637f85af872e040ff
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-982/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-320 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-320-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-982/PR.diff | 236／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-982/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-982/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `17c09f8e2e4898e0f8b7549637f85af872e040ff`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-982-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 17c09f8e2e4898e0f8b7549637f85af872e040ff
**Review：** PASS

摘要：D-320 / PR #982 將互動模式頂層 `/<名稱>` 的解析改用 `Skill` 工具相同的 `SkillCatalog`（新增 `slash_commands/top_level_skill.rs`），並共用 `launch_content` 做參數展開；`.claude/skills` 腳本不執行、`skills.paths` 與外掛腳本維持原執行方式；`--disable-slash-commands`/safe mode 透過 `discover=false` 關閉目錄解析，`bare` 由 `agent.bare` 判斷；`user-invocable: false` 回拒絕訊息且不送模型；新增 6 項整合測試並註冊於 `tests/it/main.rs`；文件更新 `docs/usage.md` 並新增 `docs/notes/swe/D-320.md`。自動檢查均清：無 crates/ 外可疑 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源/策略路徑、無憑證。合併單列出的 CI（d320 6 項、d103 29 項、d102 7 項、d131 20 項、oh-my-moda-agent --lib skill 33 項、module_lint）已於 head 17c09f8e 顯示 PASS，故不以測試失敗為由。代碼層面確認：舊 `top_level_skill_prompt` 簽章與新模組同名方法一致，既有 d102 外掛技能測試仍可編譯；`SkillManager` 僅一處建構子且已補 `discover: true`；`load_skill_catalog`/`agent.bare`/`SkillOverride::Off` 等依賴符號皆存在。無可重現的正確性缺陷、無刪除既有行為、無與任務無關的改動。

**備註：**
- `top_level_skill_prompt` 本身不檢查 `user-invocable: false`，該攔截僅在互動路徑透過 `top_level_skill_refusal` 先行執行；目前唯一呼叫端為 `interactive.rs`，行為正確，但若未來被其他路徑直接呼叫需同步加攔截。
- `--disable-slash-commands` 時 `skills.paths` 註冊技能仍可經 `/<名稱>` 執行，為合併單已說明的原本行為，非缺陷（`-p` 路徑屬 SA-318，不在此範圍）。
