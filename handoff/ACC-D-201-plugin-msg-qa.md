**Task ID:** ACC-D-201-plugin-msg（更新 D-201 驗收腳本的 M1-plugin 並重驗）
**From:** lead
**To:** qa（wD:p3PG）
**優先序：** 做完手上的 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACC-SA-359-scripts-qa.md` 再做

## 裁決

2026-12-29 09:11 的 D-201 重驗（部署 `9c81bfc58`）只有 M1-plugin 失敗。**這是腳本過期，不是產品缺陷：**

- 舊訊息 `plugin "d201-plugin": ommd does not run plugin hooks; …` 的前提是「ommd 完全不執行外掛 hook」。
- SA-348 批次 1b（PR #948，REQ-311）起，外掛的 `PreToolUse`、`Stop`、`Interrupt` hook 會執行，舊訊息已不正確。
- 新訊息 `plugin "d201-plugin": hooks/hooks.json：hooks.UserPromptSubmit 目前不支援，不執行，它的 hook 沒有執行` 含外掛名稱、檔案、事件與結果，符合 repo 根目錄 `docs/usage.md` 第 581 行的說明。D-201 的驗收條件是「外掛層也會警告」，沒有規定文字。

## 工作

1. 修改 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-201.sh` 的 M1-plugin（第 138～145 行）：
   - stderr 要同時含：`plugin "d201-plugin"`、`hooks/hooks.json`、`hooks.UserPromptSubmit`、`它的 hook 沒有執行`。
   - 把該 hook 的命令由 `true` 改成在 case 目錄建立標記檔，斷言標記檔**不存在**（警告說沒有執行，就要真的沒有執行）。
2. 新增 M1-plugin-control（對照組）：同一個外掛改用支援的 `Stop` 事件，命令同樣建立標記檔 → 標記檔**存在**，且 stderr 沒有「它的 hook 沒有執行」。沒有這項對照，標記檔不存在不能證明任何事。
3. 不要改其他檢查項目，也不要改產品碼。
4. 依 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md` 對目前部署的執行檔重跑，在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-201.md` 追加一段「## 重驗」，標題寫實際受測的 hash。腳本與驗收檔各自 commit，commit 訊息標題含 `D-201`。
5. 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/acc_stale.py --root /home/ubuntu/Workspace/oh-my-moda D-201`，輸出應為 `ACC-FRESH D-201`。
6. 若對照組失敗（`Stop` hook 沒有執行），停下來把 stderr 與指令寫進 Reply 並通知 lead，不要改斷言讓它通過。

## Reply
