**Task ID:** D-270
**PR:** #779 https://github.com/wusung/oh-my-moda/pull/779
**分支：** D-270-swe-20262376
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-270-swe-20262376
**Head：** 5842291c384b438965d71b39b672eb4c5a6ee30f
**標題：** D-270: 唯讀命令必須帶值的長選項改為取值
**開立：** task_pr.py 2026-12-24 16:51:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
本 PR 含三項，各自獨立 commit：D-270、D-274、main 測試編譯修正。

## 1. D-270：必須帶值的長選項改為取值（`2bb6831df`）
`ls`、`stat`、`wc` 有 9 個必須帶值的長選項被當成旗標，後面的路徑因此沒有被檢查，Manual 模式下可以免詢問讀到工作目錄以外的內容。

- `ls` 的 `--format`、`--indicator-style`、`--quoting-style`、`--sort`、`--time`、`--time-style`，`stat` 的 `--cached`、`--printf`，`wc` 的 `--total` 改列取值選項。沒有改解析程式。
- 新增常駐測試：以真正的程式逐一確認清單中的旗標都不需要值（680 個）。修正前這個測試失敗，列出的正是這 9 個。
- 端到端測試確認命令沒有執行、結果沒有外部檔名。

## 2. D-274：d180 測試的偶發失敗（`1431a771b`，只改測試）
`ordinary_commands_look_the_same` 的 4 個命令在 D-172 之後都是唯讀命令，不會詢問。原本能通過，是因為測試的工作目錄在判定前就被刪除。改為保留目錄，命令換成會寫檔的寫法；斷言不變。

- 12 項連續 20 次全部通過。
- 對照：保留目錄、命令維持 `echo ✅ é`，6 次都失敗。

## 3. main 測試編譯修正（`5842291c3`，只改測試支援檔一行）
#774 與 #775 合在一起後，`d248_support/mod.rs` 建立 `Out` 時缺 `offered` 欄位，`d268_settings_path` 編譯不過，會讓所有 PR 的 CI 失敗。補上空清單。

## 測試
- `cargo check --workspace --tests` 通過；`module_lint` OK。
- 併入 #775 之前：config 862 項通過、2 項略過；cli `d172_*` 20 項通過。
- 併入之後本機只跑 `d180_prompt_spoof`；`d268_*` 與完整測試以 CI 為準。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #779 c8565b50da026b33291be0ddb710dfcfc898b326（pr_merge.py）
