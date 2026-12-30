**Task ID:** SA-031
**PR:** #1018 https://github.com/wusung/oh-my-moda/pull/1018
**分支：** SA-031-swe-20262668
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-20262668
**Head：** 04cb4e59617de9f8bdf133f6803d90ce85bd1ea8
**標題：** -p 把位置參數與 stdin 一起送出，--output-format 無效值 exit 1
**開立：** task_pr.py 2026-12-30 07:30:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-031 第 1 批，REQ-031 FR-031-02、06、07）

`ommd -p` 現在把位置參數與 stdin 一起送給模型，與 Claude Code 相同。以前有位置參數時，管線的內容會被默默丟掉，`git diff | ommd -p "review this"` 只送出「review this」。

- 位置參數在前，換行後接 stdin 原文。
- 管線開著但 3 秒內沒有資料時不再等待，stderr 印一行警告；沒有位置參數時結束碼為 1。收到第一筆資料之後讀到結束，沒有上限。
- `--output-format` 的值無效時結束碼為 1，訊息與 Claude Code 相同；互動模式忽略這個旗標。

## 不相容變更（需列入 v0.12.0 changelog）

- 有位置參數時，stdin 的內容會一併送出。不需要時請加 `< /dev/null`。
- `while read` 迴圈內的 `ommd -p` 會讀走迴圈剩下的輸入，請加 `< /dev/null`。
- 很慢才輸出的命令以管線接給沒有位置參數的 `ommd -p`，會從成功變成結束碼 1。請先存成檔案，再以 `< 檔案` 傳入。
- `--output-format` 無效值的結束碼由 2 改為 1；沒有 `-p` 時不再報錯。

## 規格沒寫、這次決定的

- `/usage` 等在本機處理的指令不讀 stdin。它們略過端點的信任檢查，併入 stdin 後會變成送給模型的訊息，等於繞過檢查。
- 斜線指令只由 stdin 傳入時去掉前後空白，否則結尾換行會讓比對失敗。

## 不在這個 PR

`--input-format` 與 stream-json 多輪輸入（FR-031-01、03～05），以及 `stream-json` 未加 `--verbose` 的提示（REQ-012 FR-012-10）。

## 測試（GitHub Actions）

- 單元測試：等待上限、跨次讀取的 UTF-8、合併規則。
- 端到端 `sa031_`：以送給模型的請求判定，涵蓋 AC-031-01、02、11、12（以非終端啟動代替）、14、15、17～19 與本機指令。
- 既有測試：`sa012_`、`sa049_`、`d167_`、`d008_`、`d138_`、`sa034_`、`sa043_`、`d242_`、`boot1`、`boot2`、`resume`、`sa133_`。`sa012_` 兩項與 `sa049_` 的模型 stub 隨新行為更新。
- 執行版本：`sa012_`、`sa031_` 在最終 commit 重跑通過；其餘各組在 `80f2e6a6a` 上通過，之後只改測試檔並併入 main。
- 更新：`d114_dialog::ac20_argument_errors_come_first` 原本要求互動模式的 `--output-format stream-json` 報錯，已改用仍會報錯的兩種參數（無效值、缺少必要旗標的 `--include-partial-messages`）；`d114_` 在最終 commit 通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1018 f77041ab12d4f6573004dd4da2ecb5e0d6547ca0（pr_merge.py）
