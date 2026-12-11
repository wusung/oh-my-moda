**Task ID:** PR-64-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #64（分支 `pr/platform-merge-policy`）等 review（作者、審查者、合併者分開：你只審，合併由腳本或使用者執行）。你的判定決定是否合入 main：PASS → 腳本以 merge commit 合併（碰敏感路徑則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3fa43480395fe3be6dcbd1d541dff72e433466d1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-64/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-64/PR.diff | 414／270 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-64/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-64/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-64/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3fa43480395fe3be6dcbd1d541dff72e433466d1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-64-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3fa43480395fe3be6dcbd1d541dff72e433466d1
**Review：** PASS

審查摘要：PR #64（pr/platform-merge-policy）將合併權責從推進器背景程序收斂為 platform 執行，並把合併分級的 user-merge 範圍收斂為「資源類／策略面」（.github/**、scripts/hooks/**、scripts/git-hooks/**、.claude/settings*.json、scripts/py/pr_policy.py、AGENTS.md／CLAUDE.md、scripts/cargo-limit.sh、oh-my-moda/.cargo/**、oh-my-moda/rust-toolchain.toml、.gitattributes／.gitmodules、憑證相關檔名、符號連結、pr/* 程式碼、task／fix 的 next.md／changelog.md），其餘全部 auto（含 scripts/py/**（pr_policy.py 除外）、scripts/*.sh、.claude/skills/**、tasks/**、handoff/**、docs/**、README）。推 main 前的 push_policy 類別維持較寬的 2026-12-09 清單，不放寬。新增 pr_lib.py is-platform / platform_pane 與 git-guard 規則 d，以 hook 程序自己的 HERDR_PANE_ID／HERDR_TAB_ID 查 herdr tab label＝platform，fail-closed；pr-merge.sh / pr-land.sh 的 review_merge_denied 放行 platform pane 與推進器背景 worker，拒絕其他 agent 工作階段與 herdr pane。pr_pump.py worker 不再合併 PR APPROVED，改由 scan 階段推 platform（key pr-merge-<n>-<head12>、600 秒）。所有 reference 檔（lifecycle、guards、roles、automation、scripts、release）與測試（hooks-test、pr-flow-test、test_pr_lib、test_pr_per_task、test_pr_policy、test_push_policy、test_task_merge）已同步更新，自洽。未發現明顯正確性 bug、繞過防護、憑證外洩、流程改動未同步更新 reference 檔、備份暫存檔或衝突標記。敏感路徑 scripts/py/pr_policy.py 本身在 checks.md 已標記，PASS 後不自動合併，改由使用者在 GitHub 合併。
