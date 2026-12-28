#!/usr/bin/env python3
"""Paired release/candidate native benchmark with exact outputs."""
from pathlib import Path
import argparse,json,random,statistics,subprocess,hashlib,time
p=argparse.ArgumentParser();p.add_argument('--baseline',required=True);p.add_argument('--candidate',required=True);p.add_argument('--synthetic',type=Path,required=True);p.add_argument('--private',type=Path);p.add_argument('--report',type=Path,required=True);p.add_argument('--with-calamine',action='store_true');a=p.parse_args()
rng=random.Random(7194)
cases=[(f'{n}rows-{op}',a.synthetic/f'standings-{n}.xlsx',op) for n in (41,500,5000) for op in ('decode','standings')]
if a.private:
 cases.extend((f'official-{op}',a.private/f'view-{art}.xlsx',op) for art,op in enumerate(('starting_list','standings','individual_pairings')))
report=[]
for label,path,op in cases:
 raw={'baseline':[],'candidate':[]};expected=None
 if op=='decode' and a.with_calamine:raw['calamine']=[]
 for rnd in range(7):
  order=list(raw);rng.shuffle(order)
  for name in order:
   t=time.perf_counter_ns()
   data=json.loads(subprocess.check_output([(a.baseline if name=='calamine' else getattr(a,name)),('calamine' if name=='calamine' else op),str(path),'5'],stderr=subprocess.DEVNULL))
   data['process_ns']=time.perf_counter_ns()-t
   out=data.pop('value')
   if expected is None:expected=out
   assert out==expected,(label,name,'exact output mismatch')
   data['round']=rnd;raw[name].append(data)
 summary={}
 for name,items in raw.items():
  times=sorted(x for i in items for x in i['timings_ns'])
  alloc=[x for i in items for x in (i['allocation_calls_and_requested_bytes'] or [])]
  summary[name]={'median_ms':statistics.median(times)/1e6,'p95_ms':times[(95*len(times)+99)//100-1]/1e6,'alloc_calls':statistics.median(x[0] for x in alloc) if alloc else None,'requested_bytes':statistics.median(x[1] for x in alloc) if alloc else None,'peak_rss_kib':max(i['peak_rss_kib'] for i in items)}
 report.append({'case':label,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'output_sha256':hashlib.sha256(json.dumps(expected,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest(),'summary':summary,'raw':raw})
a.report.write_text(json.dumps(report,indent=2)+'\n')
for x in report: print(x['case'],x['summary'])
