**Task ID:** SA-180-backport-v0.9.0
**From:** rel-triage
**To:** rel-swe-20262213
**Assignee:** rel-swe-20262213
**Background:** v0.9.0-rc.5 出版失敗：合併 SA-180-backport-v0.9.0（2ec9f100c）時，`classifier.rs`、`classifier/tests.rs` 與先挑進的 D-082（43143b5，PR #522）衝突。該分支從 v0.9.0-rc.4 開出，沒有 D-082。rel-triage 完整疊加模擬 17 項，另有一個之後才會暴露的衝突：34538a77f（SA-258，PR #565）的 `config/src/settings.rs` 與 `scripts/module-baseline.json`。兩個一次修完。
**Scope:** 只在下列兩個 worktree 加 commit。不改寫歷史、不合併 main、不拆檔重構。Rust workspace 在各 worktree 的 `oh-my-moda/` 子目錄。

A. **SA-180＋D-082**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.9.0`，HEAD 2ec9f100c）
   1. `git cherry-pick -x -m 1 43143b5` 並解衝突：D-082（送完整工具參數、截斷、機密遮罩、debug log 維持摘要）與 SA-180（權限分類器）兩邊的行為與測試都要保留。可對照 main 上兩者都已合入的版本：`git show 905d32c3b:oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs`。
   2. commit 訊息必須保留 `(cherry picked from commit 43143b5…)` 那一行：release.sh 靠它判定 D-082 已由本分支帶入，不再重挑，衝突才會消失。
   3. `scripts/module-baseline.json` 還原成 v0.9.0-rc.4 的內容（目前分支有改）。若因此 lint 超標，在 Reply 寫明項目與數值，先不要自行調高基準。

B. **SA-258**（`/home/ubuntu/Workspace/oh-my-moda-wt/SA-258-backport-v0.9.0`，HEAD 05f4f5c8d＝v0.9.0-rc.4）
   1. `git cherry-pick -x -m 1 34538a77f` 並解衝突；`scripts/module-baseline.json` 還原成 v0.9.0-rc.4 的內容。
   2. 只帶 SA-258 的改動。逐段對照 `git diff 34538a77f^1 34538a77f`，不得夾帶本線沒有的其他任務內容；若 SA-258 確實依賴本線沒有的任務，停下來在 Reply 寫出是哪個合併、哪個符號，並通知 rel-triage，不要自行補進來。

**Acceptance Criteria:**
- 兩個分支 `git diff --name-only v0.9.0-rc.4 HEAD -- scripts .github .claude` 都是空的。
- 兩個分支各自 `cargo check --workspace --tests` 通過。
- 疊加驗證：暫時 worktree（detached，從 v0.9.0-rc.4）依序 `cherry-pick -x -m 1` 904d240、00d7bed，merge 1631f1c（SA-110-backport-v0.9.0），cherry-pick 18c6bf3、01285a9、ea0ee04，merge A，cherry-pick d75b8ff、5c0b83b、45d87b4、148c487、bf0cad0、ff7ad12、247a2dd，merge B，cherry-pick 234e97d；0 衝突。疊加後 `python3 -I scripts/py/module_lint.py --base v0.9.0-rc.4` 為 `MODULE-LINT OK`，`cargo test --workspace --no-fail-fast` 0 failed。
- 疊加後若 lint 或測試失敗，逐項寫出失敗名稱與它來自哪個合併；屬 A、B 的就修，屬其他合併的先回報，不要動別的分支。
**Artifact Location:** 兩個分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認兩個 worktree 的 HEAD 與乾淨狀態。
2. 做 A、B 並各自 commit（commit 結尾加 Co-Authored-By 依你自己的模型規定）。
3. 建疊加 worktree，先跑 module_lint（快），再跑完整測試。完整測試只需在疊加 worktree 跑一次。
4. 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*` 環境變數。d018_input_echo、sa201_paste_collapse 平行跑可能偶發失敗：失敗時單獨以 `--test-threads=1` 重跑並把兩次結果都寫出，不可略過不報。
5. Reply 寫：兩個分支的 commit hash、`git diff --stat v0.9.0-rc.4 HEAD`、疊加的合併結果、MODULE-LINT 行、測試總數（passed／failed／ignored）。移除你自己建的疊加 worktree。
6. 完成後 `herdr agent prompt wD:p2F0 "SA-180-backport-v0.9.0 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-backport-v0.9.0-rel-swe-20262213.md"`。
**Notes:**
- 不要 seal、不要 push、不要開 PR、不要跑 release.sh。這是 backport，不寫合併單。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

