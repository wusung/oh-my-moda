**Task ID:** PR-740-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-226 的 PR #740（swe 分支 `D-226-swe-20262345`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 46e9d6cc264241997073d1bc8dad36710ba28994
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-226 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-226-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/PR.part-02.diff | 1954／179 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-740/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `46e9d6cc264241997073d1bc8dad36710ba28994`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-740-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 46e9d6cc264241997073d1bc8dad36710ba28994
**Review：** FAIL
- D-226｜實作缺陷｜`tool/sandbox/policy.rs:155-156` 的 `protected()` 以現況連結判斷 `.git`、`.claude/skills` 等是否存在，沒有用登記目標。另一個沙箱命令正在移除連結時，後來的命令會漏掉這些位置的保護與登記，因此能改寫 git hooks／config 或技能檔並在結束後留存（違反 FR-073-22、FR-073-23「並行」）。情境與修正方向見下文。

依據：以下為讀碼推得，本輪只讀，沒有實際執行重現。

**情境一（git hooks）：** 工作目錄可寫，`work/.git` 是指向 `gitreal`（同在工作目錄內）的符號連結。命令一執行 `rm .git` 後停住，此時登記中有 `work/.git → gitreal`。命令二（另一會話或同時執行的命令）啟動，`policy.rs:156` 的 `root.join(".git").is_dir()` 直接看檔案系統，得到 false，`.git/config` 與 `.git/hooks` 都不列入 `read_only`，也就不會經 `resolved()` 取得登記目標。結果有兩種：命令二可直接寫入 `gitreal/hooks/pre-commit`；或等命令一結束、連結還原後，再把 `.git` 換成自己的目錄或連結，因為命令二沒有登記該連結，結束時不會還原。之後使用者在沙箱外執行 git，就會執行換上的 hook。

**情境二（技能與命令）：** `work/.claude → dot`，且 `dot/skills` 已存在。命令一移除 `.claude` 後，`policy.rs:155` 的 `symlink_metadata()` 回 `NotFound`，命令二不保護 `.claude/skills`、`.claude/commands`、`.claude/agents`，可直接寫入 `dot/skills/`。連結還原後，後續會話會載入這些內容。`SETTINGS` 所列設定檔不受影響，因為它們不論是否存在都列入，並經登記目標解析。

**修正方向：** 判斷存在與否之前，先以 `ctx.links.walk()` 取得登記目標，再對解析後的路徑檢查；`.git` 的 `is_dir()` 也要區分「確定不是目錄」與「讀不到」。補兩項端到端測試：命令一移除連結期間啟動命令二，分別嘗試寫入目標內的 hooks／skills，以及在命令一結束後換掉連結；兩者都應失敗或被還原。

其餘核對：前一輪退回的三個情境與上層權限問題，從程式與新增測試看都已處理；登記檔的權限、原子寫入、鎖與最早目標優先符合 FR-073-23；AC-073-41～44 都有對應測試。沒有發現與任務無關的改動、備份檔、巢狀目錄或憑證。NFR-073-01（20 ms）在 PR 說明中自述本次無法確認，重推前請在負載較低時重量一次；此項不是本次 FAIL 的理由。
