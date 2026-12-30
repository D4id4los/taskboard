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
| http | qwen/qwen3-coder-30b | plain | ok | 200 | yes | prompt_tokens=12, completion_tokens=5, total_tokens=17 | 0.000 |   |
| http | qwen/qwen3-coder-30b | json_object | ok | 200 | yes | (usage absent) | 0.000 |   |
| http | qwen/qwen3-coder-30b | json_schema | failed | 500 | (n/a) | (n/a) | 0.000 | http_5xx |
| http | qwen/qwen3-coder-30b | tool_call | ok | 200 | no | (usage absent) | 0.000 |   |
| opencode | lmstudio/qwen/qwen3-coder-30b | json_prompt | ok | 0 | yes | prompt_tokens=16, completion_tokens=5, total_tokens=21 | 0.000 |   |

Verified rungs: 4 of 5 rows.

## Appendix — the exact requests (HTTP bodies, runner argv)

### http / qwen/qwen3-coder-30b / plain

```json
{"model": "qwen/qwen3-coder-30b", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}]}
```

### http / qwen/qwen3-coder-30b / json_object

```json
{"model": "qwen/qwen3-coder-30b", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "response_format": {"type": "json_object"}}
```

### http / qwen/qwen3-coder-30b / json_schema

```json
{"model": "qwen/qwen3-coder-30b", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "response_format": {"type": "json_schema", "json_schema": {"name": "probe", "schema": {"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"], "additionalProperties": false}}}}
```

### http / qwen/qwen3-coder-30b / tool_call

```json
{"model": "qwen/qwen3-coder-30b", "messages": [{"role": "user", "content": "Reply with exactly the JSON object {\"answer\": \"ok\"}"}], "tools": [{"type": "function", "function": {"name": "record_answer", "description": "Record the answer.", "parameters": {"type": "object", "properties": {"answer": {"type": "string"}}, "required": ["answer"]}}}], "tool_choice": {"type": "function", "function": {"name": "record_answer"}}}
```

### opencode / lmstudio/qwen/qwen3-coder-30b / json_prompt

```json
["opencode", "run", "--format", "json", "--model", "lmstudio/qwen/qwen3-coder-30b", "Reply with exactly {\"ok\": true}"]
```
