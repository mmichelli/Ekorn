"""The Norwegian pages outside the guide: the front page, the pages in the menu,
the pages for the situations people arrive from, and the small print."""
from build import (DOCS, ENTRIES, LOOKED_UP, META, NAME, NET_NO, RELEASES, REPO, a, cards, closing, facts, YOUR_SYSTEM, faq_block, job, kv, limits_line, more, page_head, phase,
                   pose, rows, scene, section, shot, table, term, u)

UPSTREAM = "https://github.com/olefredrik/Bodil"
WENCHE = "https://github.com/olefredrik/Wenche"
G = "/regnskap-for-holdingselskap/"  # the guide's chapters live under this


def g(slug, text):
    return a(G + slug + "/", text)


def ask_panel():
    """The wizard's own question, word for word from the app, with the example company."""
    return """<figure class="panel ask" aria-label="Veiviseren spør hva en utbetaling til eier var">
    <p class="step">Før 2025 · steg 5 av 12</p>
    <p class="q">15.06.2025 gikk det ut 10 000 kr med teksten «Utbytte til aksjonaer». Hva er dette?</p>
    <p class="why">Det går penger til eier uten at det står et avsatt utbytte fra i fjor som dekker dem. Bare du vet hva utbetalingen er.</p>
    <ul>
      <li><b>Nedbetaling av lånet selskapet har fra deg</b>Reduserer «lån fra aksjonær». Verken resultat eller egenkapital påvirkes, og det er ikke utbytte.</li>
      <li><b>Utbytte vedtatt i år, med vedtak datert senest 15.06.2025</b>Reduserer egenkapitalen i år og går i aksjonærregisteroppgaven. Protokollen fra møtet som vedtok det, er bilaget.</li>
      <li class="stop"><b>Lån fra selskapet til deg</b>En fordring på aksjonær er utenfor det {N} fører, og har egne skatteregler.<span>Velger du dette, stopper veiviseren: en regnskapsfører må føre året.</span></li>
      <li class="stop"><b>Annen tilbakebetaling av innbetalt kapital</b>For eksempel en nedsetting av aksjekapitalen. Det krever egne vedtak og er utenfor det {N} fører.<span>Velger du dette, stopper veiviseren.</span></li>
    </ul>
    <p class="fine" style="padding-top:1rem">Slik stiller appen spørsmålet, her med eksempelselskapet som følger med appen.</p>
  </figure>"""


def deadlines_panel():
    return kv("Fire frister i året", [
        ("Aksjonærregisteroppgaven<small>RF-1086, til Skatteetaten</small>", "31. januar", False),
        ("Skattemeldingen<small>med næringsspesifikasjon, til Skatteetaten</small>", "31. mai", False),
        ("Ordinær generalforsamling<small>godkjenner regnskapet, vedtar utbytte</small>", "30. juni", False),
        ("Årsregnskapet<small>til Regnskapsregisteret i Brønnøysund</small>", "31. juli", False),
    ], "Faller fristen til Skatteetaten på en lørdag, søndag eller helligdag, flyttes den til neste virkedag (skatteforvaltningsloven § 5-5), og {N} viser deg den nye datoen. Fristen til Regnskapsregisteret flytter seg ikke, og gebyret begynner å løpe 1. august. Trykker du «Legg til i kalenderen» i {N}, får du fristene for de neste ti årene inn i kalenderen din, med et varsel før hver av dem.")


def where_panel():
    return kv("Hvor dataene dine ligger", [
        ("Regnskapet og bankfila", "I en mappe på din egen maskin", True),
        ("Bilagene", "I den samme mappa", True),
        ("Fødselsnummeret ditt", "Står aldri i regnskapet, protokollen eller loggen", True),
        ("Sikkerhetskopiene", "Kryptert, på lagringssteder du velger selv", True),
        ("Internett", "Brukes bare når du ber om det", True),
        ("Innsendingen", "Går fra appen når du har bekreftet", False),
    ], "Fra appen går innsendingen rett fra maskinen din til myndighetene, uten noe mellomledd som får se tallene eller fødselsnummeret. " + a(u("private"), "Les hva som forlater maskinen, og når") + ".")


def status_panel():
    """The status as `ekorn` prints it: ✓ done, ○ not yet, and the next step."""
    return term("ekorn", """<span class="cmd">$ ekorn</span>
2025  <span class="ok">✓</span> Bankeksport  <span class="ok">✓</span> Ført  <span class="ok">✓</span> Kontrollert  <span class="ok">✓</span> Protokoll
      <span class="ok">✓</span> Klar til innsending  <span class="dim">○ Låst  ○ Sikret</span>
      Neste: Send Aksjonærregisteroppgaven (ekorn send
      2025 aksjonaerregister). Ekorn viser hva som
      sendes, og spør før noe går.

2026  <span class="ok">✓</span> Bankeksport  <span class="dim">○ Ført  ○ Kontrollert  ○ Protokoll</span>
      <span class="dim">○ Klar til innsending  ○ Låst  ○ Sikret</span>
      Neste: Før regnskapet for 2026 (ekorn foer 2026).

Frister:
  01.02.2027  om  45 dager  Aksjonærregisteroppgaven (RF-1086)
  31.05.2027  om 164 dager  Skattemeldingen for AS""")


def review_panel():
    return f"""<figure class="panel after"><p class="panel-title">gjennomgang-2025.md</p><ul>
    <li><div><b>Det som bygger på svarene dine</b><p>Hvert svar du ga veiviseren, linje for linje.</p></div></li>
    <li><div><b>Det reglene avgjorde</b><p>Hver linje {NAME} førte uten å spørre deg, med regelen den fulgte.</p></div></li>
    <li><div><b>Skatteberegningen, steg for steg</b><p>Veien fra regnskapets resultat til skattepliktig inntekt og skatt.</p></div></li>
    <li><div><b>Bilagene og kontrollene</b><p>Hvilken dokumentasjon som er lagt ved, hva som mangler, og hva som er kontrollert.</p></div></li>
  </ul><p class="fine">Alt står i én fil, og fødselsnummeret ditt er ikke med.</p></figure>"""


STATUS = [
    ("Alt arbeidet med året: spørsmålene i veiviseren, bilagene, gjennomgangsfila til regnskapsføreren, protokollen, tallene og filene til myndighetene, låsingen og den krypterte kopien", "Ferdig, både i terminalen (<code>ekorn</code>) og i vinduet (<code>ekorn-app</code>)"),
    ("Linux-appen med vindu (GTK 4 og libadwaita)", "Ferdig"),
    ("Appene med vindu for Mac og Windows", "Ferdig. Mac-appen krever macOS 14 eller nyere, og Windows-appen virker på Windows 10 og 11. De har de samme skjermene som Linux-appen og leser de samme filene"),
    ("Ferdige nedlastinger", "Ligger under Releases på GitHub fra versjon 1.6.1: et installasjonsprogram for Windows, en diskfil for Mac og en pakke for Linux, hver med en signert attest du kan kontrollere fila mot. Appene er ikke signert hos Apple og Microsoft, så maskinen spør om du stoler på dem første gang du åpner dem"),
    ("Innsending fra appen", "Bygget for aksjonærregisteroppgaven, årsregnskapet og skattemeldingen, både fra terminalen (<code>ekorn send</code>) og fra vinduet («Send inn»). Den er prøvd mot opptak av svarene fra myndighetenes tjenester, men ingen har ennå levert en ekte innsending med den. Send derfor til myndighetenes testmiljø første gang. Ekte innsending åpnes når du har sett hva som skal sendes og skrevet inn selskapets organisasjonsnummer. Du må først gjøre et engangsoppsett hos Maskinporten, statens tjeneste som lar et program logge inn hos myndighetene på vegne av selskapet. Årsregnskapet og skattemeldingen fullfører du i Altinn med BankID"),
    ("Sikkerhetskopier", "Ferdig. Hvert låst år kopieres kryptert til minst tre lagringssteder du velger selv (mapper, S3-lagring i Norge eller lagringsplassen til en venn). Kopiene kontrolleres hvert år, og du får et ark som forklarer hvordan du henter dem tilbake"),
    ("Noten om aksjene i årsregnskapet", "Lages og sendes med årsregnskapet når selskapet eier «andre aksjer»"),
    ("Driftsselskaper med ansatte, salg eller mva", "Ligger utenfor det {N} gjør, og kommer ikke"),
]


def status_table():
    return table(["", "Hvor langt det er kommet"], STATUS, "status")


# ---- Front page ------------------------------------------------------------

META[("no", "home")] = (f"{NAME}: regnskap for holdingselskapet ditt, på din egen maskin",
                        "Holdingselskapet skal levere tre ting hvert år, også når lite har skjedd. {N} er en gratis app på din egen maskin som fører regnskapet ut fra bankens transaksjoner.",
                        "Holdingselskapet ditt skal levere tre ting i året.")


def home():
    return f"""<section class="hero">
  <div class="hero-text">
    <div class="hero-copy">
    <h1>Holdingselskapet ditt skal levere tre ting i&nbsp;året.</h1>
      <p class="lede">Aksjonærregisteroppgaven, skattemeldingen og årsregnskapet skal inn hvert år, også når kontoutskriften bare viser tolv gebyrer og ett utbytte. {NAME} fører regnskapet ut fra fila med årets transaksjoner, som du laster ned fra nettbanken, og spør deg bare om det ingen andre enn du kan vite. Ut kommer de tre innsendingene, klare til å sendes.</p>
      <p class="get"><a class="button get-here" href="{u("check")}">Sjekk om selskapet passer</a><span class="fine">{NAME} er gratis og kjører på din egen maskin.</span></p>
    </div>
    {scene("home", f"{MASCOT_ALT} ved et skrivebord med en bærbar og en sjekkliste, tre permer på hylla og en skjære i vinduet", eager=True)}
  </div>
</section>

<section class="watch">
  <p class="watch-quote">«Det var sju linjer på kontoen i fjor, og likevel skal det føres regnskap.»</p>
  <div class="stage wide-demo">{shot("veiviser", "Veiviseren i appen spør hva en innbetaling på 20 000 kr fra eier var, med en forklaring under hvert valg", "Veiviseren er den delen av appen som går gjennom året sammen med deg. Her spør den om en innbetaling fra eieren i et oppdiktet selskap, og under hvert valg står det hva valget gjør med regnskapet.")}</div>
  <p class="more-link">{a(u("how"), "Se hvordan et regnskapsår går, fra start til slutt")}</p>
</section>

<section class="entry navy">
  <div class="entry-text">
    {pose("calendar")}
    <h2>Fristen er om noen uker, og jeg har ikke begynt.</h2>
    <p>De fleste åpner {NAME} fordi en frist nærmer seg. Derfor viser appen først hvilken frist som kommer nærmest, og hva som mangler før du kan levere. Alle tre innsendingene hentes fra det samme regnskapet, så det er regnskapet du begynner med, uansett hvilken av dem som haster mest.</p>
    {more("deadline", "Når fristen nærmer seg")}
  </div>
  {deadlines_panel()}
</section>

<section class="entry flip">
  <div class="entry-text">
    {pose("papers")}
    <h2>Jeg flyttet penger mellom meg og selskapet. Hva var det, egentlig?</h2>
    <p>I et ellers stille år er dette det eneste som krever en vurdering, og det er her man lettest gjør noe ulovlig uten å vite det. {NAME} viser hvilke valg du faktisk har og hva hvert av dem gjør med regnskapet. Ligger svaret ditt utenfor det appen kan føre, stopper den og sier fra i stedet for å fortsette.</p>
    {more("loan", "Pengene mellom deg og selskapet")}
  </div>
  {ask_panel()}
</section>

<section class="entry antler">
  <div class="entry-text">
    {pose("lock")}
    <h2>Holdingselskapet er formuen min, og den vil jeg ikke legge hos andre.</h2>
    <p>Regnskapet ligger i en mappe på din egen maskin. Du har ingen konto hos {NAME}, og appen kobler seg ikke til noen tjeneste før du ber den om det. Når et år er sendt inn, låser {NAME} det med sjekksummer, slik at det ikke kan endres ved et uhell, og legger krypterte kopier på minst tre lagringssteder du velger selv. Da hviler ikke de fem årene du må ta vare på regnskapet, på én enkelt disk.</p>
    {more("private", "Hva som blir hos deg")}
  </div>
  {where_panel()}
</section>

<section class="entry">
  <div class="entry-text">
    <h2>Jeg vil at noen som kan dette, ser over én gang.</h2>
    <p>Det bør du gjøre, i hvert fall det første året. {NAME} samler alt en regnskapsfører trenger for å kontrollere arbeidet, i én fil: svarene du ga, reglene appen fulgte, skatteberegningen og bilagene, som er dokumentasjonen bak hver linje i regnskapet. Da betaler du for en gjennomgang av et ferdig år, og det er en langt mindre jobb enn å føre det.</p>
    {more("review", "Når regnskapsføreren skal se over")}
  </div>
  {review_panel()}
</section>

<section class="entry flip">
  <div class="entry-text">
    <h2>Hvor var det jeg slapp sist?</h2>
    <p>Et holdingselskap tenker man på noen få ganger i året, og i januar husker ingen hvor de slapp i juli. Skriv <code>ekorn</code> i terminalen eller åpne appen, så ser du hvert regnskapsår for seg: hva som er gjort, hva som er neste steg, og hvor mange dager det er igjen til hver frist.</p>
    {more("app", "Se appen i bilder")}
  </div>
  {status_panel()}
</section>

<section class="more wide">
  <h2>Hva har brakt deg hit?</h2>
  {cards([
      ("Første år med holdingselskap", "Hva selskapet må levere det første året, hvilke tall fra stiftelsen du trenger, og hvorfor arbeidet går lettere i februar enn i juli.", a(u("first"), "Første år")),
      ("Må jeg ha regnskapsfører?", "Loven krever ikke at du bruker en. Likevel er det gode grunner til å la en se over regnskapet, og de veier tyngst det første året.", a(u("needacc"), "Regnskapsfører eller ikke")),
      ("Selskapet har fått utbytte", "Fritaksmetoden, regelen som gjør aksjeinntekter i et selskap stort sett skattefrie, gjelder også utbyttet. Tre prosent av det kan likevel bli skattepliktig, og det er eierandelen som avgjør.", a(u("received"), "Mottatt utbytte")),
      ("Utbytte til deg selv", "Hvor mye selskapet har lov til å dele ut, hvem som vedtar det, og hvorfor en protokoll aldri skal dateres tilbake.", a(u("payout"), "Utbytte til eier")),
  ], "cards four")}
  {more("uses", "Se alle situasjonene")}
</section>

<section class="more">
  <h2>Slik fører du regnskapet for et holdingselskap</h2>
  <div>
  {facts([
      ("Året, steg for steg", f"Alt arbeidet i den rekkefølgen det må gjøres, fra du laster ned bankfila til året er sendt inn og låst. {g('aret-steg-for-steg', 'Les kapitlet')}."),
      ("Hva som føres, linje for linje", f"Hver type linje som kan stå i bankfila, og hvor i regnskapet den hører hjemme. {g('bokforingsmodellen', 'Les kapitlet')}."),
      ("Bilag og oppbevaring", f"Hvilken dokumentasjon regnskapet må ha, og hvor lenge du skal ta vare på den. {g('bilag', 'Les kapitlet')}."),
      ("Fritaksmetoden og tre prosent", f"Regelen som er grunnen til at holdingselskaper finnes, og den delen av inntekten som likevel blir skattlagt. {g('fritaksmetoden', 'Les kapitlet')}."),
  ])}
  {more("guide", "Hele regnskapsguiden, alle 16 kapitlene")}
  </div>
</section>

<section class="more">
  <h2>Det du bør vite før du begynner</h2>
  <div>
  <p>{NAME} fører bare passive holdingselskaper, det vil si selskaper som eier aksjer og ellers bare har bankgebyrer, renter og utbytte. Appen er et verktøy, så ansvaret for det som sendes inn, ligger hos deg som styre. Innsendingen er den nyeste delen av appen, og første gang bør du derfor sende til myndighetenes testmiljø før du sender på ordentlig. Ordningen er den samme hele veien: {NAME} fører regnskapet og du kontrollerer det, og ingenting sendes før du har sagt ja.</p>
  {status_table()}
  {more("limits", "Grenser og ansvar")}
  </div>
</section>
""" + closing()