**追加範圍 A2（rel-triage 裁決 2026-12-22 20:52）：** 疊加測試的 8 項 D-060 mock 失敗由 A 分支當載具一併帶入，不需等別人、不改出版計畫。
- 在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-180-backport-v0.9.0` 依序 `git cherry-pick -x -m 1 96c62d766`（PR #534）、`git cherry-pick -x -m 1 96ecf3733`（PR #537）。兩者只改 `sa043_permission_prompts.rs`、`sa074_run_loop.rs` 與一份筆記，不含產品碼。衝突時保留兩邊的 mock 修正，不得刪減斷言。
- 你已在 A 做的 5 項分類器測試修正：可以留在 A，但 Reply 要逐項寫出測試名稱、原斷言、新斷言，以及依據（SA-180 的哪個需求或 main 上同名測試的現況）。main 上已有同名測試的新版時，以 main 版本為準。若失敗其實是產品行為錯誤，改產品碼，不要改測試。
- 若這兩個 PR 不能涵蓋全部 8 項，剩下的逐項列出測試名稱與錯誤訊息，先回報。
- commit 後重放一次疊加，再跑完整測試，驗收條件不變。

**追加範圍 A3（rel-triage 裁決 2026-12-22 20:55）：核准在 A 加挑 `git cherry-pick -x 89d2c6b9c`。** 已核對：只改 `sa043_permission_prompts.rs` +4/-2、不動斷言、已在 main；對 A 模擬套用 0 衝突，結果與 v0.10.0-rc.1（CI run 51061529950 已通過）的同一檔完全相同。不挑整個 PR #583。之後照 A2 最後一點重放疊加、跑完整測試。

**核對結果 A4（rel-triage 2026-12-22 21:20）：退回，未 seal。A 分支須移除夾帶的 D-070。** 測試數字與 B 分支（SA-258，e56b8154f）核對通過，B 不用再改。
- 問題：2ec9f100c 除了 #549（只改 5 個檔），還帶入 `loop_/auto_gate.rs`，那是 D-070（PR #509，計畫歸 v0.10.0）。它讓明示 `--permission-prompts auto` 跳過權限分類器；v0.9.0-rc.4 沒有這個行為，屬放寬權限，不得隨 SA-180 帶入。D-070 的啟動提示配套（`auto_mode_notice.rs`）也沒帶進來，只有一半。這是前一版封存時就有的，不是你加的。
- 要做（在 A 加 commit，不改寫歷史）：
  1. 刪除 `loop_/auto_gate.rs`、`loop_/auto_gate/tests.rs` 與 `mod auto_gate;`。
  2. `loop_.rs` 的 `PermissionMode::Auto` 區塊改成與 v0.8.0-rc.16 相同：`git show v0.8.0-rc.16:oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 第 446-468 行（保留 FR-180-03 的 `classifier_model_from_settings_file`）。`classifier_failed_denied` 的訊息還原成 rc.4 的寫法，匯入隨之調整。
  3. 還原 5d8ab7fbf 的測試改動：`loop_/tests.rs`、`sa133_unchecked_action.rs` 回到 v0.9.0-rc.4 內容（含移除 `d070_a_…`）。例外：`loop_with_mode` 把端點固定為 127.0.0.1:9 可以保留。
  4. 保留：`mcp_alias.rs`（SA-100，本線任務）、D-082、#534、#537、89d2c6b9c、baseline 還原。
