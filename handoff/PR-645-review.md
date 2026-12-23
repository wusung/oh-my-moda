**Task ID:** PR-645-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #645（分支 `pr/release-empty-rc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d2860318fa96c9b551ba137e38f4731d95d97367
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/PR.diff | 524／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-645/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d2860318fa96c9b551ba137e38f4731d95d97367`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-645-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d2860318fa96c9b551ba137e38f4731d95d97367
**Review：** FAIL
- scripts/py/rc_same_tree.py｜實作缺陷｜absorb() 把這輪合併的承載 commit 一律改記為「基底 rc commit」（`out[c] = a.base if car in fresh else car`），但合併清單第二欄在 release.sh 是 revert 的對象：line_state 遇到「main 已 revert」或「計畫排除」時以 `REVS+=("${CAR[$c]} …")` 取承載，apply_items 對它執行 `git revert [-m 1] <承載>`，並從 NEWM 移除所有承載等於它的項目。基底 rc commit 是該 rc 最後套用的那一項，常與被記入的合併無關，結果會靜默 revert 掉別的修正，真正要拿掉的內容仍留在本線。以本 PR 的 ER 段為例：rc.2 依序合併 ZT-905、ZT-907 兩個 backport，頂端是 ZT-907 的合併；ZT-905 的 forward-merge（m5）被記為承載＝rc.2。之後 main revert m5，下一個 rc 會執行 `git revert -m 1 <rc.2>`，拿掉 ZT-907、留下 ZT-905，且沒有衝突或錯誤。sha 鍵 backport 記入後再以計畫排除該任務，路徑相同。修正方向：承載記為基底歷史中真正帶入該內容的 commit；找不到時用明確標記，讓 line_state／apply_items 對這種項目 FAIL 交 triage（或要求 backport 取代），不可拿基底 commit 去 revert。請補 e2e：記入後在 main revert 該合併（以及計畫排除該任務），斷言其他修正仍在、不會靜默出錯誤內容的 rc。
- scripts/release.sh｜需求待釐清｜內容相同時只改寫基底 rc 的合併清單，不更新 docs/releases/v<rc>.md 的「- 任務：」。該欄在正常出版時只列合併已進清單的任務（listed），而 promote_check 以 `rc_field "v$SV" 任務` 作為 promote_gate.py 的 --ids。若本線任務的合併在基底 rc 時尚未進清單、這次才被記為已含，它不會出現在該欄，正式版的任務判定檢查也就不會涵蓋它（原本由新 rc 的報告列出）。請確認是否要補記任務，或由 promote_check 另行納入。

審查方式：讀完 PR.diff 全部內容，並對照 main 上的 scripts/release.sh（line_state、apply_items、release_line、promote_check）與 scripts/lib-release.sh（tag_manifest、_replay）靜態推演；沒有執行測試，上述 revert 情境未實跑。

其餘核對沒有發現問題：tree 比對失敗或出錯時照常出 rc；凍結線 rc.1 重試不適用；release_hot.py 的結案標記、歸線與時間判斷和文件一致；每條線開跑前重讀計畫後重新推導版號線，dry-check 不受影響；reference 兩檔已同步更新；未見繞過防護、憑證外洩或備份暫存檔。
