**Task ID:** PR-817-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #817（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dfbe78084e71827eecf4554e772979396b1e4e73
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/PR.diff | 218／389 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dfbe78084e71827eecf4554e772979396b1e4e73`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-817-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dfbe78084e71827eecf4554e772979396b1e4e73
**Review：** FAIL
- scripts/pump.sh｜實作缺陷｜部署後的 changelog／版本更新流程未配合 main 版號。輸入：`deploy-ommd.sh --main` 成功，deployed.json 的 semver 為 `0.12.0-main.g<sha9>`。結果：規則 14（scripts/pump.sh:473-477）照舊推 PM 執行 RELEASE-NOTES-procedure-pm.md，其步驟 5 執行 `announce.py v0.12.0-main.g<sha9>`，scripts/py/release_notes.py:35 的 `TAG_RE` 只接受 `vX.Y.Z[-rc.N]`，scripts/py/announce.py:148-149 回 `ANNOUNCE FAIL tag 格式不符`。每次 main 部署的【版本更新】都送不出。須讓 announce.py 支援 main 版號，或停用並改寫該流程（含程序單與 release.md）。
- scripts/py/deploy_main.py｜實作缺陷｜`--rollback` 掉的程式會被自動裝回。狀態：部署含程式變更的 commit A 後執行 `deploy-ommd.sh --rollback`（deploy-hold＝A），之後 main 合入只改 scripts 的 commit B（ci.yml release-bin 在 `scripts == 'true'` 時也建置）。結果：scripts/py/deploy_main.py:61-73 只以目前部署對本機 main 頂端比程式差異（A 的變更使差異非空），hold 只比對 sha 相等（B≠A），於是回 `GO B`，含 A 程式的執行檔在下一輪被裝回。也與 release.md 首節「只部署 crates／Cargo.*／toolchain 有變動的較新 commit」「--rollback 掉的版本不自動裝回」不符。須比對目標 commit 相對於被還原版本是否有程式變動，並補測試。

其餘核對項目（停用 release.sh、移除兩個 workflow、移除出版啟動點、main 版號的部署驗證路徑、不打 tag）未發現阻擋合併的缺陷。本次為唯讀審查，未執行任何測試。

**備註：**
- scripts/regress-acceptance.sh:53 的回歸基準取「上一個正式版」tag；不再出正式版後基準固定在最後一版。`.prev` 換成 main 建置後，第 69 行的版號格式比對不接受 `-main.`，找不到基準執行檔，新納管腳本的既有缺口可能被判為新失敗。
- ci.yml：某個已通過 build／test 的 commit 若 release-bin 或 lint 失敗，後續只改文件的 push 不會重建；deploy_main.py 回 SKIP 而非 FAIL，不會通知 triage。
- scripts/py/deploy_main.py:78 的 `ids` 只增不減，使 deployed.json 的 tasks、DEPLOYMENTS.md 與部署 commit 訊息持續變長。
- 仍有舊出版敘述：SKILL.md 的 description、流程圖與第 57 條附近、scripts/lib-roles.sh:290 批次單的「batch-done.sh 觸發 release.sh 出版」、deploy-ommd.sh 檔頭第 14 行「手動部署 main／不帶 SEMVER_SET」段落、ci.yml 中 release-bin 的 next-rc.sh 註解。
- ci.yml 的 main 版號基底 `0.12.0` 為寫死值。
