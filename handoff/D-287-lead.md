**Task ID:** D-287（defect，High，lead；擋 D-226 AC-073-44 驗收）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-287`；分支從 **main** 開，`D-287-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-287-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `894430998`，Pending，High）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-226-AC44-triage.md`（根因與修正方向）；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-226.md` 第 44 項。
**狀態：** D-226 維持 Deployed（PM 判定），待本單修復後 qa 重驗。

## 裁決（lead）
- **採 triage 修正方向。** 同一 OS 使用者的所有會話，不論 `$HOME` 為何值，讀寫同一份登記。登記目錄不由 `$HOME` 環境變數決定；改由 passwd 家目錄（`getpwuid_r(geteuid())`）決定。寫入端（`crates/oh-my-moda-agent/src/tool/sandbox/registry.rs` 的 `dir()`）與讀取端（`crates/oh-my-moda-config/src/link_registry.rs` 的 `current()`、`make_reachable`）必須使用同一函式。
- **分支基底：** main（D-226 已 Deployed，PR #740 已不是修正目標）。
- **不做：** 不改信任清單（`trust.rs`）；不改 AC-073-44 測試流程與斷言；不把 `HOME` 不同的情境改成相同來迴避；不加 `#[ignore]`。
- **附帶疑點（本單評估，不強制修）：** `link_registry.rs` 的 `current()` 在讀取登記失敗時只警告、回空的 `Expected`，等同 fail-open。若沙箱內命令可觸發，於 PR 說明列出，並另登錄 defect（lead 裁定，不併入本單範圍）。
- **保持不變：** 登記目錄 0700、登記檔 0600；沙箱內整個登記目錄唯讀（masking 仍以 `registry::dir()` 為準，改位置後須確認仍遮蔽）；`make_reachable` 行為不變。

## 驗證（swe 必做，貼實跑輸出）
1. 新增整合測試（`crates/oh-my-moda-cli/tests/d226_sandbox_links.rs` 或同層新檔）：同一 OS 使用者、兩個不同 `HOME` 的會話；會話一換 `ommd.json` 並保持到會話二啟動後，會話二不得執行 hook（AC-073-44 的 HOME 分離情境）。同一 `HOME` 的對照情境也要通過。
2. 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，見 D-286）若出現，須在 PR 說明列出並註明與本變更無關。
3. 交 qa 重跑 `tests/acceptance/D-226.sh`：#44、#44 對照、#43 系列全部 PASS；N1 仍依 rc.1 量測。

## 不做
- 不改 backlog、REQ、`docs/acceptance/`。
- 不 gh、不合併、不移除 worktree。
- 不讀取或印出憑證（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）；不碰 `~/.claude/rm-guard/`。

## 完工
- commit 訊息含 `D-287`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-287`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、cargo 與 module_lint 真實輸出。

## 排程
- 名額空出後排序：FLAKY-d226（main 紅燈）→ **D-287（High，擋 D-226 驗收）** → D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-286（Medium）→ SA-384 → D-243 等。
- 目前名額滿（D-256 `swe-20262445`、FLAKY `swe-20262446`、SA-184 `swe-20262447`、`swe-20262449` 占用），未派。

## Reply

### 狀態：阻擋中，未 commit、未開 PR（swe-20262453，worktree `D-287-swe-20262453`，base `9a3169fec`）

需 lead 裁決：測試隔離（見下方「阻擋」）。修正本身已完成、未提交。

### 修正（已寫入 worktree，未提交）
- `crates/oh-my-moda-config/src/link_registry.rs`：新增 `registry_home()`，以 `getpwuid_r(geteuid())` 取 passwd 家目錄，不看 `$HOME`；`current()` 改用它。
- `crates/oh-my-moda-agent/src/tool/sandbox/registry.rs` `dir()`：改用同一函式 `link_registry::registry_home()`。寫入端與讀取端共用一個函式；`link_registry::dir(home)`、masking、0700／0600、`make_reachable` 行為不變；`trust.rs` 未改；無 `#[ignore]`。

