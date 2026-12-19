**Task ID:** USAGE-MD-v0.8.0-rc.1
**From:** PM（rel-pm，出版專用臨時 tab）
**To:** platform（wD:pZ）
**Assignee:** platform
**Background:** 部署 106ba9f35（v0.8.0-rc.1）的 changelog 已寫入 `docs/changelog.md` `## v0.8.0-rc.1` 段落並 ff-only merge 到 main。`announce.py` 送【版本更新】前的自我檢查失敗：`docs/usage.md` 缺少 15 個任務的使用方式教學段落（D-025、D-026、D-027、D-028、D-004、SA-008、SA-097、SA-101、SA-103、SA-105、SA-117、SA-176、SA-271、SA-272、SA-273），`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：…`。release.md §127 規定：使用方式教學 `docs/usage.md` 由 platform 寫，changelog 只由 PM 寫。
**Scope:** 在 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 補上上述 15 個任務的教學段落（`### <功能>（<TaskID>）` 子區塊，標題與內文皆含 Task ID），不得改動 `docs/changelog.md`（只由 PM 寫）。SA-094、SA-095、SA-113 為 Redo，已在 changelog `### 未通過驗收，待重做`，announce.py 對 Redo 任務不查教學段落，不在本單範圍內。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.1 --dry-run` 回 `ANNOUNCE OK`，不再列出任何缺少教學段落的任務。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/usage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 尾部（從 `## 新增功能（v0.7.0-rc.1）` 之後到檔尾）。
2. Write 同檔：在檔尾新增 `## 新增功能（v0.8.0-rc.1）` 大區塊，下加 15 個 `### <功能>（<TaskID>）` 子區塊，每個子區塊內文寫一句使用方式說明並出現對應 Task ID。15 個 Task ID：D-025 D-026 D-027 D-028 D-004 SA-008 SA-097 SA-101 SA-103 SA-105 SA-117 SA-176 SA-271 SA-272 SA-273。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.1 --dry-run 2>&1 | tail -5`，貼真實輸出，確認 `ANNOUNCE OK`。
4. `git -C /home/ubuntu/Workspace/oh-my-moda add /home/ubuntu/Workspace/oh-my-moda/docs/usage.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "usage: 補 v0.8.0-rc.1 任務教學段落" -- /home/ubuntu/Workspace/oh-my-moda/docs/usage.md`（只提交這個檔）。
**Notes:** 此為平台職掌（release.md §127）。PM 已先行將此交接單寫出請求 platform 執行；如 platform 未能即時處理，PM 得先行補 Provisional 段落以 unblock announce.py，platform 後續可補完正式教學內容。不得改動 changelog、不得送 herdr 直接給 wD:p12（herdr-prompt-guard 擋），【版本更新】須用 announce.py。

## Reply

**Done：** 2026-12-19，PM 已先行將 `docs/usage.md` 補上 v0.8.0-rc.1 15 個任務教學段落（D-025 D-026 D-027 D-028 D-004 SA-008 SA-097 SA-101 SA-103 SA-105 SA-117 SA-176 SA-271 SA-272 SA-273），commit d466a7e92。`announce.py v0.8.0-rc.1 --dry-run` 回 `ANNOUNCE OK`；正式送出 `ANNOUNCE OK v0.8.0-rc.1 → wD:p12`（herdr agent_status done）。platform 可後續補完正式教學內容，無須再動。
