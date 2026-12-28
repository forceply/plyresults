#!/usr/bin/env python3
"""Bounded independent Node WASM old-API screen across actual local package modules."""
import argparse,json,pathlib,subprocess,random,statistics
p=argparse.ArgumentParser();p.add_argument('--modules-json',type=pathlib.Path,required=True,help='JSON map label -> local package node.js path; include duplicate identical baseline labels for A/A');p.add_argument('--corpus',type=pathlib.Path,required=True);p.add_argument('--report',type=pathlib.Path,required=True);p.add_argument('--worker',default='scripts/benchmark-wasm-worker.mjs');p.add_argument('--mode',choices=['screen','repeat','repeat_decode'],default='screen');a=p.parse_args();modules={k:pathlib.Path(v).resolve()for k,v in json.loads(a.modules_json.read_text()).items()};rng=random.Random(624789);cases=[];blocks=5 if a.mode=='screen' else 11;workloads=[(n,o)for n in (41,500,5000)for o in ('decode','standings')] if a.mode=='screen' else [(41,'decode' if a.mode=='repeat_decode' else 'standings')]
for n,op in workloads:
 f=a.corpus/f'standings-{n}.xlsx';raw={k:[]for k in modules};digest=None;orders=[]
 for block in range(blocks):
  order=list(modules);rng.shuffle(order);orders.append(order)
  for key in order:
   x=json.loads(subprocess.check_output(['node',a.worker,str(modules[key]),op,str(f),'12','15']));digest=digest or x['output_sha256'];assert x['output_sha256']==digest,(n,op,key,'output mismatch');x['block']=block;raw[key].append(x)
 summary={}
 for k,items in raw.items():
  vals=sorted(v for i in items for v in i['raw_ms']);summary[k]={'p50_ms':statistics.median(vals),'p95_ms':vals[(95*len(vals)+99)//100-1],'init_median_ms':statistics.median(i['init_ms']for i in items),'first_median_ms':statistics.median(i['first_ms']for i in items),'maxrss_kib':max(i['rss_kib']for i in items)}
 cases.append({'n':n,'op':op,'output_sha256':digest,'input_sha256':raw[next(iter(modules))][0]['input_sha256'],'orders':orders,'raw':raw,'summary':summary});a.report.write_text(json.dumps(cases,indent=2)+'\n');print(n,op,json.dumps(summary),flush=True)