MASCOT_ALT = "Ekornet"

# ---- Passer det? -----------------------------------------------------------

META[("no", "check")] = (f"Passer {NAME} for holdingselskapet ditt? Sju spørsmål avgjør det",
                         f"Sju spørsmål du svarer ja eller nei på, som viser om {NAME} kan føre selskapet ditt, eller om du bør bruke regnskapsfører i år.",
                         "Passer det for selskapet ditt?")


def check():
    qs = [
        ("Eier selskapet aksjer i andre selskaper, og har det en bankkonto?",
         "Et passivt holdingselskap består av aksjer i andre selskaper og et innskudd i banken.",
         "Er svaret ja, går du videre. Er det nei, er det ikke et holdingselskap slik {N} bruker ordet."),
        ("Har selskapet ansatte eller revisor, eller betaler det ut lønn?",
         "Lønn fører med seg arbeidsgiveravgift, skattetrekk og egne meldinger til myndighetene, og ingenting av det finnes i den faste lista over hendelser {N} kan føre. Har selskapet revisor, skal årsregnskapet leveres som revidert, og {N} leverer det bare som et regnskap uten revisjon. De fleste små holdingselskaper har valgt bort revisjon, og du ser i Enhetsregisteret om ditt har det.",
         "Er svaret ja, passer ikke {N}. Er det nei, går du videre."),
        ("Selger selskapet noe, sender det fakturaer, eller er det registrert for merverdiavgift?",
         "Da er det et driftsselskap. {N} har ingen kontoer for salg eller merverdiavgift, og kommer ikke til å få det.",
         "Er svaret ja, passer ikke {N}. Er det nei, går du videre."),
        ("Har selskapet kassekreditt eller mer enn én bankkonto, eller sto kontoen i minus 31. desember?",
         "Et vanlig lån i banken med nedbetalingsplan fører {N}, med avdrag og renter fra bankens årsoppgave. Kassekreditt, byggelån og lån i annen valuta kan den ikke føre, og står kontoen i minus ved årsslutt, stopper veiviseren. {N} fører dessuten bare én bankkonto, så en sparekonto stopper året på samme måte. Unntaket er en konto hos en megler, som føres fra fila med årets bevegelser der.",
         "Er svaret ja, bør du bruke regnskapsfører. Er det nei, går du videre."),
        ("Har selskapet lånt penger til deg eller noen som står deg nær?",
         "Lån fra selskapet til en aksjonær har egne regler både i aksjeloven og i skatteloven, og veiviseren stopper når den møter et slikt lån. Et langsiktig lån til et datterselskap, eller til et selskap verken du eller din nærmeste familie kontrollerer, fører {N}. Lån den andre veien, fra deg til selskapet, fører {N} når lånet er rentefritt. Har det rente, stopper veiviseren.",
         "Er svaret ja, bør du bruke regnskapsfører. Er det nei, går du videre."),
        ("Eier selskapet annet enn aksjer, andeler i norske aksjefond, lån til andre selskaper og bankinnskudd?",
         "Eiendom, obligasjoner, andre fond enn norske aksjefond og andre plasseringer kan ikke føres. {N} kjenner aksjeposter i datterselskap, tilknyttet selskap og andre selskaper, børsnoterte aksjer og andeler i norske aksjefond på en konto hos megler, lån selskapet har gitt et annet selskap, og penger i banken.",
         "Er svaret ja, bør du bruke regnskapsfører. Er det nei, går du videre."),
        ("Er aksjekapitalen satt ned i år, har selskapet vært med i en fusjon eller fisjon, eller eier det aksjer i et selskap utenfor EØS, eller utenfor børs i et utenlandsk selskap?",
         "En kapitalforhøyelse der aksjonærene betaler inn penger for nye aksjer, fører {N}, og det samme gjelder tilbakebetaling av innbetalt overkurs. Kapitalnedsettelse, fusjon, fisjon og innskudd i annet enn penger fører den ikke. Børsnoterte aksjer i andre EØS-land fører den fra kontoen hos megleren, men aksjer i et selskap utenfor EØS, som et amerikansk, og en aksjepost utenfor børs i et utenlandsk selskap kan falle utenfor fritaksmetoden, skattefritaket for aksjeinntekter. Hvor et selskap hører hjemme, står ikke i bankfila, så veiviseren spør deg ved årets slutt og stopper når svaret er ja.",
         "Er svaret ja, bør du bruke regnskapsfører. Er det nei, passer selskapet."),
    ]
    items = "".join(f'<li><h3>{q}</h3><p>{why}</p><p class="yes">{yes}</p></li>' for q, why, yes in qs)
    return page_head("Passer det for selskapet ditt?", f"Svar på sju spørsmål før du begynner. Det tar to minutter, og du slipper å oppdage halvveis i året at selskapet ikke passer.", "accountant", "Ekornet og en ugle med briller ser over en sjekkliste sammen") + f"""
<ol class="check">{items}</ol>
<div class="verdict">
  <div><h3>Ja på det første spørsmålet og nei på alle de andre</h3><p>Da er selskapet et passivt holdingselskap, og {NAME} kan føre det. Utbytte inn og ut, kjøp og salg av norske aksjeposter, børsnoterte aksjer og aksjefond hos megler, lån i banken med nedbetalingsplan, lån til og fra andre selskaper, kapitalforhøyelse og lån fra deg til selskapet ligger alt sammen innenfor.</p><p>{a(u("download"), "Kom i gang")} · {a(u("how"), "Se hvordan et år går")}</p></div>
  <div><h3>Ett «ja» eller flere fra spørsmål to og ut</h3><p>Da er det beste rådet å bruke en regnskapsfører i år, og {NAME} vil si det samme, fordi den stopper heller enn å gjette. Har du allerede begynt, lager <code>ekorn gjennomgang</code> en fil med det regnskapsføreren trenger for å ta over.</p><p>{a(u("needacc"), "Når du bør bruke regnskapsfører")}</p></div>
</div>
<section class="more">
  <h2>Hvorfor reglene er så strenge</h2>
  {facts([
      ("En kort liste kan kontrolleres", f"{NAME} fører bare de hendelsene som står på en fast liste, og lista endres ikke underveis. Fordi den er kort, kan hvert tall i regnskapet kontrolleres mot den. {g('bokforingsmodellen', 'Se hele lista')}."),
      ("Den stopper heller enn å gjette", "Det som ikke passer, får du beskjed om. Et svar som ikke kan stemme, blir ikke lagret, og stemmer ikke saldoen med det banken viser, blir ikke året ført."),
      ("Du mister ikke arbeidet", "Stopper veiviseren, ligger svarene dine fortsatt lagret, og gjennomgangsfila kan du gi til en regnskapsfører som tar over."),
  ])}
</section>""" + closing()


# ---- Slik går et år --------------------------------------------------------

META[("no", "how")] = (f"Slik fører du et regnskapsår med {NAME}, fra nettbanken til ferdig innsendt",
                       "Sju steg fra fila du laster ned fra nettbanken til et år som er sendt inn og låst, med det du gjør selv og det appen gjør for deg.",
                       "Et regnskapsår i sju steg")


def how():
    return page_head("Slik fører du et regnskapsår, steg for steg", "Du fører ett år av gangen, etter at året er slutt. Du begynner med fila over årets transaksjoner som du laster ned fra nettbanken, og slutter med et år som er sendt inn og låst, slik at det ikke kan endres ved et uhell. Underveis gjør du bare det som krever deg, og appen gjør resten og viser hva den har gjort.", "how", "Ekornet peker på en liste med sju punkter på veggen, der de tre første er krysset av") + f"""
  {phase("Først fører du året", [
    ("1. Last ned bankfila", "Last ned årets transaksjoner fra nettbanken som en CSV-fil, en tabell i ren tekst. Appen forstår både komma og semikolon som skilletegn, norske datoer og beløp, og filer med én beløpskolonne like godt som filer med egne kolonner for inn og ut."),
    ("2. Svar på spørsmålene", "Veiviseren, den delen av appen som stiller spørsmålene, går gjennom året linje for linje. Bankgebyrer, renter og utbytte fra selskaper du eier, fører den selv. Om resten spør den deg: hva en overføring til deg var, hva saldoen var 31.12, om det finnes ubetalte regninger, og om styret foreslår utbytte."),
    ("Den gjetter aldri", "Et valg som ikke er lov, er sperret, og du får vite hvorfor. Stemmer ikke saldoen med det banken viser, står året stille til feilen er funnet. Svarene lagres underveis, så du kan ta en pause og fortsette senere."),
  ])}
  {phase("Så kontrollerer du det", [
    ("3. Legg ved bilagene", f"Bilag er dokumentasjonen bak det som er ført, som fakturaer, protokollen bak et utbytte og årsoppgaven fra banken. Appen sier nøyaktig hvilke dokumenter året trenger og hvorfor, og den merker det hvis et bilag blir endret etterpå. {g('bilag', 'Om bilag')}."),
    ("4. La noen se over", f"Appen lager én fil med alt en regnskapsfører trenger for å se over året: svarene dine, reglene, transaksjonene, skatteberegningen og kontrollene. Fødselsnummeret ditt står ikke i den. {a(u('review'), 'Om gjennomgangsfila')}."),
    ("5. Skriv under protokollen", f"Protokollen er referatet fra generalforsamlingen, møtet der regnskapet godkjennes og utbytte vedtas. Du oppgir når møtet ble holdt, og appen skriver protokollen ut fra det kontrollerte regnskapet. Så leser du den, retter det som ikke stemmer med møtet, og skriver under. {g('protokollen', 'Om protokollen')}."),
    ("Hvert tall blir kontrollert", "Før noe blir skrevet, kjører appen alle transaksjonene gjennom de faste reglene for føring og sammenligner resultatet tall for tall. Samtidig lager den spesifikasjonene og en SAF-T-fil, standardformatet regnskapet gis videre i når myndighetene ber om det."),
  ], " night")}
  {phase("Til slutt sender du inn og låser året", [
    ("6. Send inn", f"Du oppgir formuesverdien av aksjene, altså verdien de har i skattesammenheng. Appen lager årsregnskapet (RR-0002), skattemeldingen med næringsspesifikasjon og aksjonærregisteroppgaven (RF-1086) som filer, og sender dem når du har sett hva som skal sendes og bekreftet. Årsregnskapet og skattemeldingen fullfører du i Altinn med BankID. {a(u('send'), 'Slik sender du inn')}."),
    ("7. Lås året og ta kopi", f"Når du har fått bekreftet at alt er sendt inn, låser du året. Låsen inneholder en sjekksum for hver fil, et slags fingeravtrykk som avslører om fila senere blir endret. Deretter legger {NAME} krypterte kopier av året på lagringsstedene du har valgt, minst tre av dem. {g('lasing-og-oppbevaring', 'Om låsing')} og {g('sikkerhetskopi', 'om kopiene')}."),
    ("Alt blir loggført", "Alt som blir gjort, kontrollert og skrevet, står i en logg du kan lese, med tidspunkt, kommando, utfall og filene som ble skrevet. Loggen får bare nye linjer, og ingenting i den blir endret."),
  ])}
<section class="entry flip">
  <div class="entry-text">
    <h2>Appen vet hvor du står</h2>
    <p>Hvert år har sitt eget kort med stegene, og knappen for det neste steget er framhevet. Fristene står ved siden av, med antall dager som er igjen. I terminalen får du det samme ved å skrive <code>ekorn</code>.</p>
    {more("app", "Se appen i bilder")}
  </div>
  <figure class="panel">{shot("app", "Årskortet i appen: 2025 er ført, neste steg er å legge ved bilagene, og fristene står til venstre")}</figure>
</section>
<section class="more">
  <h2>Trenger jeg en AI-assistent?</h2>
  {facts([
      ("Nei, appen klarer seg selv", "Appen stiller spørsmålene og regner selv, og ingen språkmodell er med på å føre regnskapet."),
      ("Du kan likevel ha en å spørre", "Åpner du mappa med en AI-assistent som kan kjøre kommandoer, kan den lede deg gjennom veiviseren med vanlige ord eller lese et ferdig år med kritiske øyne."),
      ("Den svarer aldri for deg", "Assistenten bruker de samme kommandoene som du. Den svarer aldri på dine vegne og gjetter aldri et tall, og når den ser over et år, endrer den ingenting."),
  ])}
</section>
<section class="more"><h2>Før du begynner</h2><div>{limits_line()}</div></section>""" + closing()


# ---- Appen i bilder --------------------------------------------------------

META[("no", "app")] = (f"Slik bruker du {NAME}: appen i bilder, steg for steg",
                       "Skjermbilder fra Mac-appen, fra oversikten over året til spørsmålene og bilagene, og kommandoene som gjør det samme i terminalen.",
                       "Appen i bilder")


