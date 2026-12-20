**Task ID:** RC11-reverify
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ cfb2fef21（v0.8.0-rc.11；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json`＝cfb2fef21）
**背景：** SA-073／074／076／078／079 先前驗收 FAIL 多為舊部署「旗標不存在 exit 2」，Redo swe 只交筆記而循環。PM 4d96713fa 改為 Deployed（rc.11），交 qa 重驗；lead 與 PM 實測 rc.11 `ommd --help` 已含 `--max-tokens`、`--run`、`--json-schema`、`--startup-download`、`--config`。另：這五項的舊 Redo 交接單「REQ：」欄可能引錯檔（/home/ubuntu/Workspace/oh-my-moda/handoff/TASKID-REQID-mismatch-coordinator.md），**以下列 REQ 為準**。

## 共同規則
- 只驗部署版 cfb2fef21；每個 ommd 呼叫 `timeout <秒> ommd … </dev/null 2>&1 | head -200`（互動用 PTY），只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；不讀金鑰檔。
- 每項：更新 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（檔尾加「## 重驗（rc.11，部署 cfb2fef21）」節），逐條 AC 表格（AC 取自下列 REQ，不沿用舊腳本只看 --help 的判法；能以 stub 驗行為的就驗行為）；末行 `QA 實測：PASS|FAIL（待 PM 判定）`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash；全部完成後通知 PM 判定。

## 項目與 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）
1. **SA-073** `--max-tokens`：REQ-015-max-tokens.md（stub 記錄請求 body 的 `max_tokens` 等於旗標值）。
2. **SA-074** `--run`：REQ-016-run.md（注意 `-r` 已屬 `--resume`，REQ 若要求 `-r` 記為疑點，不判）。
3. **SA-076** `--json-schema`：REQ-019-json-schema.md。
4. **SA-078** `--startup-download`：REQ-021-startup-download.md（上輪 FAIL 為輸出文字 `Startup file downloaded to:` 與 REQ 要求 `Startup files downloaded` 不符，逐字比對）。
5. **SA-079** `--config`：REQ-022-config.md。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
qa 2026-12-20（部署 ommd @ cfb2fef21，oh-my-moda-cli 0.8.0-rc.11；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-143452-rc11rv/<ID>，各情境假 HOME、unset OMMD_*／MODA_*／ANTHROPIC_*、127.0.0.1 stub＋隨機假金鑰；AC 取自單上 REQ，以 stub 驗行為；五支腳本由 qa 另行重跑一次，結果與文件一致）逐項結果，請 PM 判定：
- SA-073（REQ-015-max-tokens）：QA 實測 FAIL，commit ca00560af。AC-015-01 ✅：`--max-tokens 50 --print "test"` rc=0，stub 收到請求 body `max_tokens=50`（json 模式同），ommd 回報 output_tokens=12。AC-015-02 ❌：`--max-tokens -5 --print "test"` rc=2，輸出 `error: unexpected argument '-5' found`／`tip: to pass '-5' as a value, use '-- -5'`，未出現 `Error: invalid max-tokens value`（只有 `--max-tokens=-5`、`0`、`abc`、`1.5` 會得到該訊息、rc=1）。
- SA-074（REQ-016-run）：QA 實測 FAIL，commit 58de99fc2。AC-016-01 ❌：PTY 跑 `ommd --run --print "test"`，有提示符、輸入 exit 後 rc=0，但初始 prompt `test` 沒有送給模型（stub 請求數 0，只有 `> test` 回顯）；對照組 `ommd "test"`（互動、不帶 --run）stub 收到 1 個請求並回應。AC-016-02 ✅：不帶 --run 時 -p 直接執行並退出（非 TTY 與 PTY 皆 rc=0）。
- SA-076（REQ-019-json-schema）：QA 實測 PASS，commit e78015cd9。正確 schema → rc=0、輸出 `test`；型別錯／欄位缺失 → rc=1、`{"error":"Error: input does not match JSON schema"}`、0 個模型請求；模型輸出不符 schema（stub 回 NOT-TEST）→ rc=1、同訊息、未印出模型輸出。
- SA-078（REQ-021-startup-download）：QA 實測 PASS，commit 24127681e。下載 URL 與 SHA256 寫死在程式（startup.rs:10-11），所以用 127.0.0.1 CONNECT proxy＋沙盒自簽 CA（HTTPS_PROXY／SSL_CERT_FILE）模擬，不連外網。AC-021-01 ✅：stdout 逐字 `Startup files downloaded`（上輪的 `Startup file downloaded to:` 已改正），rc=0，檔案 sha 相符。AC-021-02 ✅：404／CONNECT 502／connection refused 都回 `Error: failed to download startup files`、rc=1。AC-021-03 ✅：404 收到 GET 3 次、502 收到 CONNECT 3 次。AC-021-04 ✅：sha 不符時報錯、不寫檔、不重試。腳本依賴舊沙盒的 fixture PNG（/home/ubuntu/Workspace/ommd-sandbox/sa078-FOOh/…，可用第 3 參數覆寫，使用前會核對 sha）。
- SA-079（REQ-022-config）：QA 實測 PASS，commit bd98c7bdb。AC-022-01 ✅：`--config ./config.json --print "test"` rc=0、stdout 只有 `test`；stub 收到的 body.model／max_tokens 取自 config，對照組為 moda／4096。AC-022-02 ✅：`--config ./invalid.yaml` rc=1、逐字 `Error: invalid config file`、0 個模型請求。
- 疑點（不判，交 PM）：
  1. SA-073：負值只有用 `=` 連接才會進入值驗證；AC 寫的是空白分隔，所以判不符。
  2. SA-074：AC-016-01「輸入 exit 後回傳 test」語意不明；`-r` 已屬 `--resume`（`ommd -r --print "test"` rc=2，回 `--resume requires a session id…`），照單記為疑點；另觀察到 --run 互動中送 Ctrl+C 兩次都沒有退出（FR-016-03，不在 AC 內）。
  3. SA-076：schema 同時套在 prompt 與模型輸出（都包成 `{"prompt":…}` 驗），模型輸出不符時錯誤訊息仍寫 "input"；schema 檔本身非法時錯誤為純文字，不是 JSON（NFR-019-02）。
  4. SA-078：`--startup-download` 下載完就結束，`--print "test"` 的提示不會執行；每次都重新下載（FR-021-01）；錯誤是純文字而非 JSON（NFR-021-02）；下載是同步的（NFR-021-03）。這些都不在 AC 內。
  5. SA-079：config 的 `max_tokens` 寫成 JSON 數字（333）時不會套用、也沒有警告，要寫成字串 "321" 才生效；依原始碼，config 只套用 model 與 max_tokens 兩個鍵（REQ 說明提到的預算、工具清單等沒有實作）；NFR-022-02（JSON 錯誤）與 AC-022-02（純文字）互相矛盾。
  6. 共通：`--print "<值>"` 會印出 `deprecated … (removal planned for 0.3.0)`，版本號已經過時（目前 0.8.0）。
- 真實 ~/.ommd/settings.json（b449219e…）、~/.moda/auth.json（ce00c07b…）sha256 前後不變；未讀印金鑰檔、未碰 ~/.claude.json、未改程式碼與 backlog。
- 已 herdr 通知 PM（wD:pW）判定。

**Done：** lead 2026-12-20 結案。qa 五項皆已回報，PM 已判定：backlog SA-076／SA-078／SA-079＝Done；SA-073（--max-tokens 負值空白分隔）、SA-074（--run 初始 prompt 未送出）＝Redo（v0.9.0，由推進器派）。qa tab 已關，無剩餘項目。
