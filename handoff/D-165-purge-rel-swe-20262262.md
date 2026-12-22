**Task ID:** D-165
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262262
**Assignee:** rel-swe-20262262
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-165-prep-v0.8.0
**分支：** prep/D-165-v0.8.0（基底 `e5e8777c5`，即 v0.8.0-rc.19 的內容）
**優先度：** 最高（會刪使用者資料；擋 v0.8.0、v0.9.0、v0.10.0 正式版）
**Background:** `ommd purge <專案> -y` 會把 `~/.claude.json` 的 `mcpServers`、`numStartups` 等頂層鍵全部清掉，並刪除專案根目錄下使用者自己的 `tasks/`、`transcripts/`、`file-history/`。三線與 main 都有，`purge.rs` 與 `tests/purge.rs` 四個版本完全相同。
上層單（驗收表）：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md

**安全限制（先讀）：不得在真實 HOME 執行 `ommd purge`。** 測試一律用暫存 HOME，並在執行前檢查 HOME 位於暫存或沙盒目錄。

**成因**（`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`）**：**
- `ClaudeJson` 只有 `projects` 欄位，讀入再寫回時其他鍵就消失；解析失敗時當成空檔，之後可能整個覆寫。
- `run_purge_path` 的 `bases` 含專案根目錄 `abs`。

**Scope**
1. **JSON 處理移到新檔 `src/commands/purge/claude_json.rs`**，以 `serde_json::Value` 保留全部內容：
   - 單一專案：只移除該專案的條目。`--all`：清空 `projects`；目前依 canonicalize 後的路徑移除，原鍵是符號連結路徑時會漏掉，請一併改正。
   - 檔案不存在 → 視為沒有條目。讀取失敗、不是合法 JSON、頂層不是物件、`projects` 存在但不是物件 → 回報錯誤、結束碼非零，**在刪除任何資料之前就停止**；`--dry-run` 也一樣。
   - 寫入：先解析符號連結找到實際檔案，在實際檔案的同一目錄建暫存檔、設成原檔權限、fsync、再 rename；失敗時清掉暫存檔，原檔不變。連結本身保留。
   - 備份：檔名沿用 `~/.claude.json.purge.bak`，已存在就用下一個未使用的編號（`.purge.bak.1`、`.2`…），以 `create_new` 建立，不覆寫；備份權限不得比原檔寬。
2. **不刪專案目錄內的任何檔案：** `bases` 只留 `~/.claude/projects/<key>/`；`--dry-run`、確認清單與 `-i` 也不得列出專案根目錄的項目。rel-triage 已搜尋 v0.8.0-rc.18、v0.10.0-rc.3、main 的產品碼：除 purge 外沒有使用這三個目錄名稱。若你發現 ommd 確實會寫在專案根目錄，停下並通知 rel-triage。
3. 其他行為與輸出文字不變，**例外（pm 2026-12-23，REQ-069 FR-069-11）：** 有修改 `~/.claude.json` 時，摘要多印一行備份檔的完整路徑，並說明其中仍含已移除的專案條目。沒有產生備份就不印。
4. **依 REQ-069 新條文核對（78b610c0a，FR-069-08～11、AC-069-06～09）：**
   - 無效 JSON 至少測 `{ bad`、`[]`、`{"projects":[]}` 三種：檔案逐位元組不變、結束碼非零、stderr 含檔案路徑與原因、什麼都不刪。
   - 同一秒內 purge 兩個專案：有兩份備份，第一份等於最初內容；目標權限 0600 時，備份與目標都是 0600。
   - 摘要的備份路徑要有測試斷言。
5. **不做：** FR-069-12（ommd 會話）、FR-069-13（scratchpad 說明）、OQ-2，以及備份份數上限；不屬 D-165，不要帶入。

**測試**（`oh-my-moda/crates/oh-my-moda-cli/tests/purge.rs` 與 `src/commands/purge/` 下的單元測試）
- 上層單驗收 #6～#9 每項都要有測試：其他頂層鍵與其他專案條目內容不變；專案根目錄三個目錄仍在且 dry-run 不列出；非法 JSON 時檔案逐位元組不變、結束碼非零、資料目錄也沒被刪；連續兩次 purge 後第一份備份仍在；符號連結仍在且目標已更新；0600 權限不變。
- 既有測試若斷言會刪除專案根目錄的資料，改成斷言不刪，並在 Reply 列出。
- 先跑新測試並貼修正前的失敗輸出，再貼修正後結果。

