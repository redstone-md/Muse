"""Draws the README banners. Run: python assets/make.py assets"""

import os
import sys

OUT = sys.argv[1]
DIG = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7], [5, 5, 7, 1, 1],
       [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 2, 2, 2], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7]]
FONT = 'font-family="Inter, Segoe UI, Helvetica, Arial, sans-serif"'
MONO = 'font-family="JetBrains Mono, Cascadia Code, Consolas, monospace"'


def badge(x, y, n, s=3):
    ds = str(n)
    pad = 2 * s
    w = len(ds) * 4 * s - s + 2 * pad
    h = 5 * s + 2 * pad
    out = [f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#0c0c0c"/>']
    for i, ch in enumerate(ds):
        ox = x + pad + i * 4 * s
        for r, bits in enumerate(DIG[int(ch)]):
            for c in range(3):
                if bits >> (2 - c) & 1:
                    out.append(f'<rect x="{ox + c * s}" y="{y + pad + r * s}" width="{s}" height="{s}" fill="#fff"/>')
    return "".join(out)


def dots():
    out = []
    for i in range(7):
        for j in range(7):
            r = 1.2 + ((i * j) % 4) * 0.7
            o = 0.35 + ((i + j) % 3) * 0.2
            out.append(f'<circle cx="{14 + i * 12}" cy="{14 + j * 12}" r="{r:.1f}" fill="#8ab4ff" opacity="{o:.2f}"/>')
    return "".join(out)


SCENES = [
    '<rect width="100" height="100" fill="url(#g0)"/><circle cx="66" cy="38" r="14" fill="#ffcf8a"/>'
    '<path d="M0 100 L0 70 L22 52 L40 66 L60 44 L84 64 L100 56 L100 100Z" fill="#3a2440"/>'
    '<path d="M0 100 L0 82 L30 70 L55 84 L80 74 L100 82 L100 100Z" fill="#1d1426"/>',
    '<rect width="100" height="100" fill="#14161c"/><rect x="10" y="12" width="80" height="10" rx="2" fill="#2a2f3a"/>'
    '<rect x="10" y="30" width="36" height="58" rx="3" fill="#1f232c"/><rect x="52" y="30" width="38" height="26" rx="3" fill="#6ee7b7"/>'
    '<rect x="52" y="62" width="38" height="26" rx="3" fill="#1f232c"/><rect x="15" y="40" width="22" height="3" fill="#3b4250"/>'
    '<rect x="15" y="48" width="26" height="3" fill="#3b4250"/><rect x="15" y="56" width="18" height="3" fill="#3b4250"/>',
    '<rect width="100" height="100" fill="#e9e4da"/><text x="50" y="66" text-anchor="middle" font-size="50" font-weight="700" '
    'fill="#111" font-family="Georgia, serif">Aa</text><rect x="20" y="78" width="60" height="2" fill="#111"/>',
    '<rect width="100" height="100" fill="url(#g1)"/>'
    '<path d="M30 100 L30 52 L36 40 L42 52 L42 100Z M44 100 L44 34 L52 18 L60 34 L60 100Z M62 100 L62 48 L68 38 L74 48 L74 100Z" fill="#0b0b12"/>'
    '<rect x="0" y="88" width="100" height="12" fill="#0b0b12"/><rect x="50" y="44" width="4" height="6" fill="#ff7a59"/>',
    '<rect width="100" height="100" fill="#ff5a36"/><circle cx="50" cy="50" r="30" fill="#ffe8d6"/><circle cx="50" cy="50" r="12" fill="#ff5a36"/>',
    '<rect width="100" height="100" fill="#101418"/>' + dots(),
    '<rect width="100" height="100" fill="url(#g2)"/><path d="M0 100 L0 64 C20 56 34 72 52 62 C70 52 82 60 100 54 L100 100Z" fill="#0f3d3e"/>'
    '<path d="M0 100 L0 80 C24 72 44 88 66 78 C80 72 90 76 100 74 L100 100Z" fill="#082526"/>',
    '<rect width="100" height="100" fill="#1a1a1a"/><path d="M50 16 L80 74 L20 74Z" fill="none" stroke="#f5f5f5" stroke-width="3"/>'
    '<circle cx="50" cy="56" r="10" fill="#f5c542"/>',
    '<rect width="100" height="100" fill="#cfd8dc"/><rect x="14" y="14" width="34" height="72" fill="#263238"/>'
    '<rect x="54" y="14" width="32" height="32" fill="#ff6f61"/><rect x="54" y="52" width="32" height="34" fill="#fafafa"/>',
    '<rect width="100" height="100" fill="#0d0d12"/><path d="M18 78 Q50 10 82 78" fill="none" stroke="#a78bfa" stroke-width="5"/>'
    '<path d="M30 78 Q50 34 70 78" fill="none" stroke="#f472b6" stroke-width="5"/><rect x="0" y="78" width="100" height="22" fill="#17171f"/>',
    '<rect width="100" height="100" fill="#f2efe8"/><circle cx="38" cy="44" r="22" fill="#1e3a8a"/>'
    '<circle cx="60" cy="58" r="22" fill="#f59e0b" opacity=".9"/>',
    '<rect width="100" height="100" fill="url(#g3)"/><rect x="18" y="24" width="64" height="52" rx="4" fill="none" stroke="#e0f2fe" stroke-width="1.5" opacity=".8"/>'
    '<circle cx="50" cy="50" r="14" fill="none" stroke="#7dd3fc" stroke-width="2"/><path d="M50 30 L50 70 M30 50 L70 50" stroke="#7dd3fc" stroke-width="1"/>'
    '<rect x="22" y="28" width="16" height="3" fill="#7dd3fc"/>',
]

DEFS = (
    '<defs>'
    '<linearGradient id="g0" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6d3b6e"/><stop offset="1" stop-color="#f08a5d"/></linearGradient>'
    '<linearGradient id="g1" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b2d42"/><stop offset="1" stop-color="#8d99ae"/></linearGradient>'
    '<linearGradient id="g2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#cde8e0"/><stop offset="1" stop-color="#5fa8a0"/></linearGradient>'
    '<linearGradient id="g3" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#0c1a2b"/><stop offset="1" stop-color="#123a5c"/></linearGradient>'
    '<linearGradient id="fade" x1="0" y1="0" x2="1" y2="0"><stop offset=".42" stop-color="#0e0e10"/><stop offset=".62" stop-color="#0e0e10" stop-opacity="0"/></linearGradient>'
    '</defs>'
)


def tile(x, y, size, k, n, s=3):
    return (f'<g transform="translate({x} {y})"><svg width="{size}" height="{size}" viewBox="0 0 100 100">'
            f'{SCENES[k % len(SCENES)]}</svg>{badge(6, 6, n, s)}</g>')


def banner():
    w, h = 1280, 420
    p = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">', DEFS,
         f'<rect width="{w}" height="{h}" fill="#0e0e10"/>', '<g transform="translate(560 -70) rotate(-8)">']
    size, gap, n = 150, 10, 1
    for r in range(4):
        for c in range(5):
            p.append(tile(c * (size + gap) + (r % 2) * 40, r * (size + gap), size, r * 5 + c, n))
            n += 1
    p.append('</g>')
    p.append(f'<rect width="{w}" height="{h}" fill="url(#fade)"/>')
    p.append(f'<text x="72" y="196" {FONT} font-size="112" font-weight="800" letter-spacing="-5" fill="#f4f4f5">muse</text>')
    p.append('<rect x="78" y="222" width="56" height="6" fill="#ff5a36"/>')
    p.append(f'<text x="76" y="270" {FONT} font-size="24" fill="#d4d4d8">Design and concept-art references</text>')
    p.append(f'<text x="76" y="302" {FONT} font-size="24" fill="#d4d4d8">your agent can actually see.</text>')
    p.append(f'<text x="78" y="356" {MONO} font-size="15" fill="#71717a">MCP server · Rust · 7 sources · contact sheets</text>')
    p.append('</svg>')
    return "".join(p)


