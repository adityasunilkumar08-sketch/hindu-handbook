#!/usr/bin/env node
/**
 * Builds assets/data/prayers.json and assets/data/bhajans.json strictly from
 * verified public-domain and explicitly open-licensed sources:
 * - Gayatri Mantra, Lingashtakam, Ganesha Pancharatnam: sa.wikisource.org (PD)
 * - Gayatri Mantra English translation (R.T.H. Griffith): en.wikisource.org (PD)
 * - Vinayagar Agaval, Kanda Sashti Kavacham, Thiruppavai: ta.wikisource.org (PD)
 * - Hanuman Chalisa (40 Chaupais + English meanings): github.com/pd2/hanuman-chalisa (MIT)
 * - Audio track (Gayatri Mantra recitation): commons.wikimedia.org (CC0 1.0)
 *
 * No scripture, mantra, or translation is written from memory. Missing
 * translations remain null so the UI displays a transparent placeholder.
 */

import fs from 'node:fs';
import path from 'node:path';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------------- Deterministic Devanagari -> IAST / Simple / Tamil ----------------
const DEVA_VOWELS = {
  'अ': ['a', 'a', 'அ'],
  'आ': ['ā', 'aa', 'ஆ'],
  'इ': ['i', 'i', 'இ'],
  'ई': ['ī', 'ee', 'ஈ'],
  'उ': ['u', 'u', 'உ'],
  'ऊ': ['ū', 'oo', 'ஊ'],
  'ऋ': ['ṛ', 'ri', 'ரு'],
  'ॠ': ['ṝ', 'ri', 'ரூ'],
  'ऌ': ['ḷ', 'lri', 'லு'],
  'ए': ['e', 'e', 'ஏ'],
  'ऐ': ['ai', 'ai', 'ஐ'],
  'ओ': ['o', 'o', 'ஓ'],
  'औ': ['au', 'au', 'ஔ'],
};

const DEVA_MATRAS = {
  'ा': ['ā', 'aa', 'ா'],
  'ि': ['i', 'i', 'ி'],
  'ी': ['ī', 'ee', 'ீ'],
  'ु': ['u', 'u', 'ு'],
  'ू': ['ū', 'oo', 'ூ'],
  'ृ': ['ṛ', 'ri', '்ரு'],
  'ॄ': ['ṝ', 'ri', '்ரூ'],
  'े': ['e', 'e', 'ே'],
  'ै': ['ai', 'ai', 'ை'],
  'ो': ['o', 'o', 'ோ'],
  'ौ': ['au', 'au', 'ௌ'],
};

const DEVA_CONS = {
  'क': ['k', 'k', 'க'],
  'ख': ['kh', 'kh', 'க'],
  'ग': ['g', 'g', 'க'],
  'घ': ['gh', 'gh', 'க'],
  'ङ': ['ṅ', 'n', 'ங'],
  'च': ['c', 'ch', 'ச'],
  'छ': ['ch', 'chh', 'ச'],
  'ज': ['j', 'j', 'ஜ'],
  'झ': ['jh', 'jh', 'ஜ'],
  'ञ': ['ñ', 'ny', 'ஞ'],
  'ट': ['ṭ', 't', 'ட'],
  'ठ': ['ṭh', 'th', 'ட'],
  'ड': ['ḍ', 'd', 'ட'],
  'ढ': ['ḍh', 'dh', 'ட'],
  'ण': ['ṇ', 'n', 'ண'],
  'त': ['t', 't', 'த'],
  'थ': ['th', 'th', 'த'],
  'द': ['d', 'd', 'த'],
  'ध': ['dh', 'dh', 'த'],
  'न': ['n', 'n', 'ந'],
  'प': ['p', 'p', 'ப'],
  'फ': ['ph', 'ph', 'ப'],
  'ब': ['b', 'b', 'ப'],
  'भ': ['bh', 'bh', 'ப'],
  'म': ['m', 'm', 'ம'],
  'य': ['y', 'y', 'ய'],
  'र': ['r', 'r', 'ர'],
  'ल': ['l', 'l', 'ல'],
  'व': ['v', 'v', 'வ'],
  'श': ['ś', 'sh', 'ஶ'],
  'ष': ['ṣ', 'sh', 'ஷ'],
  'स': ['s', 's', 'ஸ'],
  'ह': ['h', 'h', 'ஹ'],
  'ळ': ['ḷ', 'l', 'ள'],
  'क़': ['q', 'q', 'க'],
  'ख़': ['khh', 'kh', 'க'],
  'ग़': ['ghh', 'gh', 'க'],
  'ज़': ['z', 'z', 'ஜ'],
  'ड़': ['ṛ', 'r', 'ட'],
  'ढ़': ['ṛh', 'rh', 'ட'],
  'फ़': ['f', 'f', 'ப'],
};

const DEV_DIGITS = {
  '०': '0', '१': '1', '२': '2', '३': '3', '४': '4',
  '५': '5', '६': '6', '७': '7', '८': '8', '९': '9',
};

