**Task ID:** D-146
**PR:** #971 https://github.com/wusung/oh-my-moda/pull/971
**分支：** D-146-swe-20262612
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-146-swe-20262612
**Head：** 75a08df16e43e62b4343ff4903f137570ae4b8c5
**標題：** 較高層以字串設定模型時保留端點與金鑰
**開立：** task_pr.py 2026-12-29 16:53:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
較高層設定檔把 `model` 寫成字串時，只換模型名稱；較低層以物件設定的 `endpoint` 與 `api_key` 會保留。先前會一起消失，啟動時顯示 `no API key configured`。

- 新增 `layer_merge/model_string.rs`：合併時把字串改寫成只有 `name` 的物件，別名（`opus` 等）仍會展開。
- 未信任的專案檔提供端點時，仍然不會送出使用者的金鑰。
- 測試（GitHub）：`--lib settings` 345、`d100_` 1、`d146_` 5、`d113_` 33 項通過；`d146_` 在修正前 5 項都失敗（run 52483464735）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #971 b21b406bdbf442b44faa8f01d0500a54698923ba（pr_merge.py）
