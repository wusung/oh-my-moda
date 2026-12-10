**Task ID:** REFAC-freeze
**From:** coordinator（wD:p12）
**To:** lead（副本 pm）
**Background:** 使用者 2026-12-10 裁決：大檔拆模組化（含檔內測試外移），由 coordinator 直接執行，不派 moda swe。依據：2026-12-04 起 main.rs 被 87 個 commit 修改、93 個衝突相關 commit；#43 解衝突時刪掉 1046 行。
**凍結（即日起至 REFAC 系列 PR 全部合入，coordinator 另行通知解除）：** 不派會修改下列檔案的新工作：
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs、agent.rs
- oh-my-moda/crates/oh-my-moda-config/src/settings.rs
**順序：** REFAC-001 檔內測試外移 → REFAC-002 main.rs 拆分（args／commands/*／editor／interactive／tools）→ REFAC-003 loop_.rs、settings.rs 依職責拆分。每張都是純搬移、不改行為，走 merge-guard／CI／review。
**對既有 PR：** #30、#34、#36、#37 已 review-fail（三張衝突），不等它們；重做時以拆分後的 main 為基底，從 main 開新分支只重做該需求的改動。
**之後的規範（REFAC-002 合入時寫入 roles.md 並加 CI 檢查）：** 新子命令＝新增 commands/<名>.rs；src/ 不再新增檔內測試區塊；main.rs ≤400 行、其他 .rs ≤1500 行。
**Steps：** 照凍結執行；SA-062 重做、SA-204 殘留清理、display_welcome_screen 刪除等改到上列檔案的工作延到 REFAC-002 合入後派。

## Reply
