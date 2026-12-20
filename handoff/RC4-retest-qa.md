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

**Done（qa，2026-12-20 05:29）：** commit `2f0f9ba47c5f72f256fc4ce29df501af886d4ab3`（main；4 份驗收檔各在末尾追加「## 重驗 2026-12-20 rc.4」，加上 SA-008.sh、SA-099.sh 腳本修正）。`ommd --version` → `oh-my-moda-cli 0.8.0-rc.4`（deployed.json hash ad6ab4dfb）。4 個修正都經 cherry-pick 進入 rc.4（751f4b3→ad6ab4dfb、a862504→dce687b48、3acaad5→bfcddcfaf、bfdfdf0→374e89a7c）。每支腳本都在隔離 HOME 下執行；真實 `~/.ommd/settings.json`（sha256 b449219e…d5b505）與 `~/.claude/settings.json` 的 metadata 前後相同，`~/.ommd/.credentials.json` 前後都不存在。

| 任務 | 重驗範圍 | 結果 | 驗收檔最後一行 | 腳本 |
|---|---|---|---|---|
| SA-008 | AC-008-01、AC-008-03 | 兩條 ✅（上一輪 ❌ 已修好）；全 7 條 PASS，exit 0 | QA 實測：PASS（待 PM 判定） | 已修正：`run()` 原本沒有 cd，cwd 固定在沙盒根目錄（本身是 git repo），fixture 的 project／local 層與 AC-008-03 的 bad fixture 都讀不到，屬腳本缺陷。改為 cd 到 fixture 並建 `.git`，加上 HOME 隔離。#7 原本只送 `x` 卻要求模型回出 marker，改為兩條路徑送同一句提示、比對 marker 集合 |
| SA-095 | 1c（AC-075-01／FR-075-07） | 1c ✅（`-p "/output-style concise"` 在本地處理，寫入 settings.local.json，假端點沒收到請求） | QA 實測：FAIL（待 PM 判定），唯一 ❌ 是 1b（模型回 9 句，屬模型遵循度，PM 01:07／03:02 已判定不計） | 未修改 |
| SA-099 | #5（AC-080-05） | ✅（60 欄時是列表、無框線、最寬行 52 欄）；#1／#2／#4 ✅，#3 ⏭ | QA 實測：PASS（待 PM 判定） | 已修正：補 HOME 隔離、`unset COLUMNS`。#5 原本要求輸出含「列表／降級」字樣，但正確的實作不會印這兩個字，改為依 REQ 原文判定（rc=0、沒有框線字元、有列表項、每行顯示寬度 ≤ 60）；排除 moda_env.py 自己印的 `MODA-ENV WARN` 行 |
| SA-101 | AC-082-02、AC-082-03 | 兩條 ✅（上一輪 ❌ 已修好）；5 條全 PASS | QA 實測：PASS（待 PM 判定） | 未修改 |

**待 PM 判定的疑點：**
- SA-095：`-p "/output-style Terse"`（自訂風格）被接受並寫入，rc=0。REQ-075 第 13 行、FR-075-07 與 PM 的 Redo 範圍都寫「不支援的自訂風格須明確報錯」。若 `-p` 的意圖是只能選內建風格，這就是實作缺陷。
- SA-099（非 AC，觀察項）：一般寬度的網格模式下，含中文的行右邊框沒對齊（71 欄對 62 欄框線）。
- SA-008：#5 的斷言是比對模型的自述，不是實際送出的 system prompt，判定力較弱；細節見驗收檔。
- **rc.4 CI：** run 50540180476 整體 `conclusion=failure`（只有 windows-build 失敗，build-test 是 success），與 `docs/releases/v0.8.0-rc.4.md` 寫的「CI PASS」不符；rc.3 也一樣（見 D-025 Reply）。
