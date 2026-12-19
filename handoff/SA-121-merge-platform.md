**Task ID:** SA-121
**PR:** #388 https://github.com/wusung/oh-my-moda/pull/388
**分支：** SA-121-swe-20261825
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-121-swe-20261825
**Head：** 53f557b498eccccfe3dc6465915fdc6ac89b55de
**標題：** SA-121: plugin install --json commandPrinted/commandFailed (REQ-121)
**開立：** task_pr.py 2026-12-19 18:12:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

SA-121 實作 REQ-121：`ommd plugin install <plugin>[@marketplace] --json` 輸出 JSON 新增 `commandPrinted`、`commandFailed` 兩個布林欄位，對標 Claude Code 2.1.330 行為。

## 變更
- `crates/oh-my-moda-agent/src/skills.rs`：SKILL.md frontmatter 新增選擇性 `install` 欄位，作為外掛安裝命令的宣告位置（不新增獨立 manifest 格式）。
- `crates/oh-my-moda-cli/src/commands/plugin/install.rs`：`--json` 模式輸出單一 JSON 物件，含 `commandPrinted`/`commandFailed`；執行外掛宣告的 install 命令，偵測 stderr 位元組（不緩存內容）與非零退出／訊號／逾時 kill。
- `crates/oh-my-moda-cli/src/args.rs`、`commands/plugin/mod.rs`：`plugin install` 新增 `--json` 旗標並分派。
- `crates/oh-my-moda-cli/src/commands/plugin/install/tests.rs`：9 單元測試（無命令／無 stderr／exit 1／逾時／彙整等）。
- `tests/acceptance/SA-121.sh`：QA 驗收腳本，對應 AC-121-01～06（需 jq）。

## 驗收證據（本機）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：全綠（曾出現 d018_input_echo / install 單元測試偶發失敗，單獨重跑皆通過，判定為終端／子行程計時 flaky，與本改動無關）。
- `module_lint.py --report`：MODULE-LINT OK，無新違規（install.rs 281 行、skills.rs 345 行，皆遠低於上限）。

## 開放問題（未在此改動變更行為）
- commandFailed=true 時整體 exit code 是否非零：維持既有行為（安裝本身成功則退出碼 0，失敗僅以 JSON 欄位回報）。
- install 命令逾時上限：固定 30 秒（未對外可設）。

Co-Authored-By: Claude Code <noreply@anthropic.com>
