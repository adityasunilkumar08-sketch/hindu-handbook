"""Generate compact offline Bhagavad Gita JSON files from public-domain sources.

Sources (recorded in SOURCES.md):
- Sanskrit verses, Devanagari, chapter structure, and Shri Purohit Swami (1935)
  English translation: github.com/gita/gita (The Unlicense / Public Domain).
- Tamil prose translation: Mahakavi Subramania Bharatiyar (1882-1921, Public Domain),
  via ta.wikisource.org.
"""

import json
import os
import re
import time
import urllib.parse
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_DIR = os.path.join(ROOT, "assets", "data", "gita")
HEADERS = {"User-Agent": "HinduHandbookPWA/1.0 (personal-devotional-app; mailto:dev@example.invalid) Python-urllib/3"}

TAMIL_CHAPTER_PAGES = [
    ("முதல் அத்தியாயம்", "அர்ஜுன விஷாத யோகம்", "துயரத்தில் அர்ஜுனன்"),
    ("இரண்டாம் அத்தியாயம்", "ஸாங்கிய யோகம்", "அறிவும் கடமையும்"),
    ("மூன்றாம் அத்தியாயம்", "கர்ம யோகம்", "செயல் யோகம்"),
    ("நான்காம் அத்தியாயம்", "ஞான கர்ம சந்யாச யோகம்", "ஞானமும் செயலும்"),
    ("ஐந்தாம் அத்தியாயம்", "சந்யாச யோகம்", "துறவு யோகம்"),
    ("ஆறாம் அத்தியாயம்", "தியான யோகம்", "மன ஒருமைப்பாடு"),
    ("ஏழாம் அத்தியாயம்", "ஞான விஞ்ஞான யோகம்", "மெய்யறிவு யோகம்"),
    ("எட்டாம் அத்தியாயம்", "அக்ஷர பிரம்ம யோகம்", "அழிவற்ற பரம்பொருள்"),
    ("ஒன்பதாம் அத்தியாயம்", "ராஜ வித்தியா ராஜ குஹ்ய யோகம்", "அருள்மிகு அரச ஞானம்"),
    ("பத்தாம் அத்தியாயம்", "விபூதி யோகம்", "இறைவனின் பெருமைகள்"),
    ("பதினொன்றாம் அத்தியாயம்", "விசுவரூப தரிசனம்", "விஸ்வரூப தரிசனம்"),
    ("பனிரெண்டாம் அத்தியாயம்", "பக்தி யோகம்", "பக்தி யோகம்"),
    ("பதின்மூன்றாம் அத்தியாயம்", "க்ஷேத்ர க்ஷேத்ரக்ஞ விபாக யோகம்", "உடலும் ஆன்மாவும்"),
    ("பதினான்காம் அத்தியாயம்", "குணத்ரய விபாக யோகம்", "முக்குண இயல்பு"),
    ("பதினைந்தாம் அத்தியாயம்", "புருஷோத்தம யோகம்", "புருஷோத்தம யோகம்"),
    ("பதினாறாம் அத்தியாயம்", "தெய்வாசுர சம்பத் விபாக யோகம்", "தெய்வீக & அசுர இயல்புகள்"),
    ("பதினேழாம் அத்தியாயம்", "சிரத்தாத்ரய விபாக யோகம்", "மூவகை நம்பிக்கை"),
    ("பதினெட்டாம் அத்தியாயம்", "மோக்ஷ சந்யாச யோகம்", "முக்தி & நிறைவுரை"),
]


def fetch(url, post_data=None):
    for attempt in range(4):
        try:
            body = post_data.encode("utf-8") if post_data is not None else None
            req = urllib.request.Request(url, data=body, headers=HEADERS)
            with urllib.request.urlopen(req, timeout=25) as r:
                return r.read().decode("utf-8", "ignore")
        except urllib.error.HTTPError as e:
            if e.code == 429 and attempt < 3:
                wait = int(e.headers.get("Retry-After", "5") or "5")
                print(f"429 throttled on {url[:60]}..., sleeping {wait}s")
                time.sleep(wait + 1)
            else:
                raise
    return ""


