**Task ID:** PR-810-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #810（分支 `pr/repeat-d197`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f78eb2431a66b24c799d74ae392ed5f91a4aacb4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-810/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-810/PR.diff | 60／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-810/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-810/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-810/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f78eb2431a66b24c799d74ae392ed5f91a4aacb4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-810-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f78eb2431a66b24c799d74ae392ed5f91a4aacb4
**Review：** PASS

本 PR 在 `.github/workflows/ci.yml` 新增僅 `workflow_dispatch` 觸發的 `repeat-d197` job，並在 `lifecycle.md` 補一行說明。審查結果：REPEAT_TESTS 的 7 個測試名皆對應 `oh-my-moda/crates/oh-my-moda-cli/tests/<名>.rs`，且與 `oh-my-moda/tests/acceptance/D-197.sh` 的 TESTS 一致；工作目錄、manifest 路徑、toolchain 腳本與 checkout／mold／rust-cache 的 SHA pin 皆與既有 build-test 相同；新 job 無 `needs`，不進入既有 push／PR 的 needs 鏈，也不影響 ci-result.sh 判定。失敗時逐輪印出失敗輸出並以 exit 1 使 job 失敗。未發現實作缺陷、刪除既有行為、無關改動、防護繞過或憑證外洩。限制：本輪為只讀審查，未實際觸發 workflow 或執行 cargo，並行行為與 cargo 建置目錄鎖的實際表現未以執行驗證。
