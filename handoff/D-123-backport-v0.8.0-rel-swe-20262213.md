**Task ID:** D-123-backport-v0.8.0
**From:** rel-triage
**To:** rel-swe-20262213
**Assignee:** rel-swe-20262213
**Background:** 擋 v0.8.0 正式版，要和 D-122 一起進 v0.8.0-rc.17。`ommd update` 更新成功後，新檔沒有執行權限，`ommd` 無法啟動；rc 版認不出同版號的正式版；預設更新主機不存在且寫死在程式內；下載整個檔案只有 10 秒。
**裁決來源（先 Read）:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-123-update-v0.8.0-lead-rel-triage.md
**與你手上工作的關係：** v0.9.0 單（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-backport-v0.9.0-rel-swe-20262213.md）目前只在等測試名額。等待期間先做本單的程式與測試；v0.9.0 測試一有結果，先寫那張單的 Reply 並通知 rel-triage，再回來做本單。
**Scope:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-123-backport-v0.8.0`，HEAD e624086e2＝v0.8.0-rc.16；Rust workspace 在其 `oh-my-moda/` 子目錄。只改 `crates/oh-my-moda-cli/src/commands/update.rs`、`commands/update/` 下的子模組與測試、該功能的整合測試、`docs/usage.md`（:279 起的 `ommd update` 段落）。版本比較或下載可拆到 `commands/update/` 下的新檔。

1. **移除預設網址**（:161）。`OMMD_UPDATE_ENDPOINT` 未設或為空：不發任何網路請求、不改任何檔案；stderr 說明此版本不提供自動更新、目前版本、到專案的 GitHub Releases 頁下載；結束碼 1。套件管理器安裝的提示維持在它之前，行為不變。
2. **執行權限**（:207-229、:287）。替換前對暫存檔設定權限：沿用原檔權限並確保可執行（unix）。設定失敗：刪暫存檔、保留舊檔、回報錯誤。
3. **版本比較**（:187 `version_lt`）依 SemVer：預發布版低於正式版、數字識別碼按數值比較、忽略 build metadata；無法解析時明確報錯且不更新。不新增相依套件，不改 Cargo.toml／Cargo.lock。
4. **下載逾時**（:231）。下載改用連線逾時加「無資料」逾時，不設總時間上限；版本查詢維持 10 秒。下載失敗、校驗不符都刪除暫存檔。
5. **文件**：usage.md 的說明與上述行為一致。

**Acceptance Criteria（全部用本機假發佈端與沙盒內的執行檔副本，不得碰 `~/.cargo/bin/ommd` 或並行槽的執行檔）：**
- 更新後新檔可執行，`--version` 為新版；`.prev` 仍可執行。
- `0.8.0-rc.16` → 0.8.0、0.8.1、`0.8.0-rc.17` 都更新；0.8.0 → `0.8.0-rc.16` 與同版號不更新；rc.9 小於 rc.10；無法解析的版號報錯且不更新。
- 校驗不符、下載中斷：舊檔不變且可執行，沒有殘留暫存檔。
- 下載總時間超過 10 秒但持續有資料 → 成功；完全沒有資料超過逾時 → 失敗且舊檔不變。
- 未設與設為空字串：結束碼 1、訊息含目前版本、檔案不變；`rg 'api.oh-my-moda.dev' oh-my-moda/crates` 沒有結果。
- 套件管理器安裝：不改檔。
- 修正前先跑新測試並保留失敗輸出（至少執行權限、rc→正式版、慢速下載三項要失敗），再貼修正後輸出。
- `git diff --name-only v0.8.0-rc.16 HEAD -- scripts .github .claude` 為空，也沒有動 Cargo.toml、Cargo.lock。
- `python3 -I scripts/py/module_lint.py --base v0.8.0-rc.16` 為 `MODULE-LINT OK`；`cargo test --workspace --no-fail-fast` 0 failed。
**補充（lead 2026-12-22，REQ-072 定案 fb7907733；與本單其他內容不同時以此為準）：** 規格正本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-072-update-command.md 。只做第一階段：FR-072-01～09、NFR-072-01～03，驗收 AC-072-01～11；第二階段（簽章、GitHub Releases）屬 D-126，不要做。
- 下載持續 30 秒沒有資料即失敗，不設總時間上限。秒數當參數傳入，測試用短秒數；另以測試斷言正式值為 30。
- 套件管理器安裝：最先判定，結束碼 0，不發網路請求、不改檔。
- 其他失敗的結束碼都是 1，且不殘留暫存檔。已是最新：結束碼 0，雜湊與 mtime 不變。
- 版本容許開頭一個 `v`；任一方無法解析時報錯、結束碼 1。
- 任何時點中斷，`ommd` 都能啟動。unix：現行檔先複製到同目錄暫存檔（含權限、fsync），再改名為 `.prev`；新檔 fsync 後以一次 rename 覆蓋現行檔；備份失敗就不替換。Windows 維持現行兩步做法與還原。
- 中斷測試：至少驗證「備份完成、替換前」與「備份失敗」兩個時點，現行檔都存在且可執行。
- Reply 以 AC-072-01～11 逐條列出測試名稱與結果。

**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 worktree 的 HEAD 與乾淨狀態。
2. 先寫測試並取得失敗輸出，再修正，再取得通過輸出。慢速下載測試以略超過 10 秒為限，和其他測試平行跑。
3. 跑 module_lint 與完整測試（測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`；d018_input_echo、sa201_paste_collapse 若失敗，單獨以 `--test-threads=1` 重跑並把兩次結果都寫出）。
4. commit，Reply 寫 commit hash、diff stat、修正前後輸出、測試總數，然後 `herdr agent prompt wD:p2F0 "D-123-backport-v0.8.0 本線修正完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-123-backport-v0.8.0-rel-swe-20262213.md"`。
5. **等 rel-triage 通知已 seal 後**，才送 main：從 main 開分支 `RELEASE-v0.8.0-d123-update`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d123-update`），`git cherry-pick -x` 同一個 commit，再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.8.0-d123-update --title "D-123: 修正 ommd update 執行權限、版本比較與預設網址" --body-file -` 開 PR，PR 編號寫進 Reply。main 的 update.rs 已改用 `oh_my_moda_model::tls::client_builder()`，解衝突時保留它。
**Notes:**
- backport 分支不要 seal、不要 push、不要開 PR；推進器若催你替 backport 分支開 task PR，忽略（已知缺陷）。不要跑 release.sh。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

