import os, glob, json, datetime, collections, re
def mtime(p): return datetime.datetime.fromtimestamp(os.path.getmtime(p), datetime.timezone.utc)
cats = {'clippy':'clippy','nextest':'nextest','cargo test':'cargo test','llvm-cov':'llvm-cov','mutants':'mutants','cargo build':'cargo build','cargo fmt':'fmt','cargo deny':'deny','gh pr':'gh-pr','gh issue':'gh-issue','sleep':'sleep','--watch':'watch','run-quality-gates':'gate-suite','memory-gate':'gate-wrap','worktree':'worktree','git worktree':'worktree'}
res={}
for d in sorted(glob.glob('/tmp/zcode-bash-NMZxeU/sess_subagent_agent_*/')):
    sid=os.path.basename(d.rstrip('/')).replace('sess_subagent_agent_','')
    files=sorted(glob.glob(d+'call_*-stdout.log'), key=mtime)
    if not files: continue
    calls=[]
    prev=None
    for f in files:
        t=mtime(f)
        dur=(t-prev).total_seconds() if prev else 0
        prev=t
        head=open(f, errors='replace').read(3000)
        body=open(f, errors='replace').read()
        cat=[v for k,v in cats.items() if k in body[:400]]
        calls.append({'file':os.path.basename(f),'t':t.isoformat(),'dur':dur,'cat':cat,'size':os.path.getsize(f)})
    res[sid]=calls
json.dump({k:[{**c,'t':c['t']} for c in v] for k,v in res.items()}, open('/tmp/zcode-bash-NMZxeU/timing/dircalls.json','w'), indent=0, default=str)
# aggregate
tot=collections.Counter(); sumd=collections.Counter(); n=0
long_cmds=[]
for sid,calls in res.items():
    for c in calls:
        n+=1
        k=' '.join(c['cat']) or 'other'
        tot[k]+=1; sumd[k]+=c['dur']
        if c['dur']>180: long_cmds.append((c['dur'],sid[:20],k))
print('total calls:',n)
for k in sorted(sumd,key=lambda x:-sumd[x])[:15]:
    print(f"{k:20} n={tot[k]:5} sum={sumd[k]/3600:7.2f}h avg={sumd[k]/max(tot[k],1):6.0f}s")
print('=== >3min cmds:', len(long_cmds), 'sum h:', round(sum(x[0] for x in long_cmds)/3600,1))
for x in sorted(long_cmds, reverse=True)[:15]: print(f"{x[0]:7.0f}s {x[1]} {x[2]}")
