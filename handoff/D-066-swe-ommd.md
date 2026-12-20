# D-066 Redo → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-066 Redo（defect，High，v0.9.0）。驗收 FAIL 條件 #4（見 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-066.md`）：工作目錄只讀 settings **頂層**的 `additionalDirectories`，沒有讀 Claude Code 格式的 `permissions.additionalDirectories`，所以照 CC 寫法設定時不生效。
**性質：試跑。** 成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd`（分支 `D-066-swe-ommd`，從 main e2762ee9c 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd/oh-my-moda`，`$B=$WT/crates/oh-my-moda-config/src/block.rs`。

## 背景（OMMD-WATCH 以 main e2762ee9c 核對）
- `$B`（343 行）`extra_working_dirs`（:143-160）：逐層讀 settings 檔（跳過 project 層），只取 `obj.get("additionalDirectories")`，也就是頂層鍵。
- `$WT/crates/oh-my-moda-config/src/permission/scope.rs:3`、`:13` 的註解寫的是 `permissions.additionalDirectories`，和實作不符。
- `$B` 檔尾已有 `#[cfg(test)] mod tests;`（`block/tests.rs`）。

## 修正範圍
1. 新檔 `$WT/crates/oh-my-moda-config/src/block/extra_dirs.rs`，在 `$B` 的 `use crate::permission::...;`（:14）之後加一行 `mod extra_dirs;`。內容：
   `pub(super) fn dirs_from_settings(obj: &serde_json::Map<String, serde_json::Value>) -> Vec<std::path::PathBuf>`
   - 先取 `obj["permissions"]["additionalDirectories"]`（CC 格式），再取頂層 `obj["additionalDirectories"]`（保留相容，避免已在用頂層寫法的使用者失效）；
   - 兩者都只收字串元素，非字串略過；不是陣列就當作沒有；
   - 同一路徑字串出現兩次只收一次，順序依「permissions 在前、頂層在後」。
2. `$B` `extra_working_dirs`：把 :152-157 取陣列、逐筆推入的那段改成 `out.extend(extra_dirs::dirs_from_settings(&obj));`，其餘（跳過 project 層、讀檔失敗略過）不動。更新 :141-142 的註解，寫明兩種鍵都讀。`$B` 行數不得增加。
3. 測試放 `$WT/crates/oh-my-moda-config/src/block/extra_dirs/tests.rs`（`extra_dirs.rs` 檔尾加 `#[cfg(test)]` 與 `mod tests;` 兩行；`use super::*;`，**直接呼叫 `dirs_from_settings`，不要寫 `extra_dirs::` 前綴**）。用 `serde_json::json!` 建物件，再 `.as_object().unwrap()`：
   - 只有 `{"permissions":{"additionalDirectories":["/a"]}}` → `["/a"]`；
   - 只有頂層 `{"additionalDirectories":["/b"]}` → `["/b"]`；
   - 兩者都有 `["/a"]`、`["/b","/a"]` → `["/a","/b"]`；
   - `{"permissions":{"additionalDirectories":"/a"}}`（不是陣列）→ 空；
   - `{"permissions":{"additionalDirectories":["/a", 1, null]}}` → `["/a"]`；
   - `{}` → 空。

**不在本試跑：** `--add-dir` 旗標、project 層匯入、`scope.rs` 的實作（只有註解不用改）。

## Steps
1. Read `$B` 第 1-20、135-180 行與最後 5 行，以及 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-066.md`。證據：貼行號。
2. Write／Edit 範圍 1～3。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd status --short`，並用 `ls` 確認兩個新檔都存在。
3. Bash：`cd $WT && timeout 300 cargo check -p oh-my-moda-config --tests 2>&1 | tail -20`。**最多 2 次；Bash 回 `deadline has elapsed` 也算一次；沒有拿到 `Finished` 就停下、不要 commit**，在 Reply 寫明（OMMD-WATCH 會代跑）。禁止 cargo test／build／clippy。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd commit -m "D-066: 工作目錄改讀 permissions.additionalDirectories（保留頂層相容，試跑）"`。
6. 用 Edit 在本檔 `## Reply` 寫：commit、cargo check 末行、lint 末行。**回報的每個檔案都要先 ls 確認存在。**

## 不要做
- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

執行完成（試跑，成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform）。

**commit：** `393b43f07`（`D-066: 工作目錄改讀 permissions.additionalDirectories（保留頂層相容，試跑）`），`git status --short` 乾淨。

**新檔（已 ls 確認存在）：**
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/block/extra_dirs.rs`
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/block/extra_dirs/tests.rs`

**cargo check 末行：**
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.27s
```
（第 2 次嘗試；第 1 次因 `extra_dirs.rs:11` `//!` 位置錯誤（E0753）失敗，已改為 `///` 再跑通。只出現現有無關 warnings，無新增錯誤。）

**module_lint 末行：**
```
MODULE-LINT OK 470
```

**修改內容：**
- `block.rs`：在 `use crate::permission::{normalize_path, path_within};` 之後加 `mod extra_dirs;`；`extra_working_dirs()` 改為 `out.extend(extra_dirs::dirs_from_settings(&obj));`，其餘（跳過 project 層、讀檔失敗略過）不動；更新第 141-142 行註解，寫明讀取 `permissions.additionalDirectories` 與頂層 `additionalDirectories`。`block.rs` 行數未增加。
- `extra_dirs.rs`：新增 `pub(super) fn dirs_from_settings(obj)`，先取 `permissions.additionalDirectories`（CC 格式），再取頂層 `additionalDirectories`；只收字串元素，非陣列當無、非字串略過，同一路徑只收一次，順序 permissions 在前、頂層在後。
- `extra_dirs/tests.rs`：6 個單元測試，對應交接單列舉的全部情境。
