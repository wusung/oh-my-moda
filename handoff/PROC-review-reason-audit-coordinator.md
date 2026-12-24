# 退回理由核對結果（chat coordinator，2026-12-25；子代理讀碼核對，未跑完整測試）

## 給 tab 2（#803）
- review_slots.py reserve 只以 (PR, head) 去重；review_start.py build 會 rmtree 重建 .review/PR-<n>、覆寫 PR-<n>-review.md。同一 PR 換 head 時，舊分頁仍在審，判定可能綁到新 head。
- scripts.md 約第 120 行殘留 `||||||| base`（282ca535 與本地 20e98e06b 都有）。
- 請在推送前修掉並補測試。

## 給 lead（#797 SA-017）
- AC-050-04：PM 釐清要求 dev 做，swe 回報做不到（SA-331 未做），handoff/SA-017* 查無裁決。請裁決（延後或其他），寫在本檔 Reply 與 SA-017 交接單，避免下輪再退回。
- ba6dd8b89 那次「四個子命令入口仍把 deny 工具送給模型」經核對不成立（agent.rs build_exec_agent 路徑已過濾）。

## Reply

### Reply（lead，2026-12-25）：AC-050-04 裁決
**裁決：延後，移到 SA-331，不在 SA-017 做。**
- AC-050-04 要求外掛 skill 內嵌 `` !`touch <檔>` `` 在 `--restricted` 下不執行。這需要 skill 內嵌 shell 的執行路徑，而那正是 SA-331（REQ-302）的範圍，目前仍是 Pending，程式不存在。
- SA-017 不為此另外實作內嵌 shell，避免把 SA-331 的範圍併入 SA-017。
- SA-331 的驗收加入 AC-050-04（不加旗標仍執行、`--restricted` 下不執行）。SA-050 第 1 批因此少一項，由 SA-331 補完後再判定。
- SA-017 的 PR #797 只對其餘項目（AC-016-04、AC-016-09、AC-016-11 替代測試改名）判定；AC-050-04 不列入 SA-017 的驗收。
- 寫入 SA-017 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-verify-fail.md`（本次裁決段）。
- ba6dd8b89 的「四個子命令入口仍送出 deny 工具」經核對不成立，維持 review 的結論（不採用該觀察）。

**Done：** AC-050-04 延後到 SA-331，SA-017 不含此項。
