// Same public synthetic input and requested work, released 0.2.1 npm vs RC.
// Timing includes JSON decoding, native WASM projection and JS owned result.
// Explicitly check intentional semantic differences before measuring.
import assert from 'node:assert/strict';
import {pathToFileURL} from 'node:url';
import {performance} from 'node:perf_hooks';
import * as next from '../pkg/node.js';
const old=await import(pathToFileURL(process.argv[2]).href);
function room(n,rounds,team){
 const total=team?n*4:n;
 const players=Array.from({length:total},(_,i)=>({username:'u'+i,name:'Synthetic P'+i,rating:1800+i%600,...(team?{team:'Synthetic T'+Math.floor(i/4)}:{})}));
 const rs=Array.from({length:rounds},(_,r)=>({id:'r'+r,name:'Round '+(r+1),roundNumber:r+1,finished:true}));
 const games=[];
 for(let r=0;r<rounds;r++)for(let m=0;m<n/2;m++){
  const a=(2*m+r)%n,b=(a+1)%n;
  for(let board=0;board<(team?4:1);board++){
   const [w,k]=team?(board%2?[b*4+board,a*4+board]:[a*4+board,b*4+board]):[a,b];
   games.push({id:`g${r}-${m}-${board}`,roundId:'r'+r,board:team?board+1:m+1,...(team?{table:m+1}:{}),white:{username:'u'+w},black:{username:'u'+k},result:['1-0','0-1','1/2-1/2'][(r+m+board)%3]});
  }
 }
 return {bytes:new TextEncoder().encode(JSON.stringify({name:'Synthetic',eventType:team?'team-swiss':'swiss',complete:true,...(team?{expectedBoards:4}:{}),players,rounds:rs,games})),games:games.length};
}
function normalizeOldPartial(p,team){
 if(!team){
  for(const r of p.tables.standings.rows){assert.equal(r.match_points,r.game_points);r.match_points=null;}
  p.tables.standings.match_points_meaning=null;
  const wins=p.tables.standings.columns.find(c=>c.key==='wins');
  assert.equal(wins.meaning,'Observed wins');
  wins.meaning='Observed played wins, excluding non-played awards';
 }
 return p;
}
const pct=(a,p)=>[...a].sort((x,y)=>x-y)[Math.ceil((a.length-1)*p)];
for(const [label,n,rounds,team] of [['swiss64',64,8,false],['swiss512',512,10,false],['swiss2500',2500,10,false],['team128',128,12,true]]){
 const {bytes,games}=room(n,rounds,team);
 // Entire returned partial output is identical apart from the disclosed old
 // erroneous duplicate individual match-points field.
 assert.deepStrictEqual(normalizeOldPartial(old.parsePartialChessComRoom(bytes),team),next.parsePartialChessComRoom(bytes));
 const raw=[[],[],[]],repeat=n>1000?1:n>100?3:12;
 const run=(lane)=>{const result=(lane<2?old:next).parsePartialChessComRoom(bytes);assert.equal(result.accepted_occurrences,games);return result;};
 for(let i=0;i<3;i++)run(i);
 for(let i=0;i<15;i++)for(let j=0;j<3;j++){
  const lane=(i+j)%3,start=performance.now();let result;
  for(let k=0;k<repeat;k++)result=run(lane);
  raw[lane].push((performance.now()-start)/repeat);
  assert(result.quarantined.length===0);
 }
 console.log(JSON.stringify({shape:label,games,mode:'partial_JSON_owned',baseline:'npm_registry_0.2.1',common_output_exact:true,intentional_difference:team?'none':'individual match_points no longer duplicates game_points; wins label clarifies played wins (identical all-played synthetic output values)',repeats:repeat,blocks:15,p50_ms_AA_candidate:raw.map(a=>pct(a,.5)),p95_ms_AA_candidate:raw.map(a=>pct(a,.95)),raw_ms:raw}));
}
