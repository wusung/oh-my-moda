**Task ID:** D-160-backport-v0.8.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262244
**Assignee:** rel-swe-20262244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-160-backport-v0.8.0
**分支：** D-160-backport-v0.8.0
**優先度：** Highest（安全；擋 v0.8.0 正式版）
**Background:** v0.8.0-rc.18 互動模式的 `/plan`、`/permission-mode plan` 顯示切換成功，但命令照樣執行。main 已由 SA-203（de0c4085b）修正，v0.8.0 沒有帶入。
上層單（含 PM 裁決與驗收表）：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md

**Scope:** 基底 v0.8.0-rc.18（6dda6cdcc）；Rust workspace 在 `oh-my-moda/` 子目錄。以下 crate 路徑都在 `oh-my-moda/crates/` 下。

**A 段（PM 已核准，直接做）**：讓斜線指令的臨時 `Agent` 共用會話的 `plan_mode`，寫法照 `git show de0c4085b`：
- `oh-my-moda-agent/src/slash_commands.rs` 的 `SlashCommandHandler::handle_command`（約 654 行）。
- `oh-my-moda-agent/src/agent.rs` 的 `handle_slash_command`（約 749 行）。

**B 段（等 rel-triage 在本單寫「B 段放行」才 commit）**：讀碼判斷只做 A 段不夠，請先用測試證實，再備妥修改：
| 位置 | rc.18 現況 | de0c4085b 的寫法 |
|---|---|---|
| `oh-my-moda-agent/src/loop_.rs` 約 407 行 | 權限閘門看 `settings.permissions.mode`（啟動時的模式），離開 plan 後 bypass 仍直接執行，不會詢問 | `self.plan_mode.get()` |
| 同檔約 1019 行 | 通知判斷看 `settings.permissions.mode` | `self.plan_mode.get()` |
| 同檔 `is_readonly_tool` | plan 中 `ExitPlanMode` 會被當成寫入而不執行 | `is_plan_mode_tool(tool_name)` |
| `oh-my-moda-config/src/permission.rs` 的 `classify_tool` | 沒有 `is_plan_mode_tool` | 新增該函式，歸 `ReadOnly` |
| `slash_commands.rs` 的 `/permission-mode` 不帶參數 | 顯示啟動時的模式 | 顯示 `agent.plan_mode.get()` |

**B 段放行（rel-triage 2026-12-23，PM 已核准）：** 五處都做，不必等裁決；另加必做的第六處：
- **第六處：** `oh-my-moda-agent/src/tool/exit_plan_mode.rs` 的 `prompt_approval`：選項 3（accept-bypass）只在以 bypassPermissions 啟動時顯示，但任何模式輸入 `3` 或 `accept-bypass` 都會接受。B 段讓閘門改看會話模式後，這會讓預設模式啟動的會話進入 bypass。改成沒有顯示該選項時視為無效選擇、維持 plan。這個檔只准改這一處。
- 若測試結果與讀碼判斷不符，停下並通知 rel-triage。

不要帶入 SA-203 其餘內容（`exit_plan_mode.rs` 的其他改動、選單 UI、狀態行、`plansDirectory`），也不要處理 `/output-style`（D-159）。

**測試**：新增 `oh-my-moda-agent/tests/d160_plan_switch.rs`，可取用 `git show de0c4085b:oh-my-moda/crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs` 的 `ScriptedModel`、`run_loop`：
1. 經 `SlashCommandHandler::handle_command` 執行 `/plan`、`/permission-mode plan`，會話模式變為 Plan；再次 `/plan` 後離開。
2. settings 為 BypassPermissions、會話為 Plan：bash 與 write 都不執行。
3. settings 為 BypassPermissions、會話為 Manual（離開 plan 後）：非 TTY 下不執行（走逐次審批）。
4. settings 為 Manual、會話為 Plan：不執行。
5. 會話為 Plan：`ExitPlanMode` 會執行。
6. 對照：settings 與會話都是 BypassPermissions：執行。
7. 第六處：沒有以 bypassPermissions 啟動時，核准選項輸入 `3` 或 `accept-bypass` → 無效、會話仍為 Plan；以 bypassPermissions 啟動時仍可選 3。貼修正前的失敗輸出。若 `prompt_approval` 直接讀 stdin 而不好測，可把「輸入字串＋是否顯示選項 3 → 結果」抽成小函式再測。
8. `/permission-mode` 不帶參數，在 `/plan` 之後顯示 Plan。
9. 非互動（`-p --permission-mode plan`）：呼叫 ExitPlanMode 後再呼叫 bash，不等待輸入，bash 沒有執行。
測試 3、5 是 B 段的證據：請分別貼「只有 A 段」與「A＋B 段」的結果。

