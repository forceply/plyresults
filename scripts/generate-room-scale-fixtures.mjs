// Authored deterministic inputs: no real names, identifiers or game records.
// Real corpus sizes describe dimensions only, not the source data.
function rotation(n,r) {
  const a=Array.from({length:n},(_,i)=>i);
  for(let i=0;i<r;i++)a.splice(1,0,a.pop());
  return Array.from({length:n/2},(_,i)=>[a[i],a[n-1-i]]);
}
function individual(label,players,rounds,gameCount) {
  const roster=Array.from({length:players},(_,id)=>({id:id+1,name:'Synthetic P'+id,fideId:900000000+id+1}));
  const games=[],rs=[];
  const n=players+(players%2);
  for(let r=0;r<rounds;r++){
    rs.push({id:r+1,slug:String(r+1)});
    const pairs=rotation(n,r).filter(p=>p.every(x=>x<players));
    const take=Math.floor(gameCount/rounds)+(r<gameCount%rounds?1:0);
    for(const [i,[a,b]] of pairs.slice(0,take).entries()){
      games.push({id:games.length+1,roomId:1,roundId:r+1,board:i+1,white:roster[a],black:roster[b],whiteId:roster[a].id,blackId:roster[b].id,result:['1-0','0-1','1/2-1/2'][(r+i)%3]});
    }
  }
  if(games.length!==gameCount)throw new Error('incorrect generated dimensions');
  return {label,expected:{rows:players,rounds,games:gameCount,matches:0},data:{room:{id:1,name:label,eventType:'swiss',scoring:'1-1/2'},rounds:rs,games}};
}
function team() {
  const teams=206,rounds=11,matches=1129,rs=[],games=[];
  const p=(team,board)=>({id:team*4+board+1,name:'Synthetic T'+team+' P'+board});
  for(let r=0;r<rounds;r++){
    rs.push({id:r+1,slug:String(r+1)});
    const take=Math.floor(matches/rounds)+(r<matches%rounds?1:0);
    for(const [i,[a,b]] of rotation(teams,r).slice(0,take).entries())for(let board=0;board<4;board++){
      const home=p(a,board),away=p(b,board),white=board%2?away:home,black=board%2?home:away,global=i*4+board+1;
      games.push({id:games.length+1,roomId:1,roundId:r+1,board:global,table:global,white,black,whiteId:white.id,blackId:black.id,whiteTeam:'Synthetic T'+(board%2?b:a),blackTeam:'Synthetic T'+(board%2?a:b),result:['1-0','0-1','1/2-1/2','0-0'][(r+i+board)%4]});
    }
  }
  if(games.length!==4516)throw new Error('incorrect generated team dimensions');
  return {label:'team-scale',expected:{rows:teams,rounds,games:4516,matches},data:{room:{id:1,name:'Synthetic team scale',eventType:'team-match',scoring:'w(1 1/2 0), t(2 1 0)',expectedBoards:4},rounds:rs,games}};
}
export function generateRoomScaleFixtures(){
  return [individual('blitz-scale',233,19,2190),individual('rapid-scale',228,13,1470),team()];
}
