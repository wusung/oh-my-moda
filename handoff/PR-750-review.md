**Task ID:** PR-750-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #750（分支 `pr/docs-inner-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3ca52d56baeb420e1a08da586a75b39b412bd673
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/PR.diff | 501／17 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-750/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3ca52d56baeb420e1a08da586a75b39b412bd673`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-750-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3ca52d56baeb420e1a08da586a75b39b412bd673
**Review：** FAIL
- scripts/py/inner_docs_guard.py｜實作缺陷｜`_clean` 沒有處理引號外的續行（`\`＋換行）：反斜線分支把兩個字元原樣留下，`shlex`（posix）再把它解成內容為換行字元的 token，不是空白。結果指令名或 cp／mv 目的地判錯，不報錯直接放行：(1) `cd <WT>/oh-my-moda && \⏎  cp /tmp/a.md docs/notes/swe/A.md` 的指令名變成換行字元，cp／mv／touch／mkdir／tee 都不檢查，`cd` 接在續行後也不會更新 cwd；(2) `cp /tmp/a.md <內層>/B.md \⏎  && ls` 或 `… \⏎  2>/dev/null` 的最後一個參數變成換行字元，被當成目的地。這是常見的多行寫法，與 guards.md 宣稱擋 cp／mv／touch／mkdir 目標不符。請在 `_clean` 把引號外與雙引號內的 `\`＋換行整個去掉（單引號內保留；lib-hook.sh 的正規化也去掉續行），並補上述寫法的測試。

以上為讀程式碼並對照 /usr/lib/python3.14/shlex.py 推演的結果，未實際執行（本 tab 沒有 Bash）。git pre-commit 與 task_guard 規則 6 仍會在 commit／合併前擋下這些檔案，影響限於 hook 這一層。

前一輪的兩項（註解與字中 `#`、帶 fd 的重導向與 `&>`／`>|`）已修正，並有對應測試。其餘核對無問題：task_guard 規則 6 用的 diff_entries 帶 `--no-renames`；pre-commit 的合併／cherry-pick 例外；guards.md 對 PR_AUTO_REASONS 的說明與 pr_policy.py 一致；修正單／Redo 單的筆記路徑與 commit 路徑一致；自動檢查列的 moda-master-key 是既有說明文字與測試中的路徑字樣，未見憑證值。

順帶一提（不列為退回原因）：`RE_HEREDOC` 會把 `<<<"abc"`／`<<<abc` 這類 here-string 誤認為 heredoc，其後各行都不檢查；可在同一次修正加上排除 `<<<`。
