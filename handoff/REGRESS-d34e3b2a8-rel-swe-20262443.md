**Task ID:** REGRESS-d34e3b2a8（worktree／hooks／互動回歸：D-284 執行單元目錄改動後的 safe-mode、recap、互動畫面、SA-212 指令往返、SA-117 清單輸出）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262443
**Assignee:** rel-swe-20262443
**Background:** 部署 d34e3b2a8 後，驗收報告 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md` 中下列任務新 FAIL：D-096（5、5-互動：`--safe-mode` 下 hooks 為空，一般模式有）、D-106（TIMEOUT）、D-122（1-*、2-*：sessionRecap 行 `歷史不符`、/config 輸出被拆行）、SA-212（4：指令往返 rc=124）、SA-117（2b：`ommd accept-program` 清單輸出異常）。
**疑似來源（未驗證，請 bisect 證實）：** `00c66170a..d34e3b2a8` 區間的 D-284 commits：`293903f52`（主 session 目錄以 exec_cwd 為準）、`899cdbddd`（子代理 EnterWorktree 不改行程目錄）、`40c83b834`（hook 子行程改讀執行單元目錄，`oh-my-moda-hooks/src/hook/spawn.rs`）、`0107ebb7b`（Interrupt hook 的 cwd）、`554d48721`（子代理沿用 worktree 降為 Existing）、`748663283`（D-285 子代理工具呼叫顯示於主 TUI）、`d136253ea`／`09245f5df`（D-284 /copy 與子代理回覆串流）。另 `acbef5fd1`、`fc6f61aa0`（D-102 頂層 /<技能>）可能影響 D-122。
**Scope:** 1) 找出各 FAIL 任務的共同根因，逐一 bisect；2) 區分產品缺陷與腳本期望（例如 D-122 的 `歷史不符` 是否為 TUI 重繪造成的腳本判讀）；3) 產品缺陷才修；腳本問題寫明交 qa 的檔與行號。
**Acceptance Criteria:**
- Reply 寫明每項根因與 commit／行號證據。
- 產品缺陷：`cargo test` 相關套件通過，`task_pr.py open REGRESS-d34e3b2a8` 開 PR。
- 不改驗收腳本；不宣告 PASS（以 main 部署後驗收為準）。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262443`（分支 `REGRESS-d34e3b2a8-rel-swe-20262443`，從 main 建立）。
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. 依 Scope 取證。cargo build 受 CARGO-GATE 限制，只用 `cargo check`／`cargo test`。
3. 產品修正 → commit `REGRESS-d34e3b2a8: <說明>` → `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-d34e3b2a8 2>&1 | tail -3`，貼真實輸出。
4. Reply 寫在本檔「## Reply」之後，用 ### 標題，含本檔絕對路徑與根因一行。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰；不改 regress 報告與 triage 檔；不 merge PR。
**Reply 寫入位置：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262443.md` 的 `## Reply`。

## Reply