- 驗收：`git diff v0.9.0-rc.4 HEAD | grep -nE '^\+.*(D-070|auto_gate|OVERRIDE_HINT)'` 沒有結果（只看程式與測試，筆記檔除外）；原本的 5 項測試以 rc.4 斷言通過，若仍失敗先回報，不要改斷言；重放疊加 0 衝突、`MODULE-LINT OK`、完整測試 0 failed（同樣分三段平行跑即可）。疊加不再含 234e97d（REBRAND 已改歸 v0.11.0，計畫為 16 項）。
- plugin install 逾時測試的單執行緒重跑結果一併寫上。
- 先做這項（改動小），測試排隊期間繼續 D-123。

## Reply

### A4 回報（rel-swe-20262213，2026-12-22）：D-070 已移除；疊加測試有 1 項既有偶發失敗（已裁決不擋，已 seal）

**A HEAD：`5fcd0ee1b`**（在 5d8ab7fbf 之上加 1 個 commit，未改寫歷史）。**B HEAD：`e56b8154f`**（未變）。A `git status` 乾淨；`scripts .github .claude` 與 rc.4 無差異。

| A4 驗收項 | 結果 |
|---|---|
| D-070 grep | 無結果（rc=1），A 與疊加皆同 |
| `loop_.rs` Auto 區塊 | 還原為 v0.8.0-rc.16 邏輯，保留 FR-180-03；`auto_gate.rs`、其 tests、`mod auto_gate;` 已刪；`classifier_failed_denied` 訊息還原 rc.4 |
| 原 5 項測試（rc.4 斷言） | 全部通過：agent lib 373 passed、0 failed（含 `test_permission_checking`）；sa133 5 passed、0 failed |
| 測試檔還原 | `sa133_unchecked_action.rs` 與 rc.4 相同；`loop_/tests.rs` 只差 `loop_with_mode` 固定端點那一行；`d070_a_…` 已移除 |
| A `cargo check --workspace --tests` | rc=0 |
| lint | A `MODULE-LINT OK 466`、疊加 `MODULE-LINT OK 485` |
| 疊加（HEAD 368b82b56，不含 234e97d） | 0 衝突 |
| 疊加完整測試 0 failed | **單輪未達成：1861 passed、1 failed、1 ignored**，見下 |

說明：還原後 `permission_gate` 為 101 行（上限 100），把 `classifier_model` 的運算式併成一行解決，未動 baseline。
疊加項數：A4 寫 16 項，我依原單清單扣除 234e97d 重放的是 15 項；推測差的是由 A 帶入的 D-082，請核對。

**疊加測試分段**

| 段 | passed | failed | ignored | rc |
|---|---|---|---|---|
| `--lib --bins` | 1187 | **1** | 0 | 101 |
| `--test '*'` | 673 | 0 | 1 | 0 |
| `--doc` | 1 | 0 | 0 | 0 |

