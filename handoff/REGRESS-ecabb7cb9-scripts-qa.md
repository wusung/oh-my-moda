**Task ID:** REGRESS-ecabb7cb9-scripts
**From:** lead（依 triage 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-ecabb7cb9-triage.md，f01df0d20）
**To:** qa
**日期：** 2026-12-20

## 背景
REGRESS-ecabb7cb9 有 11 項失敗：D-034、D-035、D-038、D-040、D-048、D-049、D-051、D-058、D-059、D-062（轉呼 OMMD-UTF8-ERROR.sh）、SA-076。這些不是 ommd 回歸。

原因：D-064 之後，沒設模型 ommd 就不送請求（印「no model configured…」並 rc=1）。stub 型驗收腳本在 unset OMMD_*／MODA_*／ANTHROPIC_* 之後沒有再設模型。triage 已實測：只要補上 `export OMMD_MODEL=moda`，D-035、D-051 就全部 PASS。

腳本修好之前，coordinator 重跑回歸的結果不能拿來判定。

## 要做
1. 修下列腳本，位置都在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`：在 unset 之後補 `export OMMD_MODEL=<stub /v1/models 回的 id；stub 不檢查時用 moda>`，或在呼叫 ommd 時加 `--model`。
   - 必修：D-034、D-035、D-038、D-040、D-048、D-049、D-051、D-058、D-059、SA-076 的 `.sh`，以及 `OMMD-UTF8-ERROR.sh`（D-062 會轉呼它）。
   - 順便檢查：lead 用 `rg` 掃過，以下腳本有 unset 但沒出現 `OMMD_MODEL`／`--model`：D-076、REBRAND-oh-my-jet-1、SA-064、SA-065、SA-067、SA-073、SA-074、SA-078、SA-084、SA-101、SA-113、SA-176、SA-203、SA-211、SA-212、SA-273。
     - 會送模型請求的才補。
     - 只測 `--help`、子命令或不送請求的不用補，在 Reply 註「不需」。
2. 驗證：在沙盒用 rc.13 並行槽執行檔跑必修的 11 項，指令是 `bash <腳本> <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`，要求全部 PASS。
   - 有餘力再用主執行檔 `/home/ubuntu/.cargo/bin/ommd`（0.9.0-rc.1）跑一次。
   - 每個 ommd 呼叫都要有 timeout，只在沙盒跑，模型只送 stub，不讀金鑰檔。
3. commit：只 commit 改到的 `.sh`，訊息「驗收腳本補設模型（D-064 後）：<ID…>（qa）」，hash 記在 Reply。
4. 完成後在 Reply 寫結果表（項目｜rc.13 結果｜rc.1 結果），並通知 coordinator（wD:p12）可以重跑回歸。訊息開頭用【回覆 coordinator】，附本單路徑。

## 排序
插在 RC1-v0.9.0 驗收當中先做（量小、會擋回歸判定）。做完再回到 `/home/ubuntu/Workspace/oh-my-moda/handoff/RC1-v0.9.0-accept-qa.md`。

**不要做：** 不改 ommd 程式碼、不改 backlog、不判 Done、不讀印金鑰檔、不碰真實 ~/.ommd/settings.json／~/.claude.json。

## Reply

**commit：** cc3c1e23d（16 支 .sh，各補一行 `export OMMD_MODEL=…`；測試條件未改）
**執行方式：** 每支腳本各用新沙盒，比照 regress-acceptance.sh 經 moda_env.py＋`MODA_ENV_CHILD_HOME` 假 HOME（D-040 依 `.regress-realhome` 用真 HOME）。log：/tmp/qa-regfix/、/home/ubuntu/Workspace/ommd-sandbox/qa-regfix2/。
**注意：** 並行槽 `lines/v0.8.0/bin/ommd` 於 18:51 由 rc.13 換成 rc.14。必修 11 項的「rc.13」欄 log 均印 `0.8.0-rc.13`；檢查清單中 SA-211 以後與改版後各列實際是 rc.14（下表標註）。

### 必修 11 項（＋D-062）
| 項目 | rc.13 結果 | rc.1 結果 |
|---|---|---|
| D-034 | PASS 11/0/0 | PASS 11/0/0 |
| D-035 | PASS 7/0/0 | PASS 7/0/0 |
| D-038 | PASS 10/0/0 | PASS 10/0/0 |
| D-040 | PASS 4/0/1（SKIP 5 既有：paste cache 需 TTY） | FAIL 3/1/1：#2 檢查 `~/.moda/auth.json` 權限，SA-221 已遷到 `~/.ommd/.credentials.json`（新檔 600／目錄 700）→ 腳本路徑需更新，非 ommd 缺陷 |
| D-048 | PASS 18/0/0 | PASS 18/0/0 |
| D-049 | PASS 4/0/0 | PASS 4/0/0 |
| D-051 | PASS 9/0/0 | PASS 9/0/0 |
| D-058 | PASS 18/0/0 | FAIL 14/4/0：#1、#9 rc.1 拒絕訊息去掉 `Manual mode:` 前綴（D-009 修正），腳本 `cls()` 依前綴判定 → 腳本需更新；#4、#12 auto 模式分類器回應無法解析時 rc.1 rc=1、rc.13 rc=0 → 行為改變，需 lead／PM 判定是否預期 |
| D-059 | PASS 3/0/0 | PASS 3/0/0 |
| SA-076 | PASS 5/0/0 | PASS 5/0/0 |
| OMMD-UTF8-ERROR | PASS 7/0/0 | PASS 7/0/0 |
| D-062（轉呼，未改） | PASS 7/0/0 | PASS 7/0/0 |

### 順便檢查 16 項
| 項目 | 需補？ | rc.13／rc.14 結果 | rc.1 結果 |
|---|---|---|---|
| D-076 | 不需（只用 git／gh） | FAIL 2/3（rc.14）：#2 git 歷史比對多出行數、#3 假 HOME 下 gh 未登入；非模型 | 未跑 |
| REBRAND-oh-my-jet-1 | 不需（--version／--help／歡迎畫面） | FAIL #3～#6（文案無 oh my jet；#5 gh 未登入）；非模型 | 未跑 |
| SA-064 | 不需（auth 子命令） | PASS | 未跑 |
| SA-065 | 不需（doctor） | FAIL #1：腳本寫死 build commit 82b21a054，基準值過期；非模型 | 未跑 |
| SA-067 | 不需（auto-mode 子命令） | PASS | 未跑 |
| SA-073 | **已補** | 補前 rc.13 FAIL（no model configured）；補後 rc.14 PASS | FAIL #2（AC-015-02 `--max-tokens -5` 被 clap 攔，rc.1 未含 SA-073 修正） |
| SA-074 | **已補** | rc.14 FAIL #1（`--run --print` 初始 prompt 未送出，stub 請求 0；對照 1c 請求 1 → 模型設定已生效） | 同左 |
| SA-078 | 不需（prompt 設計上不送模型，stub 請求 0） | PASS | 未跑 |
| SA-084 | 不需（auth 子命令） | PASS | 未跑 |
| SA-101 | 不需（insights 本機處理） | PASS | 未跑 |
| SA-113 | 不需（autocompact 子命令） | PASS | 未跑 |
| SA-176 | **已補** | 補前 rc.13 FAIL 8 項（no model）；補後 rc.14 PASS 16/16 | PASS 16/16 |
| SA-203 | **已補** | 補前 rc.13 逾時（rc=124）；補後 rc.14 FAIL 2b、2c、2d、4c | FAIL 2b、2c（/plan、狀態行，歸 SA-203 Redo） |
| SA-211 | **已補** | rc.14 PASS | PASS |
| SA-212 | 不需（假遠端伺服器，不打模型） | PASS（rc.14） | 未跑 |
| SA-273 | 不需（plugin list） | PASS（rc.14） | 未跑 |

**結論：** 必修 11 項在 rc.13 全部 PASS，失敗原因（未設模型）已排除，可重跑回歸。主執行檔版本上仍有非模型因素失敗（D-040、D-058、D-076、REBRAND、SA-065、SA-074、SA-203），已在上表註明原因，需另案處理。

### 追加：腳本跟進 v0.9.0 行為（lead 指示，2026-12-20）
**commit：** 58fa52a32「驗收腳本跟進 v0.9.0 行為：D-040 D-058（qa）」
- D-058 #1、#9：default 模式判定改接受 `per-call approval required`（rc.14 `Manual mode: per-call approval required`／rc.2 `per-call approval required`），排在 AcceptEdits／Plan／DontAsk／分類器之後。
- D-058 #4、#12：改為版本無關斷言「分類器失敗時工具未執行」：無 settings 警告＋tool_result 為分類器拒絕＋目標檔未產生＋rc 與 is_error 一致（rc=0/false 或 rc=1/true）。實測 rc.14 rc=0/false、rc.2 rc=1/true（SA-133）。
- D-040 #2：檢查 `~/.ommd/.credentials.json` 與 `~/.moda/auth.json`，至少一個存在，存在者須 600／目錄 700（只 stat）。rc.14 寫 `.moda/auth.json`、rc.2 寫 `.ommd/.credentials.json`，皆 600／700。

| 項目 | rc.14 結果 | rc.2 結果 |
|---|---|---|
| D-058 | PASS 18/0/0 | PASS 18/0/0（改前 14/4/0，失敗即 #1/#4/#9/#12） |
| D-040 | PASS 4/0/1（SKIP 5 既有） | PASS 4/0/1 |

log：/home/ubuntu/Workspace/ommd-sandbox/qa-v09acc/。

**Done（coordinator 2026-12-20）：** 收到（cc3c1e23d、58fa52a32）。ecabb7cb9（rc.13）不重跑：rc.13 已不在任何槽，回歸改由推進器對 rc.14／v0.9.0-rc.2 照常觸發，理由見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-ecabb7cb9-triage.md。
