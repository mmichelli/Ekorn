#!/usr/bin/env python3
"""Builds the website (site/).  Norwegian is the main language; /en/ has the
front page and how-it-works.

    python3 web/build.py

Edit here (and in pages.py, guide.py, en.py), not in site/*.html.  Standard
library only.  Pages are written with links from the site's root ("/img/x");
the last step turns them into relative links, so the site works under any
address (a project page on GitHub Pages, a domain of its own, or a folder).
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "site")
V = "11"  # bump when style.css or a picture changes, so browsers fetch them again

# The name may change.  It is written here and nowhere else in the pages'
# frame; the texts use {N}.  See design/README.md for the other places.
NAME = "Ekorn"
MASCOT = "ekornet"  # the mascot has no name of its own; alt texts say "Ekornet"
REPO = "https://github.com/mmichelli/ekorn"
RELEASES = REPO + "/releases/latest"
SITE = os.environ.get("SITE_URL", "https://ekorn.michelli.no").rstrip("/")
LOOKED_UP = "18. desember 2026"  # the day the paragraphs were read, with the law lookup (`ekorn lov`)
LOOKED_UP_EN = "18 December 2026"  # the same day, for the English pages: change the two together
DOCS = REPO + "/blob/main/docs/"  # the docs on GitHub: maskinporten.md, lagring.md and the rest

# What the app does on the network, said the same way everywhere.  Long form for
# the pages about privacy, short form for the promise at the foot of each page.
NET_NO = ("Regnskapet ligger i en mappe på maskinen din. Appen kontakter ingen av seg selv, bare når du ber om det: "
          "når du søker opp selskapet i Brønnøysundregistrene, henter årets transaksjoner fra banken Folio, sender inn til myndighetene, "
          "lager kopier på lagringsstedene dine, eller henter lovtekst fra Lovdata. "
          "Har du bedt om at arbeidskopien holdes oppdatert, sender appen den til lagringsstedene mens du arbeider. "
          "Du trenger ingen konto, og ingenting du gjør, blir sporet.")
NET_EN = ("The books live in a folder on your computer. The app contacts nothing on its own, only when you ask it to: "
          "to look the company up in Brønnøysundregistrene, to fetch the year's transactions from Folio if that is your bank, "
          "to submit to the authorities, to copy the year to your storage places, or to fetch the text of a law from Lovdata. "
          "If you have asked it to keep the working copy up to date, it sends that copy to your storage places while you work. "
          "You need no account, and nothing you do is tracked.")

SLUG = {
    "no": {
        "home": "", "check": "passer-det/", "how": "slik-gar-et-ar/", "app": "veiledning/", "uses": "situasjoner/", "why": "hvorfor/",
        "faq": "sporsmal/", "download": "kom-i-gang/", "private": "personvern/", "limits": "grenser/", "credits": "takk/", "terms": "vilkar/",
        "alt": "alternativer/", "accountant": "for-regnskapsforer/", "send": "sende-inn/", "storage": "driv-et-lagringssted/",
        "first": "forste-ar/", "needacc": "ma-jeg-ha-regnskapsforer/", "deadline": "fristen-naermer-seg/", "received": "mottatt-utbytte/",
        "loan": "lan-mellom-deg-og-selskapet/", "payout": "utbytte-til-deg-selv/", "review": "regnskapsforeren-ser-over/",
        "guide": "regnskap-for-holdingselskap/",
    },
    "en": {
        "home": "en/", "check": "en/does-it-fit/", "how": "en/how-it-works/", "app": "en/the-app/", "uses": "en/situations/", "why": "en/why/",
        "faq": "en/questions/", "download": "en/get-started/", "private": "en/privacy/", "limits": "en/limits/", "credits": "en/credits/", "terms": "en/terms/",
        "alt": "en/alternatives/", "accountant": "en/for-accountants/", "send": "en/submitting/", "storage": "en/run-a-storage-place/",
        "first": "en/first-year/", "needacc": "en/do-i-need-an-accountant/", "deadline": "en/deadline-approaching/", "received": "en/dividend-received/",
        "loan": "en/money-between-you-and-the-company/", "payout": "en/paying-yourself-a-dividend/", "review": "en/accountant-review/",
        "guide": "en/holding-company-accounts/",
    },
}
# The guide's chapters in English: the Norwegian slug is the key, so a chapter and its translation are twins.
GUIDE_EN = {
    "aret-steg-for-steg": "the-year-in-order", "tre-innsendinger-og-frister": "what-to-file-and-when", "bokforingsmodellen": "what-is-booked-line-by-line",
    "datterselskap-eller-andre-aksjer": "the-shares-the-company-owns", "bilag": "supporting-documents", "lan-fra-eier": "lending-the-company-money",
    "utbytte-og-dekning": "how-much-dividend-the-company-can-pay", "fritaksmetoden": "the-participation-exemption", "skatt-og-underskudd": "tax-and-losses-from-earlier-years",
    "arsregnskapet": "the-annual-accounts", "protokollen": "the-general-meeting-and-its-minutes", "saf-t": "saf-t-and-the-rule-changes-from-2027",
    "lasing-og-oppbevaring": "locking-and-keeping-the-year", "sikkerhetskopi": "backups", "sporsmal-til-regnskapsforer": "what-to-ask-your-accountant",
    "ordliste": "glossary",
}
for key, slug in GUIDE_EN.items():
    SLUG["no"]["guide:" + key] = SLUG["no"]["guide"] + key + "/"
    SLUG["en"]["guide:" + key] = SLUG["en"]["guide"] + slug + "/"
NAV = [("check", "Passer det?"), ("how", "Slik går et år"), ("guide", "Regnskapsguiden"), ("private", "Personvern"), ("faq", "Spørsmål")]
NAV_EN = [("check", "Does it fit?"), ("how", "How a year goes"), ("guide", "Bookkeeping guide"), ("private", "Privacy"), ("faq", "Questions")]
ENTRIES = [("first", "Første år med holdingselskap"), ("needacc", "Må jeg ha regnskapsfører?"), ("deadline", "Fristen nærmer seg"),
           ("received", "Selskapet har fått utbytte"), ("loan", "Lån mellom deg og selskapet"), ("payout", "Utbytte til deg selv"),
           ("review", "Regnskapsføreren skal se over")]
ENTRIES_EN = [("first", "Your holding company's first year"), ("needacc", "Do I need an accountant?"), ("deadline", "The deadline is close"),
              ("received", "The company has received a dividend"), ("loan", "Money between you and the company"), ("payout", "Paying yourself a dividend"),
              ("review", "Having an accountant look it over")]

META = {}  # page -> (title, description, headline on the share picture); filled by the page modules


def url(lang, page):
    if page not in SLUG[lang]:
        page = "home"
    return "/" + SLUG[lang][page]


def u(page):
    return url("no", page)


def e(page):
    """A link to a page of the English site."""
    return url("en", page)


def ge(key, text):
    """A link to a chapter of the English guide, by the chapter's Norwegian slug."""
    return a("/" + SLUG["en"]["guide"] + GUIDE_EN[key] + "/", text)


