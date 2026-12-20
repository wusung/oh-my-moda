**Task ID:** RC2-v0.9.0-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** 主執行檔 `ommd` @ b2581e467（v0.9.0-rc.2；lead 已核對 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝b2581e467，`ommd --version`＝oh-my-moda-cli 0.9.0-rc.2）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.2.md
**rc.2 新進項目（lead 以 `git log v0.9.0-rc.1..v0.9.0-rc.2` 核對）：** SA-203（Redo PR #510，cherry-pick 5536e06）、SA-073（PR #516，cherry-pick 849e4a9）。backlog 已標 Deployed（e3a4af1f1）。

## 與進行中驗收的關係
- **RC1-v0.9.0（/home/ubuntu/Workspace/oh-my-moda/handoff/RC1-v0.9.0-accept-qa.md）照常進行。** 主執行檔現在是 rc.2，rc.2 只比 rc.1 多上述兩項，其餘程式碼相同。尚未驗完的 RC1 項目直接以 rc.2（b2581e467）驗；在 acceptance 檔的重驗節標「v0.9.0-rc.2，部署 b2581e467」。
- SA-073 在 RC14（v0.8.0 並行槽）已排入。本單驗 v0.9.0 主執行檔版，同一個腳本換執行檔再跑一次即可，結果寫在同一個 acceptance 檔的另一節。

## 共同規則
- 只驗 b2581e467。每個 ommd 呼叫都寫成 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動模式用 PTY，同樣加 timeout），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>）跑。
- HOME 設為沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_*，之後明確設 `OMMD_MODEL=<stub 清單 id>`。
- 模型請求只送 127.0.0.1 stub；不讀、不印金鑰檔。
- 在 `docs/acceptance/<ID>.md` 檔尾加「## 重驗（v0.9.0-rc.2，部署 b2581e467）」節，逐條 AC 列表格，末行 `QA 實測：PASS|FAIL（待 PM 判定）`；腳本更新 `tests/acceptance/<ID>.sh`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同。
- 每項驗完就 commit 該項兩個檔，hash 記在 Reply，並通知 PM（wD:pW）判定。

## 項目
1. **SA-203**（plan mode，High）：先前 FAIL 的條件 #2、#4、#6，以及原先因依賴未實作而略過（⏭）的 #1、#3、#5、#7、#8、#9。依據：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md` AC-203-01～09。重點：
   - `/plan` 在互動模式進出 plan mode，狀態行有顯示。
   - `--permission-mode plan` 被接受。
   - EnterPlanMode／ExitPlanMode 工具在 stub 請求的 tools 裡。
   - `--print` 下 ExitPlanMode 不阻塞、exit 0。
   - plan 檔寫入 plansDirectory，權限 0600，唯讀目錄時失敗且 mode 不變。
2. **SA-073**（`--max-tokens`）：同 RC14 單的 a～c，執行檔換成主執行檔 `ommd`。

**排序：** 先做 SA-203（High），然後依 RC1 單的順序繼續；SA-073 跟 RC14 一起做。

**已知干擾（不判、記疑點）：** D-070、D-073、D-074、D-077（續接時 assistant 回覆被當成 user）、D-082（分類器看不到參數）。

**不要做：** 不改程式碼、不改 backlog、不判 Done、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply

| 項目 | QA 實測 | commit | 判定檔 |
|---|---|---|---|
| SA-073 | PASS（v0.9.0-rc.2 @ b2581e467） | a8ef52205 | oh-my-moda/docs/acceptance/SA-073.md 末節「## 重驗（v0.9.0-rc.2，部署 b2581e467）」；疑點：未給 --max-tokens 時預設 max_tokens 由 4096 變 32000（REQ 未定值） |
| SA-203 | FAIL | 43fefd653 | oh-my-moda/docs/acceptance/SA-203.md 末節「## 重驗（v0.9.0-rc.2…）」；上輪 ❌ #2、#4 已修，#6 ✅，原 ⏭ #3、#7、#8、#9 ✅；新 ❌ #1（互動路徑 write／bash 答 y 即執行，無 plan placeholder；-p 路徑正常）、#5（無 plan 檔豁免，同目錄其他檔可寫）；已送 triage |

**Done：** 2026-12-20 lead 結案。rc.2 兩項都已判定：SA-073 PM 判 PASS → Done；SA-203 FAIL → Redo（第 2 次 Redo，修法與 loop_.rs 排序已寫在 backlog SA-203 列，由推進器 Redo 流程處理）。本單沒有待辦。
