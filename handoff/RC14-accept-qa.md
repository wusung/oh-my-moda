**Task ID:** RC14-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** v0.8.0-rc.14 @ 6ea70c357，部署在**並行槽**。執行檔是 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`（lead 已核對 `--version`＝oh-my-moda-cli 0.8.0-rc.14）。主執行檔 `~/.cargo/bin/ommd` 是 v0.9.0-rc.1，**不要拿來驗本單**。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.14.md
**rc.14 新進項目：** lead 以 `git log --oneline ecabb7cb9..6ea70c357` 核對，只有 SA-073（PR #516）。報告的「任務」列是累計清單，其餘任務在前幾版已部署，不在本單。

## 共同規則
- 每個 ommd 呼叫都用上面那個並行槽執行檔的絕對路徑，寫成 `timeout <秒> <執行檔> … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑。
- HOME 設為沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*。之後要明確設 `OMMD_MODEL=<stub 清單 id>`（D-064 起，沒設模型就不送請求）。
- 模型請求只送 127.0.0.1 stub（隨機 key）；不讀、不印金鑰檔。
- 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-073.md` 檔尾加「## 重驗（rc.14，部署 6ea70c357）」節，逐條 AC 列表格，末行 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 腳本更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-073.sh`，unset 後要補設模型。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同（只比 hash）。
- 驗完 commit 兩個檔，訊息「驗收實測 SA-073: PASS|FAIL（qa）」。hash 記在 Reply，並通知 PM（wD:pW）判定。

## 項目
**SA-073**（`--max-tokens`）
- a. `--max-tokens 50 -p "test"`：exit 0，stub 收到的請求 `max_tokens`＝50（AC-015-01）。
- b. `--max-tokens -5 -p "test"`（空白分隔）：要回報 `Error: invalid max-tokens value`、exit 非 0，而且不能被 clap 以 `unexpected argument` 攔下（AC-015-02，本次 Redo 修正點）。
- c. `--max-tokens=-5`、`--max-tokens 0`、`--max-tokens abc`：同樣報 invalid 並非零結束；stub 都沒有收到請求。

**排序：** 本單量小，插在 RC1-v0.9.0 驗收當中先做。如果 REGRESS-ecabb7cb9-scripts 還沒做完，先做完那張。

**不要做：** 不改程式碼、不改 backlog、不判 Done、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply

| 項目 | QA 實測 | commit | 判定檔 |
|---|---|---|---|
| SA-073 | PASS（rc.14 @ 6ea70c357，並行槽 `--version`＝0.8.0-rc.14） | a8ef52205 | oh-my-moda/docs/acceptance/SA-073.md「## 重驗（rc.14，部署 6ea70c357）」節；a～c 全 ✅，b 不再被 clap 攔（rc.11 ❌ 已修） |

**Done：** 2026-12-20 lead 結案。rc.14 唯一新進項目 SA-073，qa 實測 PASS（a8ef52205，docs/acceptance/SA-073.md）；PM 已判定 Done（v0.8.0-rc.14 與 v0.9.0-rc.2 兩版都 PASS），backlog 為 Done。本單無待辦。