# Standard Devanagari -> IAST transliteration for crisp toggle between IAST & Simple Latin
CONSONANTS = {
    "क": "k", "ख": "kh", "ग": "g", "घ": "gh", "ङ": "ṅ",
    "च": "c", "छ": "ch", "ज": "j", "झ": "jh", "ञ": "ñ",
    "ट": "ṭ", "ठ": "ṭh", "ड": "ḍ", "ढ": "ḍh", "ण": "ṇ",
    "त": "t", "थ": "th", "द": "d", "ध": "dh", "न": "n",
    "प": "p", "फ": "ph", "ब": "b", "भ": "bh", "म": "m",
    "य": "y", "र": "r", "ल": "l", "व": "v",
    "श": "ś", "ष": "ṣ", "स": "s", "ह": "h",
    "ळ": "ḷ",
}
INDEP_VOWELS = {
    "अ": "a", "आ": "ā", "इ": "i", "ई": "ī", "उ": "u", "ऊ": "ū",
    "ऋ": "ṛ", "ॠ": "ṝ", "ऌ": "ḷ", "ए": "e", "ऐ": "ai", "ओ": "o", "औ": "au",
}
MATRAS = {
    "ा": "ā", "ि": "i", "ी": "ī", "ु": "u", "ू": "ū",
    "ृ": "ṛ", "ॄ": "ṝ", "ॢ": "ḷ", "े": "e", "ै": "ai", "ो": "o", "ौ": "au",
}
HALANT = "्"
MARKS = {"ं": "ṁ", "ः": "ḥ", "ँ": "m̐", "ऽ": "'"}


def format_sanskrit_deva(text: str) -> str:
    s = (text or "").replace("\r", "").strip()
    s = re.sub(r"[।|]+\s*\d+(?:\.\d+)?\s*[।|]*", " ॥", s)
    s = re.sub(r"(उवाच|नुवाच|ऊचुः)\s*", r"\1\n", s)
    s = re.sub(r"।\s*", " ।\n", s)
    lines = [re.sub(r"\s+", " ", ln).strip() for ln in s.splitlines() if ln.strip()]
    return "\n".join(lines)


def extract_spiritual_meaning(desc: str) -> str:
    if not desc:
        return ""
    m = re.search(r"Commentary\s*(.*)", desc, flags=re.S | re.I)
    body = m.group(1).strip() if m else desc.strip()
    if not body or "No Commentary" in body:
        return ""
    # Fix legacy ASCII conversion artifacts where commas became '?' inside sentences
    body = re.sub(r"\?\s+(?=[a-z(\"'])", ", ", body)
    body = re.sub(r"\?\s+(?=(?:O|I|And|But|He|She|It|They|We|You|Arjuna|Krishna|Lord|Thus|Therefore|Hence|For)\b)", ", ", body)
    body = re.sub(r"\s+", " ", body).strip()
    sentences = re.split(r"(?<=[.!])\s+", body)
    out = []
    total = 0
    for s in sentences:
        if out and total + len(s) > 360:
            break
        out.append(s)
        total += len(s) + 1
    return " ".join(out).strip()


def deva_to_iast(text: str) -> str:
    # Preserve poetic lines cleanly on newlines, dandas, and speaker tags
    text = text.replace("\r", "")
    text = re.sub(r"[।|]+\s*\d+(?:\.\d+)?\s*[।|]*", "\n", text)
    text = text.replace("।", "\n").replace("॥", "\n")
    text = re.sub(r"(उवाच|नुवाच|ऊचुः)\s*", r"\1\n", text)
    lines = []
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line:
            continue
        out = []
        i = 0
        n = len(line)
        while i < n:
            ch = line[i]
            if ch in CONSONANTS:
                out.append(CONSONANTS[ch])
                nxt = line[i + 1] if i + 1 < n else ""
                if nxt == HALANT:
                    i += 2
                    continue
                elif nxt in MATRAS:
                    out.append(MATRAS[nxt])
                    i += 2
                    continue
                else:
                    out.append("a")
            elif ch in INDEP_VOWELS:
                out.append(INDEP_VOWELS[ch])
            elif ch in MARKS:
                out.append(MARKS[ch])
            elif ch == "ॐ":
                out.append("om")
            elif ch in ("।", "॥"):
                pass
            elif ch in (" ", "\t", "-", "—"):
                out.append(" ")
            i += 1
        cleaned = re.sub(r"\s+", " ", "".join(out)).strip()
        if cleaned:
            lines.append(cleaned)
    return "\n".join(lines)