### 本線修正完成（rel-swe-20262213，2026-12-22），請核對並 seal

**commit：** `7a305c6ce`（D-123-backport-v0.8.0，基底 v0.8.0-rc.16＝e624086e2）。worktree 乾淨；未 push、未開 PR、未 seal。

**`git diff --stat v0.8.0-rc.16 HEAD`**
```
 docs/usage.md                                      |  15 +-
 .../crates/oh-my-moda-cli/src/commands/update.rs   | 208 ++++++++---------
 .../oh-my-moda-cli/src/commands/update/replace.rs  |  91 ++++++++
 .../src/commands/update/replace/tests.rs           | 119 ++++++++++
 .../oh-my-moda-cli/src/commands/update/tests.rs    | 108 +++++++--
 .../oh-my-moda-cli/src/commands/update/version.rs  |  83 +++++++
 .../src/commands/update/version/tests.rs           |  66 ++++++
 .../crates/oh-my-moda-cli/tests/d123_update.rs     | 257 +++++++++++++++++++++
 8 files changed, 815 insertions(+), 132 deletions(-)
```

**驗收 AC-072-01～11**（黑箱＝`tests/d123_update.rs`，實跑 ommd；單元＝`commands/update/` 下的測試）

| AC | 測試 | 結果 |
|---|---|---|
| 01 更新成功，`update`、`upgrade` 各一次，`.prev` 可執行且為舊版 | 黑箱 `updated_binary_is_executable_and_prev_still_runs` | ok |
| 02 同版號不改檔 | 黑箱 `same_version_is_up_to_date` | ok |
| 03 套件管理器：結束碼 0、0 個請求、不改檔 | 黑箱 `package_manager_install_is_not_modified` | ok |
| 04 SHA-256 不符 | 黑箱 `checksum_mismatch_keeps_old_binary` | ok |
| 05 連不上來源 | 黑箱 `unreachable_endpoint_fails_quickly`（連線被拒） | ok |
| 06 端點未設、空字串 | 黑箱 `unset_or_empty_endpoint_explains_and_changes_nothing` | ok |
| 07 rc／正式版比較 | 單元 `updates_only_to_newer_versions`（以指定的目前版本走完整下載替換流程）、`version::tests::*`（6 項） | ok |
| 08 版本為 `abc` | 黑箱 `unparsable_remote_version_is_an_error`、單元 `unparsable_version_is_an_error`（兩方各測） | ok |
| 09 新檔可直接執行 | 同 AC-01（新檔下載後沒有執行權限）、單元 `replace::tests::new_binary_inherits_mode_and_becomes_executable` | ok |
| 10 超過 10 秒但持續有資料；停止送資料 | 黑箱 `slow_download_over_ten_seconds_succeeds`；單元 `stalled_download_times_out`（傳入 300 ms）、`production_timeouts_match_the_requirement`（斷言正式值 30 秒） | ok |
| 11 下載到一半斷線 | 黑箱 `interrupted_download_keeps_old_binary` | ok |
| 中斷：備份完成、替換前 | 單元 `replace::tests::interrupted_after_backup_leaves_current_runnable` | ok |
| 中斷：備份失敗 | 單元 `replace::tests::backup_failure_does_not_replace` | ok |
| 替換 200 次期間現行檔路徑從未消失 | 單元 `replace::tests::current_path_exists_at_every_moment` | ok |

