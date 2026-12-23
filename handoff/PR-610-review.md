**Task ID:** PR-610-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #610（分支 `pr/git-guard-backport-scope`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 681177a87c55e95edadd082d74d5dd32f20e32e2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/PR.diff | 292／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-610/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `681177a87c55e95edadd082d74d5dd32f20e32e2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-610-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 681177a87c55e95edadd082d74d5dd32f20e32e2
**Review：** FAIL

- scripts/py/backport_branch_guard.py｜實作缺陷｜變數有先前值時，後續設定漏記，建立 backport 分支被放行（防護回歸，舊規則比對整段會擋）。assign() 只認簡單指令開頭的 `NAME=值`，但 hook_lex 把 `then`／`do`／`else`／`{` 與其後的設定放在同一個簡單指令，ASSIGN_RE 也不認 `NAME+=值`。例一：`BR=""; for t in ZT-1; do BR=$t-backport-v1.2.3; git worktree add -b "$BR" /w/x main; done`；例二：`BR=ZT-1-swe-5; if true; then BR=ZT-1-backport-v1.2.3; fi; git checkout -b "$BR"`；例三：`BR=ZT-1; BR+=-backport-v1.2.3; git checkout -b "$BR"`。三例的 env 都只有舊值，展開後不含 `$` 也不符 bp() → exit 0。與檔頭、guards.md 宣稱的「多次設定每個值都查」「fail-closed」不符。建議：assign() 先略過 shell 保留字（then／do／else／elif／if／while／until／{／!，同 hook_head），`+=` 以既有各值串接；`for NAME in`、`read NAME` 等無法追蹤的改寫把該名稱改記為無法展開；補上述測試
- scripts/py/backport_branch_guard.py｜實作缺陷｜分支名由 xargs 提供時漏擋（防護回歸）：`echo ZT-1-backport-v1.2.3 | xargs git checkout -b`、`echo ZT-1-backport-v1.2.3 | xargs -I{} git worktree add -b {} /w/x main`。取得的名稱是空字串或 `{}`，bp() 與 strict 的 `$` 判斷都不成立 → exit 0；舊規則會擋。建議：strict 時建立旗標後的名稱為空，或指令經 xargs／parallel 且名稱無法靜態得知，視為建立；補測試

上一輪兩項的原例（單次設定的變數、合併短旗標 `-fb`／`-qb`／`-qc`）已修正，`--detach` worktree 加 merge backport 分支的誤擋也已解除；reference 檔有同步，未見憑證外洩、暫存檔或無關改動（自動檢查列出的 master_key 都是路徑規則或測試既有文字）。以上由靜態追蹤 lib-hook.sh hook_lex 與 backport_branch_guard.py 得出，review tab 沒有 Bash，未實際執行測試。