def app():
    def step(n, name, title, text, pic, alt):
        return (f'<li id="{name}"><div class="guide-text"><h2><span>{n}</span>{title}</h2>{"".join(f"<p>{x}</p>" for x in text)}</div>{shot(pic, alt)}</li>')
    steps = [
        ("arskortet", "Årskortet viser hvor du står", ["Hvert regnskapsår har sitt eget kort i appen. Grønne punkter er steg som er gjort, og knappen for neste steg er blå. Til venstre står fristene, med antall dager som er igjen.",
                                                   "I terminalen skriver du <code>ekorn</code>."], "app", "Appens hovedvindu med årskortet for 2025, knapper for hvert steg og fristene til venstre"),
        ("veiviseren", "Veiviseren spør om én ting av gangen", ["Knappen <b>Åpne veiviseren</b> tar deg gjennom året linje for linje. Veiviseren spør bare om det den ikke kan avgjøre selv, og under hvert valg står det hva valget gjør med regnskapet. Valg som stopper året, er merket.",
                                                  "I terminalen skriver du <code>ekorn foer 2025 --bank kontoutskrift.csv</code>."], "veiviser", "Veiviseren spør hva en innbetaling på 20 000 kr fra eier var"),
        ("ferdig", "Du ser tallene før noe blir skrevet", ["Når alle spørsmålene er besvart, ser du resultatet, balansen og skatten. Regnskapet blir først skrevet når du bekrefter, og da kontrolleres det mot de faste reglene appen fører etter. Bildet viser tallene like etter at det er skrevet.",
                                                 "Vil du endre et svar, trykker du <code>a</code> i terminalen eller skriver <code>ekorn foer 2025 --angre &lt;id&gt;</code>."], "veiviser-ferdig", "Veiviseren etter at regnskapet er skrevet, med nøkkeltallene for året"),
        ("bilagene", "Bilagene året trenger", ["Under <b>Bilag</b> ser du hvilken dokumentasjon året trenger, utledet av det som er ført, og hva som er påkrevd og hva som bare er anbefalt. Fila du legger ved, kopieres inn i mappa og får en sjekksum.",
                                            "I terminalen skriver du <code>ekorn bilag 2025</code> for å se lista, og <code>ekorn bilag 2025 3 protokoll.pdf</code> for å legge ved en fil."], "bilag", "Listen over bilagene året trenger, med hva som er lagt ved og hva som mangler"),
    ]
    index = "".join(f'<li><a href="#{n}">{t}</a></li>' for n, t, *_ in steps)
    cmds = [
        ("<code>ekorn</code>", "Viser hvor hvert år står, hva som er neste steg, og fristene."),
        ("<code>ekorn start</code>", "Lager en mal for <code>selskap.yaml</code>, fila med selskapets faste opplysninger, i en ny mappe."),
        ("<code>ekorn foer &lt;år&gt; --bank &lt;fil&gt;</code>", "Starter veiviseren, som fører regnskapet ut fra bankfila."),
        ("<code>ekorn sjekk &lt;år&gt;</code>", "Kontrollerer regnskapet på nytt og skriver spesifikasjonene og SAF-T-fila."),
        ("<code>ekorn bilag &lt;år&gt;</code>", "Viser hvilke bilag året trenger, og hva som er lagt ved."),
        ("<code>ekorn gjennomgang &lt;år&gt; --til &lt;fil&gt;</code>", "Lager den samlede oversikten til regnskapsføreren."),
        ("<code>ekorn protokoll &lt;år&gt;</code>", "Skriver protokollen for generalforsamlingen."),
        ("<code>ekorn config &lt;år&gt;</code>", "Lager tallene innsendingen bygger på, og spør deg om formuesverdien av aksjene."),
        ("<code>ekorn innsending &lt;år&gt;</code>", "Lager filene til myndighetene, uten å sende noe."),
        ("<code>ekorn maskinporten nokkel</code> · <code>ekorn maskinporten test</code>", "Lager nøkkelen appen logger inn hos myndighetene med (det gjør du én gang), og prøver innloggingen uten å sende noe."),
        ("<code>ekorn send &lt;år&gt; aksjonaerregister|aarsregnskap|skattemelding</code>", "Sender til myndighetene, men viser først hva som skal sendes og spør deg."),
        ("<code>ekorn laas &lt;år&gt;</code>", "Låser året når alt er sendt inn. Låsen kan ikke angres."),
        ("<code>ekorn ny-nokkel</code> · <code>ekorn lager</code>", "Lager krypteringsnøkkelen (én gang) og styrer lagringsstedene, der du legger til steder, lager kopiene og kjører årskontrollen."),
        ("<code>ekorn lager sikre &lt;år&gt;</code> · <code>ekorn lager kontroller</code>", "Lager krypterte kopier av det låste året, og kjører den årlige kontrollen av dem."),
        ("<code>ekorn kontroller</code>", "Regner ut alle låsene på nytt, så du ser om et låst år er endret."),
        ("<code>ekorn logg [&lt;år&gt;]</code>", "Viser hva som er gjort, kontrollert og skrevet."),
    ]
    return page_head(f"Slik bruker du {NAME}", "Her er fire skjermbilder av appen og kommandoene som gjør det samme i terminalen. Appen og terminalen leser de samme filene, så du kan bytte mellom dem når du vil.", "download", "Ekornet ved en bærbar med en pil ned på skjermen og en eske ved siden av") + f"""
<section class="guide-index"><ol>{index}</ol><p class="fine guide-note">Bildene er tatt i Mac-appen, med oppdiktede selskaper. Appene for Windows og Linux har de samme skjermene og gjør det samme.</p></section>
<ol class="guide">{"".join(step(i + 1, *s) for i, s in enumerate(steps))}</ol>
<section class="more"><h2>Alle kommandoene</h2><div>{table(["Kommando", "Hva den gjør"], cmds)}<p class="fine table-note"><code>ekorn hjelp</code> viser alle kommandoene med valgene deres. Med <code>--mappe &lt;mappe&gt;</code> arbeider appen i en annen mappe enn den du står i.</p></div></section>""" + closing()


# ---- Situasjoner (use cases) ------------------------------------------------

META[("no", "uses")] = (f"Hva har brakt deg hit? Situasjonene {NAME} hjelper deg med",
                        "Fra det første året og fristen som nærmer seg til utbytte og penger mellom deg og selskapet: finn siden som passer situasjonen din.",
                        "Hva har brakt deg hit?")


def uses():
    items = [
        ("Første år med holdingselskap", "Du har stiftet selskapet og vet ikke helt hva det krever av deg.", a(u("first"), "Første år")),
        ("Må jeg ha regnskapsfører?", "Du lurer på om tjue linjer i banken i året virkelig krever en regnskapsfører.", a(u("needacc"), "Regnskapsfører eller ikke")),
        ("Fristen nærmer seg", "Det er en frist om noen få uker, eller den har allerede gått ut.", a(u("deadline"), "Når fristen nærmer seg")),
        ("Selskapet har fått utbytte", "Det har kommet penger fra et selskap du eier aksjer i, og du lurer på hva det betyr for skatten.", a(u("received"), "Mottatt utbytte")),
        ("Penger mellom deg og selskapet", "Du har satt inn penger eller tatt noen ut, og vet ikke hva det skal føres som.", a(u("loan"), "Pengene mellom deg og selskapet")),
        ("Utbytte til deg selv", "Du vil ta ut penger og vil gjøre det på lovlig vis.", a(u("payout"), "Utbytte til eier")),
        ("Regnskapsføreren skal se over", "Du har ført året selv og vil at en fagperson skal kontrollere det.", a(u("review"), "Gjennomgangsfila")),
        ("Du er regnskapsføreren", "En kunde har sendt deg en gjennomgangsfil og en lenke hit.", a(u("accountant"), "For regnskapsføreren")),
    ]
    wrong = [
        ("Driftsselskaper", "Har selskapet ansatte, salg, fakturaer eller mva, trenger du et vanlig regnskapsprogram eller en regnskapsfører.", ""),
        ("Lån til eier, eller kassekreditt", "Lån fra selskapet til deg og gjeld til banken uten nedbetalingsplan kan ikke føres i {N}.", ""),
        ("Når et gebyr allerede løper", f"Før du kan sende fra {NAME} første gang, må selskapet settes opp hos Maskinporten, og godkjenningene der kan ta tid. Løper det allerede et gebyr, bør du bruke den raskeste veien som faktisk leverer i dag. {a(u('deadline'), 'Har du fått et brev?')}", ""),
        ("Når du vil ha noen å holde ansvarlig", "En regnskapsfører har faglig ansvar for arbeidet sitt, og det har ikke et gratis verktøy.", ""),
    ]
    return page_head("Hva har brakt deg hit?", "Ingen fører regnskap for moro skyld. Det er alltid noe som har skjedd, eller en frist som nærmer seg, og her finner du en side for hver av situasjonene.", "filings", "Ekornet ved et skrivebord med tre konvolutter, to av dem krysset av, og en kalender på veggen") + f"""
<section class="more wide"><h2>Finn situasjonen din</h2>{cards(items)}</section>
<section class="more wide"><h2>Når {NAME} er feil verktøy</h2>{cards(wrong, "cards four")}{more("check", "Sjekk om selskapet passer")}</section>""" + closing()


# ---- Hvorfor ----------------------------------------------------------------

META[("no", "why")] = (f"Hvorfor {NAME}: det appen er laget for å hjelpe deg med",
                       "{N} er laget for at du skal levere før fristen, slippe å betale mye for tjue banklinjer, forstå det du skriver under på og beholde formuen hos deg selv.",
                       f"Hvorfor {NAME}")


def why():
    jobs = [
        ("Når fristen er to uker unna", "vil jeg gjøre om det jeg har, altså kontoutskriften, til det myndighetene vil ha, så jeg slipper gebyr.", a(u("deadline"), "Fristen nærmer seg")),
        ("Når selskapet nesten ikke har transaksjoner", "vil jeg at arbeidet og prisen skal stå i forhold til det, så jeg ikke betaler abonnement for et selskap som sover.", a(u("alt"), f"{NAME} og alternativene")),
        ("Når jeg har flyttet penger mellom meg og selskapet", "vil jeg få vite hvilke valg jeg har og hva hvert av dem betyr, så jeg ikke gjør noe ulovlig eller skattepliktig ved et uhell.", a(u("loan"), "Pengene mellom deg og selskapet")),
        ("Når jeg vil ta ut penger", "vil jeg vite om den sist godkjente balansen gir rom for det, så vedtaket blir lovlig.", a(u("payout"), "Utbytte til deg selv")),
        ("Når året er ferdig", "vil jeg ha regnskapet, bilagene og protokollen på ett sted, så jeg kan legge dem fram hvis noen spør.", g("lasing-og-oppbevaring", "Låsing og oppbevaring")),
        ("Når jeg skriver under som styre", "vil jeg vite hvorfor hvert tall er som det er, så jeg ikke skriver under i blinde.", a(u("review"), "Gjennomgangsfila")),
        ("Når det gjelder min egen formue", "vil jeg at regnskapet og fødselsnummeret mitt skal bli hos meg.", a(u("private"), "Personvern")),
        ("Når noe er utenfor det verktøyet kan", "vil jeg få beskjed om det, i stedet for å bli overlatt til å gjette.", a(u("limits"), "Grenser og ansvar")),
    ]
    return page_head(f"Hvorfor {NAME}", "Holdingselskapet er ikke jobben din. Du tenker på det fire ganger i året, og hver gang er det fordi en frist nærmer seg.", "home", "Ekornet ved skrivebordet med en bærbar og en sjekkliste") + f"""
{job("«Selskapet eier noen aksjer og har en bankkonto. Jeg vil ha det levert, riktig, uten at det koster mer enn det er verdt.»")}
<section class="more wide"><h2>Det du trenger hjelp til</h2>{rows(jobs)}</section>
<section class="more"><h2>Tre ting {NAME} lover</h2>{facts([
    ("Den spør bare om det bare du kan vite", "Bankgebyrer, renter og utbytte fra selskapene du eier, fører den selv. Du svarer på resten, og under hvert valg står det hva valget gjør med regnskapet."),
    ("Den gjetter ikke", "Passer noe ikke inn i den faste lista over hendelser appen kan føre, stopper den og sier hvorfor. Et svar som ikke kan stemme, blir ikke lagret."),
    ("Den holder alt hos deg", NET_NO),
])}</section>
<section class="more"><h2>Og tre ting den ikke lover</h2><div>{limits_line()}</div></section>""" + closing()


# ---- Spørsmål ---------------------------------------------------------------

META[("no", "faq")] = (f"Spørsmål om {NAME}: innsending, AI, personvern og ansvar",
                       f"Korte svar på det folk spør om først: om {NAME} sender inn selv, om du trenger AI, hvor tallene ligger og hva som skjer hvis prosjektet stopper.",
                       f"Spørsmål om {NAME}")


def faq():
    qa = [
        (f"Sender {NAME} inn til Skatteetaten og Brønnøysund?", f"Ja, både fra terminalen (<code>ekorn send</code>) og fra vinduet («Send inn»). Før første innsending må selskapet settes opp hos Maskinporten, statens tjeneste som lar et program logge inn hos myndighetene, og det gjør du én gang. Send til testmiljøet første gang. Ved ekte innsending ser du nøyaktig hva som sendes, og du bekrefter ved å skrive inn selskapets organisasjonsnummer. Årsregnskapet signerer du etterpå i Altinn med BankID. {a(u('send'), 'Slik sender du inn')}."),
        ("Er dette en regnskapsfører?", f"Nei, {NAME} er et hjelpeverktøy. Det appen lager, må kontrolleres før du sender det inn, og ansvaret for det som sendes, er ditt. La en regnskapsfører se over det første året."),
        ("Trenger jeg en AI eller et abonnement?", "Nei. Appen stiller spørsmålene og regner selv, og ingen språkmodell fører regnskapet. Vil du ha noen å spørre underveis, kan en AI-assistent lede deg gjennom veiviseren eller se over et ferdig år, men den svarer aldri på dine vegne."),
        ("Hva koster det?", f"Ingenting. {NAME} er gratis og har åpen kildekode under MIT-lisensen, og det finnes ingen betalt utgave."),
        ("Hvilke selskaper passer det for?", f"Passive holdingselskaper, det vil si selskaper som eier aksjer i andre selskaper og ellers bare har bankkostnader og bankrenter, og som kanskje mottar og deler ut utbytte. {a(u('check'), 'Sjekk om ditt passer')}."),
        ("Hva med Mac og Windows?", f"Begge har sin egen app med vindu. Mac-appen krever macOS 14 eller nyere, og Windows-appen virker på Windows 10 og 11. De leser de samme filene som Linux-appen og terminalprogrammet, så regnskapsmappa kan flyttes mellom maskiner uten at noe endres. Fordi appene ikke er signert hos Apple og Microsoft, spør maskinen om du stoler på dem første gang du åpner dem, og {a(u('download'), 'Kom i gang')} viser hva du trykker på."),
        ("Hvor ligger tallene mine?", f"{NET_NO} {a(u('private'), 'Personvern')}."),
        ("Hvor ligger kopiene?", f"På minst tre lagringssteder du velger selv. Det kan være mapper (en USB-disk, en NAS eller en mappe som Jottacloud speiler), S3-lagring hos en leverandør i Norge, eller lagringsplassen til en venn, som du får tilgang til med en invitasjonskode. Kopiene er kryptert med nøkkelen din, så lagringsstedet ser bare krypterte filer. Har du en maskin i Norge, kan du {a(u('storage'), 'drive et lagringssted selv')}. Steder utenfor EØS, Storbritannia og Sveits avviser appen. {g('sikkerhetskopi', 'Om kopiene')}."),
        ("Hvilke banker virker det med?", "Alle banker som lar deg laste ned transaksjonene som en CSV-fil. Appen forstår både komma og semikolon som skilletegn, norske datoer og beløp, og filer med én beløpskolonne like godt som filer med egne kolonner for inn og ut. Kjenner den ikke igjen kolonnene, forteller den hvilke den fant."),
        ("Hvordan vet jeg at det er riktig?", f"{NAME} fører bare de hendelsene som står på en kort, fast liste, og hvert tall kontrolleres mot den før noe blir skrevet. Filene til myndighetene kontrolleres mot skjemaene til Skatteetaten og Brønnøysundregistrene, og testene sammenligner dem med fasitfiler for de samme tallene. Ingenting av dette erstatter at et menneske som kan regnskap, ser over."),
        ("Hva om noe i året ikke passer?", f"Da stopper veiviseren og sier hvorfor. Svarene dine er lagret, og <code>ekorn gjennomgang</code> lager det en regnskapsfører trenger for å føre året."),
        ("Hva om jeg oppdager en feil etter at året er låst?", f"Et år som er låst, endres aldri. Feilen rettes i det året som fortsatt er åpent, men den rettelsen kan veiviseren ikke føre ennå, så ta den med en regnskapsfører. Påvirker feilen noe som er sendt inn, må også det som er levert, rettes. {g('lasing-og-oppbevaring', 'Låsing og oppbevaring')}."),
        ("Hva om prosjektet stopper?", "Året ditt er en mappe med filer du kan lese uten appen: regnskapet og protokollen som tekst, bilagene slik de var, og hovedboken som SAF-T, et standardformat som andre systemer kan lese. Ingenting er låst inne i appen."),
        ("Hvem lager det?", f"{NAME} er et norsk prosjekt med åpen kildekode, og arbeidet foregår åpent på {a(REPO, 'GitHub')}. Det bygger på ideer og kode fra {a(UPSTREAM, 'olefredrik/Bodil')}. Feil og ideer tas imot med takk der. {a(u('credits'), 'Takk til')}."),
    ]
    return page_head("Spørsmål og svar", "Her er svarene på det folk som regel lurer på før de tar appen i bruk.", "accountant", "Ekornet og en ugle med briller ved skrivebordet, uglen holder en sjekkliste") + faq_block(qa) + closing()