### Received
- 本檔：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262443.md`
- `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` → `db2b63bc2`
- `wc -l AGENTS.md` → `45`
- 未載入任何 skill；未送 coordinator；未讀取金鑰。

### 結論
- 產品缺陷：1 項（SA-117 2b），已修，PR #819（commit `83faaa5c7`）。
- 其餘 4 項（D-096、D-122、D-106、SA-212）根因皆在驗收腳本，非 D-284 產品回歸。
- 未做 binary bisect：`cargo build` 受 CARGO-GATE 限制；以程式碼路徑與腳本重跑證實。
- 未宣告 PASS；以 main 部署後驗收為準。

### 根因逐項

| 任務 | 根因 | 類別 | 證據 |
|---|---|---|---|
| D-122（1-*、2-*） | 腳本版本閘 `NEW` 把 `0.0.0-main.gd34e3b2a8` 誤判為舊版（regex 取得 m[1]=0、m[2]=0 → `NEW=False`），改走舊版歷史格式，產品新格式被判「歷史不符」 | 腳本 | `tests/acceptance/D-122.sh:108`、`:144`；`--version` 輸出；把 `NEW=True` 強制後的副本 14/14 PASS（`ommd-sandbox/REGRESS-d34-192420/d122/out.txt`） |
| D-096（5、5-互動） | 同一版本閘：`tests/acceptance/D-096.sh:113` 的 `allow_ok` 在 `NEW=False` 時要求 project／local 層 allow 不生效；產品（v0.11+ 已信任時各層生效）行為正確。實測 `a=(0,[local,project,user],[local,project,user],3,[])`、`b=(0,[local,project,user],[],3,[])`，各子條件皆 True，但 `allow_ok` 為 False | 腳本 | 同上；safe-mode hooks 為空符合 `oh-my-moda-config/src/settings/safe_mode.rs` 的 `MANAGED_ONLY`，腳本只禁止 project／local hooks，符合 |
| D-106（TIMEOUT） | 單支 300 秒上限被超過。38 項皆 PASS 後被 `Terminated`。AC-168-26a 與 26b 各自等待約 160 秒（報告內 10 段間隔總和 ≥159.5s），加上 27（38s）等項 | 腳本／harness 時長 | 報告 D-106 段；無 FAIL 行 |
| SA-212（4） | 腳本假伺服器只送 `STATE ...\n`，不送結束標示。`ef167fe3d`（2026-12-24，SA-047 Redo，在本區間內）改為每則回覆以 `\u{4}` 收尾，用戶端 `exchange()` 讀到結束標示才返回。第一則 `status` 收到回覆後阻塞，`ls` 未送出，20 秒後 rc=124 | 腳本（假伺服器協議過期） | `tests/acceptance/SA-212.sh:31`、`:34`；`oh-my-moda-cli/src/remote_control/protocol.rs:3`、`:9-10`、`:35`；`oh-my-moda-cli/src/remote_control.rs:184`（真伺服器會送）、`:298-316`（用戶端等結束標示） |
| SA-117（2b） | **產品缺陷**：`now_utc()` 為秒精度，同一秒受理的 git 與 qatool 排序依檔案順序（穩定排序），最近受理者未必在前。同一腳本重跑一次 PASS，確認為時序相依 | 產品 | `oh-my-moda-cli/src/commands/accept_program.rs`（`sort_by` 與 `now_utc()`）；引入於 `df35d0ece`／`85d2bc3da`，非 D-284 |

### D-284 bisect
- 上列 5 項無一可追到 D-284 commits（`293903f52`、`899cdbddd`、`40c83b834`、`0107ebb7b`、`554d48721`、`748663283`、`d136253ea`、`09245f5df`）或 `acbef5fd1`、`fc6f61aa0`。
- D-122 的 `/config` 多行輸出不是失敗條件；2-* 失敗同樣來自 `users()` 的 `歷史不符`（同一版本閘）。

### 產品修正
- commit：`83faaa5c7` `REGRESS-d34e3b2a8: accept-program 受理時間改毫秒精度，同秒受理的排序確定`
- 檔案：`oh-my-moda/crates/oh-my-moda-cli/src/commands/accept_program.rs`（`now_utc` 改 `%.3fZ`）、`.../accept_program/tests.rs`（新增 `list_orders_same_second_acceptances_by_time`）
- 驗證：`cargo test -p oh-my-moda-cli --bins` → `367 passed; 0 failed`
- `task_pr.py open REGRESS-d34e3b2a8`（`--title`、`--body-file -`）輸出：
  `TASKPR OPEN #819 https://github.com/wusung/oh-my-moda/pull/819 83faaa5c7d9ef16b9da3e07c9292635660030be0`
- 未 merge；交推進器 10b-pr 審查。

### 交 qa 的腳本問題（不改驗收腳本）
1. **版本閘**（D-122.sh:108、D-096.sh:113）：`0.0.0-main.g<sha>`（`scripts/deploy-ommd.sh:3` 的 main 版號格式）應視為當前版本（≥0.11）。建議：無法解析 X.Y 且為 main 版號時判定為新版。
2. **D-106 時長**：AC-168-26a/26b 合計超過 300 秒，拆成獨立支或放寬上限。
3. **SA-212 假伺服器**（SA-212.sh:34）：每則回覆後寫入 `\x04\n`（與 `protocol.rs` 一致），否則用戶端不返回。

### 附註
- 驗收沙盒：`/home/ubuntu/Workspace/ommd-sandbox/REGRESS-d34-192420/`（D-096、SA-117 重跑輸出；D-122 強制版本閘副本）。
- 重跑 D-096 與 SA-117 時以 `PYTHONPATH` 指向 `tests/acceptance`（`qa_lib.py`）；腳本未修改。
