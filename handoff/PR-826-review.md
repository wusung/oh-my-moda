**Task ID:** PR-826-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #826（分支 `pr/swe-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b8b1650fa504e14ff1c2a1a168e872369608f17e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-826/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-826/PR.diff | 55／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-826/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-826/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-826/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b8b1650fa504e14ff1c2a1a168e872369608f17e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-826-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b8b1650fa504e14ff1c2a1a168e872369608f17e
**Review：** FAIL
- scripts/hooks/herdr-prompt-guard.sh｜實作缺陷｜新階段 held 未同步到關 tab 防護。重現：swe 派工單有 `**停放（lead 裁決）：**`、worktree 有未提交改動，執行 `herdr tab close <該 swe tab>`。scripts/hooks/herdr-prompt-guard.sh:112-117 的 case 沒有 held，落入 `*` → deny「事實核對尚未完工（階段 held）…請用 herdr agent prompt 催它完成這一步再關」，與本 PR「不催 swe、關 tab 釋放名額」相反。同檔 108 行的備份放行只列 dev／handoff／fix／seal／prep，改前屬這些階段且備份新鮮的分頁可關，寫入標記後連備份也擋（既有行為消失）；109-111 行的等前置 PR 放行只認 handoff，同樣失效。修正方向：held 加入 113 行放行分支，並在 scripts/tests/hooks-test.sh 補案例。

其餘部分核對結果：推進器端的 held 分支、swe_close.py 接受 stage＝held 並套用背景工作與改派核對、已合入者優先判 wait，皆與 commit 目的相符。本次為只讀審查，未執行測試。

**備註：**
- 本單引用的 file:line 是本機主 tree（改前版本）的行號。
- scripts/py/work_audit.py:687-699 不認停放標記：held 分頁被自動關閉後，若 backlog 仍 In Progress 且無 PR 紀錄，推測會列 ORPHAN 送 coordinator；建議比照等前置 PR 停放處理。
- swe_facts.py 的 held 判定只在 worktree 存在時生效，且排在 prep 分支回傳之後：prep/* 或尚未建 worktree 的停放單仍會被催。
- HOLD_RE 不排除 ``` 區塊內的標記行（park_wait 的標記規則有排除）。
- scripts/tests/test_swe_facts_stage_order.py：LeadHold 加在 `unittest.main()` 之後，直接以檔案執行時不會跑到；CI 用 discover，不受影響。建議移到該行之前。
