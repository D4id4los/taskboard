import json, collections, datetime
def T(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
sess = json.load(open('/tmp/zcode-bash-NMZxeU/timing/sessions.json'))
by_sid = {s['sid']: s for s in sess}
usage = collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/usage.jsonl'):
    d=json.loads(l); usage[d['sid']].append(d)
bash = collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/bash.jsonl'):
    d=json.loads(l); bash[d['sid']].append(d)

# pair started/exited for durations
def bash_durations(sid):
    started={}
    durs=[]
    for b in sorted(bash.get(sid,[]), key=lambda x:x['ts']):
        if b['ev']=='tool.bash.process.started': started[b.get('toolCallId')]=b
        else:
            s=started.pop(b.get('toolCallId'),None)
            dur=b.get('dur') or 0
            durs.append((dur, b.get('cmd') or (s or {}).get('cmd',''), b['ts']))
    return durs

import statistics
top = sorted(sess, key=lambda s:-s['wall'])[:28]
print(f"{'sid':<46}{'wall_h':>7}{'mod_h':>6}{'cmd_h':>6}{'idle_h':>7}{'nreq':>6}{'nCmd':>6}{'cmdP90s':>8}")
tot={'wall':0,'mod':0,'cmd':0,'idle':0}
for s in top:
    sid=s['sid']
    durs = bash_durations(sid)
    cmd_s = sum(d[0] for d in durs)/1000
    idle = s['gap_s'] - cmd_s  # gap = wall-model; idle = gap minus command time
    print(f"{sid[:45]:<46}{s['wall']/3600:7.2f}{s['model_s']/3600:6.2f}{cmd_s/3600:6.2f}{idle/3600:7.2f}{s['nreq']:6}{len(durs):6}{(sorted(d[0] for d in durs)[-max(1,len(durs)//10)]/1000 if durs else 0):8.0f}")
    tot['wall']+=s['wall']; tot['mod']+=s['model_s']; tot['cmd']+=cmd_s; tot['idle']+=idle
print('TOP28 totals (h):', {k:round(v/3600,1) for k,v in tot.items()})
# aggregate all subagents
sub=[s for s in sess if 'subagent' in s['sid']]
tw=sum(s['wall'] for s in sub); tm=sum(s['model_s'] for s in sub)
print(f"all {len(sub)} subagents: wall {tw/3600:.1f}h model {tm/3600:.1f}h")
# usage stats for top session examples
for s in top[:5]:
    u=usage.get(s['sid'],[])
    if u:
        ins=[x['inp'] or 0 for x in u]
        outs=[x['out'] or 0 for x in u]
        print(s['sid'][:40], 'nDiag',len(u),'in min/med/max', min(ins), sorted(ins)[len(ins)//2], max(ins), 'out med', sorted(outs)[len(outs)//2])
