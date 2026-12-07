import json, datetime, collections
def T(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))
reqs=collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/requests.jsonl'):
    d=json.loads(l); reqs[d['sid']].append(d)
sess=json.load(open('/tmp/zcode-bash-NMZxeU/timing/sessions.json'))
bash=collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/bash.jsonl'):
    d=json.loads(l); bash[d['sid']].append(d)
rows=[]
for s in sess:
    rs=sorted(reqs[s['sid']], key=lambda r:r['ts'])
    # active wall: sum of request spans + trimmed gaps
    events=[(T(r['ts']), (r.get('dur') or 0)/1000) for r in rs]
    # merge: model time covered; gaps between consecutive requests beyond model dur counted if < 1800s
    bts=sorted([(T(b['ts']), b.get('dur') or 0) for b in bash[s['sid']] if b['ev']=='tool.bash.process.exited'])
    t0=events[0][0]; t1=events[-1][0]
    # compute union of "activity intervals": request [ts, ts+dur] and command [ts-dur, ts]
    ivs=[(t, t+datetime.timedelta(seconds=d)) for t,d in events]
    ivs+= [(t-datetime.timedelta(seconds=d/1000), t) for t,d in bts if d>0]
    ivs.sort()
    merged=[]
    for a,b in ivs:
        if merged and a<=merged[-1][1]: merged[-1][1]=max(merged[-1][1],b)
        else: merged.append([a,b])
    act=sum((b-a).total_seconds() for a,b in merged)
    # long gaps between activity
    gaps=[]
    for i in range(1,len(merged)):
        g=(merged[i][0]-merged[i-1][1]).total_seconds()
        if g>60: gaps.append(g)
    rows.append((act, s['wall'], sum(gaps), s['sid'], len([g for g in gaps if g>1800]), s['nreq'], s['model_s']))
rows.sort(reverse=True)
print(f"{'act_h':>6}{'wall_h':>7}{'gapTot_h':>8} {'>30mGaps':>8}{'nreq':>6}{'mod_h':>6}  sid")
for a,w,g,sid,n30,nr,m in rows[:25]:
    print(f"{a/3600:6.2f}{w/3600:7.2f}{g/3600:8.2f}{n30:8}{nr:6}{m/3600:6.2f}  {sid[:48]}")
tot=sum(r[0] for r in rows); wg=sum(r[2] for r in rows)
print('all sessions active total h:', round(tot/3600,1), 'long-gap total h:', round(wg/3600,1))
json.dump([{'sid':r[3],'active':r[0],'wall':r[1],'gaps':r[2],'g30':r[4],'nreq':r[5],'model':r[6]} for r in rows], open('/tmp/zcode-bash-NMZxeU/timing/active.json','w'), indent=1)
