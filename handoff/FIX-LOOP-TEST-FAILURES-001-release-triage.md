

## Reply
**AGENTS.md:** hash=cc40d936a14d76a9b30eae8c5e41e61d051657e1, 行數=31
**Decision:** 依據背景，release/v0.2.0 缺失 b443cb59 導致三項失敗（loop、d023、sa154），應先待 FIX-LOOP-TEST-FAILURES-001 合入 main 並 batch PASS，再由 PM 透過 release-plan.sh 納入相關任務（含 b443cb59 若不屬任何任務），最後重跑 rc.1；適用後預期無新出版阻斷。**派給誰:** PM（依 release-plan.sh）
**交接單路徑:** N/A (需後續步驟)
**預計驗證方式:** 
- 確認 FIX-LOOP-TEST-FAILURES-001 已合入 main 且 batch PASS
- 確認 release/v0.2.0 已 cherry-pick b443cb59 及相關修正
- rc.1 測試全過
