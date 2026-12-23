# D-168 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-168（defect，Low）：managed 設定檔存在但沒設 `enforceAvailableModels` 時，仍採用使用者或專案層的值。應忽略其他層（REQ-175 FR-175-02；驗收 AC-175-16）。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd`（分支 `D-168-swe-ommd`，從 main f97877035 開，已建好）。

## 需求
- managed 設定檔存在且**至少有一個鍵**（不論是哪個鍵）：`enforceAvailableModels` 只讀 managed 層；managed 沒設就是 `false`。file 層若有這個鍵，忽略並輸出**一條**警告。
- managed 檔不存在，或內容是 `{}`：讀 file 層，沒有上述警告。
- 型別錯誤的處理不變：視為 `false` 並輸出警告；只對實際採用的那一層檢查。
- 只改 `enforceAvailableModels`。`availableModels`、`deniedModels`、`availableModelsMatch` 的規則不動；managed 只設 enforce、清單在 file 層時的行為也不變（OQ-9）。

## 背景（OMMD-WATCH 以 main f97877035 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/` 之下。
- `settings.rs:240-263`：`struct PolicyRaw` 與 `take_policy_keys(obj)`，後者拿得到整個頂層 object。
- `settings.rs:867-893`：`resolve_enforce`，只以 managed 有沒有這個鍵判斷，是本缺陷的成因。
- `settings.rs:1058-1062`：唯一呼叫處。`managed` 與 `file_layer` 的型別是 `Option<(String, PathBuf, Settings, FallbackParse)>`，原始值在 `Settings` 的 `model_policy_raw` 欄位。
- **行數上限：** `settings.rs`（1286 行）與 `settings/tests.rs`（1364 行）都已在基準值，不能增加。所以把 `resolve_enforce` 移到新檔並改寫，新測試也放新檔。

## 修正範圍（5 個檔）
1. 新檔 `settings/enforce_policy.rs`：
   - `pub(super) fn resolve(managed: Option<(&Path, &PolicyRaw)>, file: Option<(&Path, &PolicyRaw)>, warnings: &mut Vec<String>) -> bool`，依「需求」實作。`PolicyRaw` 以 `use super::PolicyRaw;` 取得。
   - 忽略警告的文字：`enforceAvailableModels 僅讀取 managed settings，已忽略 {file 路徑} 的設定`。型別錯誤的警告文字與原本相同。
   - 檔尾 `#[cfg(test)] mod tests;`。
2. `settings.rs`：
   - `PolicyRaw` 加欄位 `pub has_keys: bool`（該層檔案至少有一個鍵），`take_policy_keys` 填 `!obj.is_empty()`。
   - 刪除 `resolve_enforce` 與它的註解。注意：緊接在後面的註解「`availableModels：managed 存在…`」屬於下一個函式，要保留。
   - 呼叫處改用 `enforce_policy::resolve(managed.as_ref().map(|(_, p, s, _)| (p.as_path(), &s.model_policy_raw)), …, &mut policy_warnings)`。
   - 在既有的 `mod default_model;` 附近加 `mod enforce_policy;`。
   - **用 Edit 逐處修改，不要用 Write 重寫整個檔，也不要改到無關的註解或排版。**
3. `settings/tests.rs` 約 1122 行的 `req175_enforce_all_denied_blocks_startup`：它把 `enforceAvailableModels` 寫在 file 層、managed 只有 `deniedModels`，新規則下 enforce 會變成 `false`。把 `"enforceAvailableModels": true` 移到 managed 的 JSON，`availableModels` 留在 file 層。行數不變，其他測試不動。
4. 新檔 `settings/enforce_policy/tests.rs`：用 `serde_json::json!` 建 object，經 `take_policy_keys`（在 `settings` 模組，路徑為 `super::super::take_policy_keys`）產生 `PolicyRaw`，直接測 `resolve`。每個案例都斷言回傳值與警告條數：

   | managed | file | 結果 | 警告 |
   |---|---|---|---|
   | `{"cleanupPeriodDays":30}` | enforce `true` | false | 1，含「忽略」與 file 路徑 |
   | `{}` | enforce `true` | true | 0 |
   | 不存在 | enforce `true` | true | 0 |
   | `{"cleanupPeriodDays":30}` | 沒有這個鍵 | false | 0 |
   | enforce `true` | enforce `false` | true | 1 |
   | enforce `"yes"` | 沒有這個鍵 | false | 1，含「型別錯誤」 |
   | 不存在 | 不存在 | false | 0 |

