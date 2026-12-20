**Task ID:** PR-452-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #452（分支 `pr/regress-home-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** bd363c43dbce46f7066146032faf56503e3c2189
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/PR.diff | 453／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bd363c43dbce46f7066146032faf56503e3c2189`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-452-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bd363c43dbce46f7066146032faf56503e3c2189
**Review：** FAIL
- scripts/regress-acceptance.sh｜實作缺陷｜主跑回傳 86（腳本已改動 Claude Code 設定）時，第 332 行只設 r=FAIL、HGSTOP，仍進入第 334～339 行的失敗分類；任務已有 ACCEPTANCE PASS 且上一份報告未列（新任務，正是 SA-089 這類情況）時會呼叫 base_fails，用基準執行檔在真實 HOME 再跑一次同一支已知會破壞設定的腳本，第 340 行的 break 要到這之後才執行。結果與「命中即中止本輪、只偵測不寫」相反：使用者 ~/.claude.json／~/.claude/settings*.json 可能被再破壞一次（例如 Claude Code 在兩次執行之間補回的 projects 條目被第二次 purge 清掉）。修正：rc=86 時直接把該 id 加入 newfail 並 break，不進入 prevtxt／base_fails 分類；release-e2e 補一個「新任務＋BASEBIN 存在＋腳本改 Claude 設定 → 基準不重跑」的案例。

其餘部分已核對：regress_home_guard.py 的快照（私有暫存、0600）、~/.claude.json 只在 projects 條目消失／信任旗標由 true 變非 true／檔案消失或非 JSON 時判為破壞性改動、Claude 設定不還原不搬移、~/.ommd/settings.json 以複本還原或把新建檔改名移開、憑證路徑排除清單、.regress-skip 解析與 SKIP 列，以及 lifecycle.md／scripts.md 的同步說明，都與 commit 宣稱一致。checks.md 標記的 test_regress_home_guard.py:125（master_key）只是假 HOME 內的測試路徑字串，不是憑證外洩。release-e2e 每個案例都用假 HOME，新增案例不會寫到真實 HOME。順帶提醒（不影響判定）：任何驗收腳本或 moda_env 自己以 exit 86 結束時，也會被當成 HOME-GUARD 中止。
