// Writes the app's icon SVGs from draft c ("Peeking over") of prototype/icons.js:
// assets/icon/MonitorGobloon.svg (the logo) and assets/icon/tray/<state>.svg for every tray
// state. Then render them: python tools/icon.py
// Run from the repo root: node tools/icons.mjs
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import vm from 'node:vm';

const ctx = {};
vm.runInNewContext(readFileSync('prototype/icons.js', 'utf8'), ctx);
const c = ctx.MG.drafts.find(d => d.id === 'c-peeking');
mkdirSync('assets/icon/tray', { recursive: true });
writeFileSync('assets/icon/MonitorGobloon.svg', c.draw({ mode: 'awake' }) + '\n');
for (const mode of ['awake', 'asleep']) {
  writeFileSync(`assets/icon/tray/${mode}.svg`, c.draw({ mode }) + '\n');
  writeFileSync(`assets/icon/tray/${mode}-warn.svg`, c.draw({ mode, warn: true }) + '\n');
}
console.log('icons written');
