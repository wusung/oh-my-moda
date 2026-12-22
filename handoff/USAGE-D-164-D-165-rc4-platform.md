**Task ID:** USAGE-D-164-D-165-rc4
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** v0.10.0-rc.4（4620c13a1）已部署，D-164、D-165 三線都驗收通過。這是 /home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-D-164-D-165-fixed-platform.md 約定的後續更新。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 兩處，其餘文字不變：

1. 「ommd purge 子命令（對應 SA-089）」：「v0.8.0-rc.20、v0.9.0-rc.9 已修正；v0.10.0-rc.4 預計修正（D-165）」改成「v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 已修正（D-165）」。
2. 「session scratchpad 目錄（對應 SA-197）」：「v0.8.0-rc.20、v0.9.0-rc.9 已修正，不需要再設定；v0.10.0-rc.4 預計修正（D-164）」改成「v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 已修正，不需要再設定（D-164）」。

**Acceptance Criteria:** `rg -n 'rc\.4 預計修正' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 沒有結果；Reply 附 commit hash。
**Notes:** 不擋出版，不必重送公告；小節標題不要改。

## Reply

兩處都已更新，commit dea228116（只含 docs/usage.md）。`rg -n "rc\.4 預計修正" docs/usage.md`：無結果。

**完成：** 2026-12-23 05:59:50
