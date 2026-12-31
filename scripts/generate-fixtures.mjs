import { deflateRawSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const outDir = path.join(rootDir, 'fixtures', 'admitted');
mkdirSync(outDir, { recursive: true });

const NS_MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const NS_REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
const NS_PKG = 'http://schemas.openxmlformats.org/package/2006/relationships';

function crc32(buf) {
  let crc = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    crc ^= buf[i];
    for (let j = 0; j < 8; j++) {
      crc = (crc & 1) !== 0 ? 0xedb88320 ^ (crc >>> 1) : crc >>> 1;
    }
  }
  return (~crc) >>> 0;
}

function buildZip(entries) {
  const localParts = [];
  const centralParts = [];
  let offset = 0;

  for (const e of entries) {
    const nameBuf = Buffer.from(e.name, 'utf8');
    const plain = Buffer.isBuffer(e.data) ? e.data : Buffer.from(e.data, 'utf8');
    const method = e.method ?? 8;
    const flags = e.flags ?? 0;
    const compressed = e.rawCompressed
      ? Buffer.from(e.rawCompressed)
      : method === 8
        ? deflateRawSync(plain, { level: 6 })
        : plain;
    const crc = e.crcOverride ?? crc32(plain);
    const compLen = compressed.length;
    const uncompLen = e.uncompOverride ?? plain.length;
    const lfhUncomp = e.lfhUncompOverride ?? uncompLen;

    const lfh = Buffer.alloc(30);
    lfh.writeUInt32LE(0x04034b50, 0);
    lfh.writeUInt16LE(20, 4);
    lfh.writeUInt16LE(flags, 6);
    lfh.writeUInt16LE(method, 8);
    lfh.writeUInt16LE(0, 10);
    lfh.writeUInt16LE(0, 12);
    lfh.writeUInt32LE(crc, 14);
    lfh.writeUInt32LE(compLen, 18);
    lfh.writeUInt32LE(lfhUncomp, 22);
    lfh.writeUInt16LE(nameBuf.length, 26);
    lfh.writeUInt16LE(0, 28);

    localParts.push(lfh, nameBuf, compressed);

    const cdh = Buffer.alloc(46);
    cdh.writeUInt32LE(0x02014b50, 0);
    cdh.writeUInt16LE(20, 4);
    cdh.writeUInt16LE(20, 6);
    cdh.writeUInt16LE(flags, 8);
    cdh.writeUInt16LE(method, 10);
    cdh.writeUInt16LE(0, 12);
    cdh.writeUInt16LE(0, 14);
    cdh.writeUInt32LE(crc, 16);
    cdh.writeUInt32LE(compLen, 20);
    cdh.writeUInt32LE(uncompLen, 24);
    cdh.writeUInt16LE(nameBuf.length, 28);
    cdh.writeUInt16LE(0, 30);
    cdh.writeUInt16LE(0, 32);
    cdh.writeUInt16LE(0, 34);
    cdh.writeUInt16LE(0, 36);
    cdh.writeUInt32LE(0, 38);
    cdh.writeUInt32LE(offset, 42);

    centralParts.push(cdh, nameBuf);
    offset += lfh.length + nameBuf.length + compressed.length;
  }

  const cdBuf = Buffer.concat(centralParts);
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(0, 4);
  eocd.writeUInt16LE(0, 6);
  eocd.writeUInt16LE(entries.length, 8);
  eocd.writeUInt16LE(entries.length, 10);
  eocd.writeUInt32LE(cdBuf.length, 12);
  eocd.writeUInt32LE(offset, 16);
  eocd.writeUInt16LE(0, 20);

  return Buffer.concat([...localParts, cdBuf, eocd]);
}

function colLetters(idx) {
  let out = '';
  let n = idx;
  while (true) {
    out = String.fromCharCode(65 + (n % 26)) + out;
    if (n < 26) break;
    n = Math.floor(n / 26) - 1;
  }
  return out;
}

function xmlEsc(s) {
  return s
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;');
}

