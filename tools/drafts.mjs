// Writes the icon drafts from prototype/icons.js to assets/icon/drafts/*.svg.
// Run from the repo root: node tools/drafts.mjs
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import vm from 'node:vm';

const ctx = {};
vm.runInNewContext(readFileSync('prototype/icons.js', 'utf8'), ctx);
const out = 'assets/icon/drafts';
mkdirSync(out, { recursive: true });
for (const d of ctx.MG.drafts) {
  for (const mode of ['awake', 'asleep']) {
    writeFileSync(`${out}/${d.id}${mode === 'awake' ? '' : '-' + mode}.svg`, d.draw({ mode }) + '\n');
  }
  writeFileSync(`${out}/${d.id}-warn.svg`, d.draw({ mode: 'awake', warn: true }) + '\n');
}
console.log('drafts written to', out);
