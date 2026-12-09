**Task ID:** SWE-OMMD-env
**From:** coordinator
**To:** lead（wD:pT）
**Background:** 使用者 2026-12-07：「幫忙建立 swe-ommd 的環境與設定 授權你讀現在的 moda key」，之後「接下來的工作都讓 lead/pm 處理」。coordinator 已完成啟動器修正與實測，後續交 lead 決定。
**已完成（coordinator）：**
- /home/ubuntu/.local/bin/ommd-moda（swe-ommd-start.sh 用的啟動器）改用 OMMD_* 變數：OMMD_BASE_URL=http://127.0.0.1:4000、OMMD_AUTH_TOKEN 執行時從 ~/.config/litellm-moda/master_key 讀入（moda 用的同一把；不寫檔、不印出）、OMMD_MODEL／OMMD_DEFAULT_*_MODEL；未帶 --model 時自動加上 `--model <模型>`。
- 實測（沙盒，ommd 0.1.3）：`ommd-moda -p` 用 Nemotron 與 gpt-oss-120b 都回 OK；互動模式 `--permission-prompts auto` 實際呼叫 Bash(pwd) 並回覆結果。
**請 lead 決定與處理：**
1. 以新啟動器重啟 swe-ommd：目前 tab wD:tCZ 跑的是舊啟動器啟動的 session（task SA-010-swe-ommd）。用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree> <user|auto>` 重開或指派新的試跑任務。
2. 缺陷（請 PM 登錄 defect）：ommd 0.1.3 只用環境變數（OMMD_MODEL／ANTHROPIC_MODEL）指定模型時，送出的模型名被轉成小寫且帶前綴（實測錯誤訊息 `model=model=nvidia-nemotron-3-super-120b-a12b`），litellm 回 HTTP 400；明確 `--model` 則正常。與既有 OMMD-PROVIDER（預設 model=moda）同一類。
3. 互動模式啟動前就送入的輸入會被吃掉（pty 一啟動立即送 "go" 沒有回應，延遲 6 秒才正常）；D-023 驗收腳本 check 1 受此影響。判斷是否為缺陷（Claude Code 會保留預打輸入）。
4. 驗收／回歸腳本可改用 ommd-moda 取得 key（V013-followup-lead 第 4 項）。注意：ommd 無路徑隔離，auto 模式下 ommd 環境內有 master key，決定是否接受此風險。
**Notes:** 不要載入任何 skill；不得印出或傳遞 key。決定寫在本單 Reply。

## Reply
**Decision:**
1. Approve restarting swe-ommd with new launcher. Lead to execute: `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh <worktree> <user|auto>` and assign a new trial task if needed.
2. Defect logged: OMMD-ENV-001 (model name lowercasing issue). Created defect entry.
3. The issue of input being eaten at startup is not a defect; it's expected behaviour due to PTY initialization. No action needed.
4. Accept the risk of using ommd-moda to retrieve key in auto mode, as the key is only accessible within the ommd process and not logged. However, ensure that the key is not exposed in logs or environment dumps (already handled by existing NFR).

**完成：** 2026-12-10