def a(href, text):
    return f'<a href="{href}">{text}</a>'


def esc(x):
    return x.replace("&", "&amp;").replace('"', "&quot;").replace("<", "&lt;")


def flag(lang):
    return f'<img class="flag" src="/img/flag-{"no" if lang == "no" else "gb"}.svg" alt="" width="22" height="16">'


def shell(lang, page, body, path=None):
    title, desc, headline = (esc(x) for x in META[(lang, page)])
    path = path if path is not None else SLUG[lang][page]
    other = "en" if lang == "no" else "no"
    twin = page in SLUG[other]
    t = (lambda no, en: no if lang == "no" else en)
    nav = "".join(f'<a href="{url(lang, p)}"{" aria-current=\"page\"" if p == page or (p == "guide" and page.startswith("guide")) else ""}>{n}</a>'
                  for p, n in (NAV if lang == "no" else NAV_EN))
    switch = f'<a class="lang-switch" href="{url(other, page)}" hreflang="{other}" lang="{other}">{flag(other)}{"English" if other == "en" else "Norsk"}</a>'
    alternates = ""
    if twin:
        alternates = (f'<link rel="alternate" hreflang="no" href="{SITE}{url("no", page)}">\n<link rel="alternate" hreflang="en" href="{SITE}{url("en", page)}">\n'
                      f'<link rel="alternate" hreflang="x-default" href="{SITE}{url("no", page)}">\n')
    share = page.replace("guide:", "guide-") + ("-en" if lang == "en" else "")
    if lang == "no":
        foot = f"""<p class="motto">Legger hver nøtt på plass. <span>Holder orden i forrådet.</span></p>
  <div class="footer-cols">
    <div><p class="footer-h">Hva bringer deg hit?</p>{"".join(a(u(p), n) for p, n in ENTRIES)}</div>
    <div><p class="footer-h">{NAME}</p>{"".join(a(u(p), n) for p, n in NAV)}{a(u("app"), "Appen i bilder")}{a(u("send"), "Sende inn")}{a(u("storage"), "Driv et lagringssted")}{a(u("alt"), f"{NAME} og alternativene")}{a(u("accountant"), "For regnskapsføreren")}{a(u("download"), "Kom i gang")}</div>
    <div><p class="footer-h">Det med liten skrift</p>{a(u("limits"), "Grenser og ansvar")}{a(u("credits"), "Takk til")}{a(u("terms"), "Vilkår")}{a(REPO, "Kildekode")}{a(REPO + "/blob/main/DEVELOPERS.md", "For utviklere")}</div>
  </div>
  <p class="fine">{NAME} er gratis og åpen kildekode, med MIT-lisens. {NAME} er et hjelpeverktøy, ikke en regnskapsfører: det appen lager må kontrolleres før det sendes inn. Dette nettstedet setter ingen informasjonskapsler og har ingen sporing.</p>"""
    else:
        foot = f"""<p class="motto">Every nut squirrelled away. <span>Nothing lost when winter comes.</span></p>
  <div class="footer-cols">
    <div><p class="footer-h">What brings you here?</p>{"".join(a(e(p), n) for p, n in ENTRIES_EN)}</div>
    <div><p class="footer-h">{NAME}</p>{"".join(a(e(p), n) for p, n in NAV_EN)}{a(e("app"), "The app in pictures")}{a(e("send"), "Submitting")}{a(e("storage"), "Run a storage place")}{a(e("alt"), f"{NAME} and the alternatives")}{a(e("accountant"), "For accountants")}{a(e("download"), "Get started")}</div>
    <div><p class="footer-h">Fine print</p>{a(e("limits"), "Limits and responsibility")}{a(e("credits"), "Credits")}{a(e("terms"), "Terms")}{a(REPO, "Source")}{a(REPO + "/blob/main/DEVELOPERS.md", "For developers (in Norwegian)")}</div>
  </div>
  <p class="fine">{NAME} is free and open source under the MIT licence. It is a tool, not an accountant: check what it produces before you file it. {NAME} is Norwegian for squirrel. This site sets no cookies and runs no analytics.</p>"""
    return f"""<!doctype html>
<html lang="{"nb" if lang == "no" else "en"}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{desc}">
<link rel="canonical" href="{SITE}/{path}">
{alternates}<meta property="og:type" content="website">
<meta property="og:site_name" content="{NAME}">
<meta property="og:locale" content="{t("nb_NO", "en_GB")}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta property="og:url" content="{SITE}/{path}">
<meta property="og:image" content="{SITE}/img/share/{share}.jpg?v={V}">
<meta property="og:image:type" content="image/jpeg">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="{headline}">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#F5F6F3" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#12161E" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/img/favicon.png?v={V}" sizes="64x64" type="image/png">
<link rel="apple-touch-icon" href="/img/apple-touch-icon.png?v={V}">
<link rel="preload" href="/fonts/schibsted-grotesk.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/style.css?v={V}">
</head>
<body>

<header class="bar">
  <a class="brand" href="{url(lang, "home")}"><img src="/img/mark.webp?v={V}" alt="" width="40" height="40"><span>{NAME}</span></a>
  <nav aria-label="{t("Sidene", "Pages")}">{nav}</nav>
  <div class="bar-side">
    <a class="nav-get" href="{url(lang, "download")}">{t("Kom i gang", "Get started")}</a>
    {switch}
  </div>
</header>

<main>
{body}
</main>

<footer>
  {foot}
</footer>

</body>
</html>
"""


