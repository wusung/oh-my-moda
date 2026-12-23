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
3b. **一併完成 D-212（PM 2026-12-23 裁決：#716 退回時併入）。** 依 REQ-073 FR-073-04、AC-073-05 與該檔的實測表實作（e287ab373，併入 main 後就在 worktree 內）；取代原單做法 8。本段與條文不同時以條文為準。
   - **採白名單判定：** 只有條文列為可離開的寫法才離開沙箱；清單外、看不懂、解析失敗的一律留在沙箱。
   - **`"*"` 不再直接放行。** 目前 `is_command_excluded` 開頭遇到 `*` 或整串相同就回傳 `true`，這個捷徑要移除，改成先通過白名單檢查再比對模式。`Bash(…)` 寫法與空字串不符合任何命令，檔頭註解一併改。
   - **可以離開的也要做到：** 一般變數展開、`2>&1`、`>&2`；`timeout`、`nice`、不帶選項的 `env` 等前綴先去除，去除前後的文字都可用來比對。
   - **解析後的字詞不夠用，需要看原文：** 命令名稱是否加引號、單引號內的 `$(`、兩個空白、沒加引號的 `{a,b}`、`2>&1` 與 `2>/dev/null` 的差別。不要為此改變 `bash_script` 既有欄位的意義，權限判定也在用它；swe-20262330（SA-323）正在改相鄰檔案，需要新欄位時只增加、不改舊的。
   - **放在新檔：** 白名單判定在 `settings/sandbox/excluded/` 下另開模組，不塞進 `excluded.rs`。
   - **測試：** AC-073-05 的每一例與實測表的每一列都寫成單元測試，先確認舊實作會失敗；AC-073-05 另以真實 `bwrap` 做端對端測試，用假 `docker` 記錄到外部目錄。
   - **文件：** `docs/usage.md` 的範例改為 `docker *`，列出一律留在沙箱的類別，並寫明目前 `allowUnsandboxedCommands` 沒有作用。
   - PR 說明與 commit 訊息註明含 D-212。NFR-073-01、git worktree 提交（SA-353）、沙箱外重試（SA-354）不在本輪範圍。
4. 併入後重新檢查 SA-093 其他用到 `bash_script` 的地方，確認 D-193 的解析變更沒有讓命令更容易離開沙箱。
5. 跑完整 workspace 測試，含真實 bwrap 的 `sa093_sandbox_fs`，再重推。

## 重驗：PR #716 CI FAIL（run 51289481990）（head 6f3dd7cae7e14df314d53beae50e4056328d9e02）
**來源：** 任務分支 `SA-093-swe-20262300` 的 PR #716 CI FAIL（run 51289481990）（head 6f3dd7cae7e14df314d53beae50e4056328d9e02），PR https://github.com/wusung/oh-my-moda/pull/716
**失敗項目**：CI FAIL（run 51289481990）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 51289481990 build cargo build 失敗

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## lead 指示（2026-12-23 18:05，PR #716 第二次 CI 失敗，run 51302595624，head 50f0d9c76）
上一節的編譯失敗已在 50f0d9c76 修好。這次是 3445 項測試有 16 項失敗，都要處理；已讀到的都在 `sa093_sandbox_fs`。

**已查到的事實：**
- CI 的 runner 映像現在是 `ubuntu-26.04`。`real_bwrap()` 的探測在 CI 成功，所以測試沒有跳過。
- 失敗測試的命令全部在沙箱外執行，例如 `a_star_does_not_release_everything` 的 `docker 1`～`docker 14`。
- 產品的 `availability.rs` 需要 `bwrap` 與 `socat` 都在；`real_bwrap()` 只探測 `bwrap`；`ci.yml` 沒有安裝 `socat`。

**推論（尚未重現，請先驗證）：** CI 有 `bwrap`、沒有 `socat`，產品判定沙箱不可用，警告後照常執行，測試卻以為可用。

**要做的事：**
1. 本機以沒有 `socat` 的 `PATH` 執行 `sa093_sandbox_fs`，確認失敗清單與 CI 相同。不同時先查出真正原因，不要照推論修改。
2. `real_bwrap()` 改為與產品相同的條件：`bwrap` 探測成功，而且找得到 `socat`。缺 `socat` 時印 `SKIPPED` 與原因；設 `OMMD_TEST_REQUIRE_BWRAP=1` 時改為失敗。`missing_socat_is_unavailable` 自己組 `PATH`，不需要真的 `socat`，不要因此跳過。
3. 管線接直譯器（REQ-073 FR-073-04，54a7c89a6，屬 D-212 驗收）：`docker ps | sh`、`| bash`、`| sh -s`、`| python3 -`、`| xargs docker x` 一律留在沙箱，模式為 `["docker *", "sh *"]` 或 `["*"]` 都一樣。
   - 讀碼結果：`runs_a_file()` 在沒有參數時回傳 false，所以 `docker ps | sh` 目前沒有放行。
   - 現有測試只有 `["*"]` 配 `echo x | sh`。請補上述命令在兩組模式下的單元測試，並在 `sa093_sandbox_fs` 補一項真實執行的測試。
   - 讀碼看到的缺口：`docker ps | sh /dev/stdin`、`| bash /dev/fd/0`、`| python3 /proc/self/fd/0` 的第一個參數不是選項，會被當成腳本檔而放行。改為管線右側是直譯器時一律留在沙箱，並補測試。
