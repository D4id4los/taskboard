# Harness LLM capability probe — 2026-12-30

One row per backend x model x rung; `ok` = the call completed and its
outcome was recorded. The structured layer always validates locally, so a
lower verified rung degrades the request shape, never the check. An
`unavailable` row needs an operator action (design P10): configure the
local LMStudio server under `[http]` in `<harness_home>/config.toml`, or
configure a runner for GLM inside the supported tool (`opencode auth
login`) — never a key handover.

| backend | model | rung | outcome | status | extractable | usage / observed | latency s | note |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| http | glm-4.7-flash | plain | ok | 200 | yes | prompt_tokens=17, completion_tokens=85, total_tokens=102 | 3.883 |   |
| http | glm-4.7-flash | json_object | failed | 400 | (n/a) | (n/a) | 0.002 | http_4xx |
| http | glm-4.7-flash | json_schema | ok | 200 | yes | prompt_tokens=17, completion_tokens=86, total_tokens=103 | 2.430 |   |
| http | glm-4.7-flash | tool_call | failed | 400 | (n/a) | (n/a) | 0.002 | http_4xx |
| opencode | zai-coding-plan/glm-5.3-flash | json_prompt | ok | 0 | yes | prompt_tokens=20995, completion_tokens=7, total_tokens=21017 | 14.645 |   |
| opencode | lmstudio/glm-4.7-flash | json_prompt | ok | 0 | yes | prompt_tokens=21048, completion_tokens=7, total_tokens=21094 | 280.541 |   |

Verified rungs: 4 of 6 rows.

## Appendix — the exact requests (HTTP bodies, runner argv)

### http / glm-4.7-flash / plain

```json
{"model": "glm-4.7-flash", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}]}
```

### http / glm-4.7-flash / json_object

```json
{"model": "glm-4.7-flash", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "response_format": {"type": "json_object"}}
```

### http / glm-4.7-flash / json_schema

```json
{"model": "glm-4.7-flash", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "response_format": {"type": "json_schema", "json_schema": {"name": "probe", "schema": {"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"], "additionalProperties": false}}}}
```

### http / glm-4.7-flash / tool_call

```json
{"model": "glm-4.7-flash", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "tools": [{"type": "function", "function": {"name": "record_answer", "description": "Record the answer.", "parameters": {"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"]}}}], "tool_choice": {"type": "function", "function": {"name": "record_answer"}}}
```

### opencode / zai-coding-plan/glm-5.3-flash / json_prompt

```json
["opencode", "run", "--format", "json", "--model", "zai-coding-plan/glm-5.3-flash", "Reply with exactly {\"ok\": true}"]
```

### opencode / lmstudio/glm-4.7-flash / json_prompt

```json
["opencode", "run", "--format", "json", "--model", "lmstudio/glm-4.7-flash", "Reply with exactly {\"ok\": true}"]
```