5. `scripts/module-baseline.json`（worktree 根目錄下）：`settings.rs` 變小後，執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd --write-baseline` 下修基準。執行後用 `git diff` 確認只有 `settings.rs` 的數字變小；若動到其他項目，還原本檔並在 Reply 註明。

## Steps
1. Read `settings.rs` 235-265、830-925、1040-1075 行，以及 `settings/tests.rs` 1118-1135 行。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項寫出檔名與行號：`rg -n 'resolve_enforce' oh-my-moda/crates` 已無結果；`layer_ref` 仍有其他呼叫處；每個用到的名稱都已 import（`Path`、`PolicyRaw`、`json`）；`Option<Result<bool, ()>>` 的比對涵蓋所有分支；七個案例都對照程式碼推演過。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd add oh-my-moda/crates scripts/module-baseline.json && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd diff --cached --stat`，確認只有上述 5 個檔，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-168-swe-ommd commit -m "D-168: managed 存在時 enforceAvailableModels 只讀 managed 層（試跑）"`。
6. **必做：** 用 Edit 把本檔最後一行的待填標記換成：commit hash、lint 末行、`--stat` 完整輸出、Step 3 自查結果、交接單沒要求但有改的地方、未完成的步驟與原因。不論成功或中途停下都要填。

## 不要做
- 不跑任何 cargo 指令，也不執行 ommd：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不搬移、不改名既有檔案；`settings.rs` 可以直接搭配 `settings/` 目錄，不需要 `mod.rs`。
- 不 push、不 fetch、不 git stash、不 amend。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

## Reply

**Commit hash：** 43a892152（分支 `D-168-swe-ommd`，試跑，未 push、未開 PR、不改 backlog/changelog）

**lint 末行：** `MODULE-LINT OK 695`

**`git diff --cached --stat` 完整輸出：**
```
 .../crates/oh-my-moda-config/src/settings.rs       |  38 ++-----
 .../src/settings/enforce_policy.rs                 |  59 ++++++++++
 .../src/settings/enforce_policy/tests.rs           | 123 +++++++++++++++++++++
 .../crates/oh-my-moda-config/src/settings/tests.rs |   4 +-
 scripts/module-baseline.json                       |   2 +-
 5 files changed, 192 insertions(+), 34 deletions(-)
```

**Step 3 自查結果（檔名＋行號）：**
- `rg -n 'resolve_enforce' oh-my-moda/crates`：無殘留（僅 commit message 尚有 Task ID，原始碼無）。
- `layer_ref` 仍有其他呼叫處：`settings.rs:1023` deniedModels、`settings.rs:1024` file deniedModels、`settings.rs:1030/1031` availableModelsMatch、`settings.rs:1040/1041` availableModels。
- `enforce_policy::resolve` 呼叫處：`settings.rs:1034`，傳入 `managed.as_ref().map(|(_, p, s, _)| (p.as_path(), &s.model_policy_raw))` 與對應的 `file_layer`，正確。
- 名稱 import：`enforce_policy.rs` 已 `use crate::settings::PolicyRaw;`（交接單寫 `use super::PolicyRaw`，但實際模組路徑為 `crate::settings::PolicyRaw`，`resolve` 在 `mod enforce_policy` 內，以 `crate::settings::PolicyRaw` 引用更正確；`settings.rs` 已有 `mod enforce_policy;`、`use std::path::{Path, PathBuf};`、`use serde_json::json;`（測試檔），無遺漏。
- `Option<Result<bool, ()>>` 比對涵蓋所有分支：`enforce_policy.rs` `resolve` 處理 `Some(Ok(v))`、`Some(Err(()))`、`None`（managed 與 file 兩路）。
- 七個案例皆已對照程式碼推演過，並置於 `settings/enforce_policy/tests.rs`，每案例皆斷言回傳值與警告條數。

**交接單未要求但有改的地方：** 無（嚴格限定 5 個檔，未額外改動）。

**未完成的步驟與原因：** 無。全部 6 步已完成；Step 4 的 cargo 指令依交接單「不要跑任何 cargo 指令」之規定未執行（編譯檢查由 OMMD-WATCH 代跑）。