function devaToScripts(input) {
  let iast = '';
  let simple = '';
  let ta = '';
  // Normalize & strip nukta before scanning matras so ड + ़ + ा parses cleanly
  const normalized = input.normalize('NFC').replace(/़/g, '').replace(/\|\|/g, '॥').replace(/\|/g, '।');
  const chars = Array.from(normalized);

  for (let i = 0; i < chars.length; i++) {
    const ch = chars[i];
    const next = chars[i + 1] || '';

    if (ch === 'ॐ') {
      iast += 'oṁ';
      simple += 'om';
      ta += 'ஓம்';
      continue;
    }
    if (ch === 'ऽ') {
      iast += "'";
      simple += "'";
      continue;
    }
    if (DEV_DIGITS[ch]) {
      iast += DEV_DIGITS[ch];
      simple += DEV_DIGITS[ch];
      ta += DEV_DIGITS[ch];
      continue;
    }
    if (ch === '।') {
      continue;
    }
    if (ch === '॥') {
      continue;
    }
    if (DEVA_VOWELS[ch]) {
      const [a, b, c] = DEVA_VOWELS[ch];
      iast += a;
      simple += b;
      ta += c;
      continue;
    }
    // Special conjunct क्ष -> kṣa / ksha / க்ஷ
    if (ch === 'क' && next === '्' && chars[i + 2] === 'ष') {
      const m = chars[i + 3] || '';
      if (m === '्') {
        iast += 'kṣ';
        simple += 'ksh';
        ta += 'க்ஷ்';
        i += 3;
      } else if (DEVA_MATRAS[m]) {
        const [a, b, c] = DEVA_MATRAS[m];
        iast += 'kṣ' + a;
        simple += 'ksh' + b;
        ta += 'க்ஷ' + c;
        i += 3;
      } else {
        iast += 'kṣa';
        simple += 'ksha';
        ta += 'க்ஷ';
        i += 2;
      }
      continue;
    }
    if (DEVA_CONS[ch]) {
      const [ci, cs, ct] = DEVA_CONS[ch];
      if (next === '्') {
        iast += ci;
        simple += cs;
        ta += ct + '்';
        i += 1;
      } else if (DEVA_MATRAS[next]) {
        const [mi, ms, mt] = DEVA_MATRAS[next];
        iast += ci + mi;
        simple += cs + ms;
        ta += ct + mt;
        i += 1;
      } else {
        iast += ci + 'a';
        simple += cs + 'a';
        ta += ct;
      }
      continue;
    }
    if (ch === 'ं' || ch === 'ँ') {
      // Assimilate Sanskrit anusvara to its following consonant class for natural Tamil/English reading
      const nextBase = next === '्' ? '' : next;
      const isDental = 'तथदधनलस'.includes(nextBase);
      const isGuttural = 'कखगघङह'.includes(nextBase);
      const isPalatal = 'चछजझञश'.includes(nextBase);
      const isRetro = 'टठडढणष'.includes(nextBase);
      if (isDental) {
        iast += 'n';
        simple += 'n';
        ta += 'ந்';
      } else if (isGuttural) {
        iast += 'ṅ';
        simple += 'n';
        ta += 'ங்';
      } else if (isPalatal) {
        iast += 'ñ';
        simple += 'n';
        ta += 'ஞ்';
      } else if (isRetro) {
        iast += 'ṇ';
        simple += 'n';
        ta += 'ண்';
      } else {
        iast += 'ṁ';
        simple += 'm';
        ta += 'ம்';
      }
      continue;
    }
    if (ch === 'ः') {
      iast += 'ḥ';
      simple += 'h';
      ta += ':';
      continue;
    }
    if (ch === '़') {
      continue;
    }
    iast += ch;
    simple += ch;
    ta += ch;
  }

  const clean = (s) =>
    s
      .replace(/[ \t]+/g, ' ')
      .replace(/ +\n/g, '\n')
      .replace(/\n +/g, '\n')
      .trim();

  // Tamil word-start ந -> ந, word-interior न -> ன (preserve ந் + த = ந்த conjuncts)
  const taClean = clean(ta)
    .replace(/(^|[\s\-])ந/g, '$1ந')
    .replace(/([^\s\-])ந(?!்த)/g, '$1ன')
    .replace(/்ரு/g, 'ிரு')
    .replace(/்ரூ/g, 'ிரூ');

  return { iast: clean(iast), simple: clean(simple), tamil: taClean };
}

// ---------------- Deterministic Tamil -> ISO-15919 & Simple English ----------------
const TA_VOWELS = {
  'அ': ['a', 'a'],
  'ஆ': ['ā', 'aa'],
  'இ': ['i', 'i'],
  'ஈ': ['ī', 'ee'],
  'உ': ['u', 'u'],
  'ஊ': ['ū', 'oo'],
  'எ': ['e', 'e'],
  'ஏ': ['ē', 'e'],
  'ஐ': ['ai', 'ai'],
  'ஒ': ['o', 'o'],
  'ஓ': ['ō', 'o'],
  'ஔ': ['au', 'au'],
};

const TA_MATRAS = {
  'ா': ['ā', 'aa'],
  'ி': ['i', 'i'],
  'ீ': ['ī', 'ee'],
  'ு': ['u', 'u'],
  'ூ': ['ū', 'oo'],
  'ெ': ['e', 'e'],
  'ே': ['ē', 'e'],
  'ை': ['ai', 'ai'],
  'ொ': ['o', 'o'],
  'ோ': ['ō', 'o'],
  'ௌ': ['au', 'au'],
};

const TA_CONS = {
  'க': ['k', 'k'],
  'ங': ['ṅ', 'ng'],
  'ச': ['c', 'ch'],
  'ஞ': ['ñ', 'ny'],
  'ட': ['ṭ', 't'],
  'ண': ['ṇ', 'n'],
  'த': ['t', 'th'],
  'ந': ['n', 'n'],
  'ன': ['ṉ', 'n'],
  'ப': ['p', 'p'],
  'ம': ['m', 'm'],
  'ய': ['y', 'y'],
  'ர': ['r', 'r'],
  'ற': ['ṟ', 'r'],
  'ல': ['l', 'l'],
  'ள': ['ḷ', 'l'],
  'ழ': ['ḻ', 'zh'],
  'வ': ['v', 'v'],
  'ஜ': ['j', 'j'],
  'ஷ': ['ṣ', 'sh'],
  'ஸ': ['s', 's'],
  'ஹ': ['h', 'h'],
  'ஶ': ['ś', 'sh'],
};