function buildXlsx(rows) {
  const workbook = `<?xml version="1.0" encoding="utf-8" standalone="yes"?><workbook xmlns="${NS_MAIN}" xmlns:r="${NS_REL}"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>`;
  const rels = `<?xml version="1.0" encoding="utf-8" standalone="yes"?><Relationships xmlns="${NS_PKG}"><Relationship Id="rId1" Type="${NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="${NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>`;

  const shared = [];
  const sharedMap = new Map();
  let sheet = `<?xml version="1.0" encoding="utf-8" standalone="yes"?><worksheet xmlns="${NS_MAIN}"><sheetData>`;
  for (let r = 0; r < rows.length; r++) {
    const rNum = r + 1;
    sheet += `<row r="${rNum}">`;
    for (let c = 0; c < rows[r].length; c++) {
      const val = rows[r][c];
      if (val === '') continue;
      const ref = `${colLetters(c)}${rNum}`;
      if (/^-?\d+(\.\d+)?$/.test(val) && !val.startsWith('0') || val === '0') {
        sheet += `<c r="${ref}"><v>${val}</v></c>`;
      } else {
        let idx = sharedMap.get(val);
        if (idx === undefined) {
          idx = shared.length;
          sharedMap.set(val, idx);
          shared.push(val);
        }
        sheet += `<c r="${ref}" t="s"><v>${idx}</v></c>`;
      }
    }
    sheet += '</row>';
  }
  sheet += '</sheetData></worksheet>';

  let sst = `<?xml version="1.0" encoding="utf-8" standalone="yes"?><sst xmlns="${NS_MAIN}">`;
  for (const s of shared) {
    sst += `<si><t>${xmlEsc(s)}</t></si>`;
  }
  sst += '</sst>';

  return buildZip([
    { name: 'xl/workbook.xml', data: workbook },
    { name: 'xl/_rels/workbook.xml.rels', data: rels },
    { name: 'xl/sharedStrings.xml', data: sst },
    { name: 'xl/worksheets/sheet1.xml', data: sheet },
  ]);
}