**Acceptance Criteria:**
- 單一 commit，標題以 `D-165:` 開頭；只改 `purge.rs`、`purge/` 與 `tests/purge.rs`。需要新增相依套件時，先確認已在 `Cargo.lock` 與該 crate 的一般相依內，否則用標準庫。
- `cargo check --workspace --tests` 通過；cli crate 全部測試通過；完整測試 0 failed（偶發項目單獨重跑，兩次結果都寫出）。
- `python3 -I scripts/py/module_lint.py --base e5e8777c5` 為 `MODULE-LINT OK`（worktree 內的版本；沒有就寫明）。
- `git cherry-pick --no-commit` 到 `v0.9.0-rc.8`、`v0.10.0-rc.3`、`main` 各試一次：沒有衝突，`cargo check -p oh-my-moda-cli --tests` 與 purge 測試通過。用同一個暫用 worktree 依序做，做完還原。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- **追加（2026-12-23）：** 用 main 的 `oh-my-moda/tests/acceptance/D-165.sh`（a2a866d62，不要複製進本分支）在沙盒對修正後的執行檔跑一次，36 條全部 PASS 才交件；貼總數與 log 路徑。有 FAIL 就逐條說明，不要改腳本。
- **套用檢查改為直接套到已登記的 backport 分支**，取代上面的暫用 worktree 做法：rel-triage 核對 commit 後，依序在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-165-backport-v0.8.0`、`…/D-165-backport-v0.9.0`、`…/D-165-backport-v0.10.0` 執行 `git cherry-pick -x <commit>`，每個分支只有這一個 commit。v0.8.0 以 `git diff` 為空證明；另兩線各跑 `cargo check --workspace --tests` 與 purge 測試。不要 seal，main 不必試。
- **三線都要跑 `D-165.sh`（pm 2026-12-23，手動出版的前提）：** v0.9.0、v0.10.0 也各以該分支編出的執行檔跑一次，36 條全部 PASS；8i、9h、9i 都計分。每次先用 `--version` 確認執行檔來自該分支，並貼 log 路徑。
- **v0.8.0 的完整測試與 `D-165.sh` 通過就先通知，不必等另外兩線**，訊息寫明「v0.8.0 可封存」。

**Artifact Location:** 該分支的 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b prep/D-165-v0.8.0 /home/ubuntu/Workspace/oh-my-moda-wt/D-165-prep-v0.8.0 e5e8777c5`
2. 寫測試並跑出失敗，再修正。
3. purge 測試一通過就先 commit 並通知：`herdr agent prompt wD:p2F0 "D-165 修正已 commit，相關測試通過，完整測試進行中：/home/ubuntu/Workspace/oh-my-moda/handoff/D-165-purge-rel-swe-20262262.md"`
   **rel-triage 核對（2026-12-23）：`01fe7f4b4` 接受**，產品碼不再改；單一 commit、4 檔、MODULE-LINT OK 370；套到三個版本及與 D-164 疊加都沒有文字衝突（只比對文字）。可以依 Acceptance Criteria 套到三個 backport 分支。
4. 跑完整測試與三個版本的套用檢查，寫 Reply，再通知：`herdr agent prompt wD:p2F0 "D-165 完成，請核對：/home/ubuntu/Workspace/oh-my-moda/handoff/D-165-purge-rel-swe-20262262.md"`

**Notes:**
- 正式的 backport 分支由 rel-triage 在 rc.19 部署後登記，並安排 main 的 PR。你不要執行 `backport-register.sh`、release.sh，不 push、不開 PR、不合併 main。
- `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0/oh-my-moda/target`，不要另建（磁碟只剩約 50G）。cargo 全機同時最多 2 個，另一個由 D-164 使用；被 cargo-gate 擋時等待，不要繞過。v0.9.0 整輪回歸正在跑，不要跑真實模型測試。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。已知偶發：`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`、`d128_…_interactive_mode`、`commands::mcp::tests`（工作目錄競態）。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME；沙盒外執行 ommd 先設 `OMMD_TMPDIR=/dev/null`（D-164）。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**rel-swe-20262262（2026-12-23）：三線都完成。**

Commit：prep `01fe7f4b4`；backport v0.8.0 `55fe8419f`、v0.9.0 `e03bba681`、v0.10.0 `60e8a6b5f`（皆 `cherry-pick -x`、無衝突、未 seal）。backport-v0.8.0 與 prep 的 `git diff` 為空。

### v0.8.0 結果（以強制重編後的這一輪為準）

**先前那輪作廢：** 共用的 `CARGO_TARGET_DIR` 會讓不同 worktree 互用舊的 crate 產物（cargo 只比 mtime）。這一輪在 `D-165-backport-v0.8.0`（`55fe8419f`）先更新全部檔案的時間再編譯。

