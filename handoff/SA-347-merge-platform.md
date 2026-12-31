**Task ID:** SA-347
**PR:** #1079 https://github.com/wusung/oh-my-moda/pull/1079
**分支：** SA-347-swe-20262751
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262751
**Head：** d18541b3a910b3af3ae55978995df7fd9a1c37bd
**標題：** 摘要請求的備援模型略過窗口較小的條目
**開立：** task_pr.py 2026-12-31 14:56:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-347
**分支:** SA-347-swe-20262751

批次 5c（REQ-310 FR-310-14、AC-310-24）。

## 問題

設有 `fallbackModel` 時，壓縮的摘要請求也會改用備援模型。備援模型的窗口若比目前模型小，摘要請求的內容放不進去，必定失敗。

## 改動

- 摘要請求從備援清單中略過窗口比目前模型小的條目：不送請求，也不列為失敗。窗口相同或較大的保留，順序不變。
- 沒有回報窗口的模型以 128,000 計算，與自動壓縮相同。
- 全部略過時，等同沒有設定備援模型。
- 一般請求的備援行為不變。
- 說明見 `docs/usage.md`「摘要請求的備援模型」。

## 測試

Commit `d18541b3a`：

- oh-my-moda-cli `sa347_compact_fallback`：4 項通過（run 52917942852）
- oh-my-moda-agent `--lib`：1627 項通過（run 52918217002）
- oh-my-moda-cli `sa347_`：86 項通過（run 52918479699）
- oh-my-moda-cli `d330_`：27 項通過（run 52918731017）
- oh-my-moda-cli `d106_`：6 項通過（run 52918995220）
- oh-my-moda-cli `subagent`：101 項通過（run 52919239268）

`sa347_compact_fallback` 的每項都有只差一個條件的對照：一般請求仍由較小的模型回答、沒有觸發壓縮時的花費、沒有設定備援模型、兩個模型都沒有回報窗口。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1079 2cc2e942631ea4dc15165def0ed47491a32db944（pr_merge.py）
