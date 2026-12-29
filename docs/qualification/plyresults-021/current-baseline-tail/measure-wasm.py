import subprocess,os,json,random,statistics,pathlib,sys,hashlib
D=pathlib.Path(sys.argv[1]);op=sys.argv[2];ROOT=pathlib.Path(sys.argv[3]).resolve()
mods=[D/'baseline/package/pkg/node.js', D/'baseline/package/pkg/node.js', ROOT/'pkg/node.js']
rng=random.Random(314021)
for warmups,reps,blocks in [(12,15,14),(40,60,21)]:
 raw=[[],[],[]];expected=None
 for rnd in range(blocks):
  order=[0,1,2];rng.shuffle(order)
  for k in order:
   env=os.environ.copy();env['PLYRESULTS_QUAL_WARMUPS']=str(warmups);env['PLYRESULTS_QUAL_MODULE']=mods[k].resolve().as_uri()
   x=json.loads(subprocess.check_output(['node',str(ROOT/'qualification/node/bench.mjs'),op,str(D/'synthetic/standings-41.xlsx'),str(reps)],env=env))
   v=x.pop('value')
   if expected is None:expected=v
   assert v==expected
   raw[k].append(x)
 def summary(rows):
  arr=sorted(v for row in rows for v in row['timings_ns'])
  return dict(median_ms=statistics.median(arr)/1e6,p95_ms=arr[(95*len(arr)+99)//100-1]/1e6,init_ms=statistics.median(row['init_ms'] for row in rows),per_block_median=[statistics.median(r['timings_ns'])/1e6 for r in rows])
 s=[summary(rows) for rows in raw]
 out=dict(warmups=warmups,reps=reps,blocks=blocks,output_sha256=hashlib.sha256(json.dumps(expected,sort_keys=True,separators=(',',':')).encode()).hexdigest(),summary=s,raw=raw)
 (D/f'receipt-{op}-{warmups}-{reps}.json').write_text(json.dumps(out,indent=2))
 print(json.dumps({k:v for k,v in out.items() if k!='raw'}),flush=True)
