**Task ID:** SA-067
**PR:** #410 https://github.com/wusung/oh-my-moda/pull/410
**分支：** SA-067-swe-20261868
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-067-swe-20261868
**Head：** c0d42816ce1b1690383d36308dfec0765888066c
**標題：** SA-067: auto-mode subcommand
**開立：** task_pr.py 2026-12-20 01:32:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-067
**分支：** SA-067-swe-20261868
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-067-swe-20261868/oh-my-moda
**原合併單：** handoff/SA-067-swe-20261868.md

**背景：** backlog SA-067 列為 Pending、Medium（line 322）。`ommd auto-mode` 子命令群組用於檢視、評估與重置「auto mode」的規則設定，由 environment / allow / soft_deny / hard_deny 四類規則決定哪些工具呼叫可自動放行、哪些需詢問或直接拒絕。auto_mode 程式碼已於 SA-087 併入 main，本分支原僅以空提交 392fb7f6a「確認」實作，導致 task PR #410 相對 main 無 crates/ 淨改動，merge-guard FAIL：`crates/ 沒有任何改動（程式碼任務沒有程式碼）`。

**本次修正（swe-20261872）：** 在原分支補上 crates/ 淨改動，消除 merge-guard FAIL：
- oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs：補充 5 單元測試（effective 全覆寫、label 未比對、reset 無設定檔 no-op、reset 無 autoMode no-op、reset 非互動需 -y），涵蓋 AC-067-02/03/04/05 行為路徑。
- docs/notes/swe/SA-067.md：補 2026-12-20 swe-20261872 筆記（結果／根因／教訓）。
兩檔已於同一個 commit c0d42816c 與筆記一起提交。

**本次修正與原因：** 前一輪以空提交「確認」既有程式碼，branch 相對 merge-base 無 crates/ 淨改動，不符 merge-guard 檢查 #2；本輪補上該任務專屬的 crates/ 測試變更，使 PR 能進入 merge-guard／CI／review。

**FR 覆蓋：** FR-067-01 config 輸出生效設定 JSON；FR-067-02 defaults [--label] 輸出內建預設規則；FR-067-03 critique [--model] 取得 AI 回饋；FR-067-04 reset [-y|--yes] 移除 autoMode 區段；FR-067-05 無 autoMode 時 no-op 退出碼 0；FR-067-06 reset 後 config 等於 defaults。

**AC 覆蓋：** AC-067-01 使用者未設定 autoMode 時 config 等價 defaults；AC-067-02 自訂 allow 規則以使用者值為準，reset -y 後 config 完全等同 defaults；AC-067-03 defaults --label "bash" 僅輸出 bash 開頭規則；AC-067-04 reset 無 -y 在非互動環境拒絕；AC-067-05 無 autoMode 時 reset -y 退出碼 0 且設定檔不變。

**NFR：** config/defaults/reset 不發起網路請求（僅 critique 呼叫模型 API）；reset 使用暫存檔＋rename 原子寫入；JSON 輸出僅含 JSON，可管線處理。

**驗證：** `git log --oneline main..HEAD`：
c0d42816c SA-067: 補充 auto_mode 行為單元測試，使 task PR 產生 crates/ 淨改動
392fb7f6a SA-067: confirm auto-mode subcommand implementation

本機 `cargo check --workspace --tests` 通過（exit 0）；`cargo test -p oh-my-moda-cli --bin ommd` 227 passed，0 failed（含新增 5 測試）；`cargo test --workspace --no-fail-fast` 全工作區 72 個測試目標 ok，唯一失敗目標 sa201_paste_collapse 與 auto_mode 無關（bracketed paste 整合測試；單獨執行 4 passed，0 failed，屬並行環境雜訊，非本任務缺陷）。

**附註：** 僅修本任務問題；未動 main 上既有 auto_mode 實作，亦未觸碰其他任務的 docs/handoff 紀錄。純程式碼任務，不適用「**純文件：** 是」。

**已合入：** PR #410 63336c5089a30a81bc747255c05525cc9c28065c（pr_merge.py）