4. 反斜線、行末接續、`nice -n 10` 等便利寫法另立 SA-358，本輪不做；留在沙箱不算錯。
5. 併入最新 main，跑完整 workspace 測試，再加跑一次 `OMMD_TEST_REQUIRE_BWRAP=1` 的 `sa093_sandbox_fs`。Reply 附兩次的通過數，以及第 1 項的重現結果。

6. **不要改 `sa210_fixed_bar.rs`（PM 裁決，取代 lead 先前的指示）。** 第 16 項失敗 `ac2_ac3_busy_layout_and_typing` 是已登錄的時序問題，屬 D-173；已改的部分請還原。CI 再遇到同一項時先重跑，重跑仍失敗就通知 lead。
7. **PM 補充（fc5930e58）：**
   - 第 3 點已核准，包含右側直譯器讀一般腳本檔的情況（例如 `docker ps | sh x.sh`）。
   - 測試另含帶路徑與前綴的寫法：`docker ps | /bin/sh`、`| env sh`、`| nohup sh`、`| timeout 5 sh /dev/stdin`，兩組模式都要。
   - 不得為了讓 CI 通過而改產品的降級行為（FR-073-08）。
   - 第 5 點設 `OMMD_TEST_REQUIRE_BWRAP=1` 的那次執行，須在有 `bwrap` 與 `socat` 的機器（本機即可）以最後要推的 commit 執行，並把 commit、指令與 `test result` 行寫進 PR 說明。這是合入條件。

不要改 `.github/`；CI 安裝 `socat` 由 coordinator 處理（`CI-bubblewrap-coordinator.md`）。在那之前 CI 綠燈不代表驗過隔離，以本機真實執行的結果為準。
啟動 `ommd` 的測試要設 `OMMD_TRUST_WORKSPACE=1`，`OMMD_TMPDIR` 指到測試自己的暫存目錄。測試在前景執行，不要用 `&`。

## 重驗：PR #716 review agent FAIL（head 50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6）
**來源：** 任務分支 `SA-093-swe-20262300` 的 PR #716 review agent FAIL（head 50f0d9c76eedaf7e5cca753a31e0bc7ef275e9e6），PR https://github.com/wusung/oh-my-moda/pull/716
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-093｜實作缺陷｜(1) `denyRead` 途中的符號連結可被命令換掉，下一個命令就讀得到；(2) `allowWrite` 路徑可被命令改成指向外部的連結，下一個命令就寫得到；(3) 管線接 `sh /dev/stdin` 會離開沙箱；(4) 測試的 `real_bwrap()` 沒有檢查 `socat`，本 head 的 CI 失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-093` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## lead 指示（2026-12-23，review 的 (1)、(2)）
與前一節 lead 指示的第 1～7 點同一輪完成，一次重推；(3)、(4) 已在前一節。lead 讀過 `policy.rs`、`mounts.rs`，情境與程式碼相符，但沒有執行。先寫出會失敗的真實 `bwrap` 測試，再修正；若測試本來就通過，在 Reply 附輸出說明。細節見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-716-review.md` 的 Reply。

**A. `denyRead` 不能跨命令解除**
- `denyRead` 解析前的路徑與 `denyWrite` 一樣列入連結的檢查與還原，包含連結指向另一個可寫目錄內連結時的每一層中間連結；`denyWrite` 的中間層一併補上。
- 會話內曾經隱藏過的實際位置持續隱藏，不因連結改變而解除；設定檔本身改掉 `denyRead` 時除外。
- 測試：工作目錄內 `secrets` 是指向外部目錄的連結；命令一換掉連結（含改名、刪除重建、換掉中間層），命令二讀原本的實際位置必須失敗。

**B. `allowWrite` 不能被命令擴大**
- 可寫範圍在會話開始時解析並固定，之後的命令沿用，不重新跟隨連結；設定重新載入而新增的項目，在載入時解析一次。
- 會話開始時不存在的項目，之後由命令建立時：位於已可寫的範圍內，不需要另外加入；解析後落在既有可寫範圍外，就不得加入。
- 附加工作目錄套用相同規則。
- 測試：`allowWrite: ["build"]`，命令一執行 `ln -s "$HOME" build`，命令二寫入家目錄必須失敗。另測 `build` 原本就是連結而被換掉、`a/b` 先搬走 `a` 再建連結、附加目錄位於可寫目錄內。
- 正向對照：會話開始時已存在的 `allowWrite` 目錄（含使用者自己建的連結）仍可寫；命令建立一般目錄 `build` 後仍可寫入。

會話狀態的存放位置由 swe 決定，但主會話與子 agent 必須共用同一份，互動、`-p`、`--background` 都適用。與條文不符或做不到的地方寫在 Reply，不要默默縮小範圍。
