import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const outDir = path.join(rootDir, 'target', 'qualification');
mkdirSync(outDir, { recursive: true });

const hasR = (() => {
  try {
    execFileSync('Rscript', ['--version'], { stdio: 'ignore' });
    return true;
  } catch {
    return false;
  }
})();

const report = {
  candidate_commit: execFileSync('git', ['rev-parse', 'HEAD'], { cwd: rootDir, encoding: 'utf8' }).trim(),
  comparators: [
    {
      name: 'chessResults (CRAN)',
      ecosystem: 'R',
      version: '2026.08.27',
      license: 'GPL-3.0-or-later (GPL >= 3)',
      url: 'https://cran.r-project.org/web/packages/chessResults/index.html',
      role: 'black-box-oracle-only (never copied or linked into MIT package)',
      available_on_host: hasR,
      notes: hasR ? 'Available' : 'Rscript not installed on aiserver; run in isolated R qualification runner',
    },
    {
      name: 'markjonleonard/chess-results',
      ecosystem: 'Python',
      pinned_sha: '2e5aeea33b7295332a1e0ea7ef9229d711d615a7',
      license: 'MIT',
      url: 'https://github.com/markjonleonard/chess-results',
      role: 'semantic-reference (HTML input; unequal format vs XLSX)',
      available_on_host: false,
      notes: 'HTML parser (standings, pairings, TRF); unequal input format compared to XLSX byte parsing',
    },
    {
      name: 'calamine',
      ecosystem: 'Rust',
      version: '0.41.0',
      license: 'MIT',
      url: 'https://github.com/tafia/calamine',
      role: 'decode-only-baseline (unequal workload; no tournament semantics)',
      available_on_host: true,
    },
    {
      name: 'exceljs',
      ecosystem: 'Node/npm',
      version: '4.4.0',
      license: 'MIT',
      url: 'https://github.com/exceljs/exceljs',
      role: 'decode-only-baseline (unequal workload; no tournament semantics)',
      available_on_host: true,
    },
  ],
  admitted_fixtures_manifest_present: existsSync(path.join(rootDir, 'fixtures', 'admitted', 'manifest.json')),
  reference_manifest_present: existsSync(path.join(rootDir, 'fixtures', 'reference', 'manifest.json')),
};

const manifest = JSON.parse(readFileSync(path.join(rootDir, 'fixtures', 'admitted', 'manifest.json'), 'utf8'));
report.admitted_fixture_count = manifest.fixtures.length;

writeFileSync(path.join(outDir, 'qualification-report.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report, null, 2));
