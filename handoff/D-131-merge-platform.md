**Task ID:** D-131
**PR:** #681 https://github.com/wusung/oh-my-moda/pull/681
**分支：** D-131-swe-20262284
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-131-swe-20262284
**Head：** 01498d8cff902e151468dcef7f1610f6a6523985
**標題：** D-131: 外掛支援標準技能目錄與 manifest skills 鍵
**開立：** task_pr.py 2026-12-23 09:38:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
外掛只認根目錄 `SKILL.md` 與 `<根>/<名>/SKILL.md`。照 Claude Code 標準結構 `skills/<名>/SKILL.md` 製作的外掛會以「no plugins found」失敗，無法安裝或載入。

## 修正
- 新檔 `plugin/layout.rs` 負責目錄判斷，順序為：
  1. `skills/<名>/SKILL.md`，加上 manifest `skills` 所列目錄（字串或陣列，`"."` 為外掛根目錄）
  2. 沒有 `skills/` 也沒有 `skills` 鍵：根目錄 `SKILL.md`
  3. 都沒有：`<根>/<名>/SKILL.md`（ommd 既有結構）
- install、validate、details、`--plugin-dir`（目錄、zip）、`--plugin-url`、已安裝外掛的載入共用同一套判斷。
- 路徑離開外掛（`..`、絕對路徑、符號連結，含 `SKILL.md` 本身）、不存在、不是目錄、型別錯誤、沒有以 `./` 開頭：安裝與驗證失敗並指出路徑；載入會話時警告並略過該項，其他技能照常載入。
- 同一外掛有兩個同名技能時，保留先列出的並警告；原本會讓整個外掛載入失敗。
- `docs/usage.md` 補外掛目錄結構說明。

## 行為變更
- 外掛有 `skills/` 目錄或 `skills` 鍵時，不再載入根目錄 `SKILL.md` 與 `<根>/<名>/SKILL.md`（除非以 `skills` 列出）。與 Claude Code 一致。

## 測試
- 新測試 21 項：修正前 19 失敗、2 通過；修正後全過。
- 完整測試對應 `49ecb032b`：`cargo check --workspace --tests` rc=0；整合測試 1101 passed、0 failed、1 ignored；doc rc=0。
- lib＋bins 第一次有 2 項失敗：`run_install_commands_aggregates_any_failure`、`output_is_unchanged_without_rules`。單獨重跑通過，整組重跑 rc=0。研判是同行程其他測試切換工作目錄造成的干擾，本 PR 沒有用到 `set_current_dir`。
- 目前的 head 之後又併了一次 main（無衝突），只跑過 `MODULE-LINT OK 678`，沒有在本機編譯或測試，由 CI 判定。

## 驗收條件
- 各入口都能載入標準結構，模型以 `Skill`、使用者以 `/skill` 都找得到：`d131_plugin_entrypoints.rs`
- 四種結構各有測試、路徑逃逸被拒絕：`d131_plugin_layout.rs`

## 範圍外
外掛的 `commands/`、`agents/`、hooks、MCP。

## Commits
Task ID D-131；分支 `D-131-swe-20262284`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-131-swe-20262284`；交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-131-swe-20262284.md`
- 01498d8cf Merge branch 'main' into D-131-swe-20262284
- 49ecb032b Merge branch 'main' into D-131-swe-20262284
- 2f4a085ec Merge branch 'main' into D-131-swe-20262284
- 8461fc158 Merge branch 'main' into D-131-swe-20262284
- 53c7ef658 D-131: 外掛支援標準技能目錄與 manifest skills 鍵

🤖 Generated with [Claude Code](https://claude.com/claude-code)