# ---- Kom i gang (download) --------------------------------------------------

META[("no", "download")] = (f"Kom i gang med {NAME}: last ned appen og før det første året",
                            f"Last ned {NAME} for Mac, Windows eller Linux, lag mappa for regnskapet, velg lagringssteder og før det første året.",
                            f"Kom i gang med {NAME}")


DOWNLOAD_HELP = [
    ("Hvilken fil skal jeg ha?", "På Mac: <code>ekorn-…-mac.dmg</code>. På Windows: <code>ekorn-…-windows-setup.exe</code>. På Linux: <code>ekorn-…-linux-x86_64.tar.gz</code>. De andre filene er terminalprogrammet alene og sjekksummer."),
    ("Maskinen vil ikke åpne appen", "Appen er ikke signert hos Apple eller Microsoft, så maskinen advarer første gang. På Mac trykker du «Åpne likevel» under Systeminnstillinger → Personvern og sikkerhet. På Windows velger du «Mer informasjon» og deretter «Kjør likevel»."),
    ("Hvordan installerer jeg på Linux?", "Pakk ut fila og kjør <code>./install.sh</code>. Da ligger Ekorn i programmenyen."),
    ("Hvordan vet jeg at fila er ekte?", "Hver fil har en signert attest fra GitHub. Kontroller den med <code>gh attestation verify &lt;fil&gt; --repo mmichelli/Ekorn --source-ref refs/tags/v&lt;versjon&gt;</code>. Kommandoen krever GitHubs kommandolinjeprogram <code>gh</code>, innlogget med en gratis GitHub-konto. Sjekksummen viser bare at nedlastingen er hel, ikke hvem som laget fila."),
]


MORE_HELP = [
    ("Kan jeg prøve uten mitt eget selskap?", f"Ja. Legg {a(REPO + '/blob/main/selskap.example.yaml', 'eksempelselskapet')}, omdøpt til <code>selskap.yaml</code>, og {a(REPO + '/blob/main/bankeksport.example.csv', 'eksempelfila fra banken')} i en tom mappe, og før et år med oppdiktede tall."),
    ("Jeg har flere selskaper", "Gi hvert selskap sin egen mappe. Du bytter med «Åpne et annet selskap …» nederst i sidefeltet."),
    ("Jeg vil bruke terminalen", "Kjør <code>ekorn start</code> i en ny mappe, fyll inn <code>selskap.yaml</code>, og før året med <code>ekorn foer 2025 --bank kontoutskrift.csv</code>. <code>ekorn hjelp</code> viser resten. Fila har fødselsnummer, så del den aldri."),
    ("Jeg vil bygge programmet selv", f"Kildekoden og oppskriften ligger {a(REPO + '#readme', 'på GitHub')}."),
]


def download():
    return page_head(f"Kom i gang", "Last ned appen, lag en mappe til regnskapet og før det første året.", "download", "Ekornet ved en bærbar med en pil ned på skjermen og en eske ved siden av") + f"""
<section class="download">
  <h2>Last ned</h2>
  <ul class="platforms">
    <li data-system="mac"><a class="button" href="{RELEASES}">Last ned for Mac</a><span class="fine">macOS 14 eller nyere</span></li>
    <li data-system="windows"><a class="button" href="{RELEASES}">Last ned for Windows</a><span class="fine">Windows 10 eller 11</span></li>
    <li data-system="linux"><a class="button" href="{RELEASES}">Last ned for Linux</a><span class="fine">Ubuntu 24.04 eller nyere</span></li>
  </ul>
  {YOUR_SYSTEM}
  <p class="fine">Knappene åpner den siste utgivelsen på GitHub, der filene ligger. Passer det for selskapet ditt? {a(u("check"), "Sjekk det først")}.</p>
  {faq_block(DOWNLOAD_HELP)}
</section>
<section class="steps five">
  <h2>Slik begynner du</h2>
  <ol>
    <li><h3>Fyll inn selskapet</h3><p>Lag en mappe til regnskapet og åpne den i {NAME}. Appen henter det den kan fra Brønnøysundregistrene, og du fyller inn resten.</p></li>
    <li><h3>Hent bankfila</h3><p>Last ned fjorårets transaksjoner fra nettbanken som en CSV-fil.</p></li>
    <li><h3>Før året</h3><p>{NAME} leser fila og spør deg om det den ikke kan vite. {a(u("how"), "Slik går et år")}.</p></li>
    <li><h3>Velg hvor kopiene skal ligge</h3><p>Legg til minst tre steder under «Lagring», og skriv ut gjenopprettingsarket. {g("sikkerhetskopi", "Om kopiene")}.</p></li>
    <li><h3>Gjør klar innsendingen</h3><p>Du registrerer selskapet hos Maskinporten én gang. Begynn tidlig, for andre må godkjenne det. {a(u("send"), "Slik sender du inn")}.</p></li>
  </ol>
</section>
<section class="more">
  <h2>Mer hjelp</h2>
  <div>{faq_block(MORE_HELP)}
  {limits_line()}</div>
</section>""" + closing()


# ---- Sende inn ---------------------------------------------------------------

META[("no", "send")] = (f"Sende inn fra {NAME}: aksjonærregisteroppgaven, årsregnskapet og skattemeldingen",
                        f"{NAME} sender de tre innsendingene for deg, fra terminalen eller vinduet. Her står hva du gjør i Altinn, og hvordan du setter opp Maskinporten.",
                        "Send inn fra appen")


def send():
    return page_head("Send inn fra appen", f"{NAME} sender aksjonærregisteroppgaven, årsregnskapet og skattemeldingen for deg, enten fra terminalen eller med «Send inn» i vinduet, og du ser nøyaktig hva som sendes før noe går. Før første gang må selskapet settes opp hos Maskinporten, statens påloggingstjeneste for programmer, og det bør du gjøre i god tid før fristen.", "filings", "Ekornet ved et skrivebord med tre konvolutter, to av dem krysset av") + f"""
<section class="more"><h2>Slik sender du</h2>{facts([
    ("Fra terminalen", "Skriv <code>ekorn send 2025 aksjonaerregister</code>, <code>ekorn send 2025 aarsregnskap</code> eller <code>ekorn send 2025 skattemelding</code>."),
    ("Fra vinduet", "Trykk «Send inn» på årskortet. Der får du én rad for hver innsending, med hvor langt den har kommet."),
    ("Du ser hva som sendes", "Mottakeren, filene og hvert steg blir vist, og ingenting går før du har bekreftet. Hvert forsøk blir skrevet i loggen, også de som feiler, men uten tokener (innloggingsnøklene), filinnhold eller fødselsnummer. Kvitteringen lagres i årets mappe."),
])}</section>
<section class="more"><h2>Først til testmiljøet, så på ordentlig</h2>{facts([
    ("Testmiljøet", "Myndighetene har et testmiljø med oppdiktede selskaper og personer, der det du sender, ikke får noen følger. Prøv der først, og bekreft med <code>send</code>. Bruk aldri et ekte fødselsnummer i testmiljøet."),
    ("Den ekte innsendingen", "Den ekte innsendingen åpner seg først når noen krav er oppfylt. Året må være kontrollert uten avvik og ikke låst, protokollen og de påkrevde bilagene må finnes, og <code>selskap.yaml</code> kan ikke inneholde eksempeldata. Appen sier tydelig at dette er den ekte innsendingen og ikke kan tas tilbake, og du bekrefter ved å skrive inn selskapets organisasjonsnummer."),
    ("Derfor testmiljøet først", "Ditt selskap har sitt eget oppsett hos Maskinporten og Altinn, og en feil der viser seg først når noe sendes. Send derfor til testmiljøet første gang, så ser du at filene blir tatt imot før noe går på ordentlig. Testmiljøet har sin egen klient og bruker oppdiktede selskaper, så det viser ikke at oppsettet for ditt eget selskap er riktig."),
])}</section>
<section class="more"><h2>Det siste steget gjør du selv</h2>{facts([
    ("Aksjonærregisteroppgaven", "Denne sender og bekrefter {N} på egen hånd, og oppgaven er levert når Skatteetaten har godtatt bekreftelsen."),
    ("Årsregnskapet", "{N} legger det klart i Altinn, og det er levert når du har signert der med BankID."),
    ("Skattemeldingen", "{N} henter den forhåndsutfylte skattemeldingen, kontrollerer den hos Skatteetaten og legger den klar i Altinn. Den er levert når du har trykket «Send inn» der med BankID."),
    ("Hvis svaret fra myndighetene uteblir", "Kommer det ikke noe svar på det siste steget, kan innsendingen likevel ha kommet fram. Da sier {N} at det er usikkert og ber deg se etter i innboksen i Altinn, og så forteller du hva du fant (<code>--funnet</code> eller <code>--ikke-funnet</code>). Så lenge det er usikkert, blir ikke årsregnskapet sendt på nytt, slik at du ikke får to til signering."),
])}</section>
<section class="more"><h2>Oppsettet hos Maskinporten, som du gjør én gang</h2><div>
<p>Myndighetene slipper ikke inn et program uten at selskapet har gitt det en nøkkel. Ordningen heter Maskinporten og drives av Digitaliseringsdirektoratet (Digdir).</p>
<ul>
<li><strong>En klient</strong>, altså en registrering av programmet, i Digdirs selvbetjeningsløsning. Den må lages av en som kan logge inn på vegne av selskapet, og selskapet må først ha godtatt Digdirs bruksvilkår. Testmiljøet har sin egen selvbetjening.</li>
<li><strong>Tilganger på klienten</strong>, som bestemmer hva programmet får sende. For aksjonærregisteroppgaven må Skatteetaten gi selskapet tilgang før den kan velges.</li>
<li><strong>En systembruker i Altinn</strong>, godkjent for selskapet, som trengs for skattemeldingen. Den setter du opp selv i Altinn, fordi {NAME} ikke kan gjøre det for deg.</li>
<li><strong>Nøkkelen</strong> lager {NAME} for deg med <code>ekorn maskinporten nokkel</code>, og <code>ekorn maskinporten test</code> prøver innloggingen uten å sende noe.</li>
</ul>
<p><strong>Hvor lang tid det tar:</strong> Nøkkelen og prøven er unnagjort på noen minutter. Resten venter på andre, nemlig bruksvilkårene hos Digdir, tilgangen fra Skatteetaten og systembrukeren i Altinn, og hvor lenge det tar, avhenger av når godkjenningene kommer. Begynn derfor i god tid før fristen. Blir ikke oppsettet klart i tide, kan du levere årsregnskapet selv i Altinn det året. Skattemeldingen og aksjonærregisteroppgaven kan bare sendes fra et regnskapsprogram, så de to må en regnskapsfører levere for deg.</p>
<p>Hele oppsettet står steg for steg i {a(DOCS + "maskinporten.md", "docs/maskinporten.md")}.</p>
</div></section>
<section class="more"><h2>Etter at du har sendt</h2>{facts([
    ("Ta vare på kvitteringene", "{N} lagrer sin egen kvittering i årets mappe. Legg også ved bekreftelsene fra Altinn og Skatteetaten før du låser året."),
    ("Lås året", f"<code>ekorn laas</code> låser året med sjekksummer, slik at det synes om noe senere blir endret. Låsen kan ikke angres, så appen spør deg først. {g('lasing-og-oppbevaring', 'Om låsing')}."),
    ("Lag kopiene", f"<code>ekorn lager sikre</code>, eller «Lag kopien» under «Lagring» i vinduet, legger en kryptert kopi av hele året, også bilagene og bankfila, på lagringsstedene dine. {g('sikkerhetskopi', 'Om kopiene')}."),
])}</section>
<section class="more"><h2>Det du bør vite</h2><div>
<p>To ting må du fortsatt gjøre utenfor {NAME}, og begge gjør du i Altinn: klage på en skattemelding som er fastsatt etter skjønn, og sette opp systembrukeren. Signeringen av årsregnskapet og «Send inn» for skattemeldingen gjør du alltid selv i Altinn med BankID, fordi et program ikke kan gjøre det for deg.</p>
{limits_line()}</div></section>""" + closing()


# ---- Driv et lagringssted ----------------------------------------------------

META[("no", "storage")] = (f"Driv et lagringssted for {NAME}: slik setter du opp en tjener",
                           f"Har du en maskin i Norge, kan andre som bruker {NAME}, legge de krypterte kopiene sine hos deg. Slik setter du opp tjeneren og sikkerhetskopien.",
                           "Driv et lagringssted")


