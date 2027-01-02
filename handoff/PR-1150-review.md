**Task ID:** PR-1150-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-409 的 PR #1150（swe 分支 `D-409-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a20954b026dd5270224347663d00e5fe20f5cd42
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-409 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-409-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/PR.diff | 183／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a20954b026dd5270224347663d00e5fe20f5cd42`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1150-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a20954b026dd5270224347663d00e5fe20f5cd42
**Review：** PASS

D-409（PR #1150，head a20954b026）：工作樹內併入最新 main 並解決 `tests/it/main.rs` 與 `docs/usage.md` 衝突，依字母序保留 `mod d378_plans_dir_scope;`、`mod d408_subagent_send;`、`mod d409_denied_models;`、`mod d420_session_start_long;` 四行並存，main 端 `// d382`～`// d419` 註解預留亦保留；僅新增 d409_denied_models 模組註冊一行。

實作：`model_policy.rs` 新增 `resolve_default_with`、`is_denied_with`、`first_available_with`（封鎖同時比對本名稱與 `name_of` 供應商後名稱；改選跳過被封鎖條目）；`provider/policy.rs` 新增 `Settings::resolve_default`（先 `resolve_alias_str` 別名展開，自訂供應商以展開後完整名稱比對，與 `model_allowed` 判斷一致）；`settings.rs` 與 `model_settings.rs` 兩處呼叫端已改用 `settings.resolve_default`。未開 `enforceAvailableModels` 時僅套用封鎖（FR-175-07）；非自訂供應商的含 `/` 名稱維持原行為；modelOverrides／auto 分類器由 D-411 處理，與本 PR 無關。

測試：新增 `d409_denied_models.rs` 五個整合測試（裸名封鎖、別名展開封鎖、enforce 改選跳過封鎖、未開 enforcement 僅套封鎖、完整名稱仍封鎖）與 `model_settings/tests.rs` 單元測試一個，對應五項驗收條件。文件：`docs/usage.md` 增加 D-409 修正說明；`docs/notes/swe/D-409.md` 記錄退回根因與教訓。

未發現正確性 bug、未刪除既有行為、未碰 scripts／hooks、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無衝突標記、無資源類／策略面路徑（PASS 後可由 pr-merge.sh 以 gh pr merge 合併）。`docs/usage.md:4886`「private-key」為既存文字誤報（代理規則），本 PR 未觸碰。

**備註：**
- `quick_test test oh-my-moda-cli d409_`（GitHub 背景 ID b8pw2zx5n）結果仍待產出；本判定未以「測試會失敗」作 FAIL 理由，若該測試失敗則應回退該單重判。
- 本任務無 REQ 編號，驗收條件以 D-409-merge-platform.md 五項（FR-175-07、FR-175-05(d)、OQ-6、OQ-5 等）為準，皆有對應測試覆蓋。
