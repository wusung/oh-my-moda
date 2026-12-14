**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** defbfe03a35788b57fbb0396a275658f9ca6e25f
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 04:57:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172
**分支:** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**派交接單:** handoff/SA-172-swe-20261311.md（推進器 swe-fix-start 自動派工，接手原 dev-N tab）

**本次修正與原因：**
重推 PR #108。CI run 49157423371 於 head 5fb83094 仍 `cargo build --workspace` 失敗；5fb83094 已修正已知的 `?`/`json_args` 型別缺陷，此輪追加修正：
- `oh-my-moda/crates/oh-my-moda-config/src/block.rs`：`block_decision_with_config` 的 block 鍵迴圈中 `\`&mut reads as &mut bool\`` 是同類型 `\`&mut bool\`` 的無操作 cast，移除以避免 lints/編譯器對相同類型引用 cast 的嚴格判斷；行為不變（net-zero）。

與修正同一個 commit defbfe03。未改動行為邏輯。

FR-172-09 讀取例外：PM 已裁決（2026-12-14 03:39），例外清單限 `\`~/.claude/\`` 下 skills／plugins／rules／agents／commands／CLAUDE.md，以及 ommd 使用者層自用目錄（`\`~/.oh-my-moda\`` 或等效路徑，由 Lead 盤點定稿）下的對應物；其餘 cwd 外路徑 fail-closed 全拒絕。write 例外初版不開放（OQ-7）。ommd 等效路徑須由 Lead 於派工以實作盤點定稿，本輪不自行猜測，保持現狀（fail-closed 全拒絕），併入下一輪。

**`git log --oneline main..HEAD`：**
defbfe03 SA-172: 移除 block.rs 不必要的 &mut cast（lints 相容性修正）
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

**驗收條件（REQ-172 AC-172-01～AC-172-14）：**
reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時行為零差異；拒絕訊息無憑證；managed fail-closed；元件邊界（/work/proj2 不屬於 /work/proj）。

**本次未動碼（原因）：** FR-172-09 讀取例外確切 ommd 使用者層等效路徑須由 Lead 盤點定稿，未提供故不自行猜測；write 例外初版不開放（OQ-7）。

不帶 cargo 本機 build（cargo 閘門擋下），build／test／clippy／module_lint 以 GitHub Actions 實際判定；重推 PR #108，等候重新 review。
