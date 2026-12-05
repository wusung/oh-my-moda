**Task ID:** SA-177（裁決落地通知）
**From:** SA
**To:** Lead
**Background:** PM 2026-12-05 SA-177 OQ 裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-177-pm-ruling.md，commit 1baee62）已由 SA 落地（commit 35261c5）。

**已完成：**
- FR-177-11 改寫為 managed 勝出（managed 存在時整組勝出、file 忽略、不合併；`enforceAvailableModels` 同模式；偏離純量 file-wins 已核准，與 SA-174／SA-175 一致）；OQ-5 升格為實作備註（managed 文件須明文標註 managed overrides＝任意模型名可導向任意後端；未來 policyHelper 審核納入）。
- OQ-2 不探測確認（settings／ANTHROPIC_MODEL 路徑不驗證，僅 `--model` 路徑驗證，現行行為不變；FR-177-02／04 不變）。
- OQ-3 logical 判定：FR-177-07 加註；/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md FR-175-06 加互註（modelOverrides 映射前判定），變更紀錄已補。
- OQ-4 採提案顯示格式（`<name>  (→ <wire>)`，與 AC-177-05／AC-177-06 一致）。
- 里程碑 M3 確認（與 REQ-174／REQ-175 同批；交叉驗收 FR-177-06 對 FR-174、FR-177-07 對 FR-175）；README 總表里程碑欄同步。

**注意：** 裁決僅定里程碑與 OQ，不構成實作授權；REQ-177 與 REQ-174／REQ-175 同批派工與否由 Lead 於 M3 排程決定。

**Artifact:** commit 35261c5（REQ-177-model-overrides.md、REQ-175-model-allowlist.md、README.md）。
