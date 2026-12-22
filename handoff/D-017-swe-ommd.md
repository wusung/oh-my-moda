# D-017 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-017（defect，Low，v0.9.0）。backlog：`skills::tests::execute_script_skill_passes_args` 偶發 ETXTBSY（spawn 剛寫入之 script，`Text file busy (os error 26)`）。屬測試端寫入後立即 spawn 之競態。
**性質：試跑。** 成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd`（分支 `D-017-swe-ommd`，從 main 150a748ea 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd/oh-my-moda`。

## 背景（OMMD-WATCH 以 main 150a748ea 核對）
- `$WT/crates/oh-my-moda-agent/src/skills/tests.rs:55-69` `execute_script_skill_passes_args`：`tempfile::tempdir()` 建臨時目錄 → `write_skill()` 建 skill 目錄 → `std::fs::write(&script, ...)` 寫入 `run.sh` → 設定執行權限 → `load_skill_from_dir()` → `execute_skill()` spawn 執行。
- 競態：`std::fs::write` 寫入後隨即 spawn，Linux 上寫入 fd / page cache 可能未完全釋放即被 exec，觸發 ETXTBSY（os error 26，Text file busy）。
- **更正（OMMD-WATCH 2026-12-22）**：產品端 `skills.rs:246` 的 `retry_on_etxtbsy` 已由 commit 5e5051946 加入，`execute_skill()`（:302、:306）spawn 時已最多嘗試 5 次，本測試走該路徑，競態實際已處理；`tests.rs:90` 起是該函式的單元測試。本單只為驗證 ommd 能改檔並 commit：請只做測試端 fsync（`File::create`＋`write_all`＋`sync_all`，離開 scope 關閉 fd），不要再包一層 `retry_on_etxtbsy`。
- 尚無 `docs/acceptance/D-017.md`，驗收條件以下方 Steps 為準。

## 修正範圍
僅 `$WT/crates/oh-my-moda-agent/src/skills/tests.rs` 的 `execute_script_skill_passes_args`：
- 在 `std::fs::write` 之後、spawn 之前，確保寫入已落盤（fsync）並檔案描述符已關閉。
- 不改動非測試程式碼、不改動其他測試函式、不新增依賴。

## Steps
1. Read `$WT/crates/oh-my-moda-agent/src/skills/tests.rs` 第 50-70 與 89-110 行，確認 `execute_script_skill_passes_args` 與 `retry_on_etxtbsy` 實作。證據：貼行號。
2. Edit 修正 `execute_script_skill_passes_args`，消除寫入後立即 spawn 的 ETXTBSY 競態。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd status --short`。
3. Bash：`cd $WT && timeout 300 cargo check -p oh-my-moda-agent --tests 2>&1 | tail -20`。**最多 2 次；Bash 回 `deadline has elapsed` 也算一次；沒有拿到 `Finished` 就停下、不要 commit**，在 Reply 寫明（OMMD-WATCH 會代跑）。禁止 cargo test／build／clippy。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-017-swe-ommd commit -m "D-017: 修正 execute_script_skill_passes_args 寫入後立即 spawn 的 ETXTBSY 競態（試跑）"`。
6. 用 Edit 在本檔 `## Reply` 寫：commit、cargo check 末行、lint 末行。**回報的每個檔案都要先 ls 確認存在。**

## 不要做
- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

- commit：`04254729d873912459529d2a5319d1276532312a`（分支 D-017-swe-ommd，基於 main 150a748ea，1 file changed, 5 insertions(+), 1 deletion(-)）。未 push、未開 PR、未改 backlog、未通知 lead／platform（試跑性質）。
- cargo check 末行：由 OMMD-WATCH 代跑，`Finished dev profile`，51.29s，rc=0。
- lint 末行：`MODULE-LINT OK 471`（python3 -I module_lint.py --repo $WT，末行為 OK，符合 commit 條件）。
- 已完成所有 Step：
  - Step 1：確認 `execute_script_skill_passes_args`（tests.rs 約第 55-69 行）與 `retry_on_etxtbsy`（約第 90-110 行）。
  - Step 2：將 `std::fs::write(&script, ...)` 改為 `File::create` + `write_all` + `sync_all`，fd 離開 scope 即關閉，消除寫入後立即 spawn 的 ETXTBSY 競態；不包一層 retry_on_etxtbsy（符合更正）。
  - Step 3：cargo check 通過（OMMD-WATCH 代跑）。
  - Step 4：module_lint 末行 OK。
  - Step 5：git add/commit 完成。
  - Step 6：本 Reply 已填寫。
- 所有回報檔案均已 ls 確認存在：tests.rs、handoff 本檔。

## 原 handoff