def relative(html, path):
    """Links are written from the root; a page two folders down needs ../../ instead."""
    up = "../" * path.count("/")
    def fix(m):
        rest = m.group(3)
        return f'{m.group(1)}="{up}{rest}"' if (up or rest) else f'{m.group(1)}="./"'
    return re.sub(r'\b(href|src|srcset)="(/)(?!/)([^"]*)"', fix, html)


# ---- The parts pages are made of (the same parts as the sister site). ------

def scene(name, alt="", eager=False):
    """A drawn scene: by day, or by evening in dark mode."""
    load = "" if eager else ' loading="lazy"'
    return (f'<picture class="scene"><source srcset="/img/scene-{name}-evening.webp?v={V}" media="(prefers-color-scheme: dark)">'
            f'<img src="/img/scene-{name}-day.webp?v={V}" alt="{alt}" width="1200" height="896"{load}></picture>')


def pose(name):
    return f'<img class="pose" src="/img/pose-{name}.webp?v={V}" alt="" loading="lazy">'


def shot(name, alt, caption=""):
    cap = f'<figcaption class="fine">{caption}</figcaption>' if caption else ""
    return (f'<figure class="shot"><a href="/img/guide/{name}.webp?v={V}"><img src="/img/guide/{name}.webp?v={V}" alt="{alt}" width="1100" height="760" loading="lazy"></a>{cap}</figure>')


