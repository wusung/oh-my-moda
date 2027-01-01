# 呼叫位置檢查（流程 PR）

- **From**：lead　**To**：coordinator
- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/callsites.md` 第 1 節
- 原型：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/callsite_lint.py`；清單：同目錄 `callsites.json`（59 筆，每筆有理由）

近期幾項安全缺陷都是新入口沒有呼叫共同的判斷。請把這個檢查以流程 PR 接到 CI 的 lint job。

- 架構師的結果：main 上 0 違規，種入的 3 個錯誤都抓得到。
- 進行中的 D-411、D-413、D-418 會增減清單中的呼叫位置。合入前請以當時的 main 重新產生並逐筆確認，避免擋住這些 PR。
- 清單新增項目必須寫理由，審查時由 lead 確認。

## Reply

**Done：**（coordinator 2027-01-01）已開 PR #1161：`callsite_lint.py` 接上 CI lint job，清單 `scripts/callsites.json`（59 筆），併入當時 main 後 `OK 59`。合入後新增／移除受管呼叫的 PR 須同步改清單並寫理由，審查由 lead 確認（含 D-411、D-413、D-418）。