def storage():
    pre = 'style="background:var(--paper);box-shadow:0 0 0 1px var(--line);border-radius:14px;padding:1rem 1.2rem;overflow-x:auto;font:400 .9rem/1.6 ui-monospace,Menlo,Consolas,monospace"'
    drift = a(DOCS + "lager-drift.md", "docs/lager-drift.md")
    return page_head("Driv et lagringssted", f"Har du en maskin i Norge, kan andre som bruker {NAME}, legge de krypterte kopiene av regnskapet sitt hos deg. Hele oppsettet gjøres av ett skript, og det folk lagrer, kan du ikke lese.", "lock", "Ekornet ved en låst eske med nøtter stablet i hyller bak") + f"""
{job("«Jeg har en tjener som står og går uansett. Kan den være til nytte for flere enn meg?»")}
<section class="more"><h2>Jo flere lagringssteder, jo tryggere for alle</h2><div>
<p>Et regnskap skal oppbevares i fem år, og {NAME} legger en kryptert kopi av hvert låst år på lagringssteder eieren velger. Forrådet, som er {NAME}s eget lagringssted, tar sin egen sikkerhetskopi, men ingen bør være avhengig av én enkelt som driver et lagringssted. Derfor ber {NAME} alltid om en kopi et annet sted også.</p>
<p>Finnes det flere lagringssteder, drevet av forskjellige folk, kan hver eier velge et par av dem. Da gjør det ingenting om ett blir lagt ned, er borte en uke eller mister en disk, for kopien ligger også hos de andre. Hvert nytt lagringssted gjør det lettere for alle å spre kopiene sine.</p>
<p>Det koster lite å drive et. Et år i et holdingselskap fyller noen få megabyte, så selv de minste leide tjenerne holder lenge.</p>
</div></section>
<section class="more"><h2>Det du påtar deg</h2>{facts([
    ("Maskinen står i Norge", "Da slipper de som bruker stedet ditt, å melde fra til skattekontoret om at regnskapet oppbevares i utlandet (bokføringsforskriften § 7-5)."),
    ("Den svarer det meste av tiden", f"{NAME} tåler at et lagringssted er borte en stund, og forteller det til eieren når kopiene kontrolleres hvert år."),
    ("Du sletter ikke noe", f"{NAME} sletter aldri en kopi før det har gått fem år etter at regnskapsåret var slutt, og sletter aldri plassen til noen andre."),
    ("Du sier fra i god tid hvis du slutter", "Da rekker de som bruker stedet, å legge til et annet."),
    ("Du kan ikke lese noe", "Kopiene krypteres på eierens maskin før de sendes. Det du ser, er krypterte filer, og hvilken plass som ble skrevet til og når."),
])}</section>
<section class="more"><h2>Det du trenger</h2>{facts([
    ("En maskin i Norge med Docker", "Det kan være en liten leid tjener hos en norsk leverandør eller en maskin hjemme som kan nås utenfra. Port 80 og 443 må være åpne."),
    ("To navn som peker på maskinen", "Ett som folk bruker, og ett som bare du bruker, for eksempel <code>s3.dittdomene.no</code> og <code>admin.dittdomene.no</code>."),
    ("Et sted til sikkerhetskopien", "Det kan være en annen disk eller en annen maskin du når med ssh, men den skal ikke stå ved siden av tjeneren."),
    ("Programmene", f"Du trenger <code>git</code>, <code>openssl</code> og <code>rsync</code>, og helst GitHubs <code>gh</code>, som skriptet bruker til å kontrollere {NAME} før det tar programmet i bruk. Resten henter skriptet selv."),
])}</section>
<section class="more"><h2>Slik setter du det opp</h2><div>
<p><strong>1. Hent filene</strong> til maskinen, og gå til mappa med oppsettet.</p>
<pre {pre}><code>git clone {REPO} && cd ekorn/deploy/lager</code></pre>
<p><strong>2. Programmet <code>ekorn</code> for Linux.</strong> Skriptet henter den utgaven av {NAME} det hører til, og bruker den bare når <code>gh attestation verify</code> bekrefter at fila ble bygget av {NAME} fra den utgaven. Har ikke maskinen <code>gh</code>, kontrollerer du fila på din egen maskin og gir skriptet sjekksummen som <code>EKORN_SHA256</code>. Har du bygget programmet selv ({a(u("download"), "Kom i gang")}), legger du <code>target/release/ekorn</code> i mappa, og da brukes det.</p>
<p><strong>3. Kjør oppsettet.</strong> Alt står på én linje: adressene, hvor mye av disken lagringen kan bruke, navnet folk ser, hvem som driver stedet og hvordan du kan nås, og plassen hvert selskap får, i MB. <code>KOPI_TIL</code> er stedet der sikkerhetskopien skal ligge.</p>
<pre {pre}><code>sudo KOPI_TIL=bruker@annen-maskin:ekorn-lager \\
  ./sett-opp.sh s3.dittdomene.no admin.dittdomene.no 100G \\
  aapent "Hos Ola" "Ola, ola@example.no" 200</code></pre>
<p>Skriptet kjøres som root. Det lager hemmelighetene, starter lagringen med https, tar den første sikkerhetskopien og setter opp en ny hver natt. Du kan kjøre det på nytt uten at noe blir endret. Til slutt skriver det ut adressene og et admin-token. Tokenet kan opprette og stenge plasser, men ikke lese nøklene til dem, og admin-adressen svarer bare maskinene du har nevnt i <code>ADMIN_TILLAT</code>. Send det likevel ikke til noen.</p>
<p><strong>4. Prøv selv.</strong> Åpne «Lagring» i {NAME}, velg «En invitasjon» og lim inn <code>https://s3.dittdomene.no</code>. {NAME} viser hvem som driver stedet og hvor det ligger, og prøver det med en gang.</p>
<p><strong>5. Del adressen.</strong> Alle som bruker {NAME}, kan bli med på samme måte. De trenger ingen konto, og ingenting om selskapet deres blir sendt.</p>
<p class="fine">Vil du bare ha med venner, sløyfer du <code>aapent</code> og det som kommer etter. Da lager du en invitasjon til hver venn i vinduet, under «Lagring» og «Driv et lagringssted for venner …».</p>
</div></section>
<section class="more"><h2>Sikkerhetskopien av tjeneren</h2>{facts([
    ("En kopi hver natt", "Hver natt kopierer skriptet <code>kopi.sh</code> alt til stedet du oppga, og skriver en linje med tidspunktet i <code>/var/log/ekorn-lager-kopi.log</code>, også når det mislykkes."),
    ("Brukerne ser datoen", f"Stedet oppgir når det sist tok sikkerhetskopi. {NAME} viser datoen når noen legger til stedet, og den årlige kontrollen sier fra hvis kopien mangler eller er eldre enn 35 dager."),
    ("Hente tilbake", "På en ny maskin kjører du <code>./hent-tilbake.sh</code> med stedet der sikkerhetskopien ligger, og deretter oppsettet på nytt med de samme adressene."),
    ("Hold den for deg selv", "Sikkerhetskopien inneholder hemmelighetene til tjeneren. Det folk har lagret, er kryptert fra før."),
])}</section>
<section class="more"><h2>Grenser og logger</h2>{facts([
    ("Plassen er liten", "Hvert selskap får den plassen du valgte, 200 MB hvis du ikke oppgir noe annet, og det holder til mange år."),
    ("Grenser mot misbruk", "Hver adresse kan opprette tre nye plasser i døgnet, alle til sammen 200 i døgnet, og tjeneren tar 2000 plasser i alt. Tallene kan du endre."),
    ("Tilgangsloggen", "Loggen får én linje per forespørsel, med tidspunkt, plass og om det ble skrevet eller lest. Adressen til den som spurte og innholdet blir aldri logget."),
    ("Loggene fyller ikke disken", "Hver tjeneste beholder høyst fem loggfiler på 10 MB."),
])}</section>
<section class="more"><h2>Hvis tjeneren blir angrepet</h2>{facts([
    ("Kopiene kan ikke leses", "Hver kopi er kryptert på eierens maskin, med en nøkkel som aldri forlater den. Den som tar over tjeneren, ser filnavnene, som har organisasjonsnummeret og året i seg, og hvor store filene er, men ikke hva som står i dem."),
    ("Kopiene kan ikke forfalskes", f"Lista over kopiene er signert med eierens nøkkel, og {NAME} sjekker hver kopi mot den. En kopi som er byttet ut, blir oppdaget, og {NAME} legger en hel kopi tilbake i stedet."),
    ("Men de kan slettes", f"Den som eier tjeneren, kan slette eller holde tilbake det som ligger der. Den årlige kontrollen sier fra til hver eier når en kopi mangler, og legger den tilbake. Den som bare har dette stedet, har originalen alene til et nytt sted er lagt til."),
    ("Nye tokener", "Påmeldingen og du har hvert ditt token, med bare det hver trenger. Tror du et av dem har kommet på avveie, kjører du oppsettet på nytt med <code>ROTER=1</code>, så slutter de gamle å virke."),
])}</section>
<section class="more"><h2>Før du åpner for andre</h2><div>
<p>Påmeldingen, invitasjonene, sikkerhetskopien og gjenopprettingen er prøvd mot en ekte lagringstjener. Regn likevel med at noe kan måtte rettes første gang du kjører skriptene på en leid tjener med Docker, så prøv hele kjeden selv før du deler adressen, og si fra om det du finner på {a(REPO + "/issues", "GitHub")}.</p>
<p>Selve lagringen er {a("https://garagehq.deuxfleurs.fr", "Garage")}, en åpen S3-tjener laget for små oppsett. Alt står i detalj i {drift}, også hvordan du stenger ute en som slutter.</p>
</div></section>""" + closing()


# ---- Personvern ---------------------------------------------------------------

META[("no", "private")] = (f"Regnskap på din egen maskin: hva som blir hos deg | {NAME}",
                           "Regnskapet ligger i en mappe på maskinen din, og appen kontakter ingen før du ber om det. Her står hva som forlater maskinen, og når.",
                           "Alt blir hos deg")


def private():
    return page_head("Alt blir hos deg", "Regnskapet ditt ligger i en mappe på din egen maskin. Du trenger ingen konto, og appen tar ikke kontakt med noen før du ber den om det.", "private", "Ekornet ved en bærbar med et skjold på skjermen, persiennen er trukket for og en låst eske står på hylla") + f"""
{job("«Når det gjelder min egen formue, vil jeg at regnskapet og fødselsnummeret mitt blir hos meg.»")}
<section class="entry antler">
  <div class="entry-text">
    <h2>Hva som ligger hvor</h2>
    <p>Bankfila, regnskapet, bilagene, protokollen og loggen ligger i mappa du valgte. {NET_NO}</p>
  </div>
  {where_panel()}
</section>
<section class="more"><h2>Fødselsnummeret</h2>{facts([
    ("Bare der det må stå", "Fødselsnummeret står i <code>selskap.yaml</code>, i fila med tallene til innsendingen (<code>&lt;år&gt;/config.yaml</code>) og i filene til aksjonærregisteret, fordi aksjonærregisteroppgaven krever det."),
    ("Ingen andre steder", "Det blir ikke skrevet i regnskapet, protokollen, loggen eller gjennomgangsfila til regnskapsføreren."),
    ("Holdt utenfor git", "Bruker du git, sørger <code>.gitignore</code>-fila fra <code>ekorn start</code> for at de sensitive filene, bilagene og bankfila ikke kommer med."),
    ("Tekstfiler blir sjekket", "En tekstfil der et fødselsnummer fra <code>selskap.yaml</code> står skrevet med elleve siffer i ett, blir ikke lagt ved som bilag. En PDF eller en kontorfil kan appen ikke lese på den måten, så dem må du se over selv."),
])}</section>
<section class="more"><h2>Når noe forlater maskinen</h2>{facts([
    ("Når du sender inn fra appen", f"Filene går rett fra maskinen din til Skatteetaten og Altinn, gjennom Maskinporten. Aksjonærregisteroppgaven må ha fødselsnummer, så det blir sendt dit. Nøkkelen til Maskinporten ligger i <code>~/.config/ekorn/</code> og aldri i regnskapsmappa. {a(u('send'), 'Sende inn')}."),
    ("Når noen ser over", "Gjennomgangsfila er laget for å deles. Den inneholder regnskapstallene, men ikke fødselsnummeret."),
    ("Når du lager kopier", f"Hver kopi blir kryptert med {a('https://age-encryption.org', 'age')} og nøkkelen din før den forlater maskinen. Lagringsstedet ser bare krypterte filer, med organisasjonsnummer og årstall i filnavnet. Steder utenfor EØS, Storbritannia og Sveits avviser appen. {g('sikkerhetskopi', 'Om kopiene')}."),
    ("Når du søker opp selskapet", "Skjemaet for selskapet kan søke i Brønnøysundregistrenes åpne register og fylle inn navn, adresse, stiftelsesdato, aksjekapital og leder. Registeret får bare det du skriver i søkefeltet. Et søk på elleve siffer blir aldri sendt, fordi det kan være et fødselsnummer."),
    ("Når du bruker et åpent lagringssted", "{N} spør stedet hvem det er og ber om en plass. Stedet får ikke vite noe om selskapet, og du trenger ingen konto. Det ser adressen forespørselen kom fra, og senere de krypterte kopiene."),
    ("Når du slår opp lovtekst", "<code>ekorn lov</code> henter lovtekst fra Lovdatas åpne data og legger den i mappa. Lovdata får en forespørsel om fila, men ikke noe om selskapet."),
    ("Hvis du bruker en AI-assistent", "Da leser assistenten det du lar den lese, og det går videre til leverandøren av assistenten. Appen trenger ingen assistent."),
])}</section>
<section class="more"><h2>Nøkkelen er ditt ansvar</h2><div><p>Kopiene kan bare leses med nøkkelen du lager med <code>ekorn ny-nokkel</code>. Mister du både maskinen og nøkkelen, kan ingen lese kopiene, heller ikke vi. Skriv ut gjenopprettingsarket (<code>ekorn lager gjenopprettingsark</code>) og legg det et trygt sted, men aldri sammen med kopiene. I vinduet kan du også kopiere nøkkelen til passordbehandleren din, og utklippstavla blir tømt igjen etter ett minutt. Appen legger i tillegg en kopi i maskinens egen nøkkelring. Den redder deg hvis nøkkelfila blir slettet, men ikke hvis du mister maskinen.</p>
<p>Dette nettstedet setter ingen informasjonskapsler og har ingen sporing.</p></div></section>""" + closing()


# ---- Grenser og ansvar ------------------------------------------------------

META[("no", "limits")] = (f"Grenser og ansvar: hva {NAME} ikke gjør",
                          f"{NAME} er et hjelpeverktøy for passive holdingselskaper. Den sender bare når du har bekreftet, og ansvaret for det du leverer, er ditt.",
                          "Grenser og ansvar")


