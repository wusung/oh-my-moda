# MAIN-CI-fail-b3edeebdc874 筆記

## 2026-12-20 swe-20262007
- **結果**：main CI build-test 14 個 FAIL，全為 `no model configured`；退回檔原文：「D-064 只在當時存在的測試補設模型；與它平行合入 main 的 D-060（#487）、SA-104、SA-133（#473）、SA-202 的整合測試沒有設模型」。本單負責其中 9 個（sa104／sa133／sa202／sa202_interactive_tools）。
- **根因**：D-064 改了全域預設行為（未設模型不送請求），與其平行的 PR 新增的測試以舊行為撰寫，各自 CI 綠、合入後交集才紅；`common::with_mock_env` 不設模型，依賴它的測試全部受影響。
- **教訓**：改全域預設的 PR 合入後，平行 PR 須 merge main 重跑 CI 再合；新測試啟動 ommd 一律顯式設 `OMMD_MODEL`（含 pty 互動路徑的 envs 清單），不依賴隱含預設。

## 2026-12-20 swe-20262020
- **結果**：追加退回：「D-057（#476，66cfb62ee）新增的 `d057_print_permission_mode.rs` 也撞上 D-064 的語意衝突（未設模型就不送請求），4 個測試全部 FAIL」。
- **根因**：前一輪只修 CI run 當時列出的測試；D-057 在 PR #513 開立後才合入 main，帶進新的未設模型測試，分支未含它。
- **教訓**：修「全域行為改動造成的測試失敗」時，重推前先 merge main 並以 `rg -L OMMD_MODEL` 類方式掃描所有啟動 ommd 的整合測試，不只修失敗清單上的檔案。