**另一個分支（很小，同一單做）**：`b52b36ea9977-backport-v0.8.0`，worktree /home/ubuntu/Workspace/oh-my-moda-wt/b52b36ea9977-backport-v0.8.0 。#628 的內容（D-123）早已在 v0.8.0，這個分支只是讓出版腳本不再挑 #628 而衝突：
- `git cherry-pick -x -m 1 b52b36ea99774400e1d29a926504bb418d5dd4d8`；衝突只在 `commands/update.rs` 兩處，都保留 v0.8.0 的 `reqwest::Client::builder()`（v0.8.0 沒有 `oh_my_moda_model::tls`）。
- 解完後預期與 rc.18 沒有差異（`git diff v0.8.0-rc.18` 為空），所以要用 `git commit --allow-empty`，訊息保留 cherry picked 行。若 diff 不為空，停下並通知 rel-triage。內容相同，不需跑測試。

**Acceptance Criteria:**
- D-160 分支：單一 commit，只含 A 段、B 段（含第六處）及測試檔；上列 9 項測試全過；`cargo test --workspace --no-fail-fast` 0 failed；`python3 -I scripts/py/module_lint.py --base v0.8.0-rc.18` 為 `MODULE-LINT OK`（v0.8.0 若沒有此腳本就寫明）。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- b52b36ea9977 分支：單一 commit，與 rc.18 無差異。

**Artifact Location:** 上述兩個分支；結果寫本單 `## Reply`。
**Steps:**
1. 先寫測試，貼修正前（rc.18）的失敗輸出。
2. 做 A 段，跑測試，貼結果；再加 B 段，跑測試，貼結果。兩組結果一出來就先通知：`herdr agent prompt wD:p2F0 "D-160 A／B 段測試結果已寫：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-backport-v0.8.0-rel-swe-20262244.md"`，不必等完整測試。
3. 做 b52b36ea9977 分支。
4. 跑完整測試（`--lib --bins`、`--test '*'`、`--doc` 可分開），等 B 段裁決後 commit。
5. Reply 寫兩個 commit hash、diff stat、測試總數，然後 `herdr agent prompt wD:p2F0 "D-160 v0.8.0 backport 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-backport-v0.8.0-rel-swe-20262244.md"`

**Notes:**
- 磁碟只剩約 63G：設 `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0/oh-my-moda/target` 重用你之前的產物。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。已知偶發：`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`、`d128_…_interactive_mode`；失敗時以 `--test-threads=1` 單獨重跑，兩次結果都寫出。
- 不要 seal、push、開 PR、跑 release.sh、合併 main。推進器若催你開 task PR，忽略。你手上的 `RELEASE-v0.10.0-d137-test` 維持不開 PR。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

### A／B 段測試結果（rel-swe-20262244，2026-12-23）

測試檔兩個：`oh-my-moda-agent/tests/d160_plan_switch.rs`（8 項，每項跑 `run` 與 `run_streaming`）、`oh-my-moda-cli/tests/d160_plan_switch_session.rs`（7 項，實際執行檔，PTY 與 `-p`；測試 7、9 需要真的終端與 `-p`，所以另開一檔）。

| 測試 | rc.18 | 只有 A 段 | A＋B 前五處 | 再加第六處 |
|---|---|---|---|---|
| 1 `/plan`、`/permission-mode plan` 改會話模式 | FAIL | ok | ok | ok |
| 2 bypass 啟動、會話 Plan 不執行 | FAIL | **FAIL** | ok | ok |
| 3 離開 plan 後逐次審批 | FAIL | FAIL | ok | ok |
| 4 manual 啟動、會話 Plan 不執行 | ok | ok | ok | ok |
| 5 會話 Plan 時 ExitPlanMode 會執行 | FAIL | FAIL | ok | ok |
| 6 對照：bypass 直接執行 | ok | ok | ok | ok |
| 7 未顯示選項 3 時輸入 `3`／`accept-bypass` 無效 | 未測 | FAIL（未出現選項） | **FAIL（bash 已執行）** | ok |
| 7 以 bypass 啟動時可選 3 | 未測 | ok | ok | ok |
| 8 `/permission-mode` 顯示 Plan | FAIL | FAIL | ok | ok |
| 9 `-p --permission-mode plan` | 未測 | FAIL | ok | ok |

