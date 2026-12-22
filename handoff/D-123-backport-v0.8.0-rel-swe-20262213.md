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