def limits():
    return page_head("Grenser og ansvar", f"Her står det {NAME} ikke gjør, like tydelig som det den gjør.") + f"""
<section class="more"><h2>Tre ting du bør vite først</h2>{facts([
    ("Den er ikke en regnskapsfører", "Den er et hjelpeverktøy for bokføring og dokumenter, og verken regnskapsfører, revisor eller juridisk rådgiver. Ingen har faglig ansvar for det den lager."),
    ("Den sender bare når du har bekreftet", f"Årsregnskapet, skattemeldingen og aksjonærregisteroppgaven sendes fra appen når du har sett hva som skal sendes, og bekreftet. Årsregnskapet og skattemeldingen fullfører du i Altinn med BankID. Innsendingen er den nyeste delen av appen, så send til testmiljøet første gang. {a(u('send'), 'Sende inn')}."),
    ("Bare passive holdingselskaper", f"Ansatte, salg, mva, kassekreditt, lån til eier og andre eiendeler enn aksjer, andeler i norske aksjefond, lån til andre selskaper og bankinnskudd ligger utenfor det den kan føre. {a(u('check'), 'Sjekk om selskapet passer')}."),
])}</section>
<section class="more"><h2>Ansvaret er ditt</h2><div>
<p><strong>All bruk skjer på eget ansvar.</strong> Du har selv det fulle ansvaret for at det du sender inn til myndighetene, er korrekt og fullstendig. Verktøyet kan ta feil. En transaksjon kan bli ført feil, de faste reglene appen fører etter, kan passe dårlig for nettopp ditt selskap, eller en regel kan ha endret seg.</p>
<ul>
<li><strong>Kontroller alle tall og dokumenter</strong> før du sender noe inn.</li>
<li><strong>La en regnskapsfører eller revisor se over det første året</strong>, særlig skatteberegningen. Da har du en kontrollert mal for årene etter.</li>
<li><strong>Sørg for at selskapet faktisk passer innenfor det appen kan føre.</strong></li>
<li><strong>Det er du som står ansvarlig</strong> overfor Skatteetaten, Brønnøysundregistrene og andre, og ikke verktøyet.</li>
</ul></div></section>
<section class="more"><h2>Det appen ikke gjør ennå</h2><div>{status_table()}
<ul style="margin-top:1.4rem">
<li>Den sender ikke klage på en skattemelding som Skatteetaten har fastsatt etter skjønn. Klagen leverer du selv i Altinn.</li>
<li>Noten om aksjene, som kreves når selskapet eier «andre aksjer», er en kort standardnote med kostpris og bokført verdi. Mer enn det kan du ikke skrive i den fra appen.</li>
<li>Den setter ikke opp systembrukeren i Altinn som skattemeldingen trenger. Det gjør du selv i Altinn.</li>
<li>Innsendingen er prøvd mot opptak av svarene fra myndighetenes tjenester, men ingen har ennå levert en ekte innsending med den. Den første innsendingen bør derfor gå til testmiljøet, slik at du ser at filene blir tatt imot før du sender på ordentlig.</li>
<li>Logikken bak knappene i vinduet er dekket av automatiske tester, men knappene selv er det ikke. Oppfører vinduet seg rart, kan du gjøre det samme i terminalen.</li>
</ul></div></section>
<section class="more"><h2>Det som ikke er avklart ennå</h2><div>
<p>Bokføringsloven er endret med virkning fra 2027 og 2030. Fra 2030 skal bokføringen skje i et elektronisk regnskapssystem, og det er ikke avklart om en mappe med tekstfiler, faste regler for føring og en lås oppfyller den definisjonen. Det må du avklare med en regnskapsfører før regnskapsåret 2030. {g("saf-t", "Mer om lovendringene")}.</p>
<p>Låsen gjør det synlig og beviselig om noe er endret, men den hindrer deg ikke i å slette både mappa og kopiene.</p></div></section>
<section class="more"><h2>Om guiden på dette nettstedet</h2><div>
<p>{a(u("guide"), "Regnskapsguiden")} forklarer reglene slik prosjektet har forstått dem, og paragrafene den viser til, er slått opp i Lovdatas åpne data {LOOKED_UP}. Guiden er ingen rådgivning, og lovene endres. Der guiden sier «avklar med regnskapsfører», mener den det.</p>
<p>Verktøyet leveres «som det er», uten noen form for garanti. {a(u("terms"), "Vilkår")}.</p></div></section>""" + closing()


# ---- Takk til ---------------------------------------------------------------

META[("no", "credits")] = (f"Takk til: prosjektene {NAME} bygger på",
                           f"{NAME} bygger på ideer og MIT-lisensiert kode fra olefredrik/Bodil, og på åpne data og skjemaer fra Lovdata, Skatteetaten og Brønnøysundregistrene.",
                           "Takk til")


def credits():
    projects = [
        (a(UPSTREAM, "olefredrik/Bodil"), "Ole Fredrik Lie", "Den opprinnelige malen for bokføring av passive holdingselskaper, med de faste reglene for føring, arbeidsflyten og dokumentasjonen som dette prosjektet vokste ut av", "MIT"),
        (a(WENCHE, "Wenche"), "Ole Fredrik Lie", "Innsendingen til myndighetene. Koden som lager årsregnskapet (RR-0002), aksjonærregisteroppgaven (RF-1086), skatteberegningen, næringsspesifikasjonen og skattemeldingen, er oversatt derfra til Rust", "MIT"),
    ]
    data = [
        ("Skjemaer og kodelister for skattemeldingen, RF-1086 og SAF-T", "Skatteetaten", "Filene appen lager, kontrolleres mot dem", "Apache 2.0 (skattemeldingen), se <code>LISENSER/</code>"),
        (a("https://lovdata.no", "Lovdatas åpne data"), "Lovdata", "Lovtekstene guiden viser til", "Åpne data"),
        (a("https://age-encryption.org", "age"), "Filippo Valsorda med flere", "Kryptering av sikkerhetskopien", "Se prosjektet"),
        ("Schibsted Grotesk", "Schibsted", "Skriften på dette nettstedet", "SIL Open Font License"),
        ("Rust, GTK 4 og libadwaita", "Prosjektene bak dem", "Språket og grensesnittet appen er bygget med", "Se hvert prosjekt"),
    ]
    return page_head("Takk til", f"{NAME} er et eget prosjekt, men det står på skuldrene til to andre, og det skal komme tydelig fram.") + f"""
<section class="more wide"><h2>Prosjektene det bygger på</h2>{table(["Prosjekt", "Av", "Hva det har gitt", "Lisens"], projects)}
<p class="fine table-note">Begge er utgitt under MIT-lisensen. Lisensteksten for koden som er portet fra Wenche, ligger i {a(REPO + "/tree/main/LISENSER", "LISENSER/")} i kildekoden, og opphavsretten til det opprinnelige arbeidet står i {a(REPO + "/blob/main/LICENSE", "LICENSE")}.</p></section>
<section class="more"><h2>Hva som er nytt her</h2>{facts([
    ("En app som ikke trenger en AI", "Den opprinnelige malen førte regnskapet gjennom en AI-assistent. Her er det en veiviser som stiller spørsmålene, og faste regler skrevet i Rust som regner."),
    ("Kontroll av hvert tall", "Hvert tall kontrolleres mot de faste reglene for føring, og filene kontrolleres mot myndighetenes skjemaer."),
    ("Bilag, logg, lås og kryptert kopi", "Alt som trengs for at du skal kunne legge fram året fem år senere."),
])}</section>
<section class="more wide"><h2>Data, skjemaer og verktøy</h2>{table(["Hva", "Av", "Brukt til", "Lisens"], data)}</section>
<section class="more"><h2>Tegningene</h2><div><p>Ekornet og rommene er laget for dette prosjektet med en bildegenerator, i samme stil og med samme farger som søsterprosjektet <a href="https://github.com/mmichelli/elg">Elg</a>. Nettstedets oppsett og stilark er hentet derfra.</p></div></section>""" + closing()


# ---- Vilkår -----------------------------------------------------------------

META[("no", "terms")] = (f"Vilkår | {NAME}", f"Vilkårene for {NAME} med vanlige ord: MIT-lisensen, at det ikke gis noen garanti, ditt ansvar for det du sender inn, og hva som skjer med dataene dine.", "Vilkår")


def terms():
    return page_head("Vilkår", "Her er vilkårene forklart med vanlige ord, men det er selve lisensteksten som gjelder.") + f"""
<section class="more"><h2>Lisensen</h2><div><p>{NAME} er utgitt under {a(REPO + "/blob/main/LICENSE", "MIT-lisensen")}. Du kan fritt bruke, endre og dele koden. Koden som er hentet fra Wenche, og skjemaene fra Skatteetaten, har egne lisenser i {a(REPO + "/tree/main/LISENSER", "LISENSER/")}.</p></div></section>
<section class="more"><h2>Ingen garanti</h2><div><p>Programvaren leveres «som den er», uten garanti av noe slag og uten ansvar for utfallet av bruken. Det gjelder også tekstene på dette nettstedet: guiden er ikke regnskapsmessig, skattemessig eller juridisk rådgivning.</p></div></section>
<section class="more"><h2>Ditt ansvar</h2><div><p>Du er ansvarlig for regnskapet til selskapet ditt og for det du sender inn til myndighetene. Kontroller derfor alt før du sender det inn. {a(u("limits"), "Grenser og ansvar")}.</p></div></section>
<section class="more"><h2>Dataene dine</h2><div><p>Appen lagrer alt i mappa du velger, og tar ikke kontakt med noen før du ber om det, det vil si når du søker opp selskapet i Brønnøysundregistrene, henter transaksjoner fra banken Folio, sender inn, lager kopier på lagringsstedene dine eller henter lovtekst, og når du har bedt om at arbeidskopien holdes oppdatert. Vi har ingen tjeneste, ingen konto og ingen kopi av noe som helst. {a(u("private"), "Personvern")}.</p></div></section>
<section class="more"><h2>Andre tjenester</h2><div><p>Maskinporten, Altinn, Skatteetaten, Brønnøysundregistrene, Lovdata, lagringsstedene du velger, banken din og en eventuell AI-assistent er tjenester som drives av andre, med egne vilkår.</p></div></section>""" + closing()


# ---- Alternativene ----------------------------------------------------------

META[("no", "alt")] = (f"{NAME} og alternativene: regnskapsfører, regnskapsprogram eller selv",
                       f"En ærlig sammenligning av regnskapsfører, vanlige regnskapsprogrammer, nettjenester for holdingselskaper og {NAME}, og hva hver av dem passer best til.",
                       f"{NAME} og alternativene")


def alt():
    head = ["Det du vil ha gjort", NAME, "Nettjeneste for holdingselskaper", "Vanlig regnskapsprogram", "Regnskapsfører"]
    body = [
        ("Få de tre innsendingene levert", "Lager filene, teller ned til fristene og sender, etter et engangsoppsett hos Maskinporten", "Ett produkt som også sender inn", "Sender inn selv", "Gjør alt for deg"),
        ("Slippe å lære bokføring", "Spør med vanlige ord og fører etter faste regler", "Varierer fra tjeneste til tjeneste", "Du må selv vite hvilken konto som skal brukes", "Gjør det for deg"),
        ("Være trygg på at det er riktig", "Kontrollerer hvert tall, stopper heller enn å gjette og lager en fil til gjennomgang, men ingen har faglig ansvar", "Avhenger av tjenesten", "Modne programmer med kundestøtte", "Har faglig ansvar"),
        ("Betale i forhold til arbeidet", "Gratis, uten abonnement", "Ofte gratis eller betaling per innsending", "Løpende abonnement", "Honorar"),
        ("Ha tallene hos deg selv", "Lokalt og uten konto, med krypterte kopier der du velger", "I skyen", "I skyen", "Hos regnskapsføreren"),
        ("Bruke det i dag, uten å bygge noe", "Ja, med ferdige nedlastinger for Mac, Windows og Linux", "Ja", "Ja", "Ja"),
    ]
    return page_head(f"{NAME} og alternativene", "Du har fire veier å velge mellom, og hver av dem kan være den riktige. Denne siden forsøker å si når.", "guide", "Ekornet leser i en oppslått bok, med en stabel bøker og en liten ugle ved siden av") + f"""
<section class="more wide"><h2>Hvem som er best på hva</h2>{table(head, body)}
<p class="fine table-note">Prisene hos andre endrer seg, så dem finner du hos hver enkelt leverandør. Tabellen sammenligner typer av løsninger og ingen enkeltprodukter.</p></section>
<section class="more"><h2>Velg noe annet når</h2>{facts([
    ("Du vil ha én knapp som leverer", f"Da er et produkt som sender inn uten eget oppsett, enklere. {NAME} trenger et engangsoppsett hos Maskinporten, og du må signere i Altinn."),
    ("Et gebyr allerede løper", "Bruk den veien som leverer i dag, og prøv noe nytt neste år, helst i februar."),
    ("Året ikke er et vanlig år", "Har selskapet solgt en aksjepost utenfor børs i et utenlandsk selskap, satt ned aksjekapitalen eller lånt ut penger til deg, bør du bruke regnskapsfører."),
    ("Du vil ha noen å holde ansvarlig", "Det er nettopp det en regnskapsfører selger, og det har en verdi."),
])}</section>
<section class="more"><h2>Velg {NAME} når</h2>{facts([
    ("Tallene skal bli hos deg", "Du har ingen konto og ingen leverandør som kan endre prisen eller forsvinne med dataene, og kopiene ligger kryptert der du selv velger."),
    ("Du vil forstå det du skriver under på", "Hvert valg og hver regel blir forklart, og alt som er gjort, står i en logg du kan lese."),
    ("Du vil betale for en time, ikke et år", f"Før regnskapet selv, og la en regnskapsfører {a(u('review'), 'se over fila')}."),
    ("Du vil installere det som et vanlig program", "Appen lastes ned for Mac, Windows eller Linux, og alt den trenger fra deg, er fila fra nettbanken og svar på noen få spørsmål."),
])}</section>
<section class="more"><h2>Opphavet</h2><div><p>{a(UPSTREAM, "olefredrik/Bodil")} er malen dette prosjektet vokste ut av. {a(u("credits"), "Takk til")}.</p></div></section>""" + closing()


# ---- For regnskapsføreren ---------------------------------------------------

META[("no", "accountant")] = (f"For regnskapsføreren: hva gjennomgangsfila fra {NAME} inneholder",
                              f"En kunde har ført holdingselskapet sitt med {NAME} og bedt deg se over. Her står hva verktøyet gjør, hva fila inneholder og hva du særlig bør kontrollere.",
                              "For regnskapsføreren")