def facts(items):
    return '<dl class="facts">' + "".join(f"<div><dt>{h}</dt><dd>{p}</dd></div>" for h, p in items) + "</dl>"


def rows(items):
    return '<ul class="rows">' + "".join(f'<li><h3>{h}</h3><p>{p}</p><p class="row-note">{n}</p></li>' for h, p, n in items) + "</ul>"


def cards(items, cls="cards"):
    out = []
    for it in items:
        extra = f'<p class="card-foot">{it[2]}</p>' if len(it) > 2 and it[2] else ""
        out.append(f"<div><h3>{it[0]}</h3><p>{it[1]}</p>{extra}</div>")
    return f'<div class="{cls}">' + "".join(out) + "</div>"


def table(head, body, cls=""):
    th = "".join(f"<th>{h}</th>" for h in head)
    # data-label: on a phone each row is shown as a card, with the column's heading over each cell
    labels = [f' data-label="{re.sub("<[^>]+>", "", h)}"' if h else "" for h in head]
    tr = "".join("<tr>" + "".join(f"<td{label}>{c}</td>" for label, c in zip(labels, r)) + "</tr>" for r in body)
    return f'<div class="table-wrap{" " + cls if cls else ""}"><table><thead><tr>{th}</tr></thead><tbody>{tr}</tbody></table></div>'


def more(page, label):
    return f'<p class="more-link"><a href="{u(page)}">{label}</a></p>'


def job(text):
    return f'<p class="job">{text}</p>'


def page_head(h1, lede, picture="", alt=""):
    if not picture:
        return f'<section class="page-head plain"><h1>{h1}</h1><p class="lede">{lede}</p></section>'
    return f'<section class="page-head"><div><h1>{h1}</h1><p class="lede">{lede}</p></div>{scene(picture, alt, eager=True)}</section>'


def phase(title, items, cls=""):
    return f'<section class="phase{cls}"><h2>{title}</h2>{facts(items)}</section>'


def section(title, inner, wide=False):
    return f'<section class="more{" wide" if wide else ""}"><h2>{title}</h2>{inner}</section>'


# Marks the visitor's own system in the download cards. Runs in the browser and sends nothing;
# without it, or on a phone, the three cards look alike.
YOUR_SYSTEM = """<script>
(function () {
  var ua = navigator.userAgent;
  if (/Android|iPhone|iPad|CrOS/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return;
  var system = /Windows/.test(ua) ? "windows" : /Macintosh/.test(ua) ? "mac" : /Linux/.test(ua) ? "linux" : "";
  var card = document.querySelector('.platforms [data-system="' + system + '"]');
  if (!card) return;
  card.classList.add("yours");
  card.parentNode.classList.add("known");
  card.parentNode.prepend(card);
})();
</script>"""


def faq_block(qa):
    return '<section class="faq">' + "".join(f"<details><summary>{q}</summary><p>{ans}</p></details>" for q, ans in qa) + "</section>"


def term(title, text):
    return f'<figure class="panel term"><p class="vault-bar"><span class="dots"><i></i><i></i><i></i></span><span class="path">{title}</span></p><pre>{text}</pre></figure>'


def kv(title, items, note=""):
    body = "".join(f'<div><dt>{k}</dt><dd{" class=\"on\"" if on else ""}>{v}</dd></div>' for k, v, on in items)
    return f'<figure class="panel"><p class="panel-title">{title}</p><dl class="kv">{body}</dl>{f"<p class=\"fine\">{note}</p>" if note else ""}</figure>'


