**Task ID:** SA-085
**PR:** #212 https://github.com/wusung/oh-my-moda/pull/212
**分支：** SA-085-swe-20261499
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261499
**Head：** 69cf05e2511da4107572311a4df10bf59d00928e
**標題：** SA-085 Doctor command
**開立：** task_pr.py 2026-12-16 18:37:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-085
**分支：** SA-085-swe-20261499
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261499
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-swe-20261503.md
**退回檔：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-verify-fail.md（merge-guard FAIL：crates/ 沒有任何改動（程式碼任務沒有程式碼），head 881ce95c 僅改 docs/notes）

**本次修正與原因：** 經核實，REQ-065 `ommd doctor` 程式碼（commands/doctor.rs、commands/doctor/tests.rs、crates/oh-my-moda-cli/tests/doctor.rs、commit cb18350a SA-065）已併入 main，且與本分支內容完全一致；本分支相對 main 的 merge-base 後無新 crates/ 改動，net 貢獻僅為驗收筆記（docs/notes/swe/SA-085.md）。`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：doctor 單元測試 5/5、整合測試 4/4 全通過（AC-065-01 ~ AC-065-04 皆滿足）；唯有 sa201_paste_collapse 2 個既有失敗，與本任務無關，未動。依 merge-guard 條件 2 與退回檔指示，本任務申報為純文件，不新增 crates/ 改動。
**純文件：** 是

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261499 log --oneline main..HEAD`：
69cf05e2 SA-085: 補寫 2026-12-16 swe-20261503 筆記；申報純文件（REQ-065 doctor 程式碼 cb18350a/SA-065 已併入 main，本分支無新 crates/ 改動）
881ce95c SA-085: 驗收 ommd doctor 子命令（REQ-065 安裝健康診斷）

**驗收條件（REQ-065 AC-065-01 ~ AC-065-04；實作已存在於 main）：**
- AC-065-01：`ommd doctor` 輸出版本、提交 hash、平台、安裝路徑、安裝方式，並無錯誤。
- AC-065-02：報告輸出 Search／Auto-updates／API connectivity／Remote control／Organization policy／Subscription verification。
- AC-065-03：`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` 時顯示 `Auto-updates: disabled`，且 API connectivity 標記 skipped（不測試 API 連線）。
- AC-065-04：報告格式一致（yes/no 布林值、固定縮排與標點）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #212 959583a313cd6807a05c7a2f5076424db474b465（pr_merge.py）

## 封存（lead，2026-12-16）

**裁決：** 作廢。經事實核對，分支 SA-085-swe-20261499 無本地 worktree、無本地分支（僅有 remotes/origin/SA-085-swe-20261499，不操作遠端參照）；main 上有 SA-085 相關 commit（PR #212 merge commit 959583a3、933725c4、69cf05e2、881ce95c、17f72aaf），分支已合入 main；交接單自記「已合入：PR #212 959583a313cd6807a05c7a2f5076424db474b465（pr_merge.py）」；標註「純文件：是」（本分支相對 main 的 merge-base 後無新 crates/ 改動，net 貢獻僅為驗收筆記 docs/notes/swe/SA-085.md；REQ-065 doctor 程式碼 commit cb18350a/SA-065 已併入 main），無程式碼差異。backlog SA-085 仍為 Pending（Doctor command，Medium，lead flow line），不因本合併單作廢而動。判定為作廢，移 handoff/archive/，未刪本地分支（不存在）。

**派給誰：** 無（已作廢，無須派工）
**交接單路徑：** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/SA-085-merge-platform.md
**預計驗證方式：**
- 確認 handoff/archive/SA-085-merge-platform.md 存在（已作廢）
- 確認 git log --oneline main --grep 'SA-085' 有輸出（959583a3 / 933725c4 / 69cf05e2 / 881ce95c / 17f72aaf）
- 確認 git worktree list 不含 SA-085-swe-20261499
- 確認本地不存在分支 SA-085-swe-20261499（僅 remote，未操作）
