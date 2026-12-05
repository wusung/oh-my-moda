**Task ID:** SA-120-OTEL-ASSISTANT-RESPONSE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found uncovered changelog items (2.1.332, 2026-11-25): an OpenTelemetry `assistant_response` event for text Claude sends via SendUserMessage when response logging is on; and `tool_input` now showing only the length of such text unless `OTEL_LOG_ASSISTANT_RESPONSES=1`. No existing REQ covers response-logging telemetry. Related 2.1.329 Code Mode OTel support is already covered by REQ-114 (FR-114-11).
**Scope:** Add the new REQ-120-otel-assistant-response.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-120-otel-assistant-response.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-120-otel-assistant-response.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim lines quoted in the REQ. Event schema, Cowork parity, and flag-family details are listed as open questions, not invented. Desktop-only `service.name` change explicitly out of scope. Suggested milestone M3 (depends on OTel infrastructure existing in oh-my-moda).