const files = [
  {
    name: 'team-standings-annotated.xlsx',
    op: 'standings',
    expect_ok: true,
    bytes: buildXlsx([
      ['From the Tournament-Database of Chess-Results'],
      ['Synthetic Olympiad Team Cup 2026'],
      ['Organizer(s) : Synthetic Chess Union'],
      ['Federation : Poland ( POL )'],
      ['Date : 2026/05/01 to 2026/05/07'],
      ['Last update 07.05.2026 18:00:00'],
      ['Final Ranking after 7 Rounds'],
      ['Rk.', 'SNo', 'FED', '', 'Team', 'Games', '+', '=', '-', 'TB1', 'TB2', 'TB3', 'TB4', 'SeedGroup'],
      ['1', '1', 'POL', '', 'Poland', '7', '6', '1', '0', '13', '162.5', '21', '58', 'A'],
      ['2', '4', 'CUB', '', 'Cuba', '7', '5', '1', '1', '11', '143.5', '19.5', '54', 'A'],
      ['', '8', 'UZB', '', 'Uzbekistan 1', '7', '5', '1', '1', '11', '143.5', '19.5', '54', 'B'],
      ['4', '9', '', '', 'Zero Squad', '7', '0', '0', '7', '0', '12.0', '0', '0', ''],
      ['Annotation'],
      ['Tie Break1: Matchpoints (2 for wins, 1 for Draws, 0 for Losses)'],
      ['Tie Break2: Olympiad-Sonneborn-Berger-Tie-Break'],
      ['Tie Break3: points (game-points)'],
      ['Tie Break4: Olympiad-Sum of Adjusted matchpoints without lowest result'],
    ]),
  },
  {
    name: 'individual-standings-multilingual-de.xlsx',
    op: 'standings',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetisches Meisterturnier 2026'],
      ['Endstand nach 5 Runden'],
      ['Punkte', 'Spieler', 'Titel', 'Land', 'DWZ', 'Rg.', 'StartNr', 'TB1', 'Verein'],
      ['4,5', 'Weber, Anna', 'WGM', 'GER', '2465', '1', '2', '18.5', 'SC Mitte'],
      ['4,5', 'Klein, Lukas', 'IM', 'AUT', '2420', '', '1', '18.5', 'SK Wien'],
      ['0', 'Neumann, Kai', '', 'SUI', '0', '3', '3', '0', ''],
      ['Wertung1: Buchholz'],
    ]),
  },
  ...[
    ['individual-standings-time-control-de.xlsx', 'Bedenkzeit : 90 Minuten + 30 Sekunden'],
    ['individual-standings-time-control-ambiguous.xlsx', 'Time control : 3+2'],
  ].map(([name, clock]) => ({
    name, op: 'standings', expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic clock metadata'],
      [clock],
      ['Final Ranking after 1 Rounds'],
      ['Rk.', 'SNo', 'Name', 'FED', 'Rtg', 'Pts'],
      ['1', '1', 'Synthetic A', 'GER', '2100', '1'],
      ['2', '2', 'Synthetic B', 'GER', '2000', '0'],
    ]),
  })),
  {
    name: 'starting-list-individual.xlsx',
    op: 'starting_list',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Masters 2026'],
      ['Starting rank'],
      ['No.', '', 'Name', 'FideID', 'FED', 'Rtg', 'Club/City', 'Sex'],
      ['1', 'GM', 'Alpha, First', '100001', 'ENG', '2710', 'London', 'M'],
      ['2', 'WGM', 'Beta, Second', '100002', 'FRA', '2520', 'Paris', 'F'],
      ['3', '', 'Gamma, Unrated', '', 'ISR', '0', '', ''],
    ]),
  },
  {
    name: 'team-pairings-art2.xlsx',
    op: 'team_pairings',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Olympiad Team Cup 2026'],
      ['Team-Pairings of all rounds'],
      ['Round 1 on 2026/05/01 at 15:00'],
      ['No.', 'SNo', 'FED', 'Team', 'Pts.', 'MP', 'Res.', ':', 'Res.', 'MP', 'Pts.', 'Team', 'FED', 'SNo'],
      ['1', '1', 'POL', 'Poland *)', '21', '13', '2½', ':', '1½', '11', '19½', 'Cuba', 'CUB', '4'],
      ['2', '8', 'UZB', 'Uzbekistan 1', '19½', '11', '', ':', '', '0', '0', 'Zero Squad', '', '9'],
      ['3', '12', 'ISR', 'Israel', '15', '8', '2', ':', '0', '0', '0', 'bye', '', '-1'],
      ['Round 2 on 2026/05/02 at 15:00'],
      ['1', '4', 'CUB', 'Cuba', '19½', '11', '2', ':', '2', '11', '19½', 'Uzbekistan 1', 'UZB', '8'],
    ]),
  },
  {
    name: 'board-pairings-art3.xlsx',
    op: 'board_pairings',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Olympiad Team Cup 2026'],
      ['Board Pairings'],
      ['Round 1 on 2026/05/01 at 15:00'],
      ['Bo.', '1', 'Poland (POL)', 'Rtg', '-', '4', 'Cuba (CUB)', 'Rtg', '2½ : 1½'],
      ['1/1', 'GM', 'Kowalski, Jan (w)', '2610', '-', 'GM', 'Diaz, Luis (b)', '2590', '1 - 0'],
      ['1/2', 'IM', 'Nowak, Piotr (b)', '2480', '-', 'IM', 'Perez, Carlos (w)', '2470', '½ - ½'],
      ['1/3', 'FM', 'Zielinski, Marek (w)', '2380', '-', 'FM', 'Gomez, Juan (b)', '2360', '1 - 0'],
      ['1/4', '', 'Lis, Eva (b)', '2210', '-', '', 'Cruz, Ana (w)', '2240', '0 - 1'],
      ['Round 2 on 2026/05/02 at 15:00'],
      ['Bo.', '4', 'Cuba (CUB)', 'Rtg', '-', '8', 'Uzbekistan 1 (UZB)', 'Rtg', '2 : 2'],
      ['1/1', 'GM', 'Diaz, Luis (w)', '2590', '-', 'GM', 'Karimov, Timur (b)', '2605', '½ - ½'],
      ['1/2', 'IM', 'Perez, Carlos (b)', '2470', '-', 'IM', 'Aliyev, Rustam (w)', '2490', ''],
    ]),
  },
  {
    name: 'individual-pairings-art2.xlsx',
    op: 'individual_pairings',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Open 2026'],
      ['Pairings'],
      ['Round 1 on 2026/06/01 at 09:30'],
      ['Bo.', 'No.', '', 'Name', 'Rtg', 'Pts.', 'Result', 'Pts.', '', 'Name', 'Rtg', 'No.'],
      ['1', '1', 'GM', 'Alpha, First', '2710', '0', '1 - 0', '0', 'WGM', 'Beta, Second', '2520', '2'],
      ['2', '3', '', 'Gamma, Unrated', '0', '0', '+ - -', '0', '', 'Delta, Fourth', '2100', '4'],
      ['3', '5', '', 'Epsilon, Fifth', '1950', '0', '1', '', '', 'bye', '', ''],
    ]),
  },
  {
    name: 'individual-unpaired-art2.xlsx',
    op: 'individual_pairings',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Open'],
      ['Pairings/Results'],
      ['Round 8 on 2026/12/31 at 12.00 PM'],
      ['Bo.','','White','Rtg','Pts.','Result ','Pts.','','Black','Rtg'],
      ['1','','Player A','1500','3½','0','','','not paired',''],
      ['2','','Player B','1500','3½','0','','','nicht gepaart',''],
      ['3','','Player C','1500','3½','0','','','без пары',''],
      ['4','','Player D','1500','3½','','','','',''],
      ['5','','Player E','1500','3½','1','','','bye',''],
      ['6','','Player F','1500','3½','','3½','','Player G','1500'],
      ['7','','Player H','1500','3½','0 - 1','3½','','Player I','1500'],
      ['8','','Player J','1500','3½','- - +','3½','','Player K','1500'],
    ]),
  },
  {
    name: 'round-schedule-art14.xlsx',
    op: 'round_schedule',
    expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic Open 2026'],
      ['Tournament schedule'],
      ['Rd.', 'Date', 'Time'],
      ['1', '2026/06/01', '09:30'],
      ['2', '2026/06/01', '15:30'],
      ['3', '2026/06/02', '09:30'],
    ]),
  },
  {
    name: 'player-history-art9.xlsx',
    op: 'player_history',
    expect_ok: true,
    bytes: buildXlsx([
      ['Player info'],
      ['Name : Alpha, First'],
      ['Rd.', 'Bo.', 'SNo', '', 'Name', 'Rtg', 'FED', 'Color', 'Res.'],
      ['1', '1', '2', 'WGM', 'Beta, Second', '2520', 'FRA', 'w', '1'],
      ['2', '1', '3', '', 'Gamma, Unrated', '0', 'ISR', 'b', ''],
      ['3', '', '', '', 'bye', '', '', '', '1'],
    ]),
  },
  {
    name: 'sparse-inline-richtext.xlsx',
    op: 'read_sheet',
    expect_ok: true,
    bytes: buildZip([
      {
        name: 'xl/workbook.xml',
        data: `<?xml version="1.0" encoding="utf-8"?><workbook xmlns="${NS_MAIN}" xmlns:r="${NS_REL}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>`,
      },
      {
        name: 'xl/_rels/workbook.xml.rels',
        data: `<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="${NS_PKG}"><Relationship Id="rId1" Type="${NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="${NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>`,
      },
      {
        name: 'xl/sharedStrings.xml',
        data: `<?xml version="1.0" encoding="utf-8"?><sst xmlns="${NS_MAIN}"><si><r><t>Pol&#269;ka </t></r><r><t>&amp; Co</t></r><rPh sb="0" eb="1"><t>IGN</t></rPh></si></sst>`,
      },
      {
        name: 'xl/worksheets/sheet1.xml',
        data: `<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="${NS_MAIN}"><sheetData><row r="1"><c r="D1" t="inlineStr"><is><t>Inline &#xe9;</t></is></c><c r="A1" t="s"><v>0</v></c><c r="B1"><f>1+1</f><v>42</v></c></row></sheetData></worksheet>`,
      },
    ]),
  },
  {
    name: 'starting-list-distinct-identities.xlsx', op: 'starting_list', expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic starting rank'],
      ['No.', 'Name', 'ID', 'FideID', 'Rtg', 'RtgI', 'RtgN'],
      ['1', 'Example, A', '213', '987654', '2450', '2440', '2460'],
    ]),
  },
  {
    name: 'standings-multilingual-es.xlsx', op: 'standings', expect_ok: true,
    bytes: buildXlsx([
      ['De la base de datos de torneos'], ['Clasificación sintética'], ['Última actualización 2026/01/01'],
      ['Rk.', 'No.Ini.', 'Nombre', 'Elo', 'RtgI', 'RtgN', 'Des 1'],
      ['1', '8', 'Example, A', '2450', '2440', '2460', '5.5'], ['Desempate1: points (game-points)'],
    ]),
  },
  {
    name: 'standings-bilingual-team.xlsx', op: 'standings', expect_ok: true,
    bytes: buildXlsx([
      ['Synthetic team standings'], ['Rk.', 'Team', 'Team', 'Anz', 'Wtg1', 'Wtg2'],
      ['1', 'Example Team', '地方隊', '3', '5', '10.5'], ['Wtg1: Matchpunkte (2, 1, 0)'], ['Wtg2: Spielepunkte'],
    ]),
  },
  {
    name: 'team-pairings-bilingual.xlsx', op: 'team_pairings', expect_ok: true,
    bytes: buildXlsx([
      ['Round 1'], ['No.', 'SNo', 'Team', 'Team', 'MP', 'Res.', ':', 'Res.', 'MP', 'Team', 'Team', 'SNo'],
      ['1', '11', '地方甲', 'Example A', '2', '2', ':', '0', '0', 'Example B', '地方乙', '12'],
    ]),
  },
  {
    name: 'board-pairings-shifted.xlsx', op: 'board_pairings', expect_ok: true,
    bytes: buildXlsx([
      ['Round 1'], ['Bo.', '11', 'Example A', 'Rtg', '', '-', '12', 'Example B', 'Rtg', '', '2 : 0'],
      ['1/1', 'IM+', 'Example One (w)', '2200', '', '-', 'FM', 'Example Two (b)', '2150', '', '1 - 0'],
      ['1/2', '', 'Example Three (b)', '2000', '', '-', '', 'Example Four (w)', '1950', '', '1 - 0'],
    ]),
  },
  {
    name: 'player-history-inline-color.xlsx', op: 'player_history', expect_ok: true,
    bytes: buildXlsx([
      ['Name', 'Example, A'], ['Rd.', 'Bo.', 'Name', 'Res.'], ['1', '1', 'Example B', 'w 1'], ['2', '1', 'Example C', 's ½'],
    ]),
  },
  // Adversarial cases
  {
    name: 'adv-legacy-xls.bin',
    op: 'standings',
    expect_ok: false,
    expected_code: 'unsupported_format',
    bytes: Buffer.from([0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1, 0x00, 0x00]),
  },
  {
    name: 'adv-html-page.bin',
    op: 'standings',
    expect_ok: false,
    expected_code: 'unsupported_format',
    bytes: Buffer.from('<!DOCTYPE html><html><body>Record not found</body></html>', 'utf8'),
  },
  {
    name: 'adv-truncated-zip.bin',
    op: 'standings',
    expect_ok: false,
    expected_code: 'invalid_archive',
    bytes: Buffer.from('PK\x03\x04truncated', 'binary'),
  },
  {
    name: 'adv-crc-mismatch.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'invalid_archive',
    bytes: buildZip([
      {
        name: 'xl/worksheets/sheet1.xml',
        data: '<worksheet/>',
        method: 0,
        crcOverride: 0xdeadbeef,
      },
    ]),
  },
  {
    name: 'adv-path-traversal.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'invalid_archive',
    bytes: buildZip([{ name: '../escape.xml', data: '<worksheet/>', method: 0 }]),
  },
  {
    name: 'adv-duplicate-entry.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'invalid_archive',
    bytes: buildZip([
      { name: 'xl/worksheets/sheet1.xml', data: '<worksheet/>', method: 0 },
      { name: 'XL/WORKSHEETS/SHEET1.XML', data: '<worksheet/>', method: 0 },
    ]),
  },
  {
    name: 'adv-encrypted.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'unsupported_format',
    bytes: buildZip([{ name: 'xl/worksheets/sheet1.xml', data: '<worksheet/>', method: 0, flags: 1 }]),
  },
  {
    name: 'adv-zip-bomb-ratio.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'resource_limit',
    bytes: buildZip([
      {
        name: 'xl/worksheets/sheet1.xml',
        data: Buffer.alloc(1024 * 1024, 0x20),
        method: 8,
      },
    ]),
  },
  {
    name: 'adv-xxe-doctype.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'invalid_xml',
    bytes: buildZip([
      {
        name: 'xl/worksheets/sheet1.xml',
        data: '<?xml version="1.0" encoding="utf-8"?><!DOCTYPE x [<!ENTITY a "b">]><worksheet/>',
      },
    ]),
  },
  {
    name: 'adv-sparse-col-overflow.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'resource_limit',
    bytes: buildZip([
      {
        name: 'xl/worksheets/sheet1.xml',
        data: `<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="${NS_MAIN}"><sheetData><row r="1"><c r="XFD1"><v>1</v></c></row></sheetData></worksheet>`,
      },
    ]),
  },
  {
    name: 'adv-unrecognized-shape.xlsx',
    op: 'standings',
    expect_ok: false,
    expected_code: 'shape_changed',
    bytes: buildXlsx([
      ['From the Tournament-Database of Chess-Results'],
      ['Chairman', 'Example'],
    ]),
  },
];

const manifest = {
  schema_version: 1,
  provenance: '100% original synthetic fixtures generated by scripts/generate-fixtures.mjs under MIT; zero private or scraped data.',
  fixtures: [],
};

for (const f of files) {
  const fullPath = path.join(outDir, f.name);
  writeFileSync(fullPath, f.bytes);
  const sha256 = createHash('sha256').update(f.bytes).digest('hex');
  manifest.fixtures.push({
    name: f.name,
    op: f.op,
    expect_ok: f.expect_ok,
    expected_code: f.expected_code ?? null,
    bytes: f.bytes.length,
    sha256,
  });
}

writeFileSync(path.join(outDir, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n', 'utf8');
console.log(`Generated ${manifest.fixtures.length} admitted fixtures in fixtures/admitted/`);