def accountant():
    return page_head("For regnskapsføreren", f"En kunde har ført holdingselskapet sitt med {NAME} og bedt deg se over. Her står hva du har fått tilsendt, og hva verktøyet ikke gjør.", "accountant", "En ugle med briller holder en sjekkliste, ekornet sitter ved skrivebordet ved siden av") + f"""
<section class="more"><h2>Kort om verktøyet</h2>{facts([
    ("En låst bokføringsmodell", f"Regnskapet føres fra bankens CSV-fil etter en fast liste med hendelser, og det finnes ingen fri kontering. {g('bokforingsmodellen', 'Se hele modellen')}."),
    ("Eieren svarer, modellen regner", "Det modellen ikke kan avgjøre selv, spør en veiviser eieren om. Svarene er lagret og står i fila du har fått."),
    ("Ingen språkmodell fører", "Tallene er regnet ut av et vanlig program og kontrollert mot modellen."),
])}</section>
<section class="more"><h2>Hva fila inneholder</h2>{facts([
    ("Eierens svar", "Hva eieren svarte, linje for linje, og hvilke svar som strider mot teksten fra banken."),
    ("Det reglene avgjorde", "Hver transaksjon som ble ført uten spørsmål, med regelen som avgjorde den."),
    ("Transaksjonene og åpningsbalansen", "Alle linjene fra banken, og tallene året åpner med."),
    ("Skatteberegningen", "Hele veien fra resultat via fritaksmetoden med treprosentregelen og fremført underskudd til skatt."),
    ("Bilagene", "Hva året krever, hva som er lagt ved, og hva som mangler."),
    ("Kontrollene", "Hva som ble kontrollert, og med hvilket utfall."),
])}<p class="fine" style="grid-column:2">Fila inneholder ikke fødselsnummer.</p></section>
<section class="more"><h2>Det du særlig bør se på</h2><div><ul>
<li><strong>Åpningsbalansen og fremførbart underskudd.</strong> Det første året har eieren tastet dem inn selv.</li>
<li><strong>Utbetalinger til eier.</strong> Se om det eieren kalte nedbetaling av lån eller vedtatt utbytte, faktisk var det, og om vedtaket finnes.</li>
<li><strong>Betalinger til det offentlige.</strong> Verktøyet trekker fra alle driftskostnader, men merker skatt, gebyr og mulkt for deg, fordi de ikke alltid gir fradrag.</li>
<li><strong>Eierandelene.</strong> De avgjør klassifiseringen i balansen og om treprosentregelen gjelder.</li>
<li><strong>Formuesverdien av aksjene.</strong> Den har eieren oppgitt selv, fra RF-1088.</li>
<li><strong>Notene.</strong> Sendes årsregnskapet fra {NAME}, fylles de feltene skjemaet har, som antall årsverk. Eier selskapet «andre aksjer», lages aksjenoten og sendes som vedlegg.</li>
</ul></div></section>
<section class="more"><h2>Finner du en feil</h2><div><p>Eieren retter grunnlaget, altså bankfila eller svaret, og kjører veiviseren på nytt. Regnskapet skal ikke redigeres for hånd, for kontrollen oppdager det. Er året utenfor modellen, stopper verktøyet, og da er fila ment som grunnlag for at du fører året selv.</p>
<p>Verktøyet skriver også hovedboken som SAF-T Financial, så du kan lese den inn i ditt eget system.</p></div></section>""" + closing()


# ---- Entry pages: the situations people arrive from -------------------------

def entry(page, title, desc, headline, h1, lede, pic, alt, quote, blocks, does, ask=None, read=()):
    META[("no", page)] = (title, desc, headline)

    def make():
        out = page_head(h1, lede, pic, alt) + job(quote)
        for i, (h, items) in enumerate(blocks):
            out += section(h, facts(items) if isinstance(items, list) else f"<div>{items}</div>")
        out += f'<section class="more"><h2>Slik hjelper {NAME} deg med dette</h2><div><div class="note-box does"><ul>{"".join(f"<li>{d}</li>" for d in does)}</ul></div>'
        if ask:
            out += f'<div class="note-box warn"><h3>Avklar med regnskapsfører</h3><ul>{"".join(f"<li>{x}</li>" for x in ask)}</ul></div>'
        out += "</div></section>"
        if read:
            out += section("Les videre i guiden", '<ul class="rows">' + "".join(f'<li><h3>{g(s, t)}</h3><p>{d}</p><p class="row-note"></p></li>' for s, t, d in read) + "</ul>", wide=True)
        return out + closing()
    return make


first = entry(
    "first", "Første år med holdingselskap: hva må leveres, og når?",
    "Hva et nytt holdingselskap må levere det første året, hvilke tall du trenger fra stiftelsen, og hvorfor det lønner seg å begynne i februar.",
    "Første år med holdingselskap",
    "Første år med holdingselskap", "Et holdingselskap er et aksjeselskap som alle andre. Det har derfor regnskapsplikt og bokføringsplikt, også når det knapt skjer noe i det.",
    "how", "Ekornet peker på en liste med sju punkter på veggen",
    "«Jeg stiftet et holdingselskap fordi noen sa at jeg burde. Hva har jeg egentlig sagt ja til?»",
    [("Hva du har sagt ja til", [
        ("Du skal føre regnskap", "Hver krone som går inn på eller ut av kontoen, skal bokføres og kunne dokumenteres, og det gjelder bankgebyrene like fullt som utbyttet."),
        ("Du har fire frister i året", "Aksjonærregisteroppgaven, skattemeldingen, generalforsamlingen og årsregnskapet har hver sin frist. De tre innsendingene bygger på det samme regnskapet, så når regnskapet er ført, er det meste av arbeidet gjort."),
        ("Du skal ta vare på det i fem år", "Regnskapet, spesifikasjonene og bilagene skal oppbevares i fem år etter regnskapsårets slutt (bokføringsloven § 13), slik at du kan legge dem fram hvis noen spør."),
     ]),
     ("Det du trenger det første året", [
        ("Tallene fra stiftelsen", "Du trenger aksjekapitalen, hva som ble skutt inn da selskapet ble stiftet (penger eller aksjer), og kostprisen på hver aksjepost selskapet eier."),
        ("Åpningsbalansen", "Åpningsbalansen er tallene selskapet starter året med. Har selskapet eksistert en stund før du begynner å føre det selv, trenger du balansen per 31.12 året før og det fremførbare underskuddet, altså underskudd fra tidligere år som kan trekkes fra senere. Tar du over etter en regnskapsfører, er det nettopp disse tallene du skal be om."),
        ("Bankfila", "Du laster ned alle transaksjonene fra 1. januar (eller fra stiftelsen) til 31. desember som en CSV-fil fra nettbanken."),
     ]),
     ("Begynn i februar", [
        ("Februar er bedre enn juli", "Ingen er gode til noe de gjør én gang i året, og aller minst to uker før fristen. Årsoppgaven fra banken kommer i januar, og fra da av har du det du trenger for å føre året i ro."),
        ("Formuesverdien kommer senere", "Skattemeldingen trenger formuesverdien av aksjene, og den står i aksjeoppgaven (RF-1088), som Skatteetaten sender aksjonærene. Regnskapet kan du føre lenge før den kommer."),
        ("La noen se over det første året", f"Det første året er det året en regnskapsfører har mest å tilføre, fordi et kontrollert år blir malen for alle de neste. {a(u('review'), 'Slik gjør du det med én fil')}."),
     ])],
    ["<code>ekorn start</code> lager <code>selskap.yaml</code>, fila med selskapets faste opplysninger. Den forklarer hvert felt, også hvordan du fører opp aksjer som ble skutt inn ved stiftelsen.",
     "Det første året spør veiviseren om fremførbart underskudd og fjorårets tall, og den kontrollerer at aksjene summerer seg til aksjekapitalen.",
     "Hver gang du åpner appen, ser du de fire fristene og hvor mange dager det er igjen til hver av dem."],
    ["Åpningsbalansen, hvis selskapet har en historikk du ikke har ført selv.",
     "Et første regnskapsår som er kortere eller lengre enn et kalenderår. Et slikt år bør du ikke føre med {N} før en regnskapsfører har sett på det.",
     "Om selskapet har valgt bort revisjon. Det avgjøres ved stiftelsen eller av generalforsamlingen (aksjeloven § 7-6)."],
    [("aret-steg-for-steg", "Året, steg for steg", "Rekkefølgen arbeidet må gjøres i."), ("tre-innsendinger-og-frister", "Tre innsendinger og fire frister", "Hva som skal til hvem, og når."),
     ("sporsmal-til-regnskapsforer", "Hva du bør spørre en regnskapsfører om", "Særlig nyttig det første året.")])

needacc = entry(
    "needacc", "Må et holdingselskap ha regnskapsfører? Og revisor?",
    "Loven krever ikke at et aksjeselskap bruker regnskapsfører, men styret har ansvaret. Her står når du likevel bør bruke en, og hva en gjennomgang på én time dekker.",
    "Må jeg ha regnskapsfører?",
    "Må jeg ha regnskapsfører?", "Nei, loven krever det ikke. Ansvaret ligger likevel hos styret, uansett hvem som fører regnskapet, og noen år bør du bruke en.",
    "accountant", "Ekornet og en ugle med briller ved skrivebordet, uglen holder en sjekkliste",
    "«Det er tjue linjer i banken i året. Må jeg virkelig betale noen for dette?»",
    [("Hva loven sier", [
        ("Ingen plikt til ekstern regnskapsfører", "Plikten selskapet har, er å føre regnskap. Hvem som fører det, kan du velge selv."),
        ("Styret har ansvaret", "Styret skal holde seg orientert om selskapets økonomiske stilling og påse at regnskap og formuesforvaltning er gjenstand for betryggende kontroll (aksjeloven § 6-12). Det gjelder også når du er hele styret."),
        ("Alle i styret skriver under", "Årsregnskapet skal signeres av samtlige styremedlemmer (regnskapsloven § 3-5)."),
     ]),
     ("Og hva med revisor?", [
        ("Revisjon kan velges bort", "Generalforsamlingen kan beslutte at årsregnskapet ikke skal revideres når selskapet er under terskler for driftsinntekter, balansesum og ansatte (aksjeloven § 7-6). Stifterne kan gjøre det samme i stiftelsesdokumentet."),
        ("Tersklene står i forskrift", "Beløpene er fastsatt i forskrift og kan endres, så les de gjeldende beløpene hos Brønnøysundregistrene før du bestemmer deg. Et morselskap må oppfylle vilkårene for konsernet sett som en enhet."),
        ("Valget må registreres", "Beslutningen får ikke virkning før den er registrert i Foretaksregisteret."),
     ]),
     ("Bruk regnskapsfører likevel når", [
        ("Det er første år", "Da får du en kontrollert mal for årene etter, og det er det viktigste rådet på hele dette nettstedet."),
        ("Året faller utenfor det appen fører", "Det gjelder lån til eier, kassekreditt, kapitalnedsettelse, fusjon og fisjon, aksjeposter utenfor børs i utenlandske selskaper og andre eiendeler enn aksjer, andeler i norske aksjefond, lån til andre selskaper og bankinnskudd."),
        ("Du har solgt en aksjepost", f"{NAME} fører salget, men gevinstberegningen og unntakene i fritaksmetoden er verdt et blikk fra noen som kan dem."),
        ("Du ikke vil bære det alene", "En regnskapsfører har faglig ansvar, og det har ikke et verktøy."),
     ])],
    ["Appen fører året ut fra bankfila, slik at du kan nøye deg med å kjøpe en gjennomgang av regnskapsføreren i stedet for hele føringen.",
     f"Den lager én fil med alt en regnskapsfører trenger for å se over året. {a(u('review'), 'Om gjennomgangsfila')}.",
     "Den stopper når året er utenfor det den kan føre, og sier fra at en regnskapsfører må ta over."],
    ["Om selskapet ditt oppfyller vilkårene for å velge bort revisjon.",
     "Hva en gjennomgang bør koste. Be om pris fra to regnskapsførere og sammenlign."],
    [("sporsmal-til-regnskapsforer", "Hva du bør spørre en regnskapsfører om", "En liste du kan ta med deg."), ("bokforingsmodellen", "Hva som føres, linje for linje", "Så du vet hva appen har gjort.")])

deadline = entry(
    "deadline", "Fristen nærmer seg: årsregnskap, skattemelding, aksjonærregisteroppgave",
    "Har du fått brev om gebyr eller tvangsmulkt, leverer du først, for beløpet vokser til du har levert. Her står hva brevene betyr, og når du bør velge en annen vei enn {N}.",
    "Fristen nærmer seg",
    "Fristen nærmer seg", "Lever først, og la alt annet vente til etterpå. Har du fått brev om gebyr eller mulkt, er det fordi noe mangler, og beløpet vokser helt til du har levert det.",
    "deadline", "Ekornet peker på en kalender der én dag er ringet inn, med et timeglass på skrivebordet",
    "«Jeg må bare få levert dette før fristen.»",
    [("De fire fristene", f"<div>{deadlines_panel()}</div>"),
     ("Har du fått et brev?", [
        ("Fra Regnskapsregisteret: forsinkelsesgebyr", "Dette brevet gjelder årsregnskapet, og det første du gjør, er å <strong>sende årsregnskapet</strong>. Er det ikke sendt før 1. august året etter regnskapsåret, løper gebyret til innsendingsplikten er oppfylt, men ikke i mer enn 26 uker (regnskapsloven § 8-3). Den dagen årsregnskapet er levert, slutter gebyret å vokse."),
        ("Fra Skatteetaten: tvangsmulkt", "Dette brevet gjelder skattemeldingen eller aksjonærregisteroppgaven, og også her begynner du med å <strong>levere det som mangler</strong>. Tvangsmulkten løper for hver dag og finnes for å få opplysningene levert (skatteforvaltningsloven § 14-1), så den slutter å vokse når du har levert. Samlet kan den ikke overstige 50 ganger rettsgebyret."),
        ("Betal gebyret i tide", "Blir forsinkelsesgebyret ikke betalt innen tre uker etter påkrav, svarer styremedlemmene solidarisk for det (§ 8-3 andre ledd). Er du hele styret, betyr det at kravet kan rettes mot deg personlig."),
        ("Deretter kan du søke om å slippe", "Regnskapsregisteret kan helt eller delvis ettergi gebyret når forsinkelsen skyldes forhold utenfor selskapets kontroll, eller når særlige rimelighetsgrunner tilsier det (§ 8-3 tredje ledd). Skatteetaten kan redusere eller frafalle påløpt mulkt av særlige grunner som forelå da den ble ilagt (§ 14-1 tredje ledd). Rekkefølgen er likevel den samme: du leverer først og søker etterpå."),
        ("Hva gjør jeg i dag?", "Skriv <code>ekorn brev gebyr</code> eller <code>ekorn brev tvangsmulkt</code>, så forklarer {N} hva brevet betyr, hvilke år i mappa som ikke er levert, og hva som er neste steg for hvert av dem."),
        ("Beløpene og hvordan du søker", f"Satsene og framgangsmåten for å søke står hos {a('https://www.brreg.no/', 'Brønnøysundregistrene på brreg.no')} (forsinkelsesgebyr) og {a('https://www.skatteetaten.no/', 'Skatteetaten på skatteetaten.no')} (tvangsmulkt). Beløpene endres fra år til år, så det er der du skal lese dem."),
     ]),
     ("Rekkefølgen når det haster", [
        ("1. Først regnskapet", "Alle tre innsendingene bygger på regnskapet, så før det er ført, har du ingenting å levere."),
        ("2. Så den innsendingen som har nærmest frist", "Aksjonærregisteroppgaven trenger aksjonærene og det utbyttet som er utbetalt. Skattemeldingen trenger i tillegg formuesverdien av aksjene."),
        ("3. Deretter generalforsamlingen", "Årsregnskapet kan ikke sendes før generalforsamlingen har fastsatt det, og det skal skje innen seks måneder etter årets slutt (aksjeloven § 5-5, regnskapsloven § 3-1)."),
     ])],
    ["Hver gang du åpner {N}, viser den hvilken frist som kommer først, og hva som mangler før du kan levere til den.",
     "Et vanlig år krever få svar av deg, så lenge bankfila og fjorårets tall ligger klare.",
     f"{NAME} sender de tre innsendingene fra appen. Første gang må selskapet likevel settes opp hos Maskinporten, og godkjenningene der kan ta lengre tid enn du har. Er oppsettet ikke klart, bør du bruke den veien som får levert i dag. {a(u('send'), 'Sende inn')}."],
    ["En søknad om ettergivelse av gebyr eller mulkt.", "Hva du bør gjøre når det mangler innsendinger for flere år."],
    [("tre-innsendinger-og-frister", "Tre innsendinger og fire frister", "Hva som skal leveres, til hvem og når."), ("aret-steg-for-steg", "Året, steg for steg", "Så det ikke haster neste år.")])