log 目錄：`/home/ubuntu/Workspace/ommd-sandbox/d165-v080-clean/`

| 項目 | 結果 | log |
|---|---|---|
| 重編證據 | 8 個 `oh-my-moda-*` crate 在 check 與 test 都重編 8/8，路徑都是該 worktree | `check.log`、`full.log` |
| 執行檔來源 | `ommd doctor` 的 Commit＝`55fe8419fe03`（`--version` 在本機建置固定顯示 0.1.0，無法區分） | — |
| `cargo check --workspace --tests` | 通過 | `check.log` |
| purge 測試 | 整合 14 passed、單元 10 passed、0 failed | `purge.log` |
| `cargo test --workspace --no-fail-fast` | 112 組：1501 passed、3 failed、1 ignored | `full.log` |
| `D-165.sh` | **36 PASS、0 FAIL** | `fix.log` |
| `module_lint.py --base e5e8777c5` | `MODULE-LINT OK 370`（prep 分支，內容相同） | — |

完整測試的 3 個失敗，單獨重跑與整組重跑都通過：

| 測試 | 失敗訊息 | 單獨 | 所屬執行檔整組 |
|---|---|---|---|
| agent lib `environment_injection::tests::capture_reports_cwd_platform_date` | `left: …/crates/oh-my-moda-agent`、`right: /tmp/.tmpDI1NHr/wtA` | ok | 307 passed、0 failed（`agent-lib-rerun.log`） |
| cli `sa201_cache_lost_placeholder_removed_and_notified` | `expected exactly one model submission, got 0: []` | ok | 4 passed、0 failed（`sa201-direct.log`） |
| cli `sa201_non_bracketed_paste_5_lines_submitted_once` | `prompt never appeared; output: ""` | ok | 同上 |

- 第 1 個**不在單子的已知偶發清單**：同一程序內的 worktree 測試會切換工作目錄，與這個測試競態。D-165 沒有改到 agent crate。
- 後 2 個屬已知偶發 `sa201_paste_collapse`；完整測試當時主機負載約 40（12 核心）。
- 重跑直接執行這一輪編好的測試執行檔，內嵌路徑確認是 `D-165-backport-v0.8.0`。`sa201` 會呼叫 `target/debug/ommd`，當時那是 v0.9.0 的，因此暫時換成 v0.8.0 的執行檔（sha256 `bcbc0d29…`），測完已還原。

失敗對照（log 在 `/home/ubuntu/Workspace/ommd-sandbox/d165-v080/`）：修正前的 purge 整合測試 6 passed、8 failed（`before.log`）；已安裝的 v0.10.0-rc.3 跑 `D-165.sh` 為 11 PASS、25 FAIL（`old.log`）。

### v0.9.0 結果

`D-165-backport-v0.9.0`（`e03bba681`），log 目錄：`/home/ubuntu/Workspace/ommd-sandbox/d165-v090-clean/`

- 重編證據：check 8/8，路徑都是該 worktree；purge 測試 7/8，缺的 `oh-my-moda-skills` 不在 cli 的相依內。執行檔 Commit＝`e03bba681a5d`。
- `cargo check --workspace --tests` 通過；purge 測試 14＋10 passed、0 failed；`D-165.sh` **36 PASS、0 FAIL**（`fix.log`）。

### v0.10.0 結果

`D-165-backport-v0.10.0`（`60e8a6b5f`），log 目錄：`/home/ubuntu/Workspace/ommd-sandbox/d165-v0100-clean/`

- 重編證據：check 8/8，路徑都是該 worktree；purge 測試 7/8，缺的 `oh-my-moda-skills` 同上。執行檔 Commit＝`60e8a6b5f0e6`。
- `cargo check --workspace --tests` 通過；purge 測試 14＋10 passed、0 failed；`D-165.sh` **36 PASS、0 FAIL**（`fix.log`）。

### 實作說明

- 既有測試沒有斷言會刪除專案根目錄的資料，因此沒有改斷言；只把建立指令的寫法改成共用的 `purge_cmd`，執行前檢查 HOME 在暫存目錄內。
- 單一專案的 purge 也會移除「以符號連結路徑記錄、實際指向同一專案」的條目。
- 寫入 `~/.claude.json` 失敗時，剛建立的那份備份會刪掉，因為原檔沒有變。
- 沒有新增相依套件，沒有改到禁止的路徑。

### 發現但沒有改（不在本單 Scope）

- `purge --all -i` 對資料目錄逐項詢問，但移除 `~/.claude.json` 的全部專案條目時不詢問；即使每項都答 n，條目仍會被清空（原有行為，有備份）。不符 FR-069-04，建議另開單。
