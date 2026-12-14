**Task ID:** PR-134-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #134（分支 `pr/swe-decide-lead`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** b2c6af25eabff50d0ea9a0340de271473b737071
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-134/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-134/PR.diff | 3／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-134/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-134/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-134/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b2c6af25eabff50d0ea9a0340de271473b737071`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-134-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b2c6af25eabff50d0ea9a0340de271473b737071
**Review：** PASS

判定：PASS。PR #134（pr/swe-decide-lead，head b2c6af25eabff50d0ea9a0340de271473b737071）共 2 檔、3 增 1 刪，單一 commit「herdr-prompt-guard：decide 階段的 swe tab 可關（lead 結案後釋放名額）」，與 commit 訊息一致。

scripts/hooks/herdr-prompt-guard.sh：`done) ;;` 改為 `done|decide) ;;`，允許 swe_facts 判定為 decide（派工單 ## Reply 回報「無變更／請 lead 裁決」、分支相對 main 0 commit、無未提交改動）的 swe tab 關閉以釋放名額。與 scripts/py/swe_facts.py 決策（2026-12-14、SA-216；reference/scripts.md 已記載）語義一致；decide 表示「沒有可遺失的改動」，關 tab 不致遺失工作，不擋屬正確。

scripts/tests/hooks-test.sh：新增 ZT-904 decide 階段測試（fresh worktree、0 commit、## Reply 寫「結論：功能已在 main，無變更，請 Lead 裁決。」→ 預期 allow 關 tab），結束後刪除交接單並移除 worktree，與既有測試模式一致。

檢查：diff 內無認證或憑證路徑外洩（checks.md 列出的 hooks-test.sh:701/702 為既有 gh 憑證守衛測試夾註，本 PR 未觸及）；無備份／暫存檔、無衝突標記、無 crates/ 以外的 .rs 與無關改動；decide 階段已隨 sweep_facts.py／lib-roles.sh／reference/scripts.md 同步記載，無需另改 reference 檔。scripts/hooks/** 屬資源類／策略面（user-merge 清單），PASS 後不自動合併，由使用者在 GitHub 按 Merge（merge commit），此為流程備註，不影響判定。