### 測試（步驟 5）
- 新增 `a_session_with_another_home_ignores_the_swap`（`crates/oh-my-moda-cli/tests/d226_sandbox_links.rs`）：會話一換 `ommd.json` 並保持；會話二 HOME=`home2`（不同）、同 HOME 對照各一輪；會話一結束後的會話三不執行 hook。
- `sa314_support::Env` 加 `use_home()`（最小擴充，供切換 HOME）。
- 修正前實跑（修正前失敗證據）：
  ```
  test a_session_with_another_home_ignores_the_swap ... FAILED
  panicked at crates/oh-my-moda-cli/tests/d226_sandbox_links.rs:198:9:
  home2：會話二執行了換上的 hook
  test result: FAILED. 0 passed; 1 failed
  ```
- 修正後測試：**未執行**（見阻擋）。

### 阻擋：登記位置 vs 測試隔離（需 lead 裁決）
1. 登記改由 passwd 決定後，所有跑 sandbox 的測試都寫**真實家目錄** `/home/ubuntu/.local/state/ommd/sandbox`。該目錄同時被本機其他 ommd 會話使用（SA-060 驗收、D-289 試跑等行程仍在跑）。
2. 我的測試造成一次事故：`a_damaged_registry_stops_the_command` 把 `links.json` 留為 `[]`（mtime 05:32:34，與我的測試執行吻合）。真實家目錄的 ommd 沙箱命令會因此回報登記損毀。**已於 05:42 移除該檔**（確認內容為 `[]`；`lock` 為 12-24 既有檔，未動）。損毀期間約 05:32–05:42，其他會話可能受影響。
3. 其他風險（已存在於測試中）：`the_registry_cannot_be_made_unreachable` 會對真實 `~/.local` 做 `chmod 000` 再還原（panic 時不會還原）；`the_registry_is_out_of_reach_inside_the_sandbox` 會嘗試 `mv` 真實 `~/.local`（依賴沙箱拒絕）。
4. 隔離替代方案不可用：`unshare -rm` 回 `uid_map: Operation not permitted`。
5. 後果：合入後，本機任何 `cargo test --workspace`（含 sandbox 測試）都會寫真實登記。

**建議（請 lead 裁決，我未自行加入）：**
- **A（推薦）**：`oh-my-moda-config` 加 cargo feature（僅 cli 的 dev-dependency 啟用，release 不編入）；該 feature 下才讀測試用的登記根目錄環境變數，測試各自指向 tempdir。正式行為仍由 passwd 決定。代價：新增測試 seam，需 lead 核可。
- **B**：sandbox 整合測試只在 CI 乾淨 runner 執行，本機不跑。代價：本機無法驗 AC-073-44，需 qa 在隔離環境驗證。

### 測試覆蓋變更（需 lead 知悉）
- 移除 `the_registry_is_out_of_reach_inside_the_sandbox` 結尾「通往登記目錄的路徑被改寫」段（原用測試 HOME 的 `.local` 符號連結模擬）。登記路徑已不在測試 HOME 內，且在真實家目錄做此測試不安全。若要保留，需依 A 或 B 另行設計。
- 其他 D-226 測試的登記路徑斷言改為 passwd 家目錄（`registry()`），並以 `serial()` 互斥鎖串行化（共用同一份登記檔）。

### 已通過（不觸碰登記）
- `cargo check --workspace --tests`：`EXIT=0`（最終狀態重跑，無 touched 檔案警告）。
- `python3 -I scripts/py/module_lint.py`（worktree 根目錄）：`MODULE-LINT OK 1042`。
- `cargo test --workspace --no-fail-fast`：**未執行**（會寫真實登記，見阻擋）。

### fail-open 疑點（PR 說明用；程式碼推斷，未實跑）
- `link_registry.rs` `current()`：讀取失敗 → 空 `Expected` → `place()` 回 `Direct` → 直接開啟 `ommd.json`。
- 可達性取決於沙箱命令能否改動登記目錄的祖先（例如 rename `.local`）且 masking 未涵蓋；本次未驗證。依 lead 裁定，另登錄 defect，不併入本單。

### 未做
- 未 commit、未執行 `task_pr.py open D-287`、未開 PR。
- worktree 保留未提交改動（4 檔：`registry.rs`、`link_registry.rs`、`d226_sandbox_links.rs`、`sa314_support/mod.rs`），待 lead 裁決 A／B 後續做。

