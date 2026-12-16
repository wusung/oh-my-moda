**Task ID:** MAIN-CI-fail-41b923d90cb2
**From:** lead（wD:pT）
**To:** swe-20261519 (pane wD:p1E4 取代位置，tab 待建)
**Background:** main CI lint 坏了：PR #218 (SA-089 purge) 合入 main（merge commit 41b923d90cb2）後，oh-my-moda/crates/oh-my-moda-cli/src/args.rs = 802 行，超過 FILE_MAX=800，擋下所有後續 PR lint（#221、#222）。分類：實作缺陷，擋部署。triage 單 handoff/MAIN-CI-fail-41b923d90cb2-verify-fail.md 已詳載 root cause。
**Assignee:** swe-20261519
**Scope:** 純搬移拆分 args.rs，不改行為。將 args.rs 中與各子命令相關的 `clap::Args` 結構體拆到對應的 `commands/<名>/args.rs`（或 `commands/args/<名>.rs`），args.rs 僅保留頂層 `Args` Parser 與子命令 `Commands` enum 的分派宣告；每個新檔在對應模組的 `mod.rs` 清單加一行（依字母序插入）。使每個 `.rs` ≤ 800 行，module_lint --report 無新違規。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519/oh-my-moda
**Acceptance Criteria:**
- `cargo check --workspace --tests` 通過
- `cargo test --workspace --no-fail-fast` 通過
- `python3 -I scripts/py/module_lint.py --report` 無新違規（args.rs 行數 ≤ 800，或已加入 baseline 並只下修）
- CI lint job PASS（由 GitHub Actions 最終判定）

**Steps (依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據):**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-verify-fail.md，確認 root 為 args.rs 802 行 > 800。
3. Read /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519/oh-my-moda/crates/oh-my-moda-cli/src/args.rs 全檔（先 Read 再 Edit）。
4. 拆分 args.rs：將各子命令 `clap::Args` 結構體移至 `crates/oh-my-moda-cli/src/commands/<名>/args.rs`（依字母序放入對應 mod 清單），args.rs 保留頂層 Args 與 Commands enum 分派。純搬移，不夾帶行為改動。
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519/oh-my-moda && cargo check --workspace --tests（貼最後結果行；失敗先修到通過）。
6. Bash：cd ... && cargo test --workspace --no-fail-fast（貼最後 test result 行；失敗先修到通過）。
7. Bash：cd ... && python3 -I scripts/py/module_lint.py --report（確認 args.rs ≤ 800，無新違規）。
8. 在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519/docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md（有就讀；無則建立）檔尾加一節 `## 2026-12-16 swe-20261519 MAIN-CI-fail`：**結果**、**根因**、**教訓**，各 1～3 行、只寫事實。
9. git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-41b923d90cb2-swe-20261519 add <自己改的檔案…> docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md；git commit -m "MAIN-CI-fail: args.rs 拆分子模組修復 lint 800 行上限" -- <檔案…> docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md（訊息必含 Task ID）。
10. python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-41b923d90cb2 --title "MAIN-CI-fail: args.rs 拆分子模組修復 lint 800 行上限" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-merge-platform.md；不直接執行 gh、不 prompt platform）。

**範圍規則：** 只修本任務的問題（args.rs 行數超標）；不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main，release.sh 再出版）。

**Notes:** 不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）；dispatch 後在本單 Reply 寫派工單路徑。

## Reply
**Done：** coordinator 代結案（2026-12-17）。main lint 已修（args.rs 771 行，main CI 05ca82b0 success）；PR #236（MAIN-CI-fail-41b923d90cb2-swe-20261538）已合入，PR 紀錄已歸檔 handoff/archive/MAIN-CI-fail-41b923d90cb2-merge-platform.md。