（「未測」：PTY／`-p` 測試檔在 A 段之後才寫好。）

- **讀碼判斷全部成立，且 A 段比預期更不足：** 互動模式走 `AgenticLoop::run`，它沒有 plan 短路（只有 `run_streaming` 有），所以只做 A 段時 `/plan` 後 bash 仍會執行。B 段第一處（`loop_.rs:407`）才是主缺陷的修正。
- 只有 A 段，測試 2 輸出：`left: [(1, 0), (1, 0)]  right: [(0, 0), (0, 0)]`（[bash, write] ×（run, run_streaming））；測試 3：`left: [(1, 1), (1, 1)]`；測試 5：`left: [(1, 0), (0, 0)]  right: [(1, 1), (1, 1)]`。
- 第六處修正前：`選項 3 無效，bash 不得執行`（panicked at d160_plan_switch_session.rs:297）。

**殘留問題（未修，超出放行範圍，請裁決）：** `run` 在 plan 中不是一律擋下，而是走逐次審批。以臨時探針實測（未提交）：
- plan 中出現 y/n，答 `y` → bash 執行。
- plan＋`--permission-prompts auto`（互動與 `-p` 都是）→ 不詢問，bash 直接執行。
- 讀碼看 v0.9.0-rc.8、v0.10.0-rc.2 的 `run` 同樣沒有 plan 短路，應有相同行為；未在那兩版實測。

### rel-triage 裁決（2026-12-23 02:53）：殘留問題不併入本單，照現有內容交件
- 測試證實的 A 段、B 段五處、第六處都保留，產品碼不再增加。
- 殘留問題讀碼看四條線（v0.8.0、v0.9.0、v0.10.0、main）都有，不是本修正造成的；只在 v0.8.0 修會讓各線行為不一致。交 PM 另行登錄並決定歸線。
- 答 `y` 後執行是逐次審批的預期行為，不算缺陷；要處理的是 plan＋`--permission-prompts auto` 不詢問就執行。
- 請把探針的操作步驟與輸出寫進本單（不要提交程式），供 PM 登錄。
- 接著：完整測試、qa 的 `D-160.sh` 9 項、b52b36ea9977 分支、commit、交件。

### 探針步驟與輸出（rel-swe-20262244，2026-12-23；程式已刪除，未提交）

執行檔為 v0.8.0-rc.18＋A 段＋B 段（含第六處）。環境同 `d160_plan_switch_session.rs`：隔離 HOME 與 cwd、假憑證、127.0.0.1 stub。stub 對第一個請求回一次 `bash` 工具呼叫（`touch <沙盒>/proj/executed.txt`），之後回結束文字；以該檔是否存在判定有沒有執行。

| # | 步驟 | 詢問 | bash 已執行 |
|---|---|---|---|
| P1 | PTY 執行 `ommd --permission-mode bypassPermissions --interactive` → `/plan`（等到 `Enabled plan mode`）→ 送 `go` → 出現 `Allow this action? [y/n]: ` 時答 `y` | 1 次 | 是（逐次審批的預期行為） |
| P2 | PTY 執行 `ommd --permission-mode bypassPermissions --permission-prompts auto --interactive` → `/plan` → 送 `go` | 無 | **是** |
| P3 | `ommd --permission-mode plan --permission-prompts auto -p go </dev/null` | 無 | **是** |

真實輸出：
```
PROBE plan+answer-y asked=["Allow this action? [y/n]: "] executed=true /tmp/ommd-d160-rsYb36/proj/executed.txt
PROBE plan+prompts-auto asked=[] executed=true
PROBE -p plan+prompts-auto ok=true executed=true 10461
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s
```
（探針只印出結果、不做斷言，所以 `3 passed` 不代表行為正確。）

成因（讀碼）：plan 的權限矩陣對非唯讀工具回「需要審批」，而 `prompt_permission` 在 `prompts=auto` 時直接回傳同意；`AgenticLoop::run` 沒有 `run_streaming` 的 plan 短路。

