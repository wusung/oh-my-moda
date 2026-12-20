# MAIN-CI-fail-b3edeebdc874 筆記

## 2026-12-20 swe-20262007
- **結果**：main CI build-test 14 個 FAIL，全為 `no model configured`；退回檔原文：「D-064 只在當時存在的測試補設模型；與它平行合入 main 的 D-060（#487）、SA-104、SA-133（#473）、SA-202 的整合測試沒有設模型」。本單負責其中 9 個（sa104／sa133／sa202／sa202_interactive_tools）。
- **根因**：D-064 改了全域預設行為（未設模型不送請求），與其平行的 PR 新增的測試以舊行為撰寫，各自 CI 綠、合入後交集才紅；`common::with_mock_env` 不設模型，依賴它的測試全部受影響。
- **教訓**：改全域預設的 PR 合入後，平行 PR 須 merge main 重跑 CI 再合；新測試啟動 ommd 一律顯式設 `OMMD_MODEL`（含 pty 互動路徑的 envs 清單），不依賴隱含預設。
