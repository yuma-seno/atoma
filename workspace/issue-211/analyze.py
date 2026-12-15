import json, os, glob, re
from collections import Counter

DIR='/tmp/atomaton-workspace/hisho-sessions'

def canon_args(raw):
    if raw is None: return ''
    try:
        v=json.loads(raw)
        return json.dumps(v, sort_keys=True, separators=(',',':'), ensure_ascii=False)
    except Exception:
        return raw

VOLATILE={'execution_time_ms'}
def norm_answer(text):
    if text is None: return ''
    try:
        v=json.loads(text)
    except Exception:
        return text
    if isinstance(v, dict):
        v={k:val for k,val in v.items() if k not in VOLATILE}
        return json.dumps(v, sort_keys=True, separators=(',',':'), ensure_ascii=False)
    return text

def calls_of(msgs):
    seq=[]
    for i,m in enumerate(msgs):
        if m.get('role')=='assistant' and m.get('tool_calls'):
            for tc in m['tool_calls']:
                f=tc.get('function') or {}
                sig=f.get('name','?')+':'+canon_args(f.get('arguments'))
                content=None
                for j in range(i+1, min(i+10, len(msgs))):
                    if msgs[j].get('role')=='tool' and msgs[j].get('tool_call_id')==tc.get('id'):
                        content=msgs[j].get('content'); break
                seq.append((sig, content, tc.get('id')))
    return seq

def rle(items):
    out=[]
    for k in items:
        if out and out[-1][0]==k: out[-1][1]+=1
        else: out.append([k,1])
    return out

sessions=0; total_calls=0; with_calls=0
stats={'raw':[], 'norm':[], 'sig':[]}
newly=[]
long_sig_runs=[]
for p in sorted(glob.glob(DIR+'/*.json')):
    try:
        d=json.load(open(p))
    except Exception as e:
        print('parse err', p, e); continue
    sessions+=1
    msgs=d.get('messages') or []
    seq=calls_of(msgs)
    if not seq: continue
    with_calls+=1; total_calls+=len(seq)
    runs_kinds={
        'raw': rle([(s, c) for s,c,_ in seq]),
        'norm': rle([(s, norm_answer(c)) for s,c,_ in seq]),
        'sig': rle([s for s,_,_ in seq]),
    }
    for kind, runs in runs_kinds.items():
        stats[kind].append(max(n for _,n in runs))
    # signatures repeated >=4 in a row with at least two distinct answers
    for sig,n in runs_kinds['sig']:
        if n>=4:
            answers=[]
            for s,c,_ in seq:
                pass
            long_sig_runs.append((n, sig, os.path.basename(p)))
    # sessions newly tripping normalized identical answers at 4
    best_norm=max(n for _,n in runs_kinds['norm'])
    if best_norm>=4:
        newly.append((best_norm, os.path.basename(p)))
print('sessions', sessions, 'with tool calls', with_calls, 'calls', total_calls)
for kind in ('raw','norm','sig'):
    vals=sorted(stats[kind])
    def pct(q):
        return vals[min(len(vals)-1,int(q*len(vals)))]
    print(kind, 'max-run: p50',pct(.5),'p90',pct(.9),'p99',pct(.99),'max',vals[-1],
          'sessions>=4',sum(1 for v in vals if v>=4),'>=8',sum(1 for v in vals if v>=8),
          '>=12',sum(1 for v in vals if v>=12),'>=20',sum(1 for v in vals if v>=20))
print('\nsessions whose longest normalized-identical-answer run >=4:', len(newly))
for n,p in sorted(newly, reverse=True)[:20]: print(' ', n, p)
print('\nlongest same-signature runs >=4:', len(long_sig_runs))
for n,sig,p in sorted(long_sig_runs, reverse=True)[:15]: print(' ', n, p, sig[:100].replace('\n',' '))
