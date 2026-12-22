# D-119（只做第 2 項）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-119（defect，Medium，v0.11.0）第 (2) 項：沒開 debug 時，`classifier_request_*` 稽核行不得印到 stderr。第 (1) 項（分類器 prompt）不在本單。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd`（分支 `D-119-swe-ommd`，從 main c9b2b1c15 開，已建好）。

## 背景（OMMD-WATCH 以 main c9b2b1c15 讀碼核對）
路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd/oh-my-moda/crates/` 之下。
- `oh-my-moda-agent/src/classifier.rs:309` `Classifier::debug_log`：`self.debug` 為 `None` 時走 `eprint!`，所以沒開 debug 也會印到畫面。
- `oh-my-moda-config/src/debug.rs:172` 已有 `pub fn log(category: &str, message: impl AsRef<str>)`：未啟用 debug 時不做事；只給 `--debug` 時寫 stderr；它自己加時間與換行。
- 給了 `--debug-file` 時 `self.debug` 是 `Some`，那條路徑不用改。

## 修正範圍（只改兩個檔）
1. `oh-my-moda-agent/src/classifier.rs`：
   - `debug_log` 的 `None` 分支改為呼叫 `oh_my_moda_config::debug::log("classifier", line)`，傳入的是**原始** `line`（不含 `[..ms]` 前綴與換行）；`Some` 分支的輸出內容不變。
   - 更新 `Classifier.debug` 欄位（約 :118）與 `DEBUG_SINK`（約 :98）兩處寫著「None ＝ stderr」「自行寫入 stderr」的註解。
   - 其他都不動，包括 `new` 相關程式中 `ignoring CLAUDE_CODE_AUTO_MODE_MODEL` 那段輸出，以及 `DebugSink::Stderr`。
2. `oh-my-moda-agent/src/classifier/tests.rs`：在檔尾加兩個測試。stderr 無法在同一程序內檢查，所以父測試以子程序重跑測試執行檔：
   - 子測試 `silent_without_debug_child`（`#[tokio::test]`）：用既有 `RecordingModel` 建 `Classifier`，欄位同 `recording_classifier()`，但 `debug: None`；呼叫一次 `classify("bash", &json!({"command": "ls"}), "s1").await`，斷言 `verdict == Some(true)`。
   - 父測試 `classify_without_debug_prints_nothing`（`#[test]`）：以 `std::process::Command::new(std::env::current_exe().unwrap())` 執行，參數 `["--exact", "classifier::tests::silent_without_debug_child", "--nocapture"]`，取 `.output().unwrap()`；斷言：結束碼成功、stdout 含 `1 passed`（證明子測試真的有跑）、stdout 與 stderr 都不含 `classifier_request_`。

## Steps
1. Read `classifier.rs` 70-125、300-317 行與 `classifier/tests.rs` 85-165 行。
2. 依修正範圍改檔。
3. commit 前逐項自查，每項對照實際程式碼寫出行號：`Classifier` 四個欄位都有給值且型別相同（`model` 是 `Arc<dyn Model>`）；`output.stdout`／`stderr` 是 `Vec<u8>`，要用 `String::from_utf8_lossy` 轉換；`None` 分支沒有未使用的變數；每個用到的名稱都已 import 或寫完整路徑。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd add oh-my-moda/crates/oh-my-moda-agent/src && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd commit -m "D-119: 未開 debug 時分類器稽核行不輸出（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-119-swe-ommd show --stat HEAD` 確認只有兩個檔。
6. 用 Edit 把本檔最後一行 `REPLY-PENDING-D119` 換成：commit hash、lint 末行、Step 3 自查結果（含行號）、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend、不搬移既有檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

REPLY-D119-DONE（2026-12-22）

- commit hash：`1af2f6d395be41a93b6e1f19172c90874ae43e80`（短 `1af2f6d`）
- lint 末行：`MODULE-LINT OK 533`
- Step 3 自查結果：
  - `Classifier` 四欄（classifier.rs 行 118-121）：`model: Arc<dyn Model>`、`model_name: String`、`debug: Option<Arc<DebugSink>>`（行 120）、`timeout: Duration`，皆在 `Classifier::new`（行 ~126-137）給值，型別相同。
  - `debug_log`（行 310）：`Some` 分支加 `[{}ms]` 前綴＋換線經 `sink.log`；`None` 分支僅呼叫已 import 的 `log("classifier", line)`（行 15 `use oh_my_moda_config::debug::log;`），傳入原始 `line`（不含 `[..ms]` 前綴與換行），`log` 內部自行加時間與換行；無未使用變數。
  - `output.stdout`/`stderr` 為 `Vec<u8>`，皆用 `String::from_utf8_lossy` 轉換（tests.rs 父測試）。
  - 每個名稱皆已 import：`log`（行 15）、`Command`（tests.rs import）、`from_utf8_lossy`（std prelude）。
- `git show --stat HEAD`：2 files changed，僅 `classifier.rs`（10 insertions/4 deletions）與 `classifier/tests.rs`（38 insertions）。
- 未完成步驟：無。所有 Steps 1-6 已完成；未跑 cargo（交接單規定由 OMMD-WATCH commit 後代跑）。
