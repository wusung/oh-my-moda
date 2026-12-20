**Task ID:** SA-130
**PR:** #541 https://github.com/wusung/oh-my-moda/pull/541
**分支：** SA-130-swe-20262082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-130-swe-20262082
**Head：** 4a18954180a0b55718d715a64a2ba6188563d804
**標題：** Redo plugin install --json stdout 純 JSON（修正純名稱分支與 --force 人類可讀訊息污染）
**開立：** task_pr.py 2026-12-21 02:53:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-130
**分支：** SA-130-swe-20262082
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-130-swe-20262082
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-130-swe-20262082.md
**Head commits (main..HEAD):**
4a1895418 SA-130: Redo plugin install --json stdout 純 JSON（修正純名稱分支與 --force 人類可讀訊息污染）

## 退回原因與逐條修正
驗收 AC-121-06（#6）失敗：`ommd plugin install <name>@<marketplace> --json` 的 stdout 在 JSON 前混入 `註冊外掛 '…'（來源：…）`，導致 jq 解析失敗；`--force` 重複安裝時 `Force 重新安裝外掛：…` 同樣污染 stdout。REQ-121 FR-121-05/06 要求 `commandPrinted`／`commandFailed` 兩欄恆存在、--json 不得破壞既有消費者解析，Claude Code `plugin install --json` 的 stdout 亦為純 JSON。

修正（全部在 crates/oh-my-moda-cli/src/commands/plugin/install.rs）：
1. 純名稱（name@marketplace）分支的 `println!("註冊外掛 '{}'（來源：{}）")` 改為依 `json` 旗標抑制（僅在非 json 時印）。
2. `persist_plugin_entry` 新增 `json: bool` 參數；`--force` 的「Force 重新安裝外掛：…」於 `--json` 時不印至 stdout。

測試：
- 新增 crates/oh-my-moda-cli/tests/sa130_plugin_install_json.rs（2 筆整合測試）：`name@marketplace --json` 與 `--force --json` 的 stdout 僅含一行 JSON 物件，含 `commandPrinted`／`commandFailed` 兩布林欄位，可被 jq 解析；`cargo test -p oh-my-moda-cli --test sa130_plugin_install_json` 2 passed。
- `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 中 auth/loop 模組失敗為既存環境問題，未動此兩模組。
- 筆記：oh-my-moda/docs/notes/swe/SA-130.md（2026-12-21 Redo 一節：結果、根因、教訓；與修正同一個 commit 4a1895418）。

## 驗收條件
- AC-121-01～05：先前已通過，本 Redo 範圍不重做（backlog triage 2026-12-20）。
- AC-121-06：`name@marketplace --json` 與 `--force --json` 的 stdout 僅含單一 JSON 物件，兩欄型別為 boolean，jq 解析不失敗（已以 sa130_plugin_install_json.rs 回歸覆蓋）。

## 未實作（範圍規則，原因於 PR 說明註明）
- commandFailed=true 時的整體 exit code 語義：REQ-121 開放問題，不判，不改。
- 逾時值固定 30 秒且不可設定：REQ-121 開放問題，不在本範圍。
- backport 至 v0.9.0 與重驗 #6：由 release 流程（release.sh 會把本合併標為 SA-130，changelog／驗收須寫 SA-130），不在本 PR。
