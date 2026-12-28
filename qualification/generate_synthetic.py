#!/usr/bin/env python3
"""Original deterministic equal-cell workbooks; no provider data."""
from pathlib import Path
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
from xml.sax.saxutils import escape
import hashlib,json,sys
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
NS='http://schemas.openxmlformats.org/spreadsheetml/2006/main'
REL='http://schemas.openxmlformats.org/officeDocument/2006/relationships'
PKG='http://schemas.openxmlformats.org/package/2006/relationships'
manifest=[]
for count in [41,500,5000]:
 rows=[['Rk.','SNo','Name','FED','Rtg','Pts.','TB1','TB2','TB3','TB4']]
 for i in range(1,count+1):
  rows.append([str(i),str(i),f'Synthetic Player {i:05}', 'TST',str(1400+i%1000),str(i%10),str(i%19),str(i%17),str(i%13),str(i%11)])
 xmlrows=[]
 for i,row in enumerate(rows,1):
  xmlrows.append(f'<row r="{i}">'+''.join(f'<c r="{chr(65+j)}{i}" t="inlineStr"><is><t>{escape(c)}</t></is></c>' for j,c in enumerate(row))+'</row>')
 parts={
 '[Content_Types].xml':'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>',
 '_rels/.rels':f'<Relationships xmlns="{PKG}"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="xl/workbook.xml"/></Relationships>',
 'xl/workbook.xml':f'<workbook xmlns="{NS}" xmlns:r="{REL}"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>',
 'xl/_rels/workbook.xml.rels':f'<Relationships xmlns="{PKG}"><Relationship Id="rId1" Type="{REL}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
 'xl/worksheets/sheet1.xml':f'<worksheet xmlns="{NS}"><sheetData>'+''.join(xmlrows)+'</sheetData></worksheet>'
 }
 p=out/f'standings-{count}.xlsx'
 with ZipFile(p,'w',compression=ZIP_DEFLATED,compresslevel=6) as z:
  for k,v in parts.items():
   info=ZipInfo(k,(1980,1,1,0,0,0));info.compress_type=ZIP_DEFLATED
   z.writestr(info,v,compress_type=ZIP_DEFLATED,compresslevel=6)
 raw=p.read_bytes();manifest.append({'name':p.name,'rows':count,'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()})
 (out/f'standings-{count}.expected.json').write_text(json.dumps(rows))
(out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
