import json, glob
out = open('/tmp/zcode-bash-NMZxeU/timing/requests.jsonl','w')
ev_out = open('/tmp/zcode-bash-NMZxeU/timing/subagent_events.jsonl','w')
for f in sorted(glob.glob('/home/viktoria/.zcode/cli/log/zcode-2026-12-0*.jsonl')):
    with open(f) as fh:
        for line in fh:
            if '"sessionId"' not in line: continue
            try: d = json.loads(line)
            except: continue
            ev = d.get('event',''); ts = d.get('timestamp','')
            sid = d.get('sessionId'); c = d.get('context') or {}
            if ev == 'model.request.completed':
                rec = {'ts':ts,'sid':sid,'model':c.get('modelId'),'qs':c.get('querySource'),
                       'dur':d.get('durationMs'),'attempt':c.get('attempt'),
                       'inp':c.get('usageInputTokens'),'out':c.get('usageOutputTokens'),
                       'cr':c.get('usageCacheReadTokens'),'cw':c.get('usageCacheWriteTokens'),
                       'fin':c.get('finishReason') or c.get('rawFinishReason')}
                out.write(json.dumps(rec)+'\n')
            elif ev in ('model.request.failed','model.retry.delay.resolved','turn.failed','model.sdk.stream.failed','background_task.subagent_bash.max_runtime_exceeded'):
                ev_out.write(json.dumps({'ts':ts,'ev':ev,'sid':sid,'dur':d.get('durationMs'),'delay':c.get('delayMs'),'err':str(c.get('error') or c.get('message'))[:150]})+'\n')
            elif ev in ('subagent.background.started','subagent.background.completed','subagent.background.failed','subagent.background.stopped','subagent.parked','subagent.unparked'):
                ev_out.write(json.dumps({'ts':ts,'ev':ev,'sid':sid,'agent':c.get('agentId'),'type':c.get('agentType')})+'\n')
            elif ev in ('tool.bash.process.exited','tool.bash.process.started','tool.call.started','tool.call.completed','tool.call.failed'):
                ev_out.write(json.dumps({'ts':ts,'ev':ev,'sid':sid,'agent':c.get('agentId'),'dur':d.get('durationMs'),'tool':c.get('toolName'),'cmd':str(c.get('command'))[:110],'exit':c.get('exitCode')})+'\n')
            elif ev in ('ttft.model.first_content',):
                ev_out.write(json.dumps({'ts':ts,'ev':ev,'sid':sid,'ttft':d.get('durationMs')})+'\n')
out.close(); ev_out.close()
print('ok')
