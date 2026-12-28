"""Writes docs/index.html (English) and docs/vi.html (Vietnamese) from make/texts.json."""
import json, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
V = open('Cargo.toml').read().split('version = "')[1].split('"')[0]; T = json.load(open('make/texts.json', encoding='utf8'))
G = 'https://github.com/PureEye108/pure-view-with-ai'; ZIP = f'{G}/releases/download/v{V}/Pure-View-with-Ai-{V}-windows-x64.zip'; S = 'https://pureeye108.github.io/pure-view-with-ai/'
CSS = ''':root{color-scheme:light dark;--b:#f2f6f5;--c:#fff;--t:#14211f;--s:#4c5e5a;--l:#cfdbd8;--a:#0f756f;--h:#0b5a55}@media(prefers-color-scheme:dark){:root{--b:#0e1514;--c:#17211f;--t:#e8f0ee;--s:#a5b6b2;--l:#2a3a37;--a:#57cfc6;--h:#8be6df}}
*{box-sizing:border-box;margin:0}body{font:18px/1.62 "Be Vietnam Pro",system-ui,"Segoe UI",sans-serif;background:var(--b);color:var(--t)}.w{max-width:1160px;margin:0 auto;padding:0 22px}a{color:var(--a)}a:hover{color:var(--h)}a:focus-visible{outline:3px solid #e0a526;outline-offset:3px}
@font-face{font-family:"Be Vietnam Pro";src:url(img/BeVietnamPro-Regular.ttf);font-display:swap}@font-face{font-family:"Be Vietnam Pro";font-weight:600 700;src:url(img/BeVietnamPro-SemiBold.ttf);font-display:swap}
header{display:flex;align-items:center;gap:12px;padding:20px 0}header img{border-radius:10px}header b{font-weight:600}header a{margin-left:auto;padding:8px 0}
.top{padding:26px 0 54px}h1{font-size:clamp(38px,6.4vw,66px);line-height:1.08;letter-spacing:-.02em;font-weight:600;text-wrap:balance}.top p.l{font-size:21px;line-height:1.5;color:var(--s);max-width:62ch;margin:18px 0 26px}
.go{display:flex;flex-wrap:wrap;gap:12px 26px;align-items:center;margin-bottom:34px}.go .d{background:var(--a);color:var(--b);font-weight:600;text-decoration:none;padding:13px 24px;border-radius:10px}.go .d:hover{background:var(--h)}
img.p{width:100%;height:auto;display:block;border-radius:12px;border:1px solid var(--l)}section.r{display:grid;grid-template-columns:5fr 7fr;gap:46px;align-items:center;padding:44px 0}section.r:nth-of-type(even){grid-template-columns:7fr 5fr}section.r:nth-of-type(even)>div{order:2}
h2{font-size:clamp(27px,3.6vw,38px);line-height:1.16;font-weight:600;letter-spacing:-.01em;margin-bottom:14px;text-wrap:balance}section p{color:var(--s)}.k{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,310px),1fr));gap:28px 40px;padding-top:16px}.k h3{font-size:19px;font-weight:600;margin-bottom:4px}
.g{padding:44px 0}footer{border-top:1px solid var(--l);color:var(--s);font-size:16px;padding:26px 0 60px}footer p{margin-bottom:8px;max-width:80ch}@media(max-width:820px){section.r,section.r:nth-of-type(even){grid-template-columns:1fr;gap:20px;padding:30px 0}section.r:nth-of-type(even)>div{order:0}}'''
for l, f, o, oname, code in (('en', 'index.html', 'vi.html', 'Tiếng Việt', 'en'), ('vn', 'vi.html', './', 'English', 'vi')):
    t = T[l]; i = 'en' if l == 'en' else 'vi'
    pic = lambda k: f'<img class="p" src="img/{i}-{k}.webp" width="1280" height="720" alt="" {"" if k == "browse" else "loading=lazy"}>'
    row = lambda k, p: f'<section class="r"><div><h2>{t[k][0]}</h2><p>{t[k][1]}</p></div>{pic(p)}</section>'
    open('docs/' + f, 'w', encoding='utf8').write(f'''<!doctype html><html lang="{code}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{t["page"]}</title><meta name="description" content="{t["lead"]}">
<link rel="canonical" href="{S}{'' if l == 'en' else 'vi.html'}"><link rel="alternate" hreflang="en" href="{S}"><link rel="alternate" hreflang="vi" href="{S}vi.html"><meta property="og:title" content="{t["page"]}"><meta property="og:description" content="{t["lead"]}"><meta property="og:image" content="{S}img/share-{i}.jpg"><meta name="twitter:card" content="summary_large_image"><link rel="icon" href="img/icon.png"><style>{CSS}</style></head><body><div class="w">
<header><img src="img/icon.png" width="44" height="44" alt=""><b>Pure View with Ai</b><a href="{o}">{oname}</a></header><main><div class="top"><h1>{t["t"]}</h1><p class="l">{t["lead"]}</p><div class="go"><a class="d" href="{ZIP}">{t["win"]}</a><a href="{G}">{t["src"]}</a><a href="https://birdnames.pureeye.art/privacy{'#vi' if i == 'vi' else ''}">{t["priv"]}</a></div>{pic("browse").replace('alt=""', f'alt="{t["alt"]}"')}</div>
{row("s1", "name")}{row("s2", "check")}{row("s3", "ai")}<section class="g"><h2>{t["h"]}</h2><div class="k">{"".join(f"<div><h3>{a}</h3><p>{b}</p></div>" for a, b in t["k"])}</div></section></main>
<footer><p>{t["cr"]}</p><p>{t["by"]} <a href="https://pureeye.art">pureeye.art</a></p></footer></div></body></html>''')
print('pages for', V)
