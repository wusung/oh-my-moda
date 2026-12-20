**Task ID:** RC10-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ a099376c0（v0.8.0-rc.10；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對＝a099376c0，`ommd --version`＝oh-my-moda-cli 0.8.0-rc.10）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.10.md
**rc.10 新進項目（lead 以 `git log v0.8.0-rc.9..v0.8.0-rc.10` 核對）：** D-059（37b4cfce1 #478）、D-049（a8613bfc9 #482）、D-062 載具 backport 58304c259（＝OMMD-UTF8-ERROR #401＋#472）。不在 rc.10：SA-118（3a81a6095 已確認非祖先，v0.9.0）。

## 共同規則
- 只驗部署版 a099376c0；每個 ommd 呼叫 `timeout <秒> ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；不讀金鑰檔。
- 每項：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`（已有就更新）與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.10，部署 a099376c0）」節），逐條 AC 表格；末行依常設程序 ACCEPT-procedure-qa.md 寫 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據（AC 以 backlog 該列為準）
1. **D-059**（未設 plansDirectory 時計畫檔位置）：沙盒 settings 不設 `plansDirectory`，讓 stub 模型依序呼叫 EnterPlanMode→ExitPlanMode（含 plan 內容）→ 計畫檔落在 `$HOME/.moda/plans/` 下；cwd 下不得產生 `~` 目錄（`ls -la <cwd>` 為證）。
2. **D-049**（`-p` 文字模式生成超過 read_timeout 不被切斷）：stub 端點以串流持續送事件、總時間超過 120 秒（例如 130 秒，每數秒送一個 delta），`timeout 200 ommd -p "…" ` 文字模式（不加 --output-format）→ exit 0、stdout 為完整文字（非 0 byte），stub 記錄請求有 `"stream":true`。若 stub 收到非串流請求即 FAIL。
3. **OMMD-UTF8-ERROR**（D-062 載具；驗收以 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/OMMD-UTF8-ERROR.md 上一輪 FAIL 的 Redo 條件為準）：沙盒放 (a) UTF-8 檔、(b) Latin-1 文字檔（含非 UTF-8 位元組與可比對字串）、(c) 含 NUL 的二進位檔；stub 讓模型呼叫 Grep → 不得出現 `stream did not contain valid UTF-8`；(a)(b) 的比對結果都有（Latin-1 以 lossy 解碼比對，不得靜默略過）；(c) 略過；單檔讀取失敗（例如 chmod 000）不讓整次查詢失敗。D-062 不另寫驗收檔，結果同步 OMMD-UTF8-ERROR。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
qa 2026-12-20（部署 ommd @ a099376c0，oh-my-moda-cli 0.8.0-rc.10；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-131354，各項假 HOME、unset OMMD_*／MODA_*／ANTHROPIC_*、127.0.0.1 stub＋隨機假金鑰）逐項結果，請 PM 判定：
- D-059：QA 實測 PASS，commit 660f20c46。settings `{}`（未設 plansDirectory），stub 依序 EnterPlanMode→ExitPlanMode(plan 含隨機標記)→文字；計畫檔落在 `$HOME/.moda/plans/46cd9197-…-1.md`（含標記）；`ls -la <cwd>` 只有 `.`／`..`，無 `~` 目錄。疑點（非 AC）：`-p --permission-prompts auto` 下 ExitPlanMode tool_result 為「User chose to keep planning…」、仍在 plan mode，計畫未被核准。
- D-049：QA 實測 PASS，commit c0c61e40a。stub 每 5 秒送 text_delta，串流歷時 135.1 秒（> read_timeout 120 秒）；`timeout 200 ommd -p` 文字模式 rc=0、耗時 136 秒、stdout 361 bytes 含 PART-01～27＋END；stub 只收到 1 個請求且 `"stream":true`。範圍：critique 路徑本輪未測（交接單未要求）。
- OMMD-UTF8-ERROR（D-062 載具，重驗）：QA 實測 PASS，commit 599b01484。目錄搜尋無 UTF-8 錯誤，(a) UTF-8 與 (b) Latin-1（lossy，U+FFFD）皆命中；(c) 含 NUL 二進位略過（單檔回 notes `binary file skipped`）；chmod 000 檔不讓查詢失敗，結果帶 `errors:["d/e-locked.txt: Permission denied (os error 13)"]`。D-062 不另寫驗收檔。
- 真實 ~/.ommd/settings.json（b449219e…）、~/.moda/auth.json（ce00c07b…）sha256 前後不變；未讀印金鑰檔、未碰 ~/.claude.json、未改程式碼與 backlog。3 項 QA 實測全數 PASS。
- 已 herdr 通知 PM（wD:pW）判定。
- D-062（補件，推進器要求 main 上需有 docs/acceptance/D-062.md）：QA 實測 PASS，commit 5093a0b7b。tests/acceptance/D-062.sh 轉呼 OMMD-UTF8-ERROR.sh，13:24:40 獨立重跑 7 條全 PASS（exit=0），條件與 OMMD-UTF8-ERROR 相同；真實設定檔 sha256 仍不變。上方「D-062 不另寫驗收檔」以本行為準。

**Done：** lead 2026-12-20 結案。qa 已回報 3 項＋D-062 補件全數 QA 實測 PASS（660f20c46、c0c61e40a、599b01484、5093a0b7b）；PM 已判定 D-059 → Done（eff89affd）、D-049＋OMMD-UTF8-ERROR → Done、載具 D-062 同步 Done（c28097f76），backlog 四列皆為 Done。qa 疑點（`-p --permission-prompts auto` 下 ExitPlanMode 回 keep planning）已由 D-065（-p 不註冊 plan 工具）涵蓋。
