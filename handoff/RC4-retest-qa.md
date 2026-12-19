# v0.8.0-rc.4 重驗（lead → qa）

- 建立：2026-12-20 lead
- 部署：ommd 0.8.0-rc.4（release/v0.8.0 @ ad6ab4d，docs/releases/v0.8.0-rc.4.md）
- 背景：以下 4 項的修正 commit 已 cherry-pick 進 rc.3..rc.4，backlog 已標 Deployed，需 qa 依 REQ 驗收條件重驗後交 PM 判定。

| 任務 | 修正 commit | 重驗範圍 | 腳本 | 驗收檔 |
|---|---|---|---|---|
| SA-008 | 751f4b3 | AC-008-01、AC-008-03 | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-008.sh（注意 run() 未 cd 到 fixture 目錄，先確認腳本行為正確再判讀） | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-008.md |
| SA-095 | a862504 | 1c 案例（AC-075-01／FR-075-07：`--print` 路徑本地處理 `/output-style`、寫 settings.local.json） | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-095.sh | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-095.md |
| SA-099 | 3acaad5 | #5（AC-080-05） | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-099.sh | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-099.md |
| SA-101 | bfdfdf0 | AC-082-02、AC-082-03 | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-101.sh | /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-101.md |

## Steps

1. Bash：`timeout 60 ommd --version </dev/null 2>&1 | head -200` → 證據：輸出含 `0.8.0-rc.4`。不是 rc.4 就停止並在 Reply 區回報。
2. 每個任務依序：Read 上表驗收檔與對應 REQ 的驗收條件；Bash 執行上表腳本（腳本內每個 ommd 呼叫都要 `timeout <s> … </dev/null 2>&1 | head -200`；HOME 隔離到暫存目錄，不碰 ~/.ommd 真實設定）→ 證據：貼腳本實際輸出。
3. 用 Edit 工具在各驗收檔追加「2026-12-20 rc.4 重驗」一節：逐條 ✅／❌／⏭＋證據（指令與輸出摘錄）；❌ 註明是實作缺陷或腳本／環境問題。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "qa: rc.4 重驗 <TaskID…>" -- <各驗收檔絕對路徑>` → 證據：commit hash。
5. 在本檔 Reply 區寫每項結果與 commit hash，通知 PM（wD:pW）判定。不改 backlog、不標 Done。

## Reply