SIMPLE_MAP = {
    "ā": "aa", "ī": "ee", "ū": "oo",
    "ṛ": "ri", "ṝ": "ri", "ḷ": "l",
    "ś": "sh", "ṣ": "sh",
    "ṅ": "ng", "ñ": "ny", "ṇ": "n",
    "ṭ": "t", "ḍ": "d",
    "ṁ": "m", "ṃ": "m", "m̐": "m", "ḥ": "h",
    "ch": "chh", "c": "ch",
}
SIMPLE_RE = re.compile("|".join(sorted(SIMPLE_MAP.keys(), key=len, reverse=True)))


def iast_to_simple(iast: str) -> str:
    return SIMPLE_RE.sub(lambda m: SIMPLE_MAP[m.group(0)], iast)


def clean_wikitext(raw: str) -> str:
    s = raw
    s = re.sub(r"\{\{.*?\}\}", "", s, flags=re.S)
    s = re.sub(r"<ref[^>]*>.*?</ref>", "", s, flags=re.S)
    s = re.sub(r"<[^>]+>", "", s)
    s = re.sub(r"\[\[([^|\]]+\|)?([^\]]+)\]\]", r"\2", s)
    s = s.replace("'''", "").replace("''", "")
    s = re.sub(r"[ \t]+", " ", s)
    return s.strip()


