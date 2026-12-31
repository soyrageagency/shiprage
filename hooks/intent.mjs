#!/usr/bin/env node
// UserPromptSubmit hook: notices plain-language website requests in many languages
// ("hazme una web moderna para mi peluquería", "crée-moi un site pour mon restaurant")
// and points Claude at the shiprage workflow, so people who type one line still get
// a directed, professional result. It never blocks a prompt.

const input = JSON.parse(await readStdin() || '{}');
const prompt = String(input.prompt ?? '').toLowerCase().normalize('NFC');

// Words for "website" and for "make / check" across common languages.
const SITE = [
  'website', 'web site', 'webpage', 'landing page', 'landing', 'homepage', 'online store', 'online shop',
  'página web', 'pagina web', 'sitio web', 'una web', 'mi web', 'tienda online', 'web para',
  'site web', 'site internet', 'un site', 'mon site', 'boutique en ligne',
  'sito web', 'sito internet', 'il mio sito', 'negozio online',
  'webseite', 'internetseite', 'meine seite', 'onlineshop',
  'site para', 'meu site', 'loja online', 'página da web',
  'webstek', 'strona internetowa', 'strona www', 'web sitesi', 'internet sitesi',
  'веб-сайт', 'сайт', 'موقع', 'אתר', 'वेबसाइट', '网站', 'ウェブサイト', '웹사이트',
];
const MAKE = [
  'make', 'build', 'create', 'design', 'redesign', 'need', 'want', 'new',
  'hazme', 'haz ', 'crea', 'créame', 'diseña', 'necesito', 'quiero', 'nueva', 'nuevo', 'montar',
  'fais', 'faire', 'crée', 'créer', 'refaire', 'besoin', 'nouveau',
  'fammi', 'creare', 'crea ', 'voglio', 'nuovo',
  'erstelle', 'mach', 'bauen', 'brauche', 'neue',
  'faz', 'fazer', 'criar', 'preciso', 'quero', 'novo',
  'maak', 'zrób', 'stwórz', 'yap', 'oluştur', 'сделай', 'создай', 'اصنع', 'أنشئ', 'बनाओ', '做', '创建', '作って', '만들어',
];
const CHECK = ['audit', 'check', 'review', 'analy', 'revisa', 'analiza', 'audita', 'vérifie', 'analyse', 'controlla', 'prüf', 'verifica', 'sprawdź'];

const hasSite = SITE.some(w => prompt.includes(w));
// Developers working inside an existing codebase usually mention files or code.
const looksTechnical = /\.(tsx?|jsx?|astro|css|html|rs|py)\b|```|\bcomponent\b|\bbug\b|\berror\b|\bstack trace\b/.test(prompt);

const INTERVIEW = /\bgrill me\b|\binterview me\b|interroga|entrevístame|hazme (muchas )?preguntas|pose[z]?-moi des questions/;
// A plan for an app or an API is somebody else's interview.
const aboutClients = hasSite || /\b(client|cliente|clienta|kunde|proposal|propuesta|brand|marca)\b/.test(prompt);

let context = '';
const designLink = /figma\.com\/(design|file|proto)\/|\.framer\.(website|app|ai)\b|framer\.com\/projects/.test(prompt);
if (designLink) {
  context = 'shiprage: the user shared a Figma or Framer design. Use the shiprage skill `from-design` (design-import skill): tokens first, components, pages, then the craft gate; for Framer, scan before and after and show the comparison. Reply in the user\'s language.';
} else if (INTERVIEW.test(prompt) && aboutClients && !looksTechnical) {
  context = 'shiprage: the user wants to be questioned about a client project. Use the shiprage skill `interview` (client-interview skill): read what exists, ask in rounds with a recommended answer each, and write docs/interview.md. Build nothing yet. Reply in the user\'s language.';
} else if (hasSite && !looksTechnical && MAKE.some(w => prompt.includes(w))) {
  context = [
    'shiprage: the user is asking for a website in plain words. Follow the shiprage workflow instead of jumping to code:',
    '1) design-direction: decode their adjectives for this business and offer three named directions with typefaces, icon set and palette;',
    '2) client-interview: say what you already know, then ask about the goal, the visitor, the proof and who decides, in rounds of up to four, each question with a recommended answer they can accept;',
    '3) site-copy, then a labelled demo; 4) craft-gate before showing it; 5) the real site only after the client approves the demo (studio).',
    'Reply in the language the user wrote in. Ask which languages the site needs. Never invent figures, reviews or logos.',
  ].join(' ');
} else if (hasSite && CHECK.some(w => prompt.includes(w)) && /https?:\/\/|\b[a-z0-9-]+\.[a-z]{2,}\b/.test(prompt)) {
  context = 'shiprage: the user wants a website checked. Use the shiprage skill `scan` (the shiprage scan engine) and explain the results in their language, most important fixes first.';
}

if (context) {
  process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: 'UserPromptSubmit', additionalContext: context } }));
}
process.exit(0);

async function readStdin() {
  let data = '';
  for await (const chunk of process.stdin) data += chunk;
  return data;
}
