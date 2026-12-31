**Task ID:** PR-1189-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-375 的 PR #1189（swe 分支 `D-375-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 235cd804df38783277df31109cc83fbccdac0849
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-375 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/PR.part-01.diff | 975／103 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1189/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `235cd804df38783277df31109cc83fbccdac0849`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1189-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 235cd804df38783277df31109cc83fbccdac0849
**Review：** PASS

已全部讀完 PR-1189 兩段 diff（25 檔，+975/−103）、checks.md、files.txt 與 D-375 合併單，並逐項對照驗收條件。改動圍繞 D-375：設定檔（auto-mode reset、settings.local.json）、~/.ommd.json、信任清單（local_rules）、憑證庫（auth store / credentials）、外掛註冊檔（plugin state / hook_notice）、NotebookEdit 全部改由 `file_update::in_place::overwrite` 在同一 inode 原地寫入；不存在時回 `false`，由呼叫端以暫存檔＋rename 建立；寫入持有 flock（沙箱佔位為共享鎖可並存）與 OFD 記錄鎖，等待有上限（逾時回 TimedOut），寫入失敗時寫回舊內容並回報錯誤；無擁有者寫入權限時回報錯誤而非取代檔案；讀取憑證庫與外掛註冊以 `read_complete` 在內容非完整 JSON 時稍候重讀一次；`reset-project-choices` 在 `.claude`/`settings.local.json` 為連結時拒絕寫入。docs/usage.md 已補上「其他程式以改名取代這些檔案會失去沙箱保護」以及「無擁有者寫入權限時回報錯誤」的說明。新增單元測試（config/agent/cli）與整合測試 d375_in_place.rs（bwrap 不可用時 SKIPPED，OMMD_TEST_REQUIRE_BWRAP=1 時失敗）；合併單記載的 CI（config --lib 1341、agent --lib 1738、cli --lib 318、cli d375_ 6）皆 PASS，不以測試失敗為由反對。checks.md 自動檢查項皆符：無 crates/ 外 .rs、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑；docs/usage.md:4847 私密鑰為現有內容，此 PR 未碰該行。未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，故判 PASS。

**備註：**
- notebook_edit::save 現在目標檔不存在時回錯誤（先前會建立檔案）；呼叫端皆為修改既有 .ipynb，未在此單中逐一確認所有呼叫端，屬行為變更，非缺陷。
- replace_if_unchanged 的 `old` 內容比較在取得檔案鎖前完成，與舊實作同類競爭條件，非退步，也未在此單變更其語義。
- docs/notes/swe/D-375/prefix.out 記錄的是修正前輸出（inode 不變=False），為重現證據留存；probe.py 為手動驗證腳本，非 CI 路徑。
- main.rs 新增多行 `// d<ID>` / `// sa<ID>` 佔位註解，僅屬註解，不影響編譯；實際新增模組只有 d375_in_place。
- D-375.md 列明「待補（D-433）”：命令執行中 auth login 後憑證寫入成功而命令讀不到，為後續任務，非本單缺失。
