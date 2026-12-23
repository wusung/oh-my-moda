**Task ID:** D-131
**PR:** #681 https://github.com/wusung/oh-my-moda/pull/681
**分支：** D-131-swe-20262284
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-131-swe-20262284
**Head：** d385811f2c177ea6f9643540e9f582442e3ca55a
**標題：** D-131: 外掛支援標準技能目錄與 manifest skills 鍵
**開立：** task_pr.py 2026-12-23 10:29:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
外掛只認根目錄 `SKILL.md` 與 `<根>/<名>/SKILL.md`。照 Claude Code 標準結構 `skills/<名>/SKILL.md` 製作的外掛會以「no plugins found」失敗，無法安裝或載入。

## 本輪修正（review 退回，`d385811f2`）
- 退回項目：載入會話時略過的逃逸技能仍可用 `/skill` 執行。
- 原因：載入外掛時把技能的上層目錄整個加入 `/skill` 的搜尋路徑，之後依目錄名重新找檔，繞過路徑檢查。
- 修正：外掛技能只以通過檢查的登記查找，不再加入搜尋路徑。`/skill <名>`、`/skill load`、`/skill available` 都改用同一份登記；以目錄名呼叫、`/skill remove` 後再載入仍可用。
- 同一原因的另外兩種情況一併修正：既有結構 `<根>/<名>` 是向外的符號連結；根目錄單一技能外掛旁邊的目錄。
- 新測試 `d131_plugin_skill_command.rs` 5 項：修正前 4 項失敗（其中 3 項實際執行了外掛外的 `run.sh`），修正後全過。

## 整體改動
- 新檔 `plugin/layout.rs` 負責目錄判斷，順序為：
  1. `skills/<名>/SKILL.md`，加上 manifest `skills` 所列目錄（字串或陣列，`"."` 為外掛根目錄）
  2. 沒有 `skills/` 也沒有 `skills` 鍵：根目錄 `SKILL.md`
  3. 都沒有：`<根>/<名>/SKILL.md`（ommd 既有結構）
- install、validate、details、`--plugin-dir`（目錄、zip）、`--plugin-url`、已安裝外掛的載入共用同一套判斷。
- `skills/` 與 manifest 所列路徑離開外掛（`..`、絕對路徑、符號連結，含 `SKILL.md` 本身）、不存在、不是目錄、型別錯誤、沒有以 `./` 開頭：安裝與驗證失敗並指出路徑；載入會話時警告並略過該項，其他技能照常載入。
- 同一外掛有兩個同名技能時，保留先列出的並警告；原本會讓整個外掛載入失敗。
- `docs/usage.md` 補外掛目錄結構說明。

## 行為變更
- 外掛有 `skills/` 目錄或 `skills` 鍵時，不再載入根目錄 `SKILL.md` 與 `<根>/<名>/SKILL.md`（除非以 `skills` 列出）。與 Claude Code 一致。
- 載入外掛後，`/skill` 只找得到該外掛通過檢查的技能，不再搜尋技能的上層目錄。

## 未改
- 根目錄單一技能與既有結構中，`SKILL.md` 檔案本身是向外的符號連結時仍會載入，維持原行為（前一輪已在交接單 Reply 告知 lead）。
- 外掛的 `commands/`、`agents/`、hooks、MCP 不在本任務。

## 測試（本機，`d385811f2` 的內容）
- `cargo check --workspace --tests` rc=0
- `cargo test --workspace --no-fail-fast` rc=0：2761 passed、0 failed、4 ignored
- `MODULE-LINT OK 678`
- 分支未併入最新的 main；`git merge-tree` 確認無衝突，合併後的結果由 CI 判定。

## 驗收條件
- 各入口都能載入標準結構，模型以 `Skill`、使用者以 `/skill` 都找得到：`d131_plugin_entrypoints.rs`
- 四種結構各有測試：`d131_plugin_layout.rs`
- 路徑逃逸被拒絕：`d131_plugin_layout.rs`（檢查）、`d131_plugin_skill_command.rs`（`/skill` 入口）

## Commits
Task ID D-131；分支 `D-131-swe-20262284`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-131-swe-20262284`；交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-131-swe-20262302.md`
- d385811f2 D-131: 載入時略過的外掛技能不再能用 /skill 執行
- 01498d8cf、49ecb032b、2f4a085ec、8461fc158 Merge branch 'main'
- 53c7ef658 D-131: 外掛支援標準技能目錄與 manifest skills 鍵

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #681 427507f4669a18991fe6a57943fea433695d4a30（pr_merge.py）
