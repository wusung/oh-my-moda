**Task ID:** PR-834-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #834（swe 分支 `D-187-swe-20262441`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3652bedb614c4fa13a09e6abb2dd6c650355c3e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-01.diff | 1612／46 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3652bedb614c4fa13a09e6abb2dd6c650355c3e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-834-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3652bedb614c4fa13a09e6abb2dd6c650355c3e6
**Review：** FAIL
- D-187｜實作缺陷｜背景工作階段的 daemon 沒有登記。`main` 先執行 `enroll()`（oh-my-moda/crates/oh-my-moda-cli/src/main.rs:106、active_registry.rs 的 `enroll`／`remove_on_exit`），之後 oh-my-moda/crates/oh-my-moda-cli/src/commands/background/daemon.rs:75 以 `daemonize` 做兩次不經 `exec` 的 fork。daemonize 0.5.0 的兩個中間父行程都呼叫 `std::process::exit`（lib.rs:343、378），觸發 `atexit` 刪掉原 PID 的登記；存活的 daemon 是新 PID、沒有登記，並繼承 non-dumpable。重現:Linux 上以部署版（執行檔不在 `target/` 下）執行 `ommd --background -p <耗時提示>`，執行期間 `~/.local/state/oh-my-moda/active/<daemon PID>` 不存在；`scripts/py/proc_guard.py` 的 `probe` 走「沒有登記」分支（comm＝ommd、environ 讀不到），涵蓋所有路徑。結果是只要有一個背景工作階段在跑，`wt-cleanup.sh`、`tmp_gc.py`、`sandbox_gc.py`、`wt_target_gc.py`（normal 模式）就把所有候選目錄判為使用中，清理全面停擺，`park_wait.py` 也一律 HOLD。這也不符合 `docs/usage.md` 本次新增的「ommd 會把工作目錄、執行檔路徑……登記」。修正方向:daemonize 之後以新 PID 重新登記，且 `ENTRY`（`OnceLock`）要能換成新路徑，否則 daemon 結束時不會刪除自己的登記；測試應斷言執行中的 daemon PID 有登記檔。

其餘核對項目：`exec_cwd::set` 與 `--worktree` 的登記接線、`tmp_gc.py`／`wt-cleanup.sh` 的登記讀取失敗關閉、前次退回的 SIGTERM 與清理腳本缺口，靜態閱讀未發現其他可重現缺陷。本輪只讀，未執行測試。

**備註：**
- PM 2026-12-25 裁定 (b) 要求 fd 已知限制同時寫入 `docs/changelog.md`。本 PR 只寫了 `docs/usage.md`；changelog 依 release.md:152 只由 PM 撰寫，請 PM 於 D-187 版本段補上，不需 swe 修改。
- `proc_guard.py` 的開發版例外（argv0 在 `target/<profile>/` 下且沒有登記時只看命令列）是失敗關閉的缺口，已在 PR 說明列出，屬設計取捨。
- 行程仍在而登記格式錯誤時全部不刪；舊格式殘檔的 PID 若被長駐的無關行程重用，`prune_stale` 不會清掉它，清理會停到該行程結束。
- `mount_by_statx` 只在 `ENOSYS` 時退回；以 seccomp 對 `statx` 回 `EPERM` 的舊容器環境會直接回錯誤（推測性，未驗證）。
- checks.md 列出的 `scripts/tests/hooks-test.sh:813`、`814` 疑似憑證不在本 PR 的改動行內。
