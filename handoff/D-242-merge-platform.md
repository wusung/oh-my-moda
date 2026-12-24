**Task ID:** D-242
**PR:** #755 https://github.com/wusung/oh-my-moda/pull/755
**分支：** D-242-swe-20262365
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-242-swe-20262365
**Head：** 0b88fce92504a2f54408d452e6df0ad5cb3a799f
**標題：** D-242: 金鑰只送往對應的端點
**開立：** task_pr.py 2026-12-24 09:06:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題

環境有 `ANTHROPIC_API_KEY` 或 `ANTHROPIC_AUTH_TOKEN` 時，ommd 會把它送往 moda 等非 Anthropic 端點，而且優先於 `MODA_API_KEY`。反過來，端點由 `ANTHROPIC_BASE_URL` 指定時，moda 的金鑰也會送往該端點。

## 行為變更（不相容，REQ-184 FR-184-08、FR-184-09）

- `ANTHROPIC_*` 金鑰只在端點由 `ANTHROPIC_BASE_URL` 指定，或為 `https://api.anthropic.com` 時使用；其他情況忽略並提示一次。順序改在 `OMMD_AUTH_TOKEN`、`OMMD_API_KEY` 之後。
- 端點由 `ANTHROPIC_BASE_URL` 指定，而金鑰來自 `MODA_API_KEY`、`providers.moda.apiKey`、`auth login` 或 `setup-token` 時，報錯並以結束碼 1 結束，不送出請求，也不改用其他金鑰。
- `--file` 沒有金鑰時報錯，不再送出空的 `Authorization: Bearer`。

## 做法

- 新檔 `settings/model_access/key_policy.rs` 以純函式決定金鑰，依端點來源與主機判斷，不比對網址。
- 移除 `env.rs` 的金鑰舊名對照，以及 `anthropic.rs`、`moda.rs` 自行讀環境變數的後備。
- 用戶端保存建立時的端點，每次請求都針對它決定金鑰；會話中途改設定，不會把新端點的金鑰送到舊主機。

## 測試

合併 main 後：260 個測試檔，3981 passed、0 failed、10 ignored；`MODULE-LINT OK`。新增的 `d242_key_endpoint` 涵蓋 AC-184-09～25（AC-184-15 為單元測試），未修正的程式上有 32 個失敗。內建預設端點的案例需要 bubblewrap 建立網路命名空間，沒有時略過並印出原因。

部分既有測試把 `ANTHROPIC_AUTH_TOKEN` 改為 `OMMD_AUTH_TOKEN`，因為它們搭配 `OMMD_BASE_URL`，依新條文會被忽略。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #755 be1828637e8c5307b491e165cff863458adf51c4（pr_merge.py）
