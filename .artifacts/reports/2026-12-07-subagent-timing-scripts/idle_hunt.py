import json, datetime, collections
def T(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
evs=collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/subagent_events.jsonl'):
    d=json.loads(l); evs[d['sid'] if d.get('sid') else d.get('agent')].append(d)
bigs=['sess_subagent_agent_1aa75e4d-1139-414f-b4d0-2c5c1ac10644','sess_subagent_agent_24dd0a02-66e5-41dd-9330-a326f8144a74']
for b in bigs:
    es=sorted(evs[b], key=lambda e:e['ts'])
    # find gaps > 20min between consecutive events, show context
    print('====',b, len(es))
    prev=None
    for e in es:
        t=T(e['ts'])
        if prev and (t-prev).total_seconds()>1200:
            print(f"  GAP {(t-prev).total_seconds()/3600:.1f}h after {prevE.get('ev')} {str(prevE.get('cmd'))[:80]} before {e.get('ev')} {str(e.get('cmd'))[:80]}")
        prev=t; prevE=e
