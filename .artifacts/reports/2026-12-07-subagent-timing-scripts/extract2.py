import json, glob
u_out = open('/tmp/zcode-bash-NMZxeU/timing/usage.jsonl','w')
bash_out = open('/tmp/zcode-bash-NMZxeU/timing/bash.jsonl','w')
for f in sorted(glob.glob('/home/viktoria/.zcode/cli/log/zcode-2026-12-0*.jsonl')):
    with open(f) as fh:
        for line in fh:
            if '"sessionId"' not in line: continue
            try: d = json.loads(line)
            except: continue
            ev = d.get('event',''); ts = d.get('timestamp','')
            sid = d.get('sessionId'); c = d.get('context') or {}
            if ev == 'model.response.diagnostics':
                u_out.write(json.dumps({'ts':ts,'sid':sid,'qs':c.get('querySource'),
                    'inp':c.get('usageInputTokens'),'out':c.get('usageOutputTokens'),
                    'cr':c.get('usageCacheReadTokens'),'cw':c.get('usageCacheWriteTokens'),
                    'turns':c.get('turnNumber')})+'\n')
            elif ev in ('tool.bash.process.started','tool.bash.process.exited'):
                bash_out.write(json.dumps({'ts':ts,'ev':ev,'sid':sid,'toolCallId':d.get('toolCallId'),
                    'dur':d.get('durationMs'),'cmd':str(c.get('command'))[:160]})+'\n')
u_out.close(); bash_out.close()
print('ok')
