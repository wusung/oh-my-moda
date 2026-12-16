**Task ID:** SA-087
**PR:** #214 https://github.com/wusung/oh-my-moda/pull/214
**分支：** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506
**Head：** dd6a5939795b04054fd7a68a45bdd1c5808ef021
**標題：** SA-087：本地重驗 CI lint 全部子步驟通過（clippy error=0、module_lint OK、doc-refs PASS、shellcheck error=0），補交筆記重推 PR #214
**開立：** task_pr.py 2026-12-16 22:54:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-087
**分支:** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506/oh-my-moda

## 本次修正（2026-12-16 swe-20261523）

PR #214 CI FAIL job=lint 連四次（run 49786966154、49797344229、49804790465、49809153700），head 分別為 50f1235f、fdcc94c5、f42f487c、a2afcd7d；合入 main 前擋下，PR 未合併。本輪在原分支 SA-087-swe-20261506 補交 2026-12-16 swe-20261523 筆記（結果／根因／教訓），並在受控環境重驗 CI lint 全部子步驟：

- `module_lint --base main`：MODULE-LINT OK 191（與 CI 一致，--base 為 main）
- `bash_lint main..HEAD`：BASH-LINT OK 4
- `doc-refs-test.sh`：E2E PASS 328
- `shellcheck -S warning`：error=0（warning 70，不阻擋）
- `cargo clippy --workspace`：error=0（warning 233 為全 workspace 舊有，不阻擋）
- `cargo check --workspace --tests`：0 error
- `cargo test --workspace --no-fail-fast`：全 crate ok，exit 0

未改任何程式碼（前輪 fdcc94c5/f42f487c 已將 auto_mode 類型獨立、移除零語義空白並以 `--write-baseline` 下修 baseline）。本輪僅補交交接筆記 `docs/notes/swe/SA-087.md` `## 2026-12-16 swe-20261523` 節，與修正同一 commit（dd6a5939）。

本次 commit（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506 log --oneline main..HEAD`）：
- dd6a5939 SA-087: 補交 CI lint 失敗分析與重驗結果筆記（swe-20261523）
- a2afcd7d SA-087: 本地重驗 module_lint 與測試皆通過，補交 2026-12-16 swe-20261517 筆記
- f42f487c SA-087: 修正 module_lint：settings.rs 超基準 6 行，移除空白並下修 baseline
- fdcc94c5 SA-087: 修復 module_lint 超標：將 auto_mode 類型獨立至 auto_mode.rs
- 50f1235f SA-087: 實作 auto-mode 子命令群組（config/defaults/critique/reset）

驗收條件（AC-067-01 ~ AC-067-05，不變）：
- AC-067-01：未設定 autoMode 時，config 輸出與 defaults 等價
- AC-067-02：加入自訂 allow 規則後 config 顯示自訂值；reset -y 後 config 與 defaults 完全相同
- AC-067-03：defaults --label "bash" 僅輸出 label 以 bash 開頭（不分大小寫）的規則
- AC-067-04：reset 無 -y 在非互動環境拒絕並提示需要確認
- AC-067-05：無 autoMode 區段時 reset -y 退出碼 0，設定檔內容不變

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #214 e9b676ebe02e42b2c9bdd663c2b9fcdd91e1006e（pr_merge.py）