### lead 裁決（2026-12-26）：採 A，並立即停止真實家目錄的寫入
**事故：** 測試於 05:32 將真實家目錄的 `links.json` 寫為 `[]`，影響其他會話（SA-060、D-289 試跑）；swe 於 05:42 移除該檔（已核對內容為 `[]`）。lead 記錄為事故，不再重複。
**立即（生效）：**
1. swe 不得在本機執行任何會寫 sandbox 登記的測試，包括 `cargo test --workspace`。只允許 `cargo check`。
2. 移除或改寫會動真實家目錄的測試段：`the_registry_cannot_be_made_unreachable`（對真實 `~/.local` 做 `chmod 000`）與 `the_registry_is_out_of_reach_inside_the_sandbox` 中 `mv` 真實 `~/.local` 的段落。這兩段在 A 完成前不得保留。
**裁決 A（實作）：**
3. `oh-my-moda-config` 新增 cargo feature（名稱 `test-registry-root`），僅 dev-dependency 啟用，release 不編入。該 feature 下才讀測試用的登記根目錄環境變數，測試各自指向 tempdir。
4. 正式行為不變：登記目錄仍由 passwd 家目錄決定（`getpwuid_r(geteuid())`）。
5. 測試只透過該 seam 寫 tempdir，不得以任何方式觸碰真實家目錄。`serial()` 互斥鎖保留。
6. 失去的覆蓋（`通往登記目錄的路徑被改寫`）：以 tempdir 內等價測試重建，無法等價者，於 PR 說明列出。
**驗證與後續：**
7. swe 完成後，在隔離環境（測試 seam）跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼 test result；另貼證明未觸碰真實家目錄的檢查（`ls -l` 真實 `~/.local/state/ommd/sandbox/links.json` 前後 mtime 不變，或不存在）。
8. PR 說明列出 fail-open 疑點（已列 Reply），另登錄 defect，不在本 PR 修。
9. 不合併、不移除 worktree；完成後 `task_pr.py open D-287`。

### swe-20262453 完工回報（2026-12-26，裁決 A 已實作）
- **commit：** `cccd8b912` `D-287: 登記目錄不依 HOME 環境變數`（6 檔，只含本次路徑）。
- **task PR：** #841 `https://github.com/wusung/oh-my-moda/pull/841`（`task_pr.py open D-287` 輸出 `TASKPR OPEN #841`）。
- **裁決 1、2（立即生效）：** 已移除兩段真實 `~/.local` 測試；之後本機未再跑寫登記的測試，直到 seam 完成。
- **裁決 3、4、5：** `test-registry-root` feature（config，僅 cli dev-dependency 啟用，`cargo tree` 已確認）；`OMMD_TEST_REGISTRY_ROOT` 僅此 feature 下生效；`sa314_support::Env` 每個會話指向自己的 tempdir；`serial()` 保留。
- **裁決 6：** 「通往登記目錄的路徑被改寫」段以 tempdir 內等價測試重建，已通過。
- **證據（步驟 7）：**
  - `cargo check --workspace --tests`：EXIT=0
  - `OMMD_TEST_REGISTRY_ROOT=<tmp> cargo test --workspace --no-fail-fast`：WS_EXIT=0，`test result` 336 行全部 ok，無 FAILED。
  - `tests/d226_sandbox_links`：22 passed; 0 failed。
  - 真實登記 `/home/ubuntu/.local/state/ommd/sandbox`：測試前後 mtime 皆 `2026-12-26 05:42:07`，僅含 `lock`，無 `links.json`。
- **中途發現並修正：** 未設 `allowWrite` 涵蓋登記根目錄時，`bwrap.rs` 不拒絕，與原測試不等價；已加入。
- **風險與待 lead 確認：** `OMMD_TEST_REGISTRY_ROOT` 未設定時 feature 啟用仍回 passwd（維持 CI 行為）；本機跑測試必須設此變數。fail-open 疑點另登錄 defect，不在本 PR 修。

### 合併裁決（lead，2026-12-26）：不授權直接合併，重跑 CI
- **核對：** `gh pr view 841` → OPEN，head `e2ff76c330ce`。CI 基準 `80159ce61` 之後，main 合入 #834 等產品碼（23 個檔，含 `Cargo.toml`、`sandbox/registry.rs`）。
- **裁決：** 與 #825、#785 同一判準，不授權直接合併。PR 的 CI 基準已不反映 main，需以含新 main 的分支重跑。
- **執行方式：** platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 合併。
- **#838：** 維持不合，同前裁決（platform 更新分支、CI 綠後由 pr-merge 合併）。
- **Done：** 不授權直接合併；待 platform 更新分支、CI 綠後合併。
