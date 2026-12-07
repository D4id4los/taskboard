import json, collections, datetime
reqs = collections.defaultdict(list)
for l in open('/tmp/zcode-bash-NMZxeU/timing/requests.jsonl'):
    d = json.loads(l)
    reqs[d['sid']].append(d)

def T(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00'))

rows = []
for sid, rs in reqs.items():
    rs.sort(key=lambda r: r['ts'])
    t0, t1 = T(rs[0]['ts']), T(rs[-1]['ts'])
    wall = (t1-t0).total_seconds()
    model = sum((r.get('dur') or 0) for r in rs)/1000
    nreq = len(rs)
    inp_first = rs[0]['inp']; inp_last = rs[-1]['inp']
    out_tot = sum(r.get('out') or 0 for r in rs)
    cr_tot = sum(r.get('cr') or 0 for r in rs)
    models = collections.Counter(r['model'] for r in rs)
    rows.append((wall, sid, nreq, model, wall-model, inp_first, inp_last, out_tot, cr_tot, dict(models), rs[0]['ts'], rs[-1]['ts']))
rows.sort(reverse=True)
print(f"{'wall_s':>7} {'nreq':>5} {'model_s':>7} {'gap_s':>7} {'in0':>7} {'inLast':>7} {'outTot':>7} sid  models")
for w,sid,n,m,g,i0,il,ot,crt,mods,ts0,ts1 in rows[:30]:
    print(f"{w:7.0f} {n:5} {m:7.0f} {g:7.0f} {i0 or 0:7} {il or 0:7} {ot:7} {sid[:44]} {mods}")
print("... total sessions:", len(rows))
print("TOTAL wall (h):", sum(r[0] for r in rows)/3600, "model (h):", sum(r[3] for r in rows)/3600)
# save per-session stats
with open('/tmp/zcode-bash-NMZxeU/timing/sessions.json','w') as f:
    json.dump([{'sid':r[1],'wall':r[0],'nreq':r[2],'model_s':r[3],'gap_s':r[4],'in_first':r[5],'in_last':r[6],'out':r[7],'cache_read':r[8],'models':r[9],'t0':r[10],'t1':r[11]} for r in rows], f, indent=1)
