**Task ID:** D-200
**PR:** #737 https://github.com/wusung/oh-my-moda/pull/737
**分支：** D-200-swe-20262347
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-200-swe-20262347
**Head：** c0b83cc779d9c5dbb3b9a5705a533b1556d7017e
**標題：** D-200: 對話區與底部區的顏色、前綴與縮排照 Claude Code
**開立：** task_pr.py 2026-12-23 23:51:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
互動模式的使用者訊息、排隊區、輸入列、分隔線、進度列、完成列、中斷列與模式列，樣式改為與 Claude Code 2.1.357 一致（REQ-315 FR-315-01～05）。

## 改動
- 使用者訊息以 `❯ ` 開頭，整列灰底，後續列縮排兩格，與回覆之間空一列。即時輸入與排隊送出共用 `dialogue::user_message()`，日後 `--resume` 重播（SA-335）也呼叫它。
- 排隊區使用同樣的折行與底色，文字為灰色。
- 輸入提示不再是綠色，工作中為灰色；分隔線、進度列、完成列、中斷列、模式列依規格上色。
- 助手的 `●` 改用終端預設前景色。
- `theme.rs` 新增三個模式顏色，依既有規則降級到 256 色與 16 色。
- 驗收腳本 `SA-100`、`SA-111`、`SA-210` 支援新舊兩種前綴。

## 審查重點
- 底色先以 `ESC[K` 清到行尾再寫字，右側留一欄，因此不會自動換行，縮窄視窗也不會多出一列。
- `marker.rs` 新增 `user_message_shown()`，讓訊息後的第一個工具標頭也空一列；其餘標頭與標記行為不變。
- 模式列文字不變（D-216）。

## 驗證
- 併入 main 後，全部 247 個測試目標共 3748 項通過、0 失敗；`cargo check --workspace --tests` 與 module lint 通過。
- `-p`、管線輸入與導向檔案的輸出，與 v0.10.0-rc.6 逐位元組相同（版號除外）。
- 47 張新畫面以 `ommd_screen.py` 判讀，閒置、工作中、核准詢問全部正確。
- 已知失敗，新舊版相同：`SA-210.sh` #12（左右鍵，歸 SA-303）、`SA-255.sh` 1d。

與 CC 的差異清單在交接單 `handoff/D-200-swe-20262347.md` 的 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #737 e8fc02997eb3be06c9591d464967d5f2464839cb（pr_merge.py）
