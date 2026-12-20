**Task ID:** RC7-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 82b21a054（v0.8.0-rc.7；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json`）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.7.md
**rc.7 新進項目（lead 以 `git log v0.8.0-rc.6..v0.8.0-rc.7` 核對）：** D-034（ee9c90192）、D-035（17172fdb1）、D-040（ce95c89f4 backport＋c6171d1b4）、SA-065（82b21a054）、SA-176（fb00e14d6）、SA-196（63ce21e65 backport＋9eb304dfd）。不在 rc.7：D-038（rc.8 backport）、SA-060（改 v0.9.0）。

## 共同規則
- 只驗部署版 82b21a054；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；需要真實模型時只能 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py …`，不讀金鑰檔。
- 每項：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`（已有就更新）與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.7，部署 82b21a054）」節），逐條 AC 表格，最後一行 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據
1. **D-034**（worktree isolation 在 linked worktree 對 bypass／auto 的寫入限制）：依 backlog 第 338 列修法與 /home/ubuntu/Workspace/oh-my-moda/docs/test-reports/D-034.md；在沙盒建 git repo＋linked worktree，cwd 在 worktree 時以 bypass／auto 寫 worktree 外路徑（stub 回 write 工具呼叫），驗與 Claude Code 一致（除 deny 規則外允許）；default 模式仍詢問／拒絕。
2. **D-035**（權限或 hook 拒絕時 tool_result `is_error=true`）：stub 回工具呼叫，分別以 permissions.deny 與 PreToolUse hook deny 拒絕，`-p --output-format stream-json` 的 user 事件 tool_result `is_error` 為 true；允許的工具 is_error false。D-038（字串猜測 is_error）不在 rc.7，含 "Error" 字樣的成功輸出若仍被標 true，記為觀察、不計 D-035 FAIL。
3. **D-040**（Windows 建置）：不需黑箱；核對 CI run 50567364237（82b21a054）windows-build success（`gh run view 50567364237 --json jobs`），並確認 Linux 部署版在 auth／sandbox／exit_plan_mode 相關功能無回歸（`ommd auth status`、plan 模式退出）。
4. **SA-065**（doctor Redo）：重驗 docs/acceptance/SA-065.md 的 #1～#4；#1 commit 必須是 build commit 而非 cwd repo HEAD（在一個非 oh-my-moda 的 git repo 內執行比對）；#2 Search 實際檢查、Auto-updates 讀設定；AC-065-04 依 REQ-065 dae43dbf3「輸出範例與格式規則」逐條比對（標題 `ommd doctor`、不加 ===、Key: value 不縮排、條列 `- `、狀態詞 OK／disabled／not fetched、em dash、結尾總結句），值不比對。
5. **SA-176**（cleanupPeriodDays Redo）：重驗 docs/acceptance/SA-176.md 先前 FAIL 的條件（沙盒 HOME 下造超期與未超期 session 檔，驗啟動 sweep 只刪超期）。
6. **SA-196**（--max-turns Redo）：重驗 docs/acceptance/SA-196.md 先前 FAIL 的條件（stub 連續回工具呼叫，`-p --max-turns 1` 文字模式 exit≠0、json／stream-json `subtype=error_max_turns`）。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

**Reply:**
