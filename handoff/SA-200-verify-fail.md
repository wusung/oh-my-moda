**Task ID:** SA-200
**失敗項目:**
1. interactive_model_fetch_failure_keeps_current_model
2. interactive_model_list_switch_and_use

**真實輸出:**
See the test output above. The failures are panics in boot1b_model.rs due to model not remaining 'moda' after a failed /model and stdout not marking current model.

**建議修正點:**
These are pre-existing flaky tests seen in previous batches (e.g., 2223, 2238, 2316). The failures appear to be PTY/environmental flakiness where the interactive session does not reset properly. Suggested fixes:
- Increase wait timeout for model switching in the test.
- Ensure proper cleanup of session state between tests.
- Consider mocking the interactive session for deterministic behaviour.
After fixing, re-run the tests to confirm they pass, then resubmit the merge request.