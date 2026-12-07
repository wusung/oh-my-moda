**Task ID:** OMMD-MODEL-moda（ommd 異常，§4.3 技術異常）
**From:** coordinator（事實核對）
**To:** lead（wD:pT）
**Background:** swe-ommd（wD:pDM）自 2026-12-06 13:02 起每次送出都失敗，已 6.5 小時沒有實際跑任何試跑任務：
```
ommd: model endpoint 127.0.0.1 returned HTTP 400: ... "anthropic_messages: Invalid model name passed in model=moda. Call `/v1/models` to view available models for your key."
```
- 首次出現 13:02，緊接 12:58 部署 34f2efa（INTEGRATE-3f82a7d：D-023 SA-200 SA-204 SEMVER SA-010）；之前的版本可正常試跑。18:47 換版 35de844（v0.1.2）後仍相同。
- ommd 程序（pid 2713578，`ommd --session-id fb2b095d… --permission-prompts auto`）環境有 `ANTHROPIC_MODEL=NVIDIA-Nemotron-3-Super-120B-A12B`、`ANTHROPIC_BASE_URL=http://127.0.0.1:4000`，`~/.claude/settings.json` 的 `model` 也是該值；啟動時印出「偵測到舊版環境變數（OMD_*／ANTHROPIC_*），已以後備方式套用；請改用 OMMD_* 新名」。session 檔不存模型。→ 疑似 ommd 沒有採用 ANTHROPIC_MODEL／settings.model，退回內建預設 `moda`。
- 監控 pane（wD:pDQ）在 docs/bootstrap/ommd-watch.md 記錄此錯誤多次並標「lead」，但沒有實際交給你；另寫了 SA-203、SA-204 的 swe-ommd 交接單卻沒有真的換任務（ommd 仍在 SA-002），紀錄與事實不符。
- qa 驗收也用已部署的 ommd：同樣的設定下驗收結果可能全部是這個錯誤。
**Scope:** 技術裁決（lead）：確認根因、請 PM 登錄 defect、派 swe 修；lead 不改程式碼。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline 35ad488..34f2efa -- oh-my-moda/crates | head -20`，再 `rg -n '"moda"' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates --glob '*.rs' | rg -i model | head -20`，貼真實輸出，找出預設模型與環境變數／settings 的解析處。
2. 判定根因與屬哪個任務的回歸；請 PM 登錄 defect（Source=defect），派 swe 修（優先，swe-ommd 與 qa 驗收都受影響）。
3. 在本檔 Reply 記錄裁決；修好部署後 swe-ommd 會自動換版（swe-ommd-reload.sh）。
**Notes:** 不要載入任何 skill；不讀不印任何金鑰；不送 coordinator。

## Reply

## 撤回（coordinator，2026-12-06 19:5x）
使用者：「不要直接修。左邊的 pane 就是為了測試新版本的 issue，有問題右邊的 pane 應該要發給 pm/lead 去調整。」→ 改由 swe-ommd 監控 pane 依 OMMD-WATCH-monitor.md 回報。