def flow():
    w, h = 1280, 280
    p = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">', DEFS,
         f'<rect width="{w}" height="{h}" rx="16" fill="#0e0e10"/>',
         f'<text x="56" y="46" {MONO} font-size="13" letter-spacing="2" fill="#71717a">HOW IT WORKS</text>']
    steps = [("search", "“ice cave concept”", "seven sites in parallel"),
             ("sheet", "numbered tiles 1-30", "the agent looks at them"),
             ("expand · view", "be-4 → whole project", "detail at full size"),
             ("board", "board.jpg + board.md", "links and credits kept")]
    bw, gap, x0, y0 = 262, 44, 56, 72
    for i, (t, a, b) in enumerate(steps):
        x = x0 + i * (bw + gap)
        p.append(f'<rect x="{x}" y="{y0}" width="{bw}" height="160" rx="12" fill="#17171b" stroke="#2a2a30"/>')
        for j in range(4):
            p.append(f'<g transform="translate({x + 20 + j * 34} {y0 + 20})"><svg width="28" height="28" viewBox="0 0 100 100">'
                     f'{SCENES[(i * 3 + j) % len(SCENES)]}</svg></g>')
        p.append(badge(x + bw - 40, y0 + 22, i + 1, 3))
        p.append(f'<text x="{x + 20}" y="{y0 + 88}" {FONT} font-size="24" font-weight="700" fill="#f4f4f5">{t}</text>')
        p.append(f'<text x="{x + 20}" y="{y0 + 116}" {MONO} font-size="14" fill="#ff8a6b">{a}</text>')
        p.append(f'<text x="{x + 20}" y="{y0 + 142}" {FONT} font-size="15" fill="#a1a1aa">{b}</text>')
        if i < 3:
            ax = x + bw + 7
            p.append(f'<path d="M{ax} {y0 + 80} L{ax + 28} {y0 + 80}" stroke="#52525b" stroke-width="2"/>'
                     f'<path d="M{ax + 22} {y0 + 74} L{ax + 29} {y0 + 80} L{ax + 22} {y0 + 86}" fill="none" stroke="#52525b" stroke-width="2"/>')
    p.append('</svg>')
    return "".join(p)


