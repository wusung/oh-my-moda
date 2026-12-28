**Task ID:** PR-925-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #925（分支 `pr/swe-fix-ommd-worktree`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9e74a01919372beb534e07472dfe6ddc73f52567
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/PR.diff | 358／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-925/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9e74a01919372beb534e07472dfe6ddc73f52567`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-925-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9e74a01919372beb534e07472dfe6ddc73f52567
**Review：** PASS

檢查摘要：兩 commit（3a6f4bada、9e74a0191）共 7 檔、358 行新增／2 行刪除，皆為 scripts/ 與 .claude/skills/oh-my-moda-workflow/reference/ 的流程防護改動，未碰 crates/ 程式碼、無資源／策略面路徑（故 PASS 後由 platform 以 merge commit 合入，不需使用者 GitHub 合併）、無備份暫存檔、無衝突標記、無憑證痕跡，與 checks.md 自動檢查一致。

wt_in_use.py 契約為 rc 0＝被佔用、rc 1＝可用，三處呼叫端（herdr-prompt-guard.sh tab create、swe-fix-start.sh 取號前）皆依此解讀：rc 0 時 tab create 被 deny、swe-fix-start 輸出 SWE-FIX SKIP 原因並以 0 結束；與 roles.md §2「worktree 佔用檢查」、automation.md 規則 10 述說一致。由 swe-ommd 佔用時，swe_fix_notify_ommd.py 以 .pump/.swe-fix-ommd-notified-<id> 去重，將退回檔送到其 pane（一次一份）。新增 scripts/tests/test_wt_in_use.py 覆蓋五種佔用／可用情況。改動達成兩 commit 宣稱目的：防止 swe-fix-start 重開 swe-ommd 佔用的 worktree，並以 tab create hook 同步擋住 lead 手動開 tab 指向佔用中的 worktree。

**備註：**
- herdr-prompt-guard.sh 註解寫「錯誤時 fail-closed」，但 wt_in_use.py 非預期崩潰（rc 非 0/1，如 argparse 錯誤 rc=2）會被當作可用放行，與「fail-closed」註解不符；實務上 wt_in_use.py 對子行程與檔案錯誤已兜底，屬極小風險，建議 coordinator 後續改註解或補 crash 擋下，不列為 FAIL。
- test_wt_in_use.py 註解「main() 呼叫 sys.exit，需捕捉」與實作不符（main() 僅回傳整碼，sys.exit 僅在 __main__ 呼叫），測試邏輯本身不受影響，僅為文件筆記誤植，不列為 FAIL。
