**Task ID:** SA-121
**PR:** #388 https://github.com/wusung/oh-my-moda/pull/388
**分支：** SA-121-swe-20261825
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-121-swe-20261825
**Head：** 0d1341245101eee1466f6916bbda6d8fd1ea0858
**標題：** SA-121: plugin install --json commandPrinted/commandFailed (REQ-121)
**開立：** task_pr.py 2026-12-19 18:31:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

SA-121 實作 REQ-121：`ommd plugin install <plugin>[@marketplace] --json` 輸出 JSON 新增 `commandPrinted`、`commandFailed` 兩個布林欄位，對標 Claude Code 2.1.330 行為。

## 變更
- `oh-my-moda/crates/oh-my-moda-agent/src/skills.rs`：SKILL.md frontmatter 新增選擇性 `install` 欄位，作為外掛安裝命令的宣告位置（不新增獨立 manifest 格式）。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs`：`--json` 模式輸出單一 JSON 物件，含 `commandPrinted`/`commandFailed`；執行外掛宣告的 install 命令，偵測 stderr 位元組（不緩存內容）與非零退出／訊號／逾時 kill。
- `oh-my-moda/crates/oh-my-moda-cli/src/args.rs`、`commands/plugin/mod.rs`：`plugin install` 新增 `--json` 旗標並分派。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs`：9 單元測試（無命令／無 stderr／exit 1／逾時／彙整等）。
- `oh-my-moda/tests/acceptance/SA-121.sh`：QA 驗收腳本，對應 AC-121-01～06（需 jq）。
- `docs/notes/swe/SA-121.md`：2026-12-19 swe-20261828 筆記（CI lint 失敗根因與教訓）。

## 本次修正（2026-12-19，重推 PR #388）

CI lint FAIL（run 50474895658，job=lint）：`oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs::run` 101 行，超過單一函式 100 行上限，module_lint 新違規（未在 module-baseline.json 內）。修正：把 `run` 內的「讀取註冊、產生 installed_at、建立 InstalledPlugin、同名去重或 push、save_registry 失敗則離開」邏輯抽成私有函數 `persist_plugin_entry`，`run` 從 101 行縮為 90 行；行為未變更。

本機驗證：
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：唯一失敗 `d018_input_echo`（預先存在的終端／子行程計時 flaky，與本改動無關；單獨重跑其餘全部通過，install 9 單元測試全通過）。
- `module_lint.py --repo <worktree>`：MODULE-LINT OK 304，無新違規。

## 驗收條件（維持原 PR）
AC-121-01～06（`tests/acceptance/SA-121.sh`）：commandPrinted/commandFailed 為 JSON 布林、無 install 命令時兩 false、stderr 位元組設 commandPrinted、非零退出/訊號/逾時 kill 設 commandFailed、安裝成功時整體 exit code 維持 0、失敗僅以 JSON 欄位回報。

本次修正與原因：CI lint 単一函式行數超標；抽私有函數縮短 run()，不改行為。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-121-swe-20261825 log --oneline main..HEAD`：
0d1341245 SA-121: 修正 plugin install --json run 函式超過 100 行上限（CI lint FAIL）
53f557b49 SA-121: plugin install --json commandPrinted/commandFailed (REQ-121)

Task ID：SA-121
分支：SA-121-swe-20261825
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-121-swe-20261825

**已合入：** PR #388 f104681cea33b826c57ed7e110e7e663c63d54a1（pr_merge.py）
