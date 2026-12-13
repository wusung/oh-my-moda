**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** cd5037475fba701fbaab85cf54748f8f2b7884ea
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 03:16:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172
**分支:** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302

**本次修正與原因：**
- 8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）。新增 `crates/oh-my-moda-config/src/block.rs`（兩 block 鍵解析、working directories 判定、canonicalize fail-closed 比對、拒絕訊息、settings 檔自我保護）、`src/block/tests.rs`（單元測試）；修改 `src/lib.rs` 註冊 `pub mod block`；修改 `crates/oh-my-moda-agent/src/loop_.rs` 在 `permission_gate` 插入 `block_decision` 判定（deny 同層、先於 allow/mode，bypassPermissions 不生效，net-zero 行數）。
- cd503747 SA-172: 補交 `docs/notes/swe/SA-172.md` 交接單要求的 2026-12-14 swe-20261304 筆記（結果／根因／教訓）。

CI 於 head 8a25af1b 跑 `cargo build --workspace` 失敗（run 49146450045），PR #108 未合併，退回檔分類為實作缺陷。本機 cargo 被閘門擋下（使用者 2026-12-10），無法本機編譯；靜態複查 block.rs/loop_.rs/lib.rs，引入與簽名皆吻合，未以肉眼定位編譯錯誤。本次重推 head 至 cd503747，以 GitHub Actions 重新判定 build／clippy／module_lint；結果由 CI 原始碼與 `cargo test` 實跑決定，不以本機宣稱 PASS 為準。

**`git log --oneline main..HEAD`：**
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

**驗收條件（REQ-172 AC-172-01～AC-172-14）：**
reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護（.claude/settings.json、~/.claude/settings.json、$OMMD_SETTINGS_FILE）；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時行為零差異；拒絕訊息無憑證；managed fail-closed；元件邊界（/work/proj2 不屬於 /work/proj）。

本機不編譯（cargo 由 GitHub Actions 判定）；module_lint MODULE-LINT OK。
