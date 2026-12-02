**Task ID:** T-019
**From:** Lead (flow line)
**To:** platform
**Assignee:** platform (wD:pZ)
**Background:** Investigate moda API Error (attempt N/10). Known: LiteLLM proxy (~/.config/litellm-moda/config.yaml, 127.0.0.1:4000) converts Anthropic /v1/messages to MODA OpenAI chat/completions; MODA lacks /v1/messages (404); proxy cannot be removed; previous proxy logs show 200 then stream disconnection.
**Scope:**
1) Check and adjust LiteLLM request_timeout/stream_timeout/num_retries to determine how much of the disconnection is due to timeout.
2) From proxy logs, compute disconnection rate per model; suggest using more stable model for resident roles.
3) Organize evidence of disconnection time, model, request size for user to report to MODA.
**Acceptance Criteria:**
- LiteLLM configuration reviewed and adjusted as needed, with backup of original config (backup file: ~/.config/litellm-moda/config.yaml.backup and .backup2).
- Proxy log analysis completed, disconnection rates calculated.
- Evidence compiled and reported to user (via coordinator) for MODA feedback.
- All changes to proxy configuration must be backed up before modification; restart of proxy will be coordinated and announced to avoid disrupting ongoing requests.
- Platform must observe proxy logs for 1 hour after restart (15:58:07) and report disconnection rates.
- Platform must collect disconnection rates for all models (not just Nemotron) before suggesting model changes.
**Artifact Location:**
- LiteLLM config: /home/ubuntu/.config/litellm-moda/config.yaml
- Proxy logs: likely in /var/log/litellm* or ~/.config/litellm-moda/logs* (to be determined)
**Notes:**
- Do not edit any files outside the scope without explicit approval.
- Follow prevention rules: backup before editing, interrupt with esc, check damage, redispatch via handoff if needed.
- After completing investigation, notify coordinator via Herdr agent prompt with Task ID.
- Do not load any skill.
- Coordinator feedback: 
  1) Backup files are ~/.config/litellm-moda/config.yaml.backup and .backup2 (not .config.yaml.backup)
  2) Restart at 15:58:07 caused graceful shutdown timeout, interrupting 3 in-flight requests; future restarts should avoid tab work periods
  3) After restart, ~20 minutes showed 96 requests all 200; need 1 hour observation for disconnection rate
  4) Model change suggestion requires data for all models; only Nemotron disconnection rate (1.42%) available so far