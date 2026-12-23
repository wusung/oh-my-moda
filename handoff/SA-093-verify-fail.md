**Task ID:** SA-093
**來源：** 推進器（pr_pump.py scan）：分支 `SA-093-swe-20261576` 的 PR #262 與 main 衝突（head 4d03436ca57ec29857f020b430a0d41dc7b70df6），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20261576 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #291 CI FAIL（run 50102209535）（head 0679bea9d1040e1a98b2c3e2b13c0d04c577a8f5）
**來源：** 任務分支 `SA-093-swe-20261647` 的 PR #291 CI FAIL（run 50102209535）（head 0679bea9d1040e1a98b2c3e2b13c0d04c577a8f5），PR https://github.com/wusung/oh-my-moda/pull/291
**失敗項目**：CI FAIL（run 50102209535）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50102209535 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## lead 指示（2026-12-23，PR #716 的 CI 編譯失敗）
**分支／worktree：** `SA-093-swe-20262300`／`/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-20262300`（上面 #262、#291 兩段是舊分支，已失效）。
**原因：** 語意衝突，git 不會報。main 併入 D-193（#710）後，`bash_script::Item` 多了 `Brace`、`Coproc`；`crates/oh-my-moda-config/src/settings/sandbox/excluded.rs` 的 `all_excluded` 沒處理，CI 以 E0004 編譯失敗（lint、build-test、windows-build 都是同一個錯）。
**修法：**
1. 在該 worktree `merge main`（不要 rebase）。
2. `Brace`、`Coproc` 與 `Group`、`Open` 同列，回傳 `false`：命令留在沙箱內。`{` 在 D-193 之前屬於 `Open`，這樣行為不變。**不要改用 `_ =>`**，保留逐一列出，日後新增種類時才會編譯失敗，不會默默離開沙箱。
3. 在 `excluded/tests.rs` 加案例，`excludedCommands` 為 `["docker *"]` 時仍須留在沙箱：`{ docker ps; }`、`coproc docker ps`、`docker ps && { docker ps; }`。
3b. **一併完成 D-212（PM 2026-12-23 裁決：#716 退回時併入；取代原單做法 8 與 AC-073-05 舊文）。** `excludedCommands` 的比對改照 Claude Code 2.1.357：
   - 沒有萬用字元的項目，須與整個命令完全相同：`["docker"]` 只放行 `docker`，`docker ps` 留在沙箱。
   - `名稱 *` 符合帶或不帶參數：`["docker *"]` 放行 `docker` 與 `docker ps`。
   - 含命令替換（`$(…)`、反引號）的命令一律留在沙箱，即使每一段都列入：`["mytool *", "echo *"]` 時 `mytool $(echo hi)` 留在沙箱。
   - 以 `&&`、`;`、管線連接時，每一段都符合才離開：同上設定，`echo a && mytool x` 離開；`mytool x; touch 外部` 留在沙箱。
   - `"*"` 代表全部，維持不變。程序替換、變數展開、前綴環境變數、`env`／`sudo` 包裝、重新導向，sa 尚在實測；條文未定前一律留在沙箱。開工時先查 REQ-073 是否已有新條文，有就照條文。
   - 上述各例都寫成測試，先確認舊實作會失敗。`docs/usage.md` 的範例改為 `docker *`，並寫明目前 `allowUnsandboxedCommands` 沒有作用。
   - PR 說明與 commit 訊息註明含 D-212。NFR-073-01、git worktree 提交（SA-353）、沙箱外重試（SA-354）不在本輪範圍。
4. 併入後重新檢查 SA-093 其他用到 `bash_script` 的地方，確認 D-193 的解析變更沒有讓命令更容易離開沙箱。
5. 跑完整 workspace 測試，含真實 bwrap 的 `sa093_sandbox_fs`，再重推。
