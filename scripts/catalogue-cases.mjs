// Independently authored synthetic shapes; no real provider records.
export const catalogueCases = [
 {name:'dated-collection',data:{index:{slug:'educational-series',name:'Series'},rooms:[{slug:'first',id:11,name:'First season',startTime:1750000000,eventType:'swiss'},{slug:'second',id:12,name:'Second season',startAt:'2026-11-01T00:00:00Z',eventType:'team-match',expectedBoards:4}]},kind:'index'},
 {name:'summary-ids',data:{event:{slug:'series',name:'Series',type:'index',roomIds:'11|12'}},kind:'index'},
 {name:'empty-index',data:{index:{slug:'series',name:'Series'},rooms:[]},kind:'index'},
 {name:'team-prestart',data:{room:{slug:'competition',name:'Competition',eventType:'team',format:'swiss'},rounds:[],games:[]},kind:'room',competition:'team'},
 {name:'unknown-team-format',data:{room:{slug:'competition',name:'Competition',eventType:'team',format:'unqualified'}},kind:'room',competition:'team'},
 {name:'individual',data:{room:{slug:'competition',name:'Competition',eventType:'individual',format:'swiss'},rounds:[]},kind:'room',competition:'individual'},
 {name:'conflicting',data:{room:{slug:'competition',name:'Competition',eventType:'individual',format:'team-swiss'}},kind:'room',competition:'conflicting'},
 {name:'unknown-explicit-qualifier',data:{room:{slug:'competition',name:'Competition',eventType:'unqualified-team-variant',format:'swiss'}},kind:'room',competition:'unknown'},
 {name:'unknown-room-structure',data:{room:{slug:'competition',name:'Team in name',expectedBoards:4},rounds:[]},kind:'room',competition:'unknown'},
 {name:'room-with-outer-status-and-empty-rooms',data:{status:'ok',slug:'competition',rooms:[],room:{slug:'competition',name:'Competition',eventType:'team',status:'scheduled'}},kind:'room',competition:'team'},
 {name:'index-with-corroborating-children',data:{index:{slug:'series',name:'Series',rooms:[{id:1,slug:'a',name:'A'}]},rooms:[{id:'1',slug:'a',name:'A'}],roomIds:'1|2'},kind:'index'},
 {name:'unknown-envelope',data:{event:{slug:'competition',name:'Team in name',roomIds:'11'}},kind:'unknown'},
 {name:'wrong-kind',data:{room:{slug:'competition',name:'Competition'},rooms:[{slug:'other',name:'Other'}]},error:'shape_changed'},
 {name:'duplicate-child',data:{index:{slug:'series',name:'Series'},rooms:[{slug:'same',name:'First'},{slug:'same',name:'Second'}]},error:'shape_changed'},
 {name:'invalid-wrapper',data:{room:[]},error:'invalid_input'},
 {name:'child-limit',data:{index:{slug:'series',name:'Series'},rooms:[{slug:'a',name:'A'},{slug:'b',name:'B'}]},limits:{max_children:1},error:'resource_limit'},
];