**失敗項：** `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（install/tests.rs:96，`assert!(!printed)`）。與先前 A 單獨跑時的 `install_command_timed_out_sets_command_failed`（tests.rs:73）症狀相同。

**重跑（同一個疊加測試執行檔）**
- `plugin::install --test-threads=1`：15 passed、0 failed，上述兩項皆 ok。
- 整個 ommd 單元測試執行檔平行跑 3 輪：303／0、303／0、302／1（第 3 輪失敗的是 `install_command_timed_out_sets_command_failed`）。

**根因（2026-12-22 修訂：分開列出直接證據與推論）**

確定（有直接證據）：
- 失敗由同時執行的 mcp 測試引發。對照組各跑 45 秒：只跑 install 測試，171 輪 0 輪失敗；install＋mcp 測試一起跑，95 輪有 31 輪失敗，失敗的全是 install 測試。以 `/tmp/a4-with_mcp.log`、`/tmp/a4-without_mcp.log` 的 `test result` 行數複核相符。rel-triage 引用的 48／12 與 84／0 和最終 log 不同，推測是測試還在跑時讀到的中途數字；結論相同。
- `commands/mcp/tests.rs:18`、`mcp/add_json/tests.rs:13` 會把整個行程的 cwd 切到臨時目錄；`TEST_CWD_MUTEX` 只序列化 mcp 測試，install 測試沒有取得這個鎖。
- 在已刪除的目錄啟動 `sh`，stderr 會出現 `sh: 0: getcwd() failed: No such file or directory`，rc=0（單獨實測）。`run_install_command` 只要 stderr 有任何位元組就回報 `printed = true`。
- install 測試與 `mcp/tests.rs` 的內容，疊加與 v0.9.0-rc.4 相同；`mcp/add_json/tests.rs` 的切 cwd 測試在 rc.4 也已存在。

推論（未直接觀察）：
- 失敗當下的 `printed = true` 是由上述 `getcwd` 訊息造成。測試不記錄 stderr 內容，失敗 log 裡沒有這行字，所以只能說機制吻合。
- 先前 A 單獨跑時的 `install_command_timed_out_sets_command_failed` 失敗屬同一原因（症狀相同，且同一測試在對照組也失敗 9 次）。

**裁決（rel-triage 2026-12-22）：** 既有測試競態，與兩分支無關，不擋 rc.5，不再加跑；A、B 已 seal。

**原建議：** 不擋 seal，依 d018／sa201 的方式處理（失敗時單執行緒重跑）。但 rc.5 的 CI 可能隨機遇到。若要根治，另開只改測試的單，讓 install 測試也取得 `TEST_CWD_MUTEX`。這屬於本單範圍外，我沒有改。

> 以下「最終回報」是 A4 之前的紀錄；其中 A 的 HEAD、diff stat、疊加與測試數字、5 項斷言對照、`d070_a` 說明都已由本節取代。B 的內容仍有效。

**A 目前的 `git diff --stat v0.9.0-rc.4 HEAD`**
```
 docs/notes/swe/MAIN-CI-fail-49551a9ebf13.md        |  11 ++
 docs/notes/swe/SA-180.md                           |   7 ++
 .../crates/oh-my-moda-agent/src/classifier.rs      |  65 +++++++++---
 .../oh-my-moda-agent/src/classifier/prompt.rs      | 102 ++++++++++++++++++
 .../src/classifier/prompt/tests.rs                 |  70 ++++++++++++
 .../oh-my-moda-agent/src/classifier/tests.rs       | 118 +++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |  17 ++-
 .../crates/oh-my-moda-agent/src/loop_/mcp_alias.rs |  35 ++++++
 .../crates/oh-my-moda-agent/src/loop_/tests.rs     |   2 +-
 .../tests/sa043_permission_prompts.rs              |  18 +++-
 .../crates/oh-my-moda-cli/tests/sa074_run_loop.rs  |   5 +
 11 files changed, 423 insertions(+), 27 deletions(-)