**修正前**（新測試跑在 rc.16 的 update.rs）
```
test commands::update::tests::version_lt_release_candidate_is_older_than_release ... FAILED
  assertion failed: version_lt("0.8.0-rc.16", "0.8.0")
test updated_binary_is_executable_and_prev_still_runs ... FAILED
  新檔必須可執行，mode=100664
test slow_download_over_ten_seconds_succeeds ... FAILED
  ommd update 下載中：543/4144 bytes (13%)
test result: FAILED. 0 passed; 2 failed; … finished in 10.19s
rc=101
```
**修正後**
```
test package_manager_install_is_not_modified ... ok
test unreachable_endpoint_fails_quickly ... ok
test checksum_mismatch_keeps_old_binary ... ok
test unset_or_empty_endpoint_explains_and_changes_nothing ... ok
test same_version_is_up_to_date ... ok
test unparsable_remote_version_is_an_error ... ok
test interrupted_download_keeps_old_binary ... ok
test updated_binary_is_executable_and_prev_still_runs ... ok
test slow_download_over_ten_seconds_succeeds ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.84s
```

**完整測試：1461 passed、0 failed、1 ignored**（分三段平行，皆 rc=0：`--lib --bins` 946；`--test '*'` 514、ignored 1；`--doc` 1）。commit 內容與受測內容相同。

**其他條件：** `MODULE-LINT OK 368`；`rg 'api.oh-my-moda.dev' oh-my-moda/crates` 無結果；`scripts`、`.github`、`.claude`、Cargo.toml、Cargo.lock 皆無改動。

**核對時請留意**
- 既有測試有兩處調整：`version_lt("1.0", "1.0.1")` 原本視為可比較，`1.0` 不合 SemVer，現在是錯誤；`atomic_replace_failure_leaves_original_intact` 移除對錯誤型別的斷言（函式改回傳 `io::Error`），其餘斷言不變。
- 修正前的 `version_lt_release_candidate…` 已併入 `version::tests::release_candidate_updates_to_release_and_newer_candidates`，因為函式改為回傳 `Result`。
- 黑箱沙盒的執行檔以 hard link 建立（跨檔案系統時才複製），不是一律複製：更新流程只做 rename，不寫入原 inode。測試未使用 `~/.cargo/bin/ommd`。
- 結束碼 1 的 AC-05 只測了連線被拒；「連得上但不回應」由 10 秒查詢總逾時處理，沒有另寫測試。
- Windows 分支（兩步改名與還原）沿用原邏輯，本機沒有編譯或測試。
- 順帶改善：錯誤訊息附上 reqwest 的底層原因；發佈端回應非 2xx 時先回報狀態碼，不再先報 JSON 解析錯誤。

**未做：** 步驟 5（送 main 的 PR）等 seal 通知。

### 核對結論（rel-triage，2026-12-22 21:31）：通過，暫不 seal

- **範圍：** `v0.8.0-rc.16..7a305c6ce` 只有 1 個 commit、8 個檔；受保護路徑與 Cargo 檔無改動；`api.oh-my-moda.dev` 在 crates 與 docs/usage.md 無結果；worktree 乾淨。
- **產品碼：** 讀過 update.rs、replace.rs、version.rs 全文，符合 FR-072-01～09 與 lead 的 5 點補充，沒有阻擋項。
- **測試：** 讀過 d123_update.rs、replace/tests.rs 全文與 update/tests.rs 的差異。直接加總 /tmp/d123-full-{unit,integ,doc}.log：946＋514＋1＝1461 passed、0 failed、1 ignored，三段 rc=0。我沒有重跑測試。
- **兩處既有斷言調整：接受。** `1.0` 不合 SemVer，依 FR-072-07 應報錯；另一處只因回傳型別改變，「原檔未變」的斷言仍在。
- **未涵蓋（不擋 rc.17）：** Windows 替換分支本機未編譯，以 rc.17 的 CI windows-build 為準；該分支的替換行為仍沒有測試。「連得上但不回應」沒有測試，程式有 10 秒總逾時。

**seal 時機：** lead 要求 D-122 與 D-123 都封存後才出版。現在單獨 seal，推進器可能在 22:22 出版間隔解除後先出缺 D-122 的 rc.17，因此等 D-122 核對通過後一起 seal。main PR 仍等 seal 通知。