def fetch_tamil_chapters() -> dict[int, dict[int, str]]:
    result: dict[int, dict[int, str]] = {}
    # Single MediaWiki revisions query for all 18 chapters
    titles = "|".join(f"பாரதியாரின் பகவத் கீதை மொழிபெயர்ப்பு/{name}" for name, _, _ in TAMIL_CHAPTER_PAGES)
    form = urllib.parse.urlencode({
        "action": "query",
        "format": "json",
        "prop": "revisions",
        "rvprop": "content",
        "rvslots": "main",
        "titles": titles,
    })
    data = json.loads(fetch("https://ta.wikisource.org/w/api.php", post_data=form))
    pages = data.get("query", {}).get("pages", {})
    by_title = {p.get("title", ""): p for p in pages.values()}
    for idx_offset, (name, _, _) in enumerate(TAMIL_CHAPTER_PAGES):
        ch_num = idx_offset + 1
        title = f"பாரதியாரின் பகவத் கீதை மொழிபெயர்ப்பு/{name}"
        page = by_title.get(title, {})
        revs = page.get("revisions", [])
        wt = revs[0].get("slots", {}).get("main", {}).get("*", "") if revs else ""
        cleaned = clean_wikitext(wt)
        entries: dict[int, str] = {}
        matches = list(re.finditer(r"(?m)^\s*(\d+(?:\s*[-–,]\s*\d+)*)\.\s+", cleaned))
        for m_idx, m in enumerate(matches):
            start_pos = m.end()
            end_pos = matches[m_idx + 1].start() if m_idx + 1 < len(matches) else len(cleaned)
            body = cleaned[start_pos:end_pos].strip()
            body = re.sub(r"\n+", " ", body).strip()
            num_spec = m.group(1)
            parts = [int(p) for p in re.findall(r"\d+", num_spec)]
            if len(parts) == 2 and ("-" in num_spec or "–" in num_spec) and parts[1] > parts[0]:
                for vn in range(parts[0], parts[1] + 1):
                    entries[vn] = body
            else:
                for vn in parts:
                    entries[vn] = body
        result[ch_num] = entries
    return result


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    chapters_raw = json.loads(fetch("https://raw.githubusercontent.com/gita/gita/main/data/chapters.json"))
    verses_raw = json.loads(fetch("https://raw.githubusercontent.com/gita/gita/main/data/verse.json"))
    trans_raw = json.loads(fetch("https://raw.githubusercontent.com/gita/gita/main/data/translation.json"))
    comm_raw = json.loads(fetch("https://raw.githubusercontent.com/gita/gita/main/data/commentary.json"))

    # Public domain English translation: Shri Purohit Swami (1935)
    purohit_by_vid = {}
    sivananda_by_vid = {}
    for t in trans_raw:
        if t.get("lang") != "english":
            continue
        vid = t.get("verse_id")
        if t.get("authorName") == "Shri Purohit Swami":
            purohit_by_vid[vid] = t.get("description", "").strip()
        elif t.get("authorName") == "Swami Sivananda":
            sivananda_by_vid[vid] = t.get("description", "").strip()

    # Swami Sivananda English spiritual commentary / purport
    spirit_by_vid = {}
    for c in comm_raw:
        if c.get("lang") == "english" and c.get("authorName") == "Swami Sivananda":
            spirit_by_vid[c.get("verse_id")] = extract_spiritual_meaning(c.get("description", ""))

    tamil_map = fetch_tamil_chapters()

    chapters_index = []
    verses_by_ch: dict[int, list] = {}
    for v in verses_raw:
        verses_by_ch.setdefault(v["chapter_number"], []).append(v)

    missing_ta_count = 0
    for ch in chapters_raw:
        ch_num = ch["chapter_number"]
        ch_verses = sorted(verses_by_ch.get(ch_num, []), key=lambda x: x["verse_number"])
        ta_verses = tamil_map.get(ch_num, {})
        _, ta_title, ta_sub = TAMIL_CHAPTER_PAGES[ch_num - 1]

        out_verses = []
        for v in ch_verses:
            v_num = v["verse_number"]
            vid = v["id"]
            sa = format_sanskrit_deva(v.get("text", ""))
            iast = deva_to_iast(v.get("text", "")) or v.get("transliteration", "").strip()
            simple = iast_to_simple(iast)
            en = purohit_by_vid.get(vid) or sivananda_by_vid.get(vid) or ""
            spirit = spirit_by_vid.get(vid, "")
            ta = ta_verses.get(v_num, "")
            if not ta:
                missing_ta_count += 1
            out_verses.append({
                "v": v_num,
                "sa": sa,
                "iast": iast,
                "simple": simple,
                "en": en,
                "spirit": spirit,
                "ta": ta,
            })

        chapters_index.append({
            "ch": ch_num,
            "name_en": ch.get("name_translation", "").strip() or ch.get("name_transliterated", "").strip(),
            "name_meaning": ch.get("name_meaning", "").strip(),
            "name_ta": ta_title,
            "sub_ta": ta_sub,
            "verses_count": len(out_verses),
            "summary_en": ch.get("chapter_summary", "").strip(),
        })

        ch_path = os.path.join(OUT_DIR, f"ch_{ch_num:02d}.json")
        with open(ch_path, "w", encoding="utf-8") as f:
            json.dump({"ch": ch_num, "verses": out_verses}, f, ensure_ascii=False, separators=(",", ":"))
        print(f"Ch {ch_num:2d}: {len(out_verses):2d} verses, ta={sum(1 for x in out_verses if x['ta']):2d}, size={os.path.getsize(ch_path)} B")

    idx_path = os.path.join(OUT_DIR, "chapters.json")
    with open(idx_path, "w", encoding="utf-8") as f:
        json.dump(chapters_index, f, ensure_ascii=False, separators=(",", ":"))
    print(f"Wrote {idx_path} ({os.path.getsize(idx_path)} B); missing Tamil verses: {missing_ta_count}")


if __name__ == "__main__":
    main()
