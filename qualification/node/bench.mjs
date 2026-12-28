import { readFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { createHash } from 'node:crypto';
const [op, file, repsRaw] = process.argv.slice(2);
const reps=Number(repsRaw??1);
if (!(Number.isInteger(reps)&&reps>0&&reps<=100)) throw Error('invalid repetitions');
const t0=performance.now();
const library=op==='exceljs'? await import('exceljs'):await import(process.env.PLYRESULTS_QUAL_MODULE ?? 'plyresults/node');
if(op!=='exceljs') library.initSync();
const initMs=performance.now()-t0;
const input=readFileSync(file);
const run=async()=>{
  if(op==='decode') return library.readXlsxSheet(input);
  if(op==='standings') return library.parseXlsxStandings(input);
  if(op==='exceljs'){
    const workbook=new library.default.Workbook();
    await workbook.xlsx.load(input);
    const sheet=workbook.worksheets[0];
    return Array.from({length:sheet.rowCount},(_,i)=>{
      const row=sheet.getRow(i+1);
      return Array.from({length:row.cellCount},(_,j)=>row.getCell(j+1).text.trim());
    });
  }
  throw Error('invalid operation');
};
const warmups=Number(process.env.PLYRESULTS_QUAL_WARMUPS ?? 2);
if(!Number.isInteger(warmups)||warmups<0||warmups>50)throw Error("invalid warmups");
for(let i=0;i<warmups;i++) await run();
let value,timings=[];
for(let i=0;i<reps;i++){
  const t=performance.now();
  value=await run();
  timings.push(Math.round((performance.now()-t)*1e6));
}
console.log(JSON.stringify({value,timings_ns:timings,init_ms:initMs,rss_bytes:process.resourceUsage().maxRSS*1024,heap_used_bytes:process.memoryUsage().heapUsed,sha256:createHash('sha256').update(input).digest('hex')}));