def social():
    # 1280x640 preview for the repository card.
    w, h = 1280, 640
    p = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">', DEFS,
         f'<rect width="{w}" height="{h}" fill="#0e0e10"/>', '<g transform="translate(560 -60) rotate(-8)">']
    size, gap, n = 170, 12, 1
    for r in range(5):
        for c in range(5):
            p.append(tile(c * (size + gap) + (r % 2) * 46, r * (size + gap), size, r * 5 + c + 2, n, 4))
            n += 1
    p.append('</g>')
    p.append(f'<rect width="{w}" height="{h}" fill="url(#fade)"/>')
    p.append(f'<text x="80" y="300" {FONT} font-size="150" font-weight="800" letter-spacing="-7" fill="#f4f4f5">muse</text>')
    p.append('<rect x="88" y="332" width="72" height="8" fill="#ff5a36"/>')
    p.append(f'<text x="84" y="392" {FONT} font-size="30" fill="#d4d4d8">Design references your agent can see.</text>')
    p.append(f'<text x="86" y="452" {MONO} font-size="18" fill="#71717a">MCP server · Rust · 7 sources</text>')
    p.append('</svg>')
    return "".join(p)


os.makedirs(OUT, exist_ok=True)
for name, fn in [("banner.svg", banner), ("flow.svg", flow), ("social.svg", social)]:
    with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
        f.write(fn())