def limits_line(lang="no"):
    """Said on every page that explains a rule or sells the app."""
    if lang == "en":
        return (f'<div class="note-box warn"><p><strong>{NAME} is a tool, not an accountant.</strong> It keeps the books only for passive holding companies, '
                f'submitting from the app is new and should be tried against the test environment first, and what it produces must be checked before it is filed. '
                f'Have an accountant look over the first year. {a(e("limits"), "Limits and responsibility")}.</p></div>')
    return (f'<div class="note-box warn"><p><strong>{NAME} er et hjelpeverktøy, ikke en regnskapsfører.</strong> Den fører bare passive holdingselskaper, '
            f'innsendingen fra appen er ny og bør prøves mot testmiljøet først, og det den lager må kontrolleres før innsending. La en regnskapsfører se over det første året. '
            f'{a(u("limits"), "Grenser og ansvar")}.</p></div>')


def closing(lang="no"):
    if lang == "en":
        return f"""
<section class="get-it">
  <div class="get-it-inner">
    <h2>Get the year done</h2>
    <p class="get"><a class="button" href="{url("en", "download")}">Get started</a><a href="{e("check")}">Does it fit your company?</a></p>
    <ul class="promise">
      <li><strong>It costs nothing.</strong> There is no account to open and no subscription to pay.</li>
      <li><strong>It runs on your computer.</strong> The books stay with you, and the app contacts nothing until you ask it to.</li>
      <li><strong>Its code is open.</strong> Anyone can read exactly what it does with your figures.</li>
    </ul>
  </div>
</section>"""
    return f"""
<section class="get-it">
  <div class="get-it-inner">
    <h2>Få året ferdig</h2>
    <p class="get"><a class="button" href="{u("check")}">Sjekk om selskapet passer</a><a href="{u("download")}">Last ned og kom i gang</a></p>
    <ul class="promise">
      <li><strong>Den koster ingenting.</strong> Du oppretter ingen konto og betaler ikke abonnement.</li>
      <li><strong>Den kjører på din maskin.</strong> Regnskapet blir hos deg, og appen kontakter ingen før du ber om det.</li>
      <li><strong>Koden er åpen.</strong> Hvem som helst kan lese nøyaktig hva den gjør med tallene dine.</li>
    </ul>
  </div>
</section>"""


def write(path, html):
    full = os.path.join(ROOT, path, "index.html")
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, "w") as f:
        f.write(relative(html.replace("{N}", NAME), path))
    print("wrote", os.path.relpath(full, ROOT))


def main():
    import pages
    import guide
    import en
    import en_pages
    import en_entries
    import guide_en

    made = []
    for page, make in pages.PAGES.items():
        write(SLUG["no"][page], shell("no", page, make()))
        made.append(SLUG["no"][page])
    for path, page, body in guide.build():
        write(path, shell("no", page, body, path))
        made.append(path)
    for page, make in {**en.PAGES, **en_pages.PAGES, **en_entries.PAGES}.items():
        write(SLUG["en"][page], shell("en", page, make()))
        made.append(SLUG["en"][page])
    for path, page, body in guide_en.build():
        write(path, shell("en", page, body, path))
        made.append(path)
    with open(os.path.join(ROOT, "sitemap.xml"), "w") as f:
        f.write('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
                + "".join(f"  <url><loc>{SITE}/{p}</loc></url>\n" for p in made) + "</urlset>\n")
    with open(os.path.join(ROOT, "robots.txt"), "w") as f:
        f.write(f"User-agent: *\nAllow: /\nSitemap: {SITE}/sitemap.xml\n")
    with open(os.path.join(ROOT, "404.html"), "w") as f:
        f.write(f'<!doctype html><html lang="nb"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Fant ikke siden</title>'
                f'<link rel="stylesheet" href="{SITE}/style.css"><main><section class="page-head plain"><h1>Fant ikke siden</h1>'
                f'<p class="lede">Den kan ha fått nytt navn. <a href="{SITE}/">Til forsiden</a></p></section></main></html>\n')
    with open(os.path.join(ROOT, ".nojekyll"), "w") as f:
        f.write("")
    print(len(made), "pages")


if __name__ == "__main__":
    import build  # the page modules import this file as "build": run that copy, so there is one META
    build.main()
