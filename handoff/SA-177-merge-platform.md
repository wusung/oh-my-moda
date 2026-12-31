**Task ID:** SA-177
**PR:** #1084 https://github.com/wusung/oh-my-moda/pull/1084
**分支：** SA-177-swe-20262758
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-177-swe-20262758
**Head：** d5836f1d4a19fcf9cdd5fb7f69113ee9980dabfe
**標題：** modelOverrides：把模型名稱對應到端點的模型 ID
**開立：** task_pr.py 2026-12-31 15:55:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-177
**分支:** SA-177-swe-20262758

## 改動

新增設定 `modelOverrides`（REQ-177）：端點的模型 ID 與慣用名稱不同時，把名稱對應到實際送出的 ID。

- 適用於送到 moda 端點的所有請求：主會話、`fallbackModel`、子代理與權限分類器。自訂供應商不適用。
- 先展開別名、去掉 `moda/` 前綴，再查一次對應。`availableModels`、`deniedModels` 與畫面仍以原名稱為準。
- `--model` 以對應後的 ID 檢查端點清單；不存在時說明原名稱與對應的 ID。
- `/model` 列出對應的名稱並可切換；ID 不在端點清單時只警告。
- managed 設定檔有 `modelOverrides` 時只採用 managed 的內容。
- `--debug` 記錄改用其他 ID 的請求。

沒有設定 `modelOverrides` 時，送出的模型名稱不受這項設定影響。

## 行為變更

`--model` 與 `--config` 的 `model` 現在也會展開 `opus`、`sonnet`、`haiku`：有設定 `OMMD_DEFAULT_*_MODEL`（或舊名）時改用該模型。以前只有設定檔與 `OMMD_MODEL` 會展開。變數沒有設定時不變。

## 測試

Commit `d5836f1d4`：

- oh-my-moda-cli `sa177_`：11 項通過（run 52925284008）
- oh-my-moda-cli `sa365_`：21 項通過（run 52925524773）
- oh-my-moda-cli `d330_`：27 項通過（run 52925744316）
- oh-my-moda-cli `sa035_`：55 項通過（run 52925992582）
- oh-my-moda-cli `sa184_`：11 項通過（run 52926205919）
- oh-my-moda-config `--lib`：1272 項通過（run 52926442809）
- oh-my-moda-model `--lib`：198 項通過（run 52926751318）
- oh-my-moda-agent `--lib`：1635 項通過（run 52926893036）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1084 b6feb20aaca0d2d47e31f0173c2cae55854cdcca（pr_merge.py）