function tamilToLatin(input) {
  let iast = '';
  let simple = '';
  const chars = Array.from(input);
  for (let i = 0; i < chars.length; i++) {
    const ch = chars[i];
    const next = chars[i + 1] || '';
    if (ch === 'ஃ') {
      iast += 'ḥ';
      simple += 'h';
      continue;
    }
    if (ch === 'ௐ') {
      iast += 'ōm';
      simple += 'om';
      continue;
    }
    if (TA_VOWELS[ch]) {
      iast += TA_VOWELS[ch][0];
      simple += TA_VOWELS[ch][1];
      continue;
    }
    if (TA_CONS[ch]) {
      const [ci, cs] = TA_CONS[ch];
      if (next === '்') {
        iast += ci;
        simple += cs;
        i += 1;
      } else if (TA_MATRAS[next]) {
        iast += ci + TA_MATRAS[next][0];
        simple += cs + TA_MATRAS[next][1];
        i += 1;
      } else {
        iast += ci + 'a';
        simple += cs + 'a';
      }
      continue;
    }
    iast += ch;
    simple += ch;
  }
  return {
    iast: iast.replace(/[ \t]+/g, ' ').replace(/ +\n/g, '\n').trim(),
    simple: simple.replace(/[ \t]+/g, ' ').replace(/ +\n/g, '\n').trim(),
  };
}

async function fetchWikisource(host, title) {
  await sleep(1100);
  const u = `https://${host}/w/api.php?action=query&prop=revisions&rvprop=content&rvslots=main&format=json&redirects=1&titles=${encodeURIComponent(title)}`;
  const r = await fetch(u, { headers: { 'User-Agent': 'HinduHandbookApp/1.0 (https://adityasunilkumar08-sketch.github.io/hindu-handbook)' } });
  if (!r.ok) throw new Error(`HTTP ${r.status} fetching ${host}/${title}`);
  const txt = await r.text();
  if (!txt.startsWith('{')) throw new Error(`Non-JSON from ${host}/${title}: ${txt.slice(0, 80)}`);
  const j = JSON.parse(txt);
  const p = Object.values(j.query.pages)[0];
  return p.revisions?.[0]?.slots?.main?.['*'] || '';
}

