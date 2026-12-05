**Task ID:** RENAME-moda
**From:** lead (wD:pT)
**To:** swe-1019（2026-12-04 直接動工；stale worktree 已依裁決備份至 handoff/backup/ 後移除、分支已刪）
**Background:** 使用者 2026-12-04 決策「都是 moda，沒有 omda」「oh-my-moda，簡稱 ommd，把 cli 也改名」。AGENTS.md §4.2 B 影響評估已完成並經 PM 核准排序（backlog 狀態 `Pending`，2026-12-04 提交於 backlog.md）：**RENAME-moda 先於所有其他待派 swe 任務執行；完成前不得派發任何新 swe**。本交接單即為執行依據；驗收條件見 §驗收。

**依據文件：** `handoff/RENAME-moda-lead.md`（使用者決策原文）、`handoff/RENAME-moda-impact.md`（影響評估，含實測基準數字）。

**範圍（純改名，不夾帶任何功能變更）：**

- 目錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/` → `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/`（`git mv`）
- crate：`oh-my-omda-{agent,cli,config,hooks,model,skills,ui}` → `oh-my-moda-*`；Rust crate 名 `oh_my_omda_*` → `oh_my_moda_*`；`Cargo.toml`／`Cargo.lock` 同步
- CLI 執行檔：`[[bin]] name = "omd"` → `ommd`；所有測試中的 `cargo_bin("omd")`／`Command::new("omd")` → `"ommd"`；README／docs／help 文字同步；**不得用 `moda`**（與 `~/.local/bin/moda` 撞名）
- 文字替換：`omda`／`OMDA`／`OhMyOda` 等所有大小寫變體（先 `rg -i -o 'oh[-_]?my[-_]?omda|OM-DA|OMDA'` 等盤點變體後逐一替換）；路徑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/` → `.../oh-my-moda/`
- **不動**：`docs/coordination/**`、`DEPLOYMENTS.md`、`.git/`（歷史紀錄保留舊名）
- **三件 stray（使用者未裁決刪除 → 一律保留，純隨目錄改名，嚴禁刪除）**：
  1. `oh-my-omda/main.rs` → `oh-my-moda/main.rs`（git mv 隨目錄搬移）
  2. `oh-my-omda/oh-my-omda-skills/` → `oh-my-moda/oh-my-moda-skills/`（同上；內部檔案內容照常套用 omda→moda 文字替換，不刪除）
  3. `oh-my-omda/handoff/` → `oh-my-moda/handoff/`（隨目錄改名）

**Acceptance Criteria（全部須實測貼輸出）：**
1. `rg -i -c 'omda' /home/ubuntu/Workspace/oh-my-moda --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' | wc -l` == **0**
2. `test -d /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && ! test -e /home/ubuntu/Workspace/oh-my-moda/oh-my-omda` 成立
3. `cargo build --workspace` 與 `cargo test --workspace` 全綠
4. `cargo install --locked --force` 後 `ommd --version`、`ommd --help` 正常；舊 `omd` 由 deploy 腳本自動移除（`deploy-ommd.sh` 已支援新舊雙名，見 `scripts/deploy-ommd.sh`）
5. `rg -w 'omd' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 無輸出

**Steps（§4.1 A.2 格式）：**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b RENAME-moda-swe-1019 /home/ubuntu/Workspace/oh-my-moda-wt/RENAME-moda-swe-1019 main`，貼輸出。
2. Bash：`cd <worktree> && rg -i -o -N '..(omda|omd)[a-z-]*' --glob '!docs/coordination/**' --glob '!DEPLOYMENTS.md' --glob '!target/**' -l . | sort | uniq -c | sort -rn | head -30`，貼輸出（先盤點變體與分佈）。
3. Bash：`git mv oh-my-omda oh-my-moda`；`cd oh-my-moda && for c in crates/*/; do git mv "$c" "${c/oh-my-omda-/oh-my-moda-}"; done`；逐一確認 crate 內 `Cargo.toml` 的 `name`/`[lib] name`/相依 crate 名與 `[[bin]] name = "ommd"`（僅 cli crate）。
4. Bash + Edit：find/replace `oh_my_omda_` → `oh_my_moda_`、`oh-my-omda` → `oh-my-moda`、`oh-my-omda-*` → `oh-my-moda-*`（含 `.rs`、`.toml`、**`.lock`（Cargo.lock 必改）**、`.md`、CI、`.gitignore`）；`cargo build --workspace 2>&1 | tail -30`，貼輸出；編譯錯誤逐一修正（僅限機械性改名，不改邏輯）。
5. Bash：`cargo test --workspace 2>&1 | tail -15`，全綠才繼續；失敗貼輸出並修正。
6. Bash：`rg -i -c 'omda' . --glob '!.git' --glob '!target/**' | wc -l` 與 `rg -w 'omd' . --glob '!target/**'`，貼輸出（應為 0 / 空）；漏網處手動補（注意 `oh-my-omda` 以外還可能有 `omd` 裸字，如測試的 `cargo_bin`）。
7. Bash：同 commit 內單一 commit：`git add -A && git commit -m "RENAME-moda: omda→moda、omd→ommd（純改名）"`（本任務例外於「git add -A 禁令」：純改名且 worktree 隔離、單一 commit，毋須夾帶他人檔案；仍須先 `git status` 檢查無非預期檔案）。
8. Bash：`git rebase main && cargo test --workspace 2>&1 | tail -5`，通過後 `git -C /home/ubuntu/Workspace/oh-my-moda merge --ff-only RENAME-moda-swe-1019`。
9. Bash：`git worktree remove`、`git branch -d`，貼 `git worktree list` 確認無殘留。
10. Write `docs/test-reports/RENAME-moda.md`、`docs/qa/RENAME-moda.md`（QA 逐條驗收上列 5 條，貼真實輸出）；Write `handoff/RENAME-moda-release.md`；Bash：`herdr agent prompt wD:pZ "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda-release.md"`。
11. 回報：merge 後 main hash、`git worktree list`、rg 兩項驗收輸出、platform prompt 回傳值。

**約束：**
- 單一 commit、純改名；不夾帶功能修改、不順手修 bug（SA-003/SA-004 是 Redo 任務，rename 後才派）。
- 提交前 `git status` 必貼輸出；worktree 內無他人檔案。
- 不 `reset --hard`、不 `clean -fdx`（`target/` 已被 gitignore，worktree 內 cargo clean 除外——但不允許刪除未提交的非 target 檔案）。
- RENAME 完成前（merge + platform DEPLOY PASS）不得派發 SA-003／SA-004 或任何其他 swe。

**Rollback：** 單一 commit `git revert` + `scripts/deploy-ommd.sh --rollback`（見 handoff/RENAME-moda-impact.md §⑤）。

**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/RENAME-moda.md（本檔）