```

### （A4 之前）最終回報（rel-swe-20262213，2026-12-22）

**分支 HEAD**（兩者 `git status` 乾淨；`git diff --name-only v0.9.0-rc.4 HEAD -- scripts .github .claude` 皆為空）

| 分支 | HEAD | 在原基底之上新增的 commit |
|---|---|---|
| SA-180-backport-v0.9.0（A） | `5d8ab7fbf` | e1ac40058（D-082，保留 `cherry picked from commit 43143b5f612c…`）、f318a0150（baseline 還原 rc.4）、d7b066143（#534）、3117e2860（#537）、bf9ff2e40（89d2c6b9c）、5d8ab7fbf（分類器測試） |
| SA-258-backport-v0.9.0（B） | `e56b8154f` | e56b8154f（SA-258，保留 `cherry picked from commit 34538a77f459…`） |

**`git diff --stat v0.9.0-rc.4 HEAD`**
```
A：
 docs/notes/swe/MAIN-CI-fail-49551a9ebf13.md        |  11 ++
 docs/notes/swe/SA-180.md                           |   7 ++
 .../crates/oh-my-moda-agent/src/classifier.rs      |  65 +++++++++---
 .../oh-my-moda-agent/src/classifier/prompt.rs      | 102 ++++++++++++++++++
 .../src/classifier/prompt/tests.rs                 |  70 ++++++++++++
 .../oh-my-moda-agent/src/classifier/tests.rs       | 118 +++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs    |  38 +++----
 .../crates/oh-my-moda-agent/src/loop_/auto_gate.rs |  46 ++++++++
 .../oh-my-moda-agent/src/loop_/auto_gate/tests.rs  |  96 +++++++++++++++++
 .../crates/oh-my-moda-agent/src/loop_/mcp_alias.rs |  35 ++++++
 .../crates/oh-my-moda-agent/src/loop_/tests.rs     |   8 +-
 .../tests/sa043_permission_prompts.rs              |  18 +++-
 .../crates/oh-my-moda-cli/tests/sa074_run_loop.rs  |   5 +
 .../oh-my-moda-cli/tests/sa133_unchecked_action.rs |  17 ++-
 14 files changed, 590 insertions(+), 46 deletions(-)
B：
 docs/notes/swe/SA-258.md                           |  23 ++
 .../oh-my-moda-agent/src/device_code_flow.rs       | 280 +++++++++++++++++----
 .../oh-my-moda-agent/src/device_code_flow/tests.rs | 193 ++++++++++++++
 .../src/commands/auth/login_device.rs              |  23 ++
 .../crates/oh-my-moda-cli/src/commands/auth/mod.rs |   3 +
 oh-my-moda/crates/oh-my-moda-config/src/idp.rs     |  19 ++
 oh-my-moda/crates/oh-my-moda-config/src/lib.rs     |   1 +
 .../crates/oh-my-moda-config/src/settings.rs       |  31 ++-
 8 files changed, 503 insertions(+), 70 deletions(-)