received = entry(
    "received", "Utbytte fra datterselskap til holdingselskap: fritaksmetoden og 3 %",
    "Utbytte til holdingselskapet er stort sett skattefritt. Her står når tre prosent likevel blir skattlagt, og hvorfor en eierandel over 90 prosent gjør utslaget.",
    "Selskapet har fått utbytte",
    "Selskapet har fått utbytte", "Utbytte til et aksjeselskap er i hovedsak skattefritt, og det er selve grunnen til at holdingselskaper finnes. Tre prosent av utbyttet er likevel ofte skattepliktig.",
    "dividend", "Ekornet ved et skrivebord med tre stabler mynter og en liste",
    "«Det kom utbytte inn på selskapets konto. Blir det skatt av det?»",
    [("Hovedregelen", [
        ("Fritaksmetoden", "Et aksjeselskap er fritatt for skatt på lovlig utdelt utbytte og på gevinst ved salg av aksjer, og har ikke fradrag for tap (skatteloven § 2-38 første og andre ledd)."),
        ("Tre prosent likevel", "Tre prosent av utbyttet som er fritatt, skal likevel anses som skattepliktig inntekt (§ 2-38 sjette ledd bokstav a)."),
        ("Unntaket i konsern over 90 %", "Treprosentregelen gjelder ikke når selskapene tilhører samme konsern og morselskapet eier mer enn ni tideler av aksjene og har en tilsvarende del av stemmene (§ 2-38 sjette ledd bokstav c, jf. § 10-4)."),
     ]),
     ("Et regneeksempel", f"""<p>Holdingselskapet eier 40 % av et selskap og mottar 100 000 kr i utbytte. Det har 1 500 kr i bankgebyrer og 300 kr i renteinntekter.</p>
{table(["", "Beløp"], [("3 % av utbyttet", "3 000 kr"), ("Renteinntekter", "300 kr"), ("Driftskostnader", "− 1 500 kr"), ("Skattepliktig inntekt", "1 800 kr"), ("Skatt, med 22 % som {N} regner med", "396 kr")])}
<p>Hadde eierandelen vært over 90 %, ville utbyttet vært helt skattefritt, og året ville gitt et underskudd på 1 200 kr, som kan fremføres og trekkes fra i senere år.</p>"""),
     ("Det fritaksmetoden ikke dekker", [
        ("Lavskatteland og små poster utenfor EØS", "Paragrafen har unntak for selskaper i lavskatteland og for eierandeler utenfor EØS under ti prosent (§ 2-38 tredje ledd)."),
        ("Renter", "Renter fra banken er vanlig inntekt for selskapet og fullt skattepliktige."),
        ("Din egen skatt", "Fritaksmetoden gjelder bare selskapet. Tar du pengene videre ut til deg selv, gjelder andre regler for din egen skatt."),
     ])],
    ["Appen kjenner igjen utbytte fra et selskap du har oppgitt som eierpost, og fører det uten å spørre.",
     "Den regner treprosentregelen ut fra eierandelen: over 90 % gir ingen skatt på utbyttet, og 90 % eller lavere gir tre prosent.",
     "Den fører skattekostnaden som egen linje og betalbar skatt i balansen når skattepliktig inntekt blir positiv.",
     "Den ber om utbyttemeldingen fra selskapet som anbefalt bilag."],
    ["Utbytte fra utenlandske selskaper.", "Når stemmeandelen din er en annen enn eierandelen.", "Skattesatsen for året. {N} regner med 22 %, og den gjeldende satsen står i Stortingets skattevedtak."],
    [("fritaksmetoden", "Fritaksmetoden og tre prosent", "Hele kapitlet."), ("skatt-og-underskudd", "Skatt og fremførbart underskudd", "Hvordan skatten regnes i et stille år."),
     ("datterselskap-eller-andre-aksjer", "Datterselskap eller andre aksjer", "De tre grensene: 20, 50 og 90 prosent.")])

loan = entry(
    "loan", "Lån fra aksjonær til AS, og penger ut igjen: hva var det?",
    "Har du satt penger inn i holdingselskapet eller tatt noen ut, kan det være lån, nedbetaling, utbytte eller lån til deg. Her står hva hvert av dem betyr.",
    "Penger mellom deg og selskapet",
    "Penger mellom deg og selskapet", "Penger du setter inn, er vanligvis et lån til selskapet. Penger du tar ut, er én av fire ting, og bare du vet hvilken.",
    "home", "Ekornet ved skrivebordet med en bærbar og en sjekkliste",
    "«Jeg flyttet penger mellom meg og selskapet. Hva var det, egentlig?»",
    [("Penger inn fra deg", [
        ("Et lån til selskapet", "Det vanlige er at selskapet låner pengene av deg og skylder deg dem tilbake. Lånet påvirker verken resultatet eller egenkapitalen."),
        ("Skriv en låneavtale", "Avtalen sier hvor mye du lånte ut og når, om det skal betales rente, og når pengene skal betales tilbake. Den er bilaget, altså dokumentasjonen, for gjelden."),
        ("Eller en kapitalforhøyelse", "Da krever det vedtak i generalforsamlingen og registrering i Foretaksregisteret, og aksjekapitalen endres. Appen fører aksjeinnskuddet når aksjonærene har betalt inn penger for nye aksjer og forhøyelsen er registrert i året."),
     ]),
     ("Penger ut til deg", f"<div>{ask_panel()}</div>"),
     ("Hvorfor forskjellen betyr noe", [
        ("For deg", "Utbytte er skattepliktig for deg og går i aksjonærregisteroppgaven. Tilbakebetaling av et lån du har gitt, er ikke inntekt."),
        ("For selskapet", "Utbytte krever et vedtak og dekning i den sist godkjente balansen, mens nedbetaling av lån bare krever at lånet finnes."),
        ("Lån til deg er noe annet", "Selskapet kan bare gi kreditt til en aksjonær innenfor det det kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). For en personlig aksjonær regnes slik kreditt som utbytte ved skattleggingen (skatteloven § 10-11 fjerde ledd)."),
        ("Større avtaler", "Avtaler mellom selskapet og en aksjonær der selskapets ytelse er over 2,5 % av balansesummen, skal godkjennes av styret med en redegjørelse, med unntak blant annet under 100 000 kr (aksjeloven § 3-8)."),
     ])],
    ["Appen fører penger inn fra eier som lån fra aksjonær, og sier fra hvis teksten tyder på en kapitalforhøyelse.",
     "Den spør hva en utbetaling var når den kan være flere ting, i stedet for å regne den som utbetaling av fjorårets avsatte utbytte uten å spørre.",
     "Den sperrer nedbetaling utover det selskapet faktisk skylder deg.",
     "Den fører tilbakebetaling av innbetalt overkurs når generalforsamlingen har vedtatt den, og stopper på lån fra selskapet til deg og på nedsetting av aksjekapitalen. Da må en regnskapsfører føre året.",
     "Den merker svar som strider mot teksten fra banken, for eksempel når en utbetaling merket «utbytte» blir besvart som nedbetaling av lån."],
    ["Om en avtale mellom deg og selskapet krever styrebehandling etter § 3-8.", "Rente på lånet. Renter til eier kan ikke føres i appen, og den sier fra om dem.", "Alt som ligner lån fra selskapet til deg."],
    [("lan-fra-eier", "Lån fra eier", "Hele kapitlet."), ("utbytte-og-dekning", "Utbytte og dekning", "Når utbetalingen var utbytte.")])

payout = entry(
    "payout", "Utbytte fra holdingselskap til privat: hvor mye, og hvordan?",
    "Hvor mye aksjeloven § 8-1 lar holdingselskapet dele ut, hvem som vedtar det, hvorfor protokollen aldri dateres tilbake, og hva det betyr for din egen skatt.",
    "Utbytte til deg selv",
    "Utbytte til deg selv", "Selskapet kan dele ut det som er igjen etter at aksjekapitalen og annen bundet egenkapital er dekket, regnet fra sist godkjente balanse.",
    "dividend", "Ekornet ved et skrivebord med tre stabler mynter og en liste",
    "«Kan jeg ta ut utbytte i år, og hvor mye?»",
    [("Hvor mye", [
        ("Dekning i sist godkjente balanse", "Selskapet kan bare dele ut utbytte så langt det etterpå har netto eiendeler som dekker aksjekapitalen og øvrig bundet egenkapital. Beregningen bygger på balansen i sist godkjente årsregnskap (aksjeloven § 8-1 første ledd)."),
        ("Forsvarlig egenkapital og likviditet", "I tillegg må selskapet ha en forsvarlig egenkapital og likviditet etter utdelingen (§ 8-1 fjerde ledd, jf. § 3-4). Det er en vurdering styret må gjøre, og den lar seg ikke regne ut."),
        ("Lån til aksjonær trekkes fra", "Kreditt til aksjonærer fra før balansedagen skal som hovedregel trekkes fra i det som kan deles ut (§ 8-1 andre ledd)."),
     ]),
     ("Hvem og når", [
        ("Generalforsamlingen vedtar", "Generalforsamlingen vedtar utbyttet etter forslag fra styret, og aldri høyere enn det styret har foreslått eller godtar (§ 8-2)."),
        ("To veier", f"Utbytte for regnskapsåret vedtas når årsregnskapet godkjennes, og står da som avsatt utbytte i balansen 31.12, altså som gjeld selskapet har til deg. Utbytte kan også vedtas senere i året, på grunnlag av sist godkjente regnskap."),
        ("Utbetaling innen seks måneder", "Utbetalingsdagen kan ikke settes senere enn seks måneder etter beslutningen (§ 8-3)."),
        ("Aldri tilbakedatert", "Vedtaket skal finnes før pengene går. Er utbyttet allerede utbetalt, kan ikke en protokoll skrevet etterpå late som den vedtok det."),
     ]),
     ("Din egen skatt", [
        ("Skattepliktig for deg", "Utbytte til en personlig aksjonær er skattepliktig inntekt, etter fradrag for skjerming, og oppjusteres med en faktor før det skattlegges (skatteloven § 10-11). Dette hører hjemme i din egen skattemelding."),
        ("Rapporteres av selskapet", "Utdelt utbytte går i aksjonærregisteroppgaven, og derfra til din forhåndsutfylte skattemelding."),
     ])],
    ["Appen regner ut om et foreslått utbytte har dekning, og sperrer valget med en forklaring når det ikke har det.",
     "Den fører utbytte for året som gjeld i balansen, slik at utbetalingen året etter bare gjør opp gjelden.",
     "For utbytte vedtatt i løpet av året krever den et vedtak datert senest på betalingsdagen, og den lager aldri vedtaket i ettertid.",
     "Den skriver protokollen ut fra det kontrollerte regnskapet, og henter vedtaksdatoen inn i aksjonærregisteroppgaven året etter."],
    ["Om egenkapitalen og likviditeten er forsvarlig etter utdelingen. Appen regner ut dekningen, men vurderer ikke forsvarligheten.", "Utbytte på grunnlag av mellombalanse eller styrefullmakt, som appen ikke fører.", "Din personlige skatt av utbyttet."],
    [("utbytte-og-dekning", "Utbytte og dekning", "Hele kapitlet."), ("protokollen", "Protokollen", "Hva den skal inneholde, og hvem som signerer.")])

review = entry(
    "review", "Regnskapsføreren skal se over: én fil med alt de trenger",
    "Du har ført holdingselskapet selv og vil at en regnskapsfører ser over. {N} samler svarene dine, reglene, skatteberegningen og bilagene i én fil uten fødselsnummer.",
    "Regnskapsføreren skal se over",
    "Regnskapsføreren skal se over", "Gi regnskapsføreren én fil som viser hva du svarte, hva reglene avgjorde, hvordan skatten er regnet ut, og hva som er dokumentert.",
    "accountant", "En ugle med briller holder en sjekkliste, ekornet sitter ved skrivebordet ved siden av",
    "«Jeg vil at noen som kan dette, ser over én gang. Jeg vil betale for en time, ikke for et år.»",
    [("Slik gjør du det", f"""<pre style="background:var(--paper);box-shadow:0 0 0 1px var(--line);border-radius:14px;padding:1rem 1.2rem;overflow-x:auto;font:400 .9rem/1.6 ui-monospace,Menlo,Consolas,monospace">ekorn gjennomgang 2025 --til gjennomgang-2025.md</pre>
<p>Du kan også trykke <strong>Vis gjennomgangen</strong> på årskortet i appen. Send fila, gjerne sammen med lenken til {a(u("accountant"), "siden for regnskapsføreren")}, som forklarer hva de har fått.</p>"""),
     ("Hva fila inneholder", f"<div>{review_panel()}</div>"),
     ("Når i året", [
        ("Etter bilagene, før protokollen", "Da kan det som blir funnet, rettes før noe er vedtatt eller sendt."),
        ("Særlig det første året", "Da blir åpningsbalansen, underskuddet og måten du har svart på, kontrollert, og årene etter følger samme mønster."),
        ("Ved alt uvanlig", "Har du solgt en aksjepost, fått utbytte for første gang eller tatt ut penger, bør noen se på det året også."),
     ])],
    ["Appen samler alt i én fil, uten fødselsnummer.",
     "Den merker det en regnskapsfører bør se på, som betalinger til det offentlige ført som kostnad og svar som strider mot teksten fra banken.",
     "Den skriver ikke over andre filer enn en tidligere gjennomgang.",
     "Vil du ha en runde før regnskapsføreren, kan en AI-assistent lese den samme fila med kritiske øyne. Assistenten endrer ingenting."],
    None,
    [("sporsmal-til-regnskapsforer", "Hva du bør spørre en regnskapsfører om", "Spørsmålene som gir mest for timen.")])


PAGES = {"home": home, "check": check, "how": how, "app": app, "uses": uses, "why": why, "faq": faq, "download": download, "send": send, "storage": storage,
         "private": private, "limits": limits, "credits": credits, "terms": terms, "alt": alt, "accountant": accountant,
         "first": first, "needacc": needacc, "deadline": deadline, "received": received, "loan": loan, "payout": payout, "review": review}