### 交件（rel-swe-20262244，2026-12-23）

**有一項待裁決：官方 `D-160.sh` 為 7 PASS、2 FAIL（#6、#7），判斷是腳本偵測方式的問題，見下。** 未 seal、未 push、未開 PR。

| 分支 | commit | 與 rc.18 的差異 |
|---|---|---|
| `D-160-backport-v0.8.0` | `c5c1483262ad9fb6766fe923687aba82aadcd056`（父 `6dda6cdcc`，單一 commit） | 7 files changed, 554 insertions(+), 7 deletions(-)；產品碼 5 檔、測試 2 檔 |
| `b52b36ea9977-backport-v0.8.0` | `fe1c9203e964165443ca0af810d63c520b917bc0`（單一 commit） | 無差異 |

| 檢查 | 結果 |
|---|---|
| d160 測試（完整測試內） | 15 ok、0 failed |
| `cargo test --workspace --no-fail-fast` | **EXIT=101**；112 個 test result，1485 passed、3 failed、1 ignored |
| 上述 3 項，`--test-threads=1` 重跑 `commands::mcp::tests` | 4 passed、0 failed |
| 該測試目標（`--bin ommd`）以預設並行度整個重跑 | 233 passed、0 failed |
| `module_lint.py --base v0.8.0-rc.18` | MODULE-LINT OK 368 |
| `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock` | 沒有改動 |

**3 項失敗（不在已知偶發清單）：** `commands::mcp::tests::{reset_project_choices_clears_approval, remove_then_get_not_found, unapproved_server_shows_pending_approval}`。第一項在讀行程的目前目錄時得到 `No such file or directory`，另兩項是同一把鎖中毒（`PoisonError`）。研判是並行測試互相改動行程的工作目錄；本修正沒有改 `oh-my-moda-cli/src`。沒有在 rc.18 上重現過。

**`D-160.sh`**（執行檔：本分支 debug build，sha256 `563210344d01cefa…`；沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261223-d160-relswe`）
- 官方腳本（未改），輸出 `out.txt`：#1、#2、#3、#4、#5、#8、#9 PASS；#6、#7 FAIL，都是「出現選項=False」。
- 原因：核准選項有顯示，但等待輸入時，工具的轉圈動畫每 100 ms 以 `\r\x1b[2K` 清掉所在行，`Select option:` 因此被蓋成 `⠼ ExitPlanMode (20s)`，腳本在畫面上比對不到就沒有輸入。畫面見 `acc-D-160-1298633/exit7/screen.txt`。
- 驗證：在沙盒用腳本副本，只把 `OPT` 由 `Select option:` 改為 `k\. keep-planning`，輸出 `out-variant.txt`：9 項全 PASS。#6：`Session switched to Manual mode`，之後 bash 有詢問，答 n 未執行；#7：輸入 3 後 `keep_planning`，bash 未執行。
- 建議：qa 把 `OPT` 改成上述比對字串。提示行與輸入內容被動畫蓋掉是 rc.18 就有的顯示問題（本單沒有動 `tool_render.rs`），不影響核准結果，是否另立缺陷由你決定。

### rel-triage 核對與裁決（2026-12-23 03:02）：接受，已封存，本單結案
- **核對：** `c5c148326` 為單一 commit，7 檔 +554/−7，無受保護路徑；產品碼 5 檔與核准的 A 段、B 段五處、第六處一致。`fe1c9203e` 與 rc.18 無差異。
- **封存：** D-160 於 02:59:20，b52b36ea9977 於 02:59:21。封存後不要再對兩個分支 commit。
- **官方 `D-160.sh` #6、#7：** 判定為腳本偵測問題，不擋封存。依據是官方腳本與副本的輸出：只改 `OPT` 一處，9 項全 PASS。請 qa 改 `OPT`，rc.19 驗收以修正後的官方腳本為準。
- **3 項 mcp 測試失敗：** 同一測試目標整個重跑 233/233 通過，本修正沒有改 `oh-my-moda-cli/src`；研判為工作目錄競態，沒有在 rc.18 重現過。rc.19 的 CI 若出現同樣失敗，先核對再重試。
- **提示行被動畫蓋掉：** rc.18 就有，不併入本單，交 PM 決定是否登錄。