```

**疊加（從 v0.9.0-rc.4 依單上順序重放，HEAD c8bb3599e）：** 16 項全部 OK，0 衝突。`MODULE-LINT OK 487`。單獨 lint：A `MODULE-LINT OK 468`、B `MODULE-LINT OK 466`，baseline 還原後無超標。

**疊加完整測試：1868 passed、0 failed、1 ignored。** 以 `--workspace --no-fail-fast` 按 target 種類分三段跑，合計等於完整一輪：

| 段 | passed | failed | ignored | rc |
|---|---|---|---|---|
| `--lib --bins` | 1193 | 0 | 0 | 0 |
| `--test '*'` | 674 | 0 | 1 | 0 |
| `--doc` | 1 | 0 | 0 | 0 |

**各分支 cargo check：** B `cargo check --workspace --tests` 通過（commit 前，內容與 HEAD 相同）。A 的 check 在 20:49 通過（rc=0），之後才加入 #534、#537、89d2c6b9c 的測試檔改動；最終內容由 A 的 `cargo test --workspace --test '*'` 編譯並實跑通過（651 passed、0 failed、1 ignored）。針對 5d8ab7fbf 再跑一次的 check 仍在排名額，有異常會另行通知。

**A 單獨跑時的一次失敗（如實記錄）：** A 的 `--lib --bins`＋`--doc` 為 1135 passed、1 failed：`commands::plugin::install::tests::install_command_timed_out_sets_command_failed`（tests.rs:73，`commandPrinted 應為 false`）。A 沒有改 plugin 檔案；同一測試在兩輪疊加測試都通過，判斷為高負載偶發，尚未找出根因。單執行緒重跑與上述 check 同一批排隊中。

**衝突處理**
- A：`classifier.rs`、`classifier/` 解完後與 main 905d32c3b 完全相同（`git diff` 為空）。
- B：`layer_merge`（PR #527／#542 的重構）是本線沒有的，SA-258 不依賴它，保留本線原寫法，未帶入。
- **B 與原 PR 的差異（請留意）：** 原 PR 在 `auth/login.rs` 加 device 分支，而本線的 SA-064（5c0b83b）重構了同一段，照原樣帶入會在疊加時衝突（原單未列）。改為在 `auth/mod.rs` 分派 `--method device` 到新檔 `auth/login_device.rs`，流程內容與原 PR 的 `run_device_login` 相同，`login.rs` 不動。

**A2 要求的 5 項分類器測試對照**

| 測試 | 原斷言／前提 | 新斷言／前提 | 依據 |
|---|---|---|---|
| loop_::tests::test_permission_checking | Auto mode 分類器不可用時，bash、write 為 `Deny` | 為 `ToolPermission::ClassifierFailed(_)`；端點固定為關閉的本機埠 127.0.0.1:9 | main 同名測試的 Auto 斷言相同；FR-180-05／SA-133：非互動時由 `classifier_failed_denied` 拒絕，仍為 fail-closed |
| sa133_a_json_unchecked_action_fails_run | 斷言不變；執行時帶 `--permission-prompts auto` | 斷言不變；不帶該旗標 | main 的 `run_print` 相同；D-070：明示 `auto` 會跳過分類器，測不到分類器路徑 |
| sa133_a_stream_json_unchecked_action_fails_run | 同上 | 同上 | 同上 |
| sa133_a_text_unchecked_action_exit_1_with_signal | 同上 | 同上 | 同上 |
| sa133_b_env_opt_out_restores_previous_behavior | 同上 | 同上 | 同上 |

另從 main 帶入 `d070_a_explicit_prompts_auto_runs_tool_without_classifier`（明示 auto 直接執行）。main 的 `d070_b` 未帶入：它檢查的啟動提示 `decided by the permission classifier` 在本分支原始碼中不存在。

### 中間回報（已由 A3 裁決並解決）：A2 的兩個 PR 不能涵蓋全部 8 項

**當時狀態：未完成。** 已在 A 挑入 #534（d7b066143）、#537（3117e2860），0 衝突。在疊加 worktree 套用同樣的測試檔後實跑：`sa074_run_loop` 2 passed、0 failed（已修好）；`sa043_permission_prompts` 4 passed、**7 failed**：

| 測試 | 錯誤（sa043_permission_prompts.rs 行號） |
|---|---|
| ac043_02_none_denies_automatically | :172 `tool_result:`（空） |
| ac043_03_none_with_bypass_permissions_runs | :184 `mode already allows the call; stderr:`（空） |
| ac043_04_default_host_without_handler_denies_needs_approval | :192 `tool_result:`（空） |
| ac043_05_prompt_tool_allow_runs_call | :199 `allow must run the call; tool_result:`（空） |
| ac043_05_prompt_tool_deny_message_is_tool_result | :210 `tool_result:`（空） |
| ac043_06_none_never_asks_prompt_tool | :219 `tool_result:`（空） |
| ac043_08_legacy_deny_behaves_like_none | :258 `tool_result:`（空） |

**根因：** mock 以 `listener.incoming().take(8).enumerate()` 的連線序號 `idx` 取腳本回覆；`GET /v1/models` 雖回 404 並 `continue`，仍佔掉序號 0，tool_use 回覆因此被跳過。屬測試 mock 問題，不是產品行為錯誤。

**建議：** 在 A 加挑 `git cherry-pick -x 89d2c6b9c`（D-075，main 上隨 PR #583 合入的單一 commit；只改 `sa043_permission_prompts.rs` +4/-2，改為 `responses.next()`，不動斷言）。不挑整個 PR #583（含 hooks 產品碼）。未獲裁決前不挑入。
