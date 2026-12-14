// Monitor Gobloon icon drafts. Each draft draws a 256x256 SVG for a state:
// mode = awake | asleep | red | warm, warn = signal warning badge.
// The goblin is the one from the other Gobloon apps (FinanceGobloon/assets/icon).
// Write the SVG files: node tools/drafts.mjs
(() => {
  const SCREEN = { awake: '#3b5b86', asleep: '#0d1117', red: '#8e1f1f', warm: '#9a5a14' };
  const BEZEL = '#2e3440', STAND = '#4c566a';

  // The goblin face, centred on (cx, cy) at scale s. Asleep: eyes closed, small mouth.
  function goblin(cx, cy, s, mode, opt = {}) {
    const sleep = mode === 'asleep';
    const ears = opt.noEars ? '' :
      '<circle cx="62.1" cy="68.7" r="30" fill="#9acd32"/><circle cx="62.1" cy="68.7" r="16.5" fill="#6f9a1c"/>' +
      '<circle cx="193.9" cy="68.7" r="30" fill="#9acd32"/><circle cx="193.9" cy="68.7" r="16.5" fill="#6f9a1c"/>';
    const head = opt.noHead ? '' : '<circle cx="128" cy="124" r="84" fill="#9acd32"/>';
    const brows = '<path d="M72 80l40 14" stroke="#3d5a0a" stroke-width="9" stroke-linecap="round"/>' +
      '<path d="M146 92q16-10 32 0" stroke="#3d5a0a" stroke-width="7" fill="none" stroke-linecap="round"/>';
    const eyeL = sleep || opt.winkL
      ? '<path d="M78 110q14 12 28 0" stroke="#3d5a0a" stroke-width="8" fill="none" stroke-linecap="round"/>'
      : '<ellipse cx="92" cy="110" rx="14" ry="10" fill="#fff"/><circle cx="94" cy="111" r="6" fill="#111"/>';
    const eyeR = sleep || opt.winkR
      ? '<path d="M148 110q14 12 28 0" stroke="#3d5a0a" stroke-width="8" fill="none" stroke-linecap="round"/>'
      : '<ellipse cx="162" cy="110" rx="14" ry="10" fill="#fff"/><circle cx="160" cy="111" r="6" fill="#111"/>';
    const mouth = sleep
      ? '<ellipse cx="128" cy="164" rx="13" ry="9" fill="#3a1606"/>'
      : '<path d="M70 150q58 64 116 0q-58 34-116 0z" fill="#3a1606"/><path d="M80 158l4-20 7 22z M176 158l-4-20-7 22z" fill="#fff"/>';
    return `<g transform="translate(${cx} ${cy}) scale(${s}) translate(-128 -124)">${ears}${head}${brows}${eyeL}${eyeR}${mouth}</g>`;
  }

  // Sleepy "z z" at (x, y), size k.
  const zz = (x, y, k, c = '#e5e9f0') =>
    `<path d="M${x} ${y}h${k}l-${k} ${k * 1.2}h${k}M${x + k * 1.5} ${y - k * 1.4}h${k * .7}l-${k * .7} ${k * .84}h${k * .7}" stroke="${c}" stroke-width="${Math.max(6, k / 3.2)}" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`;

  // Amber "!" badge in the bottom-right corner, as in the Finance tray icons.
  const warnBadge = '<circle cx="200" cy="200" r="52" fill="#f5a33a" stroke="#1b1d22" stroke-width="10"/>' +
    '<rect x="192" y="166" width="16" height="44" rx="8" fill="#1b1d22"/><circle cx="200" cy="228" r="9" fill="#1b1d22"/>';

  // A colour wash over the goblin for the red / warm filter.
  const wash = (mode, shape) => mode === 'red' ? shape.replace('FILL', '#ff2a2a" opacity=".38')
    : mode === 'warm' ? shape.replace('FILL', '#ff9a2a" opacity=".28') : '';

  const svg = (body, st) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">${body}${st.warn ? warnBadge : ''}</svg>`;

  const drafts = [
    {
      id: 'a-face-on-screen', name: 'Face on screen',
      note: 'The goblin lives inside a monitor. Reads as “monitor app” first.',
      draw(st) {
        const m = st.mode;
        let b = `<rect x="12" y="26" width="232" height="168" rx="26" fill="${BEZEL}"/>` +
          `<rect x="26" y="40" width="204" height="140" rx="14" fill="${SCREEN[m]}"/>` +
          `<rect x="110" y="194" width="36" height="22" fill="${STAND}"/><rect x="66" y="212" width="124" height="24" rx="12" fill="${STAND}"/>`;
        b += goblin(128, 116, .62, m);
        b += wash(m, '<rect x="26" y="40" width="204" height="140" rx="14" fill="FILL"/>');
        if (m === 'asleep') b += zz(186, 76, 22);
        return svg(b, st);
      }
    },
    {
      id: 'b-monitor-head', name: 'Monitor head',
      note: 'The head is the screen: square face, bezel, stand as a neck. Bold at 16 px.',
      draw(st) {
        const m = st.mode, face = m === 'asleep' ? '#6f8f3a' : '#9acd32';
        let b = '<circle cx="46" cy="56" r="34" fill="#9acd32"/><circle cx="46" cy="56" r="18" fill="#6f9a1c"/>' +
          '<circle cx="210" cy="56" r="34" fill="#9acd32"/><circle cx="210" cy="56" r="18" fill="#6f9a1c"/>' +
          `<rect x="106" y="196" width="44" height="26" fill="${STAND}"/><rect x="62" y="216" width="132" height="24" rx="12" fill="${STAND}"/>` +
          `<rect x="20" y="36" width="216" height="166" rx="34" fill="${BEZEL}"/><rect x="34" y="50" width="188" height="138" rx="24" fill="${face}"/>`;
        b += goblin(128, 124, .92, m, { noEars: true, noHead: true });
        b += wash(m, '<rect x="34" y="50" width="188" height="138" rx="24" fill="FILL"/>');
        if (m === 'asleep') b += zz(176, 70, 20, '#1b2a08');
        return svg(b, st);
      }
    },
    {
      id: 'c-peeking', name: 'Peeking over',
      note: 'The goblin peeks over the top of a monitor, hands on the edge.',
      draw(st) {
        const m = st.mode;
        let b = goblin(128, 96, .9, m);
        b += `<rect x="14" y="100" width="228" height="118" rx="22" fill="${BEZEL}"/>` +
          `<rect x="28" y="114" width="200" height="90" rx="12" fill="${SCREEN[m]}"/>` +
          `<rect x="112" y="218" width="32" height="14" fill="${STAND}"/><rect x="72" y="228" width="112" height="20" rx="10" fill="${STAND}"/>` +
          '<circle cx="66" cy="102" r="17" fill="#9acd32" stroke="#6f9a1c" stroke-width="5"/><circle cx="190" cy="102" r="17" fill="#9acd32" stroke="#6f9a1c" stroke-width="5"/>';
        b += wash(m, '<rect x="28" y="114" width="200" height="90" rx="12" fill="FILL"/>');
        if (m === 'asleep') b += zz(150, 150, 28);
        return svg(b, st);
      }
    },
    {
      id: 'd-round-screen', name: 'Round screen',
      note: 'Same family as Finance and Joystick tray icons: a disc with the goblin. The disc is the screen colour.',
      draw(st) {
        const m = st.mode;
        let b = `<circle cx="128" cy="128" r="118" fill="${SCREEN[m]}" stroke="${BEZEL}" stroke-width="14"/>`;
        b += goblin(128, 136, 1.1, m);
        b += wash(m, '<circle cx="128" cy="128" r="118" fill="FILL"/>');
        if (m === 'asleep') b += zz(176, 56, 24);
        return svg(b, st);
      }
    },
    {
      id: 'e-half-asleep', name: 'Half asleep',
      note: 'One eye open, one shut: one screen sleeps, the others stay on. The idea of the app in one face.',
      draw(st) {
        const m = st.mode;
        const right = m === 'awake' ? SCREEN.asleep : SCREEN[m];
        let b = `<circle cx="128" cy="128" r="118" fill="${BEZEL}"/>` +
          `<path d="M128 18a110 110 0 0 0 0 220z" fill="${m === 'asleep' ? SCREEN.asleep : SCREEN[m === 'awake' ? 'awake' : m]}"/>` +
          `<path d="M128 18a110 110 0 0 1 0 220z" fill="${right}"/>`;
        b += goblin(128, 136, 1.06, m === 'asleep' ? 'asleep' : 'awake', { winkR: true });
        b += wash(m, '<circle cx="128" cy="128" r="110" fill="FILL"/>');
        b += zz(184, 54, 20);
        return svg(b, st);
      }
    },
    {
      id: 'f-two-screens', name: 'Two screens',
      note: 'Literal: the goblin on one screen, the other one dark. Best as the app logo, busy in the tray.',
      draw(st) {
        const m = st.mode;
        const left = m === 'asleep' ? SCREEN.asleep : SCREEN[m];
        let b = `<rect x="4" y="54" width="150" height="112" rx="18" fill="${BEZEL}"/><rect x="15" y="65" width="128" height="90" rx="9" fill="${left}"/>` +
          `<rect x="140" y="82" width="112" height="86" rx="16" fill="${BEZEL}"/><rect x="150" y="92" width="92" height="66" rx="8" fill="${SCREEN.asleep}"/>` +
          `<rect x="66" y="166" width="26" height="22" fill="${STAND}"/><rect x="36" y="184" width="86" height="18" rx="9" fill="${STAND}"/>` +
          `<rect x="186" y="168" width="20" height="18" fill="${STAND}"/><rect x="162" y="182" width="68" height="16" rx="8" fill="${STAND}"/>`;
        b += goblin(79, 112, .42, m);
        b += wash(m, '<rect x="15" y="65" width="128" height="90" rx="9" fill="FILL"/>');
        b += zz(178, 118, 18);
        return svg(b, st);
      }
    }
  ];

  const api = { drafts, states: ['awake', 'asleep', 'red', 'warm'] };
  if (typeof window !== 'undefined') window.MG = api;
  if (typeof globalThis !== 'undefined') globalThis.MG = api;
})();
