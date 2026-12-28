#!/usr/bin/env python3
"""Original synthetic identity-scoped room workloads; not provider captures."""
import json, sys
from pathlib import Path
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
for n,round_count in [(64,8),(512,10),(2500,10)]:
 players=[{'username':f'player-{i}','name':f'Synthetic player {i}','rating':1800+i%600} for i in range(n)]
 rounds=[{'id':f'r{r}','name':f'Round {r+1}','roundNumber':r+1,'finished':True} for r in range(round_count)];games=[]
 for r in range(round_count):
  for j in range(n//2):
   a=(2*j+r)%n;b=(2*j+r+1)%n
   games.append({'id':f'g{r}-{j}','roundId':f'r{r}','board':j+1,'white':{'username':players[a]['username']},'black':{'username':players[b]['username']},'result':['1-0','0-1','1/2-1/2'][(j+r)%3]})
 d={'name':f'Synthetic {n} players','eventType':'swiss','complete':True,'players':players,'rounds':rounds,'games':games};(out/f'room-{n}.json').write_text(json.dumps(d,separators=(',',':')))
