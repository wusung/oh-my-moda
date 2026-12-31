**Task ID:** PR-1058-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1058（swe 分支 `SA-346-swe-20262717`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3839ab8c1107ec27bf69a2ccb479ae530aac7f60
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/PR.part-01.diff | 1759／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3839ab8c1107ec27bf69a2ccb479ae530aac7f60`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1058-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3839ab8c1107ec27bf69a2ccb479ae530aac7f60
**Review：** PASS

**審查範圍：** 全部 30 檔已逐讀（diff 兩部分完整讀畢），僅 SA-346 一項任務，無與任務無關的改動，未動到 scripts／hooks／.claude／.github／AGENTS.md 或資源／策略路徑（plugin/hooks/load.rs 為 hooks crate 原始碼，非 scripts/hooks），無巢狀重複目錄、備份／暫存檔、衝突標記或憑證。

**對 REQ-309（FR-309-13／14／16）與 AC-309-09 的核對：** `PermissionRequest` 已從不支援清單移除、註冊進 matcher 與 SUPPORTED 清單；守門事件格式錯誤使整個外掛不載入（GUARD_EVENTS 已含 PermissionRequest）。`-p` 無人回答時先等 hook，無決策才照原方式拒絕；互動模式下與詢問畫面並行、先決定者生效；任一 `deny` 立即拒絕並捨棄其餘 hook，否則全部完成後採設定順序最後一個 `allow`／`updatedInput`。`allow` 等同使用者對這一次呼叫答「是」，但 `may_approve` 禁止 hook 核准關鍵路徑刪除與 `always_ask` 損失（`AlwaysAsk`、`CriticalRemoval` 回 false，`ProtectedWrite` 回 true），違者 `allow` 無效並警告，仍由使用者回答（`-p` 拒絕）。`updatedInput` 改寫後重跑閘門與 schema，命中 deny 規則就拒絕，命中 ask 規則改由使用者回答（`-p` 拒絕），不合 schema 拒絕並說明。結束碼：0／1／2 配 `allow` 皆生效；非 0／2 且 `onFailure: "block"` 拒絕；exit 2 且無決策不算失敗；逾時＋block 拒絕。`interrupt: true` 結束回合，`-p` 結束碼 1。輸入中的工具名稱經 `claude_tool_name` 換成 Claude Code 名稱，無 `tool_use_id`。設定檔損毀（fail-closed）不執行 hook 且拒絕；`updatedPermissions` 警告後忽略，`allow` 仍有效；deny 規則／`dontAsk`／PreToolUse `ask`／安全模式／`--bare`／managed-only 時不觸發 hook。單元測試覆蓋 `may_approve` 的關鍵路徑與受保護路徑界線。

**CI：** head `3839ab8c1` 於本 PR 內的跑已全部綠：agent `subagent` 52 項、`d293_` 1 項、`d292_` 2 項、cli `sa346_` 100 項；先前的 17 項 matcher 失敗（commit `655b12941`）與 5 項子代理堆疊溢位（commit `3839ab8c1`）已在本 PR 內修正。CI 已顯示 PASS 的測試不作為 FAIL 理由；CI 亦無尚未跑完的項目。

**備註：**
- `ask_permission` 用 `Box::pin` 將大的 async 狀態放堆上緩解子代理堆疊溢位；docs/notes/swe/SA-346.md 自註「暫存仍會留在呼叫端的堆疊框」，d292_／d293_／subagent CI 已綠，後續若再出現溢位才處理，不列入本次 FAIL。
- 使用者先回答時 hook future 被 drop；相關互動測試已驗證子行程終止，依賴既有 hook 執行體在 drop 時終止子行程的行為。
- `updatedPermissions`（FR-309-15）本批次不支援、警告並忽略，與 PR 說明一致，留待下一張 PR。
- 互動模式中使用者先答時不列印 hook 決定訊息（`by_hook` 為 false），符合「先決定者生效」。

**沿用判定：** 舊 head 3839ab8c1107ec27bf69a2ccb479ae530aac7f60 的 PASS 沿用於新 head 6ec95faf1d1bc67e2ce1c0a2b1aaab3cbfea4113（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