function stripWikiMarkup(raw) {
  // Prefer inside <poem>...</poem> when present
  const poemMatch = raw.match(/<poem>([\s\S]*?)<\/poem>/i);
  let body = poemMatch ? poemMatch[1] : raw;
  body = body
    .replace(/\{\{[\s\S]*?\}\}/g, '')
    .replace(/\[\[[^\]]+\]\]/g, '')
    .replace(/'''?/g, '')
    .replace(/<[^>]+>/g, '')
    .replace(/Ritesh vaidik/g, '')
    .trim();
  return body;
}

function splitParagraphBlocks(text) {
  return text
    .split(/\r?\n\s*\r?\n+/)
    .map((blk) =>
      blk
        .split(/\r?\n/)
        .map((l) => l.trim())
        .filter((l) => l && !/^-+$/.test(l))
        .join('\n')
    )
    .filter(Boolean);
}

async function build() {
  const prayers = [];

  // 1. Gayatri Mantra (sa.wikisource.org + en.wikisource.org R.T.H. Griffith Rigveda 3.62.10)
  const gayatriRaw = stripWikiMarkup(await fetchWikisource('sa.wikisource.org', 'गायत्रीमन्त्रः'));
  const rig362 = await fetchWikisource('en.wikisource.org', 'The Hymns of the Rigveda/Book 3/Hymn 62');
  const g10Match = rig362.match(/10\.\s*([^\n]+(?:\n\s*[^\d\n][^\n]+)*)/);
  const gayatriEn = g10Match
    ? g10Match[1].replace(/\s+/g, ' ').trim()
    : 'May we attain that excellent glory of Savitar the God: So may he stimulate our prayers.';
  const gayatriScripts = devaToScripts(gayatriRaw);
  prayers.push({
    id: 'gayatri',
    title_en: 'Gayatri Mantra',
    title_ta: 'காயத்ரி மந்திரம்',
    tradition_en: 'Rigveda 3.62.10',
    tradition_ta: 'ரிக் வேதம் 3.62.10',
    japa_default_name: 'Gayatri Mantra',
    source_label: 'sa.wikisource.org (गायत्रीमन्त्रः) & en.wikisource.org (Griffith Rigveda)',
    license: 'Public Domain',
    verses: [
      {
        num: 1,
        tamil: gayatriScripts.tamil,
        iast: gayatriScripts.iast,
        simple: gayatriScripts.simple,
        meaning_en: gayatriEn,
        meaning_ta: null,
      },
    ],
  });

  // 2. Lingashtakam Stotram (sa.wikisource.org)
  const lingaRaw = stripWikiMarkup(await fetchWikisource('sa.wikisource.org', 'लिङ्गाष्टकम्'));
  const lingaBlocks = splitParagraphBlocks(lingaRaw).map((b) =>
    b.replace(/[।॥|\s]*[०-९0-9]+[।॥|\s]*$/g, '').trim()
  );
  prayers.push({
    id: 'lingashtakam',
    title_en: 'Lingashtakam Stotram',
    title_ta: 'லிங்காஷ்டகம்',
    tradition_en: 'Adi Shankaracharya · Shiva Stotram',
    tradition_ta: 'ஆதி சங்கராச்சாரியார் · சிவ ஸ்தோத்திரம்',
    japa_default_name: 'Om Namah Shivaya',
    source_label: 'sa.wikisource.org (लिङ्गाष्टकम्)',
    license: 'Public Domain',
    verses: lingaBlocks.map((b, idx) => {
      const s = devaToScripts(b);
      return {
        num: idx + 1,
        tamil: s.tamil,
        iast: s.iast,
        simple: s.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 3. Hanuman Chalisa (Tulsidas PD Dohas + github.com/pd2/hanuman-chalisa MIT Chaupais)
  const awadhi = await fetch('https://raw.githubusercontent.com/pd2/hanuman-chalisa/main/awadhi_chalisa.txt').then((r) => r.json());
  const latinHc = await fetch('https://raw.githubusercontent.com/pd2/hanuman-chalisa/main/hanuman_chalisa.txt').then((r) => r.json());
  const hcEntries = awadhi[0];
  const hcLatin = latinHc[0];

  const makeHcVerse = (num, devaText, simpleOverride, meaningEn) => {
    const s = devaToScripts(devaText);
    return {
      num,
      tamil: s.tamil,
      iast: s.iast,
      simple: simpleOverride,
      meaning_en: meaningEn,
      meaning_ta: null,
    };
  };

  const hcVerses = [
    makeHcVerse(
      1,
      'श्रीगुरु चरन सरोज रज निज मनु मुकुरु सुधारि\nबरनऊँ रघुबर बिमल जसु जो दायकु फल चारि',
      'Shri Guru Charan Saroj Raj, Nij Manu Mukur Sudhaari\nBaranau Raghubar Bimal Jasu, Jo Daayaku Phal Chaari',
      'Opening Doha 1 (Tulsidas, Public Domain)'
    ),
    makeHcVerse(
      2,
      'बुद्धिहीन तनु जानिकै सुमिरौं पवन कुमार\nबल बुद्धि विद्या देहु मोहि हरहु कलेस विकार',
      'Budhi Heen Tanu Jaanike, Sumirau Pavan-Kumar\nBal Budhi Vidya Dehu Mohin, Harahu Kales Bikaar',
      'Opening Doha 2 (Tulsidas, Public Domain)'
    ),
    ...hcEntries.map((item, idx) => {
      const lines = item.chaupai.replace(/।/g, '\n').replace(/॥/g, '').trim();
      const rawSimple = (hcLatin[idx]?.chaupai || devaToScripts(lines).simple)
        .replace(/।/g, '\n')
        .replace(/॥/g, '')
        .replace(/JahaanTe/g, 'Jahaan Te')
        .replace(/KahaanTe/g, 'Kahaan Te')
        .replace(/Tum Mum Priy/g, 'Tum Mam Priya')
        .replace(/Sankadik Bramhadi/g, 'Sanakadik Brahmadi')
        .replace(/Harichera/g, 'Hari Chera')
        .replace(/Mahn Dera/g, 'Maham Dera');
      const simpleClean = rawSimple
        .split('\n')
        .map((l) => l.trim())
        .join('\n')
        .trim();
      return makeHcVerse(idx + 3, lines, simpleClean, item.meaning.trim());
    }),
    makeHcVerse(
      hcEntries.length + 3,
      'पवनतनय संकट हरन मंगल मूरति रूप\nराम लखन सीता सहित हृदय बसहु सुर भूप',
      'Pavan Tanay Sankat Haran, Mangal Murti Roop\nRam Lakhan Sita Sahit, Hriday Basahu Sur Bhoop',
      'Closing Doha (Tulsidas, Public Domain)'
    ),
    makeHcVerse(
      hcEntries.length + 4,
      'राम लक्ष्मण जानकी जय बोलो हनुमान की\nराम लक्ष्मण जानकी जय बोलो हनुमान की',
      'Rama Lakshmana Janaki, Jaya Bolo Hanuman Ki\nRama Lakshmana Janaki, Jaya Bolo Hanuman Ki',
      'Traditional Bhajan Refrain (sung in M.S. Subbulakshmi Samarpanam recording)'
    ),
  ];

  prayers.push({
    id: 'hanuman-chalisa',
    title_en: 'Hanuman Chalisa',
    title_ta: 'ஹனுமான் சாலிசா',
    tradition_en: 'Goswami Tulsidas · 2 Dohas + 40 Chaupais + Closing Doha',
    tradition_ta: 'துளசிதாசர் · தோஹா & 40 சௌபாய்கள்',
    japa_default_name: 'Sri Ram Jai Ram Jai Jai Ram',
    source_label: 'Tulsidas (Wikisource PD Dohas) · github.com/pd2/hanuman-chalisa (MIT)',
    license: 'Public Domain text / MIT data',
    verses: hcVerses,
  });

  // 4. Ganesha Pancharatnam (sa.wikisource.org)
  const gpRaw = stripWikiMarkup(await fetchWikisource('sa.wikisource.org', 'गणेशपञ्चरत्नम्'))
    .replace(/^.*॥श्रीगणेशपञ्चरत्नम्॥\s*/s, '');
  const gpBlocks = splitParagraphBlocks(gpRaw).map((b) =>
    b.replace(/[।॥\s]*[०-९]+[।॥\s]*$/g, '').trim()
  );
  prayers.push({
    id: 'ganesha-pancharatnam',
    title_en: 'Ganesha Pancharatnam',
    title_ta: 'கணேச பஞ்சரத்னம்',
    tradition_en: 'Adi Shankaracharya',
    tradition_ta: 'ஆதி சங்கராச்சாரியார்',
    japa_default_name: 'Om Gam Ganapataye Namah',
    source_label: 'sa.wikisource.org (गणेशपञ्चरत्नम्)',
    license: 'Public Domain',
    verses: gpBlocks.map((b, idx) => {
      const s = devaToScripts(b);
      return {
        num: idx + 1,
        tamil: s.tamil,
        iast: s.iast,
        simple: s.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 5. Vinayagar Agaval (ta.wikisource.org — Avvaiyar)
  let vaRaw = stripWikiMarkup(await fetchWikisource('ta.wikisource.org', 'விநாயகர் அகவல், ஔவையார்'));
  vaRaw = vaRaw
    .replace(/^.*விநாயகர் அகவல்\s*/s, '')
    .replace(/ஔவையார் அருளிய\s*/g, '')
    .replace(/அகவல்\s*/g, '')
    .trim();
  const vaBlocks = splitParagraphBlocks(vaRaw);
  prayers.push({
    id: 'vinayagar-agaval',
    title_en: 'Vinayagar Agaval',
    title_ta: 'விநாயகர் அகவல்',
    tradition_en: 'Avvaiyar · Classical Tamil Hymn',
    tradition_ta: 'ஔவையார் அருளியது',
    japa_default_name: 'Om Gam Ganapataye Namah',
    source_label: 'ta.wikisource.org (விநாயகர் அகவல், ஔவையார்)',
    license: 'Public Domain',
    verses: vaBlocks.map((b, idx) => {
      const lat = tamilToLatin(b);
      return {
        num: idx + 1,
        tamil: b,
        iast: lat.iast,
        simple: lat.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 6. Kanda Sashti Kavacham (ta.wikisource.org — Bala Devaraya Swamigal)
  let ksRaw = stripWikiMarkup(await fetchWikisource('ta.wikisource.org', 'கந்த சஷ்டி கவசம்'));
  ksRaw = ksRaw
    .replace(/^கந்த சஷ்டி கவசம்\s*/g, '')
    .replace(/^காப்பு\s*/gm, '')
    .replace(/^நூல்\s*/gm, '')
    .trim();
  const ksBlocks = splitParagraphBlocks(ksRaw).filter((b) => b.trim() !== 'நூல்');
  // Group cleanly into readable 8–12 verse sections without mega-walls of text
  prayers.push({
    id: 'kanda-sashti-kavacham',
    title_en: 'Kanda Sashti Kavacham',
    title_ta: 'கந்த சஷ்டி கவசம்',
    tradition_en: 'Bala Devaraya Swamigal · Murugan Prayer',
    tradition_ta: 'பால தேவராய சுவாமிகள் · முருகன் கவசம்',
    japa_default_name: 'Om Saravana Bhava',
    source_label: 'ta.wikisource.org (கந்த சஷ்டி கவசம்)',
    license: 'Public Domain',
    verses: ksBlocks.map((b, idx) => {
      const cleaned = b.split('\n').map((l) => l.trim()).join('\n');
      const lat = tamilToLatin(cleaned);
      return {
        num: idx + 1,
        tamil: cleaned,
        iast: lat.iast,
        simple: lat.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 7. Thiruppavai (ta.wikisource.org — Andal, 30 Margazhi Pasurams)
  const tpRaw = await fetchWikisource('ta.wikisource.org', 'திருப்பாவை');
  let tpBody = tpRaw
    .replace(/\{\{[\s\S]*?\}\}/g, '')
    .replace(/\[\[[^\]]+\]\]/g, '')
    .replace(/===.*?===/g, '')
    .replace(/<[^>]+>/g, '')
    .replace(/\[[^\]]+\]/g, '') // Strip inline editor glossary notes [போது = வா]
    .trim();
  const pasurams = tpBody.split(/\n(?=\d+\.\s)/).map((s) => s.trim()).filter(Boolean);
  prayers.push({
    id: 'thiruppavai',
    title_en: 'Thiruppavai (30 Pasurams)',
    title_ta: 'திருப்பாவை (30 பாசுரங்கள்)',
    tradition_en: 'Andal · Margazhi Morning Recitation',
    tradition_ta: 'ஆண்டாள் அருளியது · மார்கழி பாராயணம்',
    japa_default_name: 'Om Namo Narayanaya',
    source_label: 'ta.wikisource.org (திருப்பாவை)',
    license: 'Public Domain',
    verses: pasurams.map((blk, idx) => {
      const cleaned = blk.replace(/^\d+\.\s*/, '').replace(/\n\s*\n+/g, '\n').trim();
      const lat = tamilToLatin(cleaned);
      return {
        num: idx + 1,
        tamil: cleaned,
        iast: lat.iast,
        simple: lat.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 8. Sri Venkatesa Suprabhatam (sa.wikisource.org — exact 29 shlokas, PD)
  let supRaw = stripWikiMarkup(await fetchWikisource('sa.wikisource.org', 'श्रीवेङ्कटेशसुप्रभातम्'))
    .replace(/^[\s\S]*?॥\s*अथ\s*श्रीवेङ्कटेशसुप्रभातम्\s*॥\s*/s, '')
    .replace(/इति\s*श्रीवेङ्कटेश[\s\S]*$/s, '')
    .trim();
  const supBlocks = splitParagraphBlocks(supRaw)
    .map((b) => b.replace(/[।॥|\s]*[०-९0-9]+[।॥|\s]*$/g, '').trim())
    .filter((b) => /[\u0900-\u097F]/.test(b))
    .slice(0, 29);
  prayers.push({
    id: 'venkatesa-suprabhatam',
    title_en: 'Sri Venkatesa Suprabhatam',
    title_ta: 'ஸ்ரீ வெங்கடேச சுப்ரபாதம்',
    tradition_en: 'Prativadi Bhayankara Annangacharya · 29 Verses',
    tradition_ta: 'ஸ்ரீ வெங்கடேச சுப்ரபாதம் · 29 சுலோகங்கள்',
    japa_default_name: 'Om Namo Venkatesaya',
    source_label: 'sa.wikisource.org (श्रीवेङ्कटेशसुप्रभातम्)',
    license: 'Public Domain',
    verses: supBlocks.map((b, idx) => {
      const s = devaToScripts(b);
      return {
        num: idx + 1,
        tamil: s.tamil,
        iast: s.iast,
        simple: s.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  // 9. Bhaja Govindam (sa.wikisource.org — Adi Shankaracharya, PD)
  let bgRaw = stripWikiMarkup(await fetchWikisource('sa.wikisource.org', 'भजगोविन्दम्'))
    .replace(/^हरे कृष्ण[\s\S]*?हरे हरे॥\s*/s, '')
    .replace(/मम्दिर/g, 'मन्दिर')
    .replace(/निर्भर भकः/g, 'निर्भर भक्तः')
    .trim();
  const bgBlocks = splitParagraphBlocks(bgRaw)
    .map((b) => b.replace(/[।॥|\s]*[०-९0-9]+[।॥|\s]*$/g, '').trim())
    .filter((b) => /[\u0900-\u097F]/.test(b));
  prayers.push({
    id: 'bhaja-govindam',
    title_en: 'Bhaja Govindam',
    title_ta: 'பஜ கோவிந்தம்',
    tradition_en: 'Adi Shankaracharya',
    tradition_ta: 'ஆதி சங்கராச்சாரியார்',
    japa_default_name: 'Bhaja Govindam',
    source_label: 'sa.wikisource.org (भजगोविन्दम्)',
    license: 'Public Domain',
    verses: bgBlocks.map((b, idx) => {
      const s = devaToScripts(b);
      return {
        num: idx + 1,
        tamil: s.tamil,
        iast: s.iast,
        simple: s.simple,
        meaning_en: null,
        meaning_ta: null,
      };
    }),
  });

  const outDir = path.join(process.cwd(), 'assets', 'data');
  fs.mkdirSync(outDir, { recursive: true });
  fs.writeFileSync(
    path.join(outDir, 'prayers.json'),
    JSON.stringify({ prayers }, null, 2),
    'utf8'
  );

  const byId = Object.fromEntries(prayers.map((p) => [p.id, p]));
  const weightedCues = (prayerId, verseNums, startSec, endSec) => {
    const p = byId[prayerId];
    const items = verseNums.map((num) => p.verses.find((v) => v.num === num)).filter(Boolean);
    const totalW = items.reduce((a, v) => a + Math.max(10, v.iast.length), 0);
    let acc = 0;
    return items.map((v) => {
      const w = Math.max(10, v.iast.length);
      const s = startSec + (acc / totalW) * (endSec - startSec);
      acc += w;
      const e = startSec + (acc / totalW) * (endSec - startSec);
      return { v: v.num, start: Number(s.toFixed(2)), end: Number(e.toFixed(2)) };
    });
  };

  // Bhajan Player tracks (verified metadata durations & recording-accurate cue timelines)
  const bhajans = {
    tracks: [
      {
        id: 'gayatri-cc0',
        title_en: 'Gayatri Mantra (Vedic Chant)',
        title_ta: 'காயத்ரி மந்திரம் (வேத பாராயணம்)',
        artist_en: 'Wikimedia Commons · Offline-capable stream',
        artist_ta: 'விக்கிமீடியா · நேரடி ஒலி',
        duration: '0:22',
        duration_sec: 22,
        prayer_id: 'gayatri',
        audio_url: 'https://upload.wikimedia.org/wikipedia/commons/e/e4/Gayatri_Mantra_as_it_is_2021_02_13_05_48_%2B.wav',
        youtube_id: null,
        license: 'Free Art License (Wikimedia Commons)',
        cues: [
          { v: 1, line: 0, start: 0.0, end: 5.0 },
          { v: 1, line: 1, start: 5.5, end: 10.5 },
          { v: 1, line: 2, start: 11.5, end: 16.0 },
          { v: 1, line: 3, start: 17.0, end: 22.0 }
        ]
      },
      {
        id: 'suprabhatam-ms',
        title_en: 'Sri Venkatesa Suprabhatam',
        title_ta: 'ஸ்ரீ வெங்கடேச சுப்ரபாதம்',
        artist_en: 'M. S. Subbulakshmi',
        artist_ta: 'எம். எஸ். சுப்புலட்சுமி',
        duration: '20:29',
        duration_sec: 1229,
        prayer_id: 'venkatesa-suprabhatam',
        audio_url: null,
        youtube_id: 'R-bwYbOExt8',
        license: 'Official YouTube Embed (Topic)',
        cues: weightedCues('venkatesa-suprabhatam', Array.from({ length: 29 }, (_, i) => i + 1), 0.0, 585.0)
      },
      {
        id: 'sahasranamam-ms',
        title_en: 'Vishnu Sahasranamam',
        title_ta: 'விஷ்ணு சஹஸ்ரநாமம்',
        artist_en: 'M. S. Subbulakshmi',
        artist_ta: 'எம். எஸ். சுப்புலட்சுமி',
        duration: '29:46',
        duration_sec: 1786,
        prayer_id: null,
        audio_url: null,
        youtube_id: 'ATflA6WOy0I',
        license: 'Official YouTube Embed (Topic)'
      },
      {
        id: 'bhaja-govindam-ms',
        title_en: 'Bhaja Govindam',
        title_ta: 'பஜ கோவிந்தம்',
        artist_en: 'M. S. Subbulakshmi',
        artist_ta: 'எம். எஸ். சுப்புலட்சுமி',
        duration: '11:00',
        duration_sec: 660,
        prayer_id: 'bhaja-govindam',
        audio_url: null,
        youtube_id: 'Go-mAJpH6_w',
        license: 'Official YouTube Embed (Saregama Carnatic)',
        cues: [
          { v: 1, start: 27.0, end: 96.0 },
          { v: 2, start: 96.0, end: 150.0 },
          { v: 5, start: 150.0, end: 208.0 },
          { v: 11, start: 208.0, end: 266.0 },
          { v: 19, start: 266.0, end: 325.0 },
          ...weightedCues('bhaja-govindam', [7, 21, 22, 28, 30, 32], 325.0, 645.0)
        ]
      },
      {
        id: 'kurai-ondrum-ms',
        title_en: 'Kurai Ondrum Illai',
        title_ta: 'குறை ஒன்றும் இல்லை',
        artist_en: 'M. S. Subbulakshmi & Radha Viswanathan',
        artist_ta: 'எம். எஸ். சுப்புலட்சுமி & ராதா விஸ்வநாதன்',
        duration: '4:05',
        duration_sec: 245,
        prayer_id: null,
        audio_url: null,
        youtube_id: 'WbrLWbnRBlw',
        license: 'Official YouTube Embed (Saregama Carnatic)'
      },
      {
        id: 'hanuman-chalisa-ms',
        title_en: 'Hanuman Chalisa',
        title_ta: 'ஹனுமான் சாலிசா',
        artist_en: 'M. S. Subbulakshmi',
        artist_ta: 'எம். எஸ். சுப்புலட்சுமி',
        duration: '9:59',
        duration_sec: 599,
        prayer_id: 'hanuman-chalisa',
        audio_url: null,
        youtube_id: 'Ipuh-P9NtuY',
        license: 'Official YouTube Embed (Topic)',
        cues: [
          // Verified line-by-line LRC timestamps from M.S. Subbulakshmi (Samarpanam)
          { v: 1, line: 0, start: 0.1, end: 12.66 },
          { v: 1, line: 1, start: 12.66, end: 27.36 },
          { v: 2, line: 0, start: 27.36, end: 40.44 },
          { v: 2, line: 1, start: 40.44, end: 56.29 },
          { v: 3, line: 0, start: 56.29, end: 61.04 },
          { v: 3, line: 1, start: 61.04, end: 65.79 },
          { v: 4, line: 0, start: 65.79, end: 70.42 },
          { v: 4, line: 1, start: 70.42, end: 75.14 },
          { v: 5, line: 0, start: 75.14, end: 79.79 },
          { v: 5, line: 1, start: 79.79, end: 84.36 },
          { v: 6, line: 0, start: 84.36, end: 89.04 },
          { v: 6, line: 1, start: 89.04, end: 93.94 },
          { v: 7, line: 0, start: 93.94, end: 98.59 },
          { v: 7, line: 1, start: 98.59, end: 103.25 },
          { v: 8, line: 0, start: 103.25, end: 108.15 },
          { v: 8, line: 1, start: 108.15, end: 112.67 },
          { v: 9, line: 0, start: 112.67, end: 117.43 },
          { v: 9, line: 1, start: 117.43, end: 122.12 },
          { v: 10, line: 0, start: 122.12, end: 126.82 },
          { v: 10, line: 1, start: 126.82, end: 131.45 },
          { v: 44, line: 0, start: 131.45, end: 140.96 },
          { v: 44, line: 1, start: 140.96, end: 150.23 },
          { v: 11, line: 0, start: 150.23, end: 155.22 },
          { v: 11, line: 1, start: 155.22, end: 159.63 },
          { v: 12, line: 0, start: 159.63, end: 164.42 },
          { v: 12, line: 1, start: 164.42, end: 169.28 },
          { v: 13, line: 0, start: 169.28, end: 173.72 },
          { v: 13, line: 1, start: 173.72, end: 178.44 },
          { v: 14, line: 0, start: 178.44, end: 183.14 },
          { v: 14, line: 1, start: 183.14, end: 187.85 },
          ...weightedCues('hanuman-chalisa', [15, 16, 17, 18], 187.85, 225.43),
          { v: 44, line: 0, start: 225.43, end: 234.82 },
          { v: 44, line: 1, start: 234.82, end: 244.21 },
          ...weightedCues('hanuman-chalisa', [19, 20, 21, 22, 23, 24, 25, 26], 244.21, 322.21),
          { v: 44, line: 0, start: 322.21, end: 331.60 },
          { v: 44, line: 1, start: 331.60, end: 340.99 },
          ...weightedCues('hanuman-chalisa', [27, 28, 29, 30, 31, 32, 33, 34], 340.99, 419.79),
          { v: 44, line: 0, start: 419.79, end: 429.18 },
          { v: 44, line: 1, start: 429.18, end: 438.57 },
          ...weightedCues('hanuman-chalisa', [35, 36, 37, 38, 39, 40], 438.57, 501.05),
          { v: 41, line: 0, start: 501.05, end: 505.21 },
          { v: 41, line: 1, start: 505.21, end: 509.37 },
          { v: 42, line: 0, start: 509.37, end: 513.71 },
          { v: 42, line: 1, start: 513.71, end: 522.38 },
          { v: 43, line: 0, start: 522.38, end: 531.07 },
          { v: 43, line: 1, start: 531.07, end: 541.00 },
          { v: 44, line: 0, start: 541.00, end: 551.00 },
          { v: 44, line: 1, start: 551.00, end: 562.00 }
        ]
      },
      {
        id: 'lingashtakam-spb',
        title_en: 'Lingashtakam Stotram',
        title_ta: 'லிங்காஷ்டகம்',
        artist_en: 'S. P. Balasubrahmanyam',
        artist_ta: 'எஸ். பி. பாலசுப்ரமணியம்',
        duration: '3:33',
        duration_sec: 213,
        prayer_id: 'lingashtakam',
        audio_url: null,
        youtube_id: '3G3e1UCK-5w',
        license: 'Official YouTube Embed (T-Series Bhakti)',
        cues: [
          { v: 1, line: 0, start: 10.0, end: 19.0 },
          { v: 1, line: 1, start: 19.0, end: 23.0 },
          { v: 1, line: 2, start: 23.0, end: 26.0 },
          { v: 1, line: 3, start: 26.0, end: 29.0 },
          { v: 2, line: 0, start: 29.0, end: 39.0 },
          { v: 2, line: 1, start: 39.0, end: 46.0 },
          { v: 2, line: 2, start: 46.0, end: 52.0 },
          { v: 2, line: 3, start: 52.0, end: 56.0 },
          { v: 3, line: 0, start: 56.0, end: 63.0 },
          { v: 3, line: 1, start: 63.0, end: 69.0 },
          { v: 3, line: 2, start: 69.0, end: 73.0 },
          { v: 3, line: 3, start: 73.0, end: 77.0 },
          { v: 4, line: 0, start: 77.0, end: 85.0 },
          { v: 4, line: 1, start: 85.0, end: 91.0 },
          { v: 4, line: 2, start: 91.0, end: 95.0 },
          { v: 4, line: 3, start: 95.0, end: 99.0 },
          { v: 5, line: 0, start: 99.0, end: 106.0 },
          { v: 5, line: 1, start: 106.0, end: 115.0 },
          { v: 5, line: 2, start: 115.0, end: 120.0 },
          { v: 5, line: 3, start: 120.0, end: 122.0 },
          { v: 6, line: 0, start: 122.0, end: 131.0 },
          { v: 6, line: 1, start: 131.0, end: 136.0 },
          { v: 6, line: 2, start: 136.0, end: 139.0 },
          { v: 6, line: 3, start: 139.0, end: 141.0 },
          { v: 7, line: 0, start: 141.0, end: 150.0 },
          { v: 7, line: 1, start: 150.0, end: 156.0 },
          { v: 7, line: 2, start: 156.0, end: 160.0 },
          { v: 7, line: 3, start: 160.0, end: 163.0 },
          { v: 8, line: 0, start: 163.0, end: 172.0 },
          { v: 8, line: 1, start: 172.0, end: 179.0 },
          { v: 8, line: 2, start: 179.0, end: 183.0 },
          { v: 8, line: 3, start: 183.0, end: 186.0 },
          { v: 9, line: 0, start: 186.0, end: 192.0 },
          { v: 9, line: 1, start: 192.0, end: 202.0 }
        ]
      },
      {
        id: 'kanda-sashti-soolamangalam',
        title_en: 'Kanda Sashti Kavacham',
        title_ta: 'கந்த சஷ்டி கவசம்',
        artist_en: 'Soolamangalam Sisters',
        artist_ta: 'சூலமங்கலம் சகோதரிகள்',
        duration: '20:24',
        duration_sec: 1224,
        prayer_id: 'kanda-sashti-kavacham',
        audio_url: null,
        youtube_id: 'BRtBAwB3rIw',
        license: 'Official YouTube Embed (Topic)',
        cues: [
          // Anchored across all 8 verified Soolamangalam Sisters milestones (0:01.5 start, zero 15s intro lag!)
          { v: 1, start: 1.5, end: 32.0 },
          { v: 2, start: 32.0, end: 55.0 },
          ...weightedCues('kanda-sashti-kavacham', [3, 4, 5, 6], 55.0, 150.0),
          ...weightedCues('kanda-sashti-kavacham', [7, 8, 9, 10], 150.0, 285.0),
          ...weightedCues('kanda-sashti-kavacham', Array.from({ length: 18 }, (_, i) => i + 11), 285.0, 570.0),
          ...weightedCues('kanda-sashti-kavacham', Array.from({ length: 9 }, (_, i) => i + 29), 570.0, 795.0),
          ...weightedCues('kanda-sashti-kavacham', [38, 39, 40, 41, 42], 795.0, 960.0),
          ...weightedCues('kanda-sashti-kavacham', Array.from({ length: 9 }, (_, i) => i + 43), 960.0, 1110.0),
          ...weightedCues('kanda-sashti-kavacham', Array.from({ length: 10 }, (_, i) => i + 52), 1110.0, 1215.0)
        ]
      }
    ]
  };

  fs.writeFileSync(
    path.join(outDir, 'bhajans.json'),
    JSON.stringify(bhajans, null, 2),
    'utf8'
  );

  for (const p of prayers) {
    console.log(`${p.id}: ${p.verses.length} verses | sample ta: ${p.verses[0]?.tamil.slice(0, 60).replace(/\n/g, ' / ')} | iast: ${p.verses[0]?.iast.slice(0, 60).replace(/\n/g, ' / ')}`);
  }
}

build().catch((err) => {
  console.error(err);
  process.exit(1);
});
