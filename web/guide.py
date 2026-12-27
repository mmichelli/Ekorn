"""«Slik fører du regnskapet for et holdingselskap»: the guide, one chapter per page.

Every legal statement here was read in the law's current text with
`ekorn lov <lov> <paragraf>` (then still `scripts/lov.py`) on the day in build.LOOKED_UP.  A
chapter lists the paragraphs it rests on; add one only after reading it, and
write «avklar med regnskapsfører» where the text does not settle the matter.
"""
import re

from build import LOOKED_UP, LOOKED_UP_EN, META, NAME, SLUG, a, closing, limits_line, page_head, scene, shot, table, u, url

BASE = SLUG["no"]["guide"]
LAW = {"asl": ("aksjeloven", "lov/1997-06-13-44"), "bokfl": ("bokføringsloven", "lov/2004-11-19-73"), "bokff": ("bokføringsforskriften", "forskrift/2004-12-01-1558"),
       "rskl": ("regnskapsloven", "lov/1998-07-17-56"), "sktl": ("skatteloven", "lov/1999-03-26-14"), "sktfvl": ("skatteforvaltningsloven", "lov/2016-05-27-14")}


def law(code, par, what):
    name, path = LAW[code]
    return f'<li><a href="https://lovdata.no/{path}/§{par.replace(" ", "")}">{name} § {par}</a>: {what}</li>'


def c(slug, text):
    return a("/" + BASE + slug + "/", text)


def box(title, items, cls=""):
    return f'<div class="note-box{" " + cls if cls else ""}"><h3>{title}</h3><ul>{"".join(f"<li>{x}</li>" for x in items)}</ul></div>'


MODEL = [
    ("Penger inn fra eier", "Lån fra aksjonær, altså gjeld, når teksten i banken sier lån eller du bekrefter det: da skylder selskapet deg pengene. Ellers spør appen om det var lån eller egenkapital. Annet innskudd av egenkapital enn et aksjeinnskudd ved en kapitalforhøyelse, for eksempel en tilleggsinnbetaling, fører den ikke, og da stopper året"),
    ("Aksjeinnskudd ved en kapitalforhøyelse", "Aksjekapital og overkurs, altså innskutt egenkapital, når aksjonærene har betalt inn penger for nye aksjer og forhøyelsen er registrert i Foretaksregisteret i året. Det er verken inntekt eller lån"),
    ("Utbytte en eierpost har vedtatt, men ikke betalt 31.12 (står ikke i banken)", "Finansinntekt i året utbyttet ble vedtatt, med en fordring som motpost. Når pengene kommer året etter, er det ikke en ny inntekt"),
    ("Utbytte mottatt fra en eierpost (en aksjepost selskapet eier)", "Finansinntekt. Ved en eierandel på 20 % eller mer føres det som utbytte fra datterselskap, ellers som utbytte fra andre aksjer"),
    ("Penger ut til eier, opp til det avsatte utbyttet som ennå ikke er betalt", "Reduserer det avsatte utbyttet, som er gjeld, og rører ikke egenkapitalen. Har selskapet også lån fra aksjonær, blir du spurt om utbetalingen var utbytte eller nedbetaling av lånet"),
    ("Penger ut til eier som du bekrefter er nedbetaling, opp til det selskapet fortsatt skylder deg", "Reduserer lånet fra aksjonær, som er gjeld, og rører ikke egenkapitalen"),
    ("Penger ut til eier som tilbakebetaling av innbetalt overkurs", "Reduserer overkursen når generalforsamlingen har vedtatt tilbakebetalingen. Det er ikke utbytte, og det rører verken resultatet eller annen egenkapital"),
    ("Penger ut til eier utover dette", "Appen spør hva det var: nedbetaling av lån fra aksjonær, utbytte vedtatt i løpet av året, lån til aksjonær eller tilbakebetaling av kapital"),
    ("Utbytte for regnskapsåret, som styret foreslår (står ikke i banken)", "Avsatt utbytte, en kortsiktig gjeld. Det reduserer egenkapitalen i det året utbyttet gjelder"),
    ("Renteinntekt fra banken", "Annen finansinntekt. Den er fullt skattepliktig, og fritaksmetoden gjelder ikke for den"),
    ("Renter banken belaster kontoen (debetrenter)", "Rentekostnad"),
    ("Lån fra et annet selskap", "Gjeld. Ved årets slutt spør appen hva som er avtalt om tilbakebetalingen: et lån som løper lenger enn ett år, står som andre langsiktige lån, og et lån som långiveren kan kreve tilbake når som helst, står som kortsiktig gjeld. Nedbetalinger reduserer lånet, og rentene er rentekostnader, enten de er betalt fra kontoen eller lagt til lånet. Er långiveren ditt eget datterselskap, står rentene på egen linje, «Rentekostnad til foretak i samme konsern», og gjelden regnes som gjeld til selskap i samme konsern"),
    ("Utbytte eller salgssum som långiveren skylder selskapet, og som er trukket fra lånet", "Dette heter motregning, og ingen penger går over kontoen. Utbyttet er inntekt det året det ble vedtatt, og et salg føres med gevinst eller tap det året aksjene gikk over til kjøperen. Deretter går lånet og det selskapet har til gode, ned like mye. Avtalen om motregningen er bilaget"),
    ("Lån selskapet gir et annet selskap", "En fordring, og ikke en kostnad. Nedbetalinger reduserer fordringen, og rentene er finansinntekt som er fullt skattepliktig. Lån til deg eller dine nærmeste fører appen ikke"),
    ("Lån i banken med nedbetalingsplan", "Gjeld til kredittinstitusjoner. Det selskapet betaler på lånet, fordeles ved årets slutt etter bankens årsoppgave: avdragene reduserer gjelden, og rentene og gebyrene er rentekostnader"),
    ("Renter til Skatteetaten", "Rentekostnad. Renter Skatteetaten har lagt på skatten, gir ikke fradrag, og appen legger dem til igjen i skattemeldingen. Forsinkelsesrenter, som løper når skatten er betalt etter forfall, gir fradrag. Appen spør deg hvilke det er, og du skriver beløpet slik skatteoppgjøret viser det"),
    ("Renter til eier", "Appen spør deg hva det var"),
    ("Alle andre utbetalinger", "Driftskostnad. Går betalingen til det offentlige, som skatt, gebyr eller mulkt, blir den merket, fordi den ikke alltid gir fradrag"),
    ("Kontoen står i minus 31.12", "Appen stopper året. Kassekreditt og overtrekk er utenfor modellen"),
    ("Kjøp av eierpost", "Finansielt anleggsmiddel, ført til kostpris. Med kontroll (over 50 % av stemmene) er det aksjer i datterselskap, med betydelig innflytelse (normalt 20 % av stemmene eller mer) investeringer i tilknyttet selskap, og ellers andre aksjer"),
    ("Børsnoterte aksjer og andeler i norske aksjefond på en konto hos megler", "Føres fra fila med årets bevegelser hos megleren. Pengene der er et innskudd, og aksjene står til den laveste av kostpris og markedsverdi 31.12"),
    ("Aksjer som har falt i verdi, når fallet ikke ventes å gå over (står ikke i banken)", "Nedskrivning, en finanskostnad som ikke endrer skattepliktig inntekt. Er grunnen borte et senere år, føres nedskrivningen tilbake, høyst opp til kostprisen"),
    ("Salg av eierpost", "Kostprisen tas ut av balansen. Forskjellen mellom kostprisen og salgssummen er gevinst eller tap ved realisasjon av aksjer, og føres som en finanspost"),
    ("Salg av eierpost der kjøperen ikke har betalt alt 31.12", "Salget føres i året aksjene gikk over til kjøperen, og det kjøperen skylder, står som en fordring. Når pengene kommer, er det ikke en ny gevinst"),
    ("Betaling av skatt til Skatteetaten", "Reduserer betalbar skatt, som er gjeld. Betalingen er ikke en kostnad"),
    ("Forskuddsskatt som er større enn skatten selskapet skylder", "Forskuddsskatten settes etter skatten året før, så den kan bli større enn årets. Det selskapet har betalt for mye, står til gode hos Skatteetaten og er ikke en kostnad"),
    ("Skatt selskapet får tilbake fra Skatteetaten", "Gjør opp det selskapet hadde til gode. Rentene Skatteetaten betaler på beløpet, er inntekt i regnskapet, men ikke skattepliktig, og appen holder dem utenfor i skattemeldingen. Du skriver rentene slik skatteoppgjøret viser dem. Er pengene ikke kommet tilbake 31.12, stopper appen året"),
    ("Skatt for i fjor som ble fastsatt til et annet beløp enn regnskapet satte av", "Skatten i årsregnskapet er et anslag, og skatteoppgjøret kan vise et annet beløp. Du skriver skatten slik skatteoppgjøret viser den, og forskjellen føres som skattekostnad i år, uten å endre årets skattepliktige inntekt. Ble skatten fastsatt til null, eller hadde regnskapet ingen skatt, stopper appen året"),
    ("Fjorårets skatt som ikke kreves inn fordi skatteoppgjøret viser under 100 kr (står ikke i banken)", "Den betalbare skatten føres ut mot årets skattekostnad, som blir like mye lavere. Var skatten 100 kr eller mer, eller krevde Skatteetaten et annet beløp, spør appen deg"),
    ("Utsatt skattefordel som sto i balansen fra før (står ikke i banken)", "Du velger ved årets slutt om den skal følge underskuddet til fremføring, stå som den er eller føres ut av balansen. Endringen er skattekostnad, uten at noe betales"),
    ("Regning for året som ikke var betalt 31.12 (står ikke i banken)", "Driftskostnad i året, med leverandørgjeld som motpost. Når regningen betales året etter, er det ikke en ny kostnad. Kom regningen på mer enn du satte av, er bare resten en kostnad året den betales"),
]

BILAG = [
    ("En kostnad som ikke er et bankgebyr, eller en regning som ikke er betalt", "Fakturaen eller kvitteringen", "påkrevd"),
    ("Utbytte vedtatt og utbetalt i løpet av året", "Protokollen fra generalforsamlingen som vedtok utbyttet", "påkrevd"),
    ("Kjøp eller salg av aksjer", "Kjøpsavtalen eller sluttseddelen", "påkrevd"),
    ("Betaling av skatt", "Skatteoppgjøret", "påkrevd"),
    ("Skatt under 100 kr som ikke kreves inn", "Skatteoppgjøret", "påkrevd"),
    ("Skatt selskapet får tilbake, skatt fastsatt til et annet beløp, og renter til eller fra Skatteetaten", "Skatteoppgjøret", "påkrevd"),
    ("Pengene på bankkontoen 31.12", "Årsoppgaven fra banken", "påkrevd"),
    ("Penger du har lånt selskapet", "Låneavtalen", "påkrevd"),
    ("Åpningsbalansen og fjorårets tall, når du har skrevet dem inn selv", "Fjorårets årsregnskap, slik det ble sendt inn", "påkrevd"),
    ("Fremførbart underskudd du har skrevet inn selv", "Fjorårets skattemelding, slik den ble levert", "påkrevd"),
    ("Utbytte selskapet har mottatt", "Utbyttemeldingen fra selskapet som betalte", "anbefalt"),
]

DATES = [
    ("31. januar", "Aksjonærregisteroppgaven (RF-1086)", "Skatteetaten", "Aksjekapitalen, hvem som eier aksjene, endringer i løpet av året og utbytte som er delt ut"),
    ("31. mai", "Skattemeldingen, med næringsspesifikasjonen", "Skatteetaten", "Det ferdige regnskapet og formuesverdien av aksjene selskapet eier, altså deres skattemessige verdi"),
    ("30. juni", "Ordinær generalforsamling", "Selskapet selv", "Årsregnskapet, som skal godkjennes, og styrets forslag om utbytte"),
    ("31. juli", "Årsregnskapet", "Regnskapsregisteret i Brønnøysund", "Det fastsatte årsregnskapet med noter, og datoen det ble fastsatt"),
]

CH = []


def chapter(slug, short, title, desc, lede, body, does=(), ask=(), laws=(), pic=""):
    CH.append(dict(slug=slug, short=short, title=title, desc=desc, lede=lede, body=body, does=does, ask=ask, laws=laws, pic=pic))


chapter("aret-steg-for-steg", "Hele året, i riktig rekkefølge",
        "Regnskap for holdingselskap steg for steg: fra bankfila i januar til året er levert og arkivert",
        "Slik fører du selv regnskapet for et passivt holdingselskap: arbeidet i riktig rekkefølge, fra årsoppgaven fra banken i januar til året er levert og arkivert.",
        "Her ser du hva som skal gjøres gjennom året, og i hvilken rekkefølge. Arbeidet følger ikke fristene, for regnskapet må komme først: alle tre innsendingene leses ut av det.",
        f"""<h2>Hvorfor et selskap som «ikke gjør noe», likevel må føre regnskap</h2>
<p>Et holdingselskap er et aksjeselskap, og aksjeselskaper har regnskapsplikt. Den som har regnskapsplikt etter regnskapsloven, har også bokføringsplikt (bokføringsloven § 2), uansett hvor lite som skjer i selskapet. Tolv bankgebyrer og en rente blir tretten posteringer, og hver av dem skal føres.</p>
<p>Til gjengjeld har et <em>passivt</em> holdingselskap, et selskap som bare eier aksjer og har en bankkonto, svært få slags hendelser. Når du har lært dem én gang, ser hvert år omtrent likt ut.</p>
<h2>Rekkefølgen, fra januar til sommeren</h2>
<ol>
<li><strong>Januar: samle grunnlaget.</strong> Last ned alle fjorårets transaksjoner fra nettbanken som en fil, og ta vare på årsoppgaven banken sender. Den dokumenterer hva som sto på kontoen 31.12.</li>
<li><strong>Før regnskapet for året.</strong> Gå gjennom hver linje fra banken og bestem hva den var. De fleste avgjør seg selv, som et bankgebyr eller en rente. {c("bokforingsmodellen", "Hva som føres, linje for linje")}.</li>
<li><strong>Ta med det banken ikke viser.</strong> Det gjelder regninger for året som ikke var betalt 31.12, og utbyttet styret foreslår for året.</li>
<li><strong>Stem av mot banken.</strong> Saldoen regnskapet kommer fram til, skal være den samme som banken oppgir for 31.12. Er den ikke det, mangler det en linje, eller noe er ført feil, og det må finnes før du går videre.</li>
<li><strong>Dokumenter.</strong> Det som krever det, skal ha et bilag, altså et dokument som viser at posteringen er berettiget, for eksempel en faktura eller en avtale. {c("bilag", "Bilag: dokumentene bak tallene")}.</li>
<li><strong>Regn ut skatten.</strong> I et stille år blir den som regel null. {c("skatt-og-underskudd", "Skatten, og underskudd fra tidligere år")}.</li>
<li><strong>La en som kan faget, se over</strong>, særlig det første året. {c("sporsmal-til-regnskapsforer", "Hva du spør regnskapsføreren om")}.</li>
<li><strong>Lever aksjonærregisteroppgaven</strong> innen 31. januar. Har du ikke rukket å føre hele året da, trenger du i det minste å vite hvem som eide aksjene, og hvilket utbytte som er delt ut.</li>
<li><strong>Lever skattemeldingen</strong> innen 31. mai. Den trenger formuesverdien av aksjene, altså deres skattemessige verdi, som står i aksjeoppgaven (RF-1088) fra Skatteetaten.</li>
<li><strong>Hold generalforsamling</strong> innen 30. juni. Der godkjenner du regnskapet og vedtar eventuelt utbytte, og du skriver protokoll over det. {c("protokollen", "Generalforsamlingen og protokollen")}.</li>
<li><strong>Send årsregnskapet</strong> til Regnskapsregisteret senest én måned etter at det er fastsatt, og før 1. august.</li>
<li><strong>Lås året og ta vare på det.</strong> Regnskapet og bilagene skal kunne legges fram i fem år. {c("lasing-og-oppbevaring", "Å låse og ta vare på året")}.</li>
</ol>
<h2>Hvem som gjør hva når du bruker {NAME}</h2>
{table(["Steg", "Du gjør", f"{NAME} gjør"], [
    ("1. Bankfila", "Laster ned årets transaksjoner fra nettbanken som en CSV-fil", "Leser fila, også de norske formatene med semikolon og egne kolonner for penger inn og penger ut"),
    ("2. Veiviseren", "Svarer på spørsmålene bare du kan svare på", "Fører resten etter den låste modellen, et fast sett regler for hver slags banklinje, forklarer hvert valg og stopper på det den ikke kan føre"),
    ("3. Bilag", "Legger ved fakturaer, protokoller og årsoppgaven fra banken", "Sier hvilke dokumenter året trenger og hvorfor, og oppdager det hvis et bilag blir endret"),
    ("4. Gjennomgang", "Sender én fil til regnskapsføreren", "Samler svarene dine, reglene, transaksjonene, skatteberegningen og kontrollene i den fila, uten fødselsnummeret ditt"),
    ("5. Protokoll", "Oppgir datoen generalforsamlingen ble holdt", "Skriver protokollen ut fra det kontrollerte regnskapet"),
    ("6. Filer og innsending", "Oppgir formuesverdien av aksjene, bekrefter innsendingen og signerer i Altinn med BankID", "Lager årsregnskapet, skattemeldingen og aksjonærregisteroppgaven, og sender dem når du har bekreftet"),
    ("7. Lås", "Bekrefter at alt er sendt inn", "Låser året med sjekksummer, slik at en senere endring blir synlig, og legger krypterte kopier på lagringsstedene du har valgt"),
])}
<h2>Tre vanlige feil</h2>
<ul>
<li><strong>Å begynne i juli.</strong> Da er fristen for generalforsamlingen passert, ingen har husket formuesverdien, og alt haster på en gang.</li>
<li><strong>Å rette resultatet i stedet for grunnlaget.</strong> Stemmer ikke et tall, er det en banklinje eller en avgjørelse som er feil. Rett den, og regn ut året på nytt.</li>
<li><strong>Å la en overføring til deg selv forbli uavklart.</strong> Den må være én bestemt ting, og det må kunne dokumenteres. Les om {c("lan-fra-eier", "lån fra eier")} og om {c("utbytte-og-dekning", "utbytte")}.</li>
</ul>""",
        ["Viser hvor hvert år står og hva som er neste steg, når du skriver <code>ekorn</code> i terminalen eller ser på årskortet i appen.",
         "Stopper året hvis saldoen ikke stemmer med det banken oppgir.",
         "Lagrer svarene underveis, så du kan ta en pause og fortsette senere."],
        ["Om selskapet har et regnskapsår som ikke følger kalenderåret."],
        [("bokfl", "2", "regnskapspliktige har bokføringsplikt"), ("bokfl", "4", "de grunnleggende bokføringsprinsippene"),
         ("asl", "5-5", "ordinær generalforsamling innen seks måneder"), ("rskl", "8-2", "årsregnskapet sendes senest én måned etter fastsetting")], pic="how")

chapter("tre-innsendinger-og-frister", "Hva som skal leveres, og når",
        "Holdingselskap: hva må leveres, og når? Tre innsendinger og fire frister",
        "Aksjonærregisteroppgaven 31. januar, skattemeldingen 31. mai, generalforsamlingen 30. juni, årsregnskapet 31. juli: hva hver er, og hva det koster å være sen.",
        "Selskapet skal sende tre ting til myndighetene og holde én generalforsamling, og datoene er de samme hvert år. Her står hva hver av dem er, hvem som skal ha den, og hva som skjer hvis du kommer for sent.",
        f"""{table(["Når", "Hva", "Til hvem", "Du trenger"], DATES)}
<p class="fine">Fristene 31. januar og 31. mai er de {NAME} viser. Faller en av dem på en helg, kan fristen flytte seg, så sjekk årets dato hos Skatteetaten. Fristene 30. juni og 31. juli følger av lovtekstene nederst på siden.</p>
<h2>Aksjonærregisteroppgaven, 31. januar</h2>
<p>Aksjeselskaper skal gi opplysninger om forhold som har betydning for hvordan aksjonærene skattlegges: aksjekapitalen og aksjene, hvem som eide dem, endringer i løpet av året, utbytte som er delt ut, og aksjenes formuesverdi når de ikke er børsnoterte (skatteforvaltningsloven § 7-7). Oppgaven skal leveres også i år der ingenting er endret.</p>
<p>Det er her fødselsnummeret ditt trengs, og det er den eneste grunnen til at det i det hele tatt ligger i regnskapsmappa.</p>
<h2>Skattemeldingen, 31. mai</h2>
<p>Selskapet skal levere en skattemelding med opplysninger om formue, inntekt og fradrag (skatteforvaltningsloven § 8-2). For et aksjeselskap hører næringsspesifikasjonen med, et vedlegg der regnskapet settes opp slik Skatteetaten vil ha det. I et stille år viser den et lite underskudd, som selskapet tar med seg til senere år. {c("skatt-og-underskudd", "Slik regnes skatten")}.</p>
<p>Skattemeldingen trenger også <strong>formuesverdien av aksjene</strong> selskapet eier, og den kan ikke leses ut av banken. Du finner den i aksjeoppgaven (RF-1088), som Skatteetaten sender aksjonærene, og den kommer gjerne først et stykke ut på vinteren. Står ikke verdien der, spør du selskapet du eier aksjer i.</p>
<h2>Generalforsamlingen, 30. juni</h2>
<p>Innen seks måneder etter at regnskapsåret er slutt, skal selskapet holde ordinær generalforsamling, møtet som godkjenner årsregnskapet og avgjør om det skal deles ut utbytte (aksjeloven § 5-5). Regnskapsloven sier det samme fra den andre siden: årsregnskapet skal fastsettes senest seks måneder etter regnskapsårets slutt (§ 3-1). {c("protokollen", "Om generalforsamlingen og protokollen")}.</p>
<h2>Årsregnskapet, 31. juli</h2>
<p>Senest én måned etter at årsregnskapet er fastsatt, skal det sendes til Regnskapsregisteret i Brønnøysund, sammen med opplysning om når det ble fastsatt (regnskapsloven § 8-2). {c("arsregnskapet", "Hva årsregnskapet inneholder")}.</p>
<h2>Hvis du kommer for sent</h2>
<ul>
<li><strong>Årsregnskapet:</strong> er det ikke sendt før 1. august året etter regnskapsåret, skal selskapet betale forsinkelsesgebyr fram til det er levert, men for høyst 26 uker. Betales gebyret ikke innen tre uker etter påkrav, svarer styremedlemmene solidarisk for det, som betyr at hvert av dem kan kreves for hele beløpet. Regnskapsregisteret kan ettergi gebyret når forsinkelsen skyldes forhold utenfor selskapets kontroll, eller når særlige rimelighetsgrunner tilsier det (regnskapsloven § 8-3).</li>
<li><strong>Skattemeldingen og aksjonærregisteroppgaven:</strong> når opplysningene ikke er gitt innen fristen, kan Skatteetaten ilegge en tvangsmulkt som løper for hver dag. Til sammen kan den ikke bli høyere enn 50 ganger rettsgebyret, og den kan reduseres eller frafalles når det foreligger særlige grunner (skatteforvaltningsloven § 14-1).</li>
<li><strong>Generalforsamlingen:</strong> paragrafene nederst på siden har ikke noe eget gebyr for en sen generalforsamling. Men årsregnskapet kan ikke sendes før det er fastsatt, så kommer møtet sent, kommer årsregnskapet også sent.</li>
</ul>
<p><strong>Har du fått et brev om forsinkelsesgebyr eller tvangsmulkt, så lever først.</strong> Forsinkelsesgebyret løper til årsregnskapet er levert, og tvangsmulkten finnes for å få opplysningene inn. Søk om ettergivelse etterpå. {a(u("deadline"), "Hva du gjør når brevet har kommet")}.</p>
<p>Hvor mye gebyret og mulkten er, og hvordan du søker om ettergivelse, finner du hos {a("https://www.brreg.no/", "Brønnøysundregistrene på brreg.no")} og {a("https://www.skatteetaten.no/", "Skatteetaten på skatteetaten.no")}. Les beløpene der: det er deres tall som gjelder, og de kan endre seg fra år til år.</p>
<h2>Hvordan du faktisk sender</h2>
<p>{NAME} sender de tre innsendingene fra appen etter at du har sett hva som sendes, og bekreftet det. Årsregnskapet signerer du etterpå i Altinn med BankID, og skattemeldingen sender du der med «Send inn». Første gang må selskapet settes opp hos Maskinporten, den offentlige tjenesten som gir et program lov til å sende inn på vegne av selskapet. {a(u("send"), "Slik sender du inn")}.</p>""",
        ["Viser de fire datoene med antall dager igjen, og sier fra når en frist er passert.",
         "Lager årsregnskapet (RR-0002), skattemeldingen (RF-1028) med næringsspesifikasjonen (RF-1167) og aksjonærregisteroppgaven (RF-1086) som filer, og kontrollerer dem mot myndighetenes egne skjemaer.",
         "Setter datoen årsregnskapet ble fastsatt, til den samme som møtedatoen i protokollen.",
         "Sender innsendingene når du ber om det og har bekreftet (<code>ekorn send</code>, eller «Send inn» i vinduet), og sier fra hvis et svar ikke kom fram."],
        ["Årets nøyaktige frist når en dato faller på en helg.", "Søknad om ettergivelse av gebyr eller tvangsmulkt."],
        [("sktfvl", "7-7", "opplysninger om aksjonærer"), ("sktfvl", "8-2", "plikt til å levere skattemelding"), ("sktfvl", "14-1", "tvangsmulkt"),
         ("asl", "5-5", "ordinær generalforsamling"), ("rskl", "3-1", "årsregnskapet fastsettes innen seks måneder"), ("rskl", "8-2", "innsending til Regnskapsregisteret"), ("rskl", "8-3", "forsinkelsesgebyr")],
        pic="filings")

chapter("bokforingsmodellen", "Hva som føres, linje for linje",
        "Bokføring for holdingselskap: hva som føres, linje for linje",
        "Hver slags linje i bankutskriften til et passivt holdingselskap, og hvor den havner i regnskapet: bankgebyr, renter, utbytte, lån fra eier og skatt.",
        "Her ser du hvor hver linje fra banken havner i regnskapet. Et passivt holdingselskap har bare seksten slags hendelser, og hver av dem føres alltid på samme måte. Det faste settet med regler kaller vi den låste modellen, og det er grunnen til at en bankfil kan bli et regnskap nesten mekanisk.",
        f"""<h2>Alle de seksten hendelsene, og hvor de føres</h2>
{table(["Hendelse i banken", "Føres som"], MODEL)}
<p>Det finnes ingen andre kontoer, og ingen andre inntekter enn utbytte fra aksjene selskapet eier, renter fra banken og gevinst når en aksjepost selges. Resultatet blir derfor som regel et lite underskudd, lik driftskostnadene minus bankrentene, med mindre selskapet har mottatt utbytte.</p>
<h2>Tre ting som overrasker de fleste</h2>
<h3>Når du tar ut utbytte, endres ikke nødvendigvis egenkapitalen</h3>
<p>Ble utbyttet avsatt i fjorårets regnskap, står det som gjeld fra selskapet til deg, og utbetalingen gjør bare opp den gjelden. Egenkapitalen ble redusert i det året utbyttet gjaldt, ikke i det året pengene gikk.</p>
<h3>Skatt du betaler, er ikke en kostnad</h3>
<p>Skattekostnaden føres i det året skatten gjelder, med betalbar skatt som gjeld i balansen. Når du betaler året etter, forsvinner gjelden. Fører du betalingen som en kostnad i tillegg, har du ført skatten to ganger.</p>
<p>Er skatten liten, blir den kanskje aldri krevd inn: «Skatte- og avgiftskrav samt tilgodebeløp ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Da føres gjelden ut året etter, og skattekostnaden det året blir like mye lavere (§ 10-4-3). Er skatten ikke betalt fra kontoen, spør {NAME} hva skatteoppgjøret viste.</p>
<h3>En regning hører til året den gjelder</h3>
<p>Kom fakturaen fra Brønnøysund i desember og ble betalt i januar, er den en kostnad i det gamle året og en gjeld per 31.12. Betalingen i januar er ikke en ny kostnad.</p>
<h2>Det modellen ikke gjetter på</h2>
<p>Verdien av en låst modell ligger i det den nekter å gjøre. Alt som ikke passer entydig i én rad, blir merket, og du blir spurt:</p>
<ul>
<li>transaksjoner som ikke passer i noen av radene</li>
<li>uvanlig store beløp</li>
<li>penger ut til deg uten et avsatt utbytte som dekker dem</li>
<li>penger ut til deg som kan være både utbytte og nedbetaling av lån</li>
<li>utbytte uten dekning i fri egenkapital, altså i det selskapet lovlig kan dele ut</li>
<li>penger inn fra deg som ser ut som en kapitalforhøyelse</li>
<li>et gebyr til det offentlige, som ikke er et bankgebyr selv om teksten i banken sier «gebyr»</li>
</ul>
<h2>Prinsippene i loven som modellen bygger på</h2>
<p>Bokføringsloven § 4 lister opp ti grunnleggende prinsipper. Fire av dem forklarer det meste av modellen: <strong>fullstendighet</strong> (alle transaksjoner skal bokføres), <strong>realitet</strong> (det bokførte skal være resultat av faktisk inntrufne hendelser), <strong>dokumentasjon</strong> (det bokførte skal være dokumentert på en måte som viser at det er berettiget) og <strong>sporbarhet</strong> (det skal være kontrollspor begge veier mellom dokumentasjon, spesifikasjoner og rapportering).</p>
<p>Bokføringen skal være à jour innen fristene for pliktig regnskapsrapportering, og ikke sjeldnere enn hver fjerde måned (§ 7). Bokføringspliktige med færre enn 600 bilag i året kan ajourføre senest innen fristene for pliktig regnskapsrapportering (bokføringsforskriften § 4-1). § 7 er vedtatt endret med virkning fra 2030.</p>
<h2>Oversiktene du skal kunne ta ut</h2>
<p>Selskapet skal kunne lage blant annet bokføringsspesifikasjon, kontospesifikasjon, leverandørspesifikasjon og spesifikasjon av uttak til eiere (bokføringsloven § 5), det vil si oversikter over posteringene i rekkefølge, per konto, per leverandør og over det eierne har tatt ut. For et holdingselskap blir de korte, men de skal kunne lages.</p>""",
        ["Kjører hver linje i bankfila gjennom modellen, og viser hvilken regel som avgjorde hvor den ble ført.",
         "Spør deg om resten, ett spørsmål om gangen, og forklarer hva hvert svar gjør med regnskapet.",
         "Kontrollerer hvert tall i regnskapet mot modellen før noe skrives, og lager spesifikasjonene.",
         "Stopper på det som faller utenfor. Kontonumrene trenger du ikke kunne, for dem setter appen selv."],
        ["Alt som ble merket, og som du er usikker på.", "Om en betaling til det offentlige gir fradrag."],
        [("bokfl", "4", "grunnleggende bokføringsprinsipper"), ("bokfl", "5", "spesifikasjoner av pliktig regnskapsrapportering"), ("bokfl", "7", "bokføring og ajourhold"),
         ("bokff", "4-1", "ajourhold ved få transaksjoner"), ("rskl", "6-1", "oppstillingsplanen for resultatregnskapet")], pic="home")

chapter("datterselskap-eller-andre-aksjer", "Aksjene selskapet eier",
        "Datterselskap eller andre aksjer? Grensene på 20, 50 og 90 prosent",
        "Hvordan aksjene et holdingselskap eier, føres: til kostpris, som datterselskap over 50 prosent, med egen utbyttelinje fra 20 prosent, og 90 prosent for skatten.",
        "Her ser du hvordan aksjene selskapet eier, står i regnskapet. De føres til det selskapet betalte for dem, og tre prosentgrenser avgjør hvor i balansen de står, hvilken linje utbyttet vises på, og om utbyttet gir skatt.",
        f"""<h2>Aksjene står til det de kostet</h2>
<p>En aksjepost føres som et finansielt anleggsmiddel, til det selskapet betalte for den. Den skrives ikke opp fordi selskapet du eier aksjer i, går godt. Dette er ett av stedene der regnskapet og spørsmålet om hva selskapet egentlig er verdt, går hver sin vei.</p>
{table(["Grense", "Hva den avgjør", "Hvor regelen står"], [
    ("Over 50 % av stemmene", "Om posten står som aksjer i datterselskap i balansen", "Regnskapsloven § 1-3, aksjeloven § 1-3"),
    ("20 % eller mer", f"Om posten står som investeringer i tilknyttet selskap i balansen, og hvilken linje utbyttet vises på i resultatregnskapet: utbytte fra datterselskap og tilknyttet selskap, eller fra andre investeringer. Slik fører {NAME} det", "Regnskapsloven § 1-4, oppstillingsplanene i §§ 6-1 og 6-2"),
    ("Mer enn 90 % av aksjene og stemmene", "Om utbyttet selskapet mottar, er helt skattefritt, eller om tre prosent av det er skattepliktig", "Skatteloven § 2-38 sjette ledd, jf. § 10-4"),
])}
<h2>Når selskapet har kontroll: datterselskap</h2>
<p>Et selskap er morselskap når det har bestemmende innflytelse over et annet selskap. Det har det alltid når det eier så mange aksjer at de representerer flertallet av stemmene, eller når det har rett til å velge eller avsette flertallet av styret (aksjeloven § 1-3). Kontroll kan også følge av en avtale.</p>
<p>Skillet betyr mer enn hvilken linje posten står på: et selskap med aksjer i et datterselskap skal oppgis som morselskap i årsregnskapet. Morselskap i små konsern kan likevel unnlate å utarbeide konsernregnskap (regnskapsloven § 3-2 tredje ledd).</p>
<p>Et selskap med et datterselskap regnes også som selskap i konsern etter regelen som begrenser rentefradraget (skatteloven § 6-41), selv om konsernet er lite og ikke lager konsernregnskap. Skattemeldingen skal da ha en oversikt over netto rentekostnader for hvert selskap i den norske delen av konsernet. {NAME} spør hvilket selskap som gir oversikten, og setter den opp når det er ditt. Er rentene til sammen over 25 millioner kroner, kan fradraget bli kuttet, og da stopper appen året.</p>
<h2>Når selskapet har betydelig innflytelse: tilknyttet selskap</h2>
<p>Selv uten kontroll kan selskapet ha betydelig innflytelse over et annet selskap. Da er det andre selskapet et tilknyttet selskap, og posten står på sin egen linje i balansen, «Investeringer i tilknyttet selskap». Betydelig innflytelse «skal normalt anses å foreligge når den regnskapspliktige eier så mange aksjer eller andeler at de representerer minst 20 prosent av stemmene i foretaket» (regnskapsloven § 1-4). Ellers står posten som andre aksjer.</p>
<p>Årsregnskapet slik {NAME} sender det, har ingen egen linje for tilknyttet selskap, så der står posten under andre aksjer. I næringsspesifikasjonen til skattemeldingen har den sin egen kode, 1332.</p>
<h2>Grensen på 90 prosent gjelder bare skatten</h2>
<p>Grensen er <em>mer enn</em> ni tideler, og kravet må være oppfylt ved utgangen av inntektsåret (skatteloven § 10-4). Eier selskapet nøyaktig 90 %, er det altså ikke nok. {c("fritaksmetoden", "Om fritaksmetoden og de tre prosentene")}.</p>
<h2>Når selskapet kjøper eller selger aksjer</h2>
<p>Når selskapet kjøper, går kostprisen inn i balansen. Når det selger, går kostprisen ut, og forskjellen mot salgssummen er gevinst eller tap. Under fritaksmetoden er gevinsten skattefri og tapet uten fradrag, så begge står i resultatregnskapet, men holdes utenfor skatteberegningen.</p>""",
        ["Leser eierandelen fra <code>selskap.yaml</code>, fila med opplysningene om selskapet: over 50 % føres som datterselskap, 20 % eller mer som tilknyttet selskap, og resten som andre aksjer. Ved nøyaktig 50 %, eller når eierandelen mangler, spør den.",
         "Flytter et tilknyttet selskap ut av andre aksjer i et fjorår som ble ført før linjen fantes, også i sammenligningstallene.",
         "Lar deg overstyre når stemmene ikke følger eierandelen, eller når kontrollen følger av en avtale.",
         "Spør ved årets slutt om selskapet eier, eller har eid i året, aksjer i et utenlandsk selskap, og stopper året når svaret er ja.",
         "Ber om avtalen eller sluttseddelen som bilag ved kjøp og salg."],
        ["Kontroll eller betydelig innflytelse som følger av en avtale, eller av stemmerett som ikke følger eierandelen.", "Om en aksjepost har falt varig i verdi, og hva den da er verdt. Appen fører nedskrivningen når du oppgir verdien, men vurderingen er din.", "Utenlandske aksjeposter."],
        [("asl", "1-3", "konsern og bestemmende innflytelse"), ("rskl", "1-3", "konsern etter regnskapsloven"), ("rskl", "1-4", "tilknyttet selskap"), ("rskl", "3-2", "små konsern kan unnlate konsernregnskap"), ("sktl", "6-41", "rentefradraget i konsern"),
         ("rskl", "6-1", "linjene i resultatregnskapet"), ("sktl", "10-4", "mer enn ni tideler"), ("sktl", "2-38", "fritaksmetoden")])

chapter("bilag", "Bilag: dokumentene bak tallene",
        "Bilag for holdingselskap: hva må dokumenteres, og hvor lenge?",
        "Hvilke bilag et passivt holdingselskap trenger, som fakturaer, protokollen bak et utbytte og årsoppgaven fra banken, og hvor lenge de skal oppbevares uendret.",
        "Alt som er ført i regnskapet, skal kunne dokumenteres med et bilag, det vil si et dokument som viser at posteringen er berettiget. Her står hvilke dokumenter et holdingselskap trenger, og hvor lenge de skal tas vare på. Lista er kort, og banken har allerede laget det meste av den.",
        f"""<h2>Hva loven krever</h2>
<p>Det som er bokført, skal være dokumentert. Dokumentasjonen skal ha korrekt og fullstendig innhold, vise at posteringen er berettiget, og <strong>ikke endres etter at den er utstedt</strong> (bokføringsloven § 10). Ved årsslutt skal det i tillegg finnes dokumentasjon for alle poster i balansen som ikke er ubetydelige (§ 11). Derfor er årsoppgaven fra banken et bilag: den dokumenterer pengene på kontoen.</p>
<h2>Bilagene et vanlig år trenger</h2>
{table(["Det som er ført", "Bilaget", "Krav"], BILAG)}
<p>Bankgebyrer og bankrenter er dokumentert av bankens egne utskrifter, så for dem trenger du ikke noe mer.</p>
<h2>Det folk glemmer</h2>
<ul>
<li><strong>Årsoppgaven fra banken.</strong> Den kommer i januar, så last den ned med en gang.</li>
<li><strong>Fakturaen fra Brønnøysund</strong> og andre offentlige gebyrer. En slik faktura er ikke et bankgebyr, og trenger sitt eget bilag.</li>
<li><strong>Låneavtalen</strong> når du har satt inn penger i selskapet. Skriv den samme dag.</li>
<li><strong>Protokollen</strong> bak et utbytte. Den skal være datert før pengene ble overført.</li>
<li><strong>Aksjeoppgaven (RF-1088)</strong> fra Skatteetaten. Der står formuesverdien av aksjene.</li>
</ul>
<h2>Hvor lenge du skal ta vare på det</h2>
<p>Årsregnskapet, spesifikasjonene og dokumentasjonen av det som er bokført og av balansen, skal oppbevares i fem år etter at regnskapsåret er slutt. Avtaler som gjelder virksomheten, og korrespondanse med vesentlig tilleggsinformasjon, skal oppbevares i tre år og seks måneder (bokføringsloven § 13). Materialet skal være ordnet, sikret mot ødeleggelse, tap og endring, og kunne leses og skrives ut i hele perioden.</p>
<p>Protokollen fra generalforsamlingen er et unntak den andre veien: den skal oppbevares så lenge selskapet finnes (aksjeloven § 5-16).</p>
<h2>Det som endres fra 2027</h2>
<p>Bokføringsloven § 10 er vedtatt endret fra 1. januar 2027, med krav om elektronisk faktura mellom bokføringspliktige og en overgangstid. Et holdingselskap sender ikke fakturaer, men det mottar noen. Om ditt selskap må kunne ta imot elektronisk faktura, er et spørsmål å ta med til en regnskapsfører.</p>""",
        ["Finner ut hvilke bilag året trenger ut fra det som faktisk er ført, og sier hva som er påkrevd og hva som er anbefalt.",
         "Kopierer fila inn i årets mappe og registrerer den med en sjekksum, et fingeravtrykk regnet ut av innholdet. Endres eller forsvinner fila, sier kontrollen fra.",
         "Legger ikke ved en fil som inneholder fødselsnummeret ditt.",
         "Advarer om påkrevde bilag som mangler, før året låses."],
        ["Om selskapet må kunne ta imot elektronisk faktura fra 2027.", "Hva som er god nok dokumentasjon når originalen er borte."],
        [("bokfl", "10", "dokumentasjon av bokførte opplysninger"), ("bokfl", "11", "dokumentasjon av balansen"), ("bokfl", "13", "oppbevaring"), ("asl", "5-16", "protokollen oppbevares i selskapets levetid")],
        pic="receipts")

chapter("lan-fra-eier", "Når du låner selskapet penger",
        "Lån fra aksjonær til eget AS: slik føres det, og slik betales det tilbake",
        "Når du setter penger inn i holdingselskapet ditt: lån fra aksjonær, låneavtalen, nedbetalingen, og hvorfor et lån fra selskapet til deg er noe helt annet.",
        "Har du satt penger inn i selskapet, skylder selskapet deg dem. Det er den enkleste posten i hele regnskapet så lenge du holder den adskilt fra utbyttet, og her ser du hvordan.",
        f"""<h2>Når du setter inn penger</h2>
<p>En innbetaling fra deg føres som <strong>lån fra aksjonær</strong>, en gjeldspost. Den er verken inntekt for selskapet eller egenkapital. Skriv en kort låneavtale med beløp, dato, om lånet skal ha rente, og når det skal betales tilbake.</p>
<p>Alternativet er en kapitalforhøyelse, der det er aksjekapitalen som øker, og ikke gjelden. Den krever vedtak i generalforsamlingen og registrering i Foretaksregisteret. {NAME} fører aksjeinnskuddet når aksjonærene har betalt inn penger for nye aksjer og forhøyelsen er registrert i året.</p>
<h2>Når selskapet betaler deg tilbake</h2>
<p>En nedbetaling reduserer gjelden. Den påvirker verken resultatet eller egenkapitalen, og den er ikke inntekt for deg. Du kan ikke betale tilbake mer enn selskapet skylder deg.</p>
<p>Det blir vanskelig når selskapet <em>også</em> har avsatt utbytte til deg, for da kan en utbetaling være to ting. Utbytte er skattepliktig for deg og skal med i aksjonærregisteroppgaven. En nedbetaling av lån er ingen av delene. Bare du vet hva utbetalingen var, og det bør du bestemme før du overfører pengene, ikke etterpå.</p>
<h2>Når selskapet låner ut til deg</h2>
<p>Et lån fra selskapet til deg er ikke speilbildet av lånet ditt til selskapet. Selskapet kan bare gi kreditt til en aksjeeier innenfor det det kan dele ut som utbytte, og det skal stilles betryggende sikkerhet (aksjeloven § 8-7). For en personlig aksjonær skal kreditt fra selskapet regnes som utbytte når det skattlegges (skatteloven § 10-11 fjerde ledd). Og enhver overføring av verdier som kommer aksjeeieren til gode, regnes som utdeling (aksjeloven § 3-6).</p>
<p>Det finnes altså ingen nøytral måte å «låne litt» av selskapet på, og {NAME} stopper når det skjer.</p>
<h2>Avtaler mellom deg og selskapet</h2>
<p>Styret skal godkjenne avtaler mellom selskapet og en aksjeeier der det selskapet yter, har en virkelig verdi på over 2,5 % av balansesummen i sist godkjente årsregnskap, og det skal utarbeide en redegjørelse for avtalen. Blant unntakene er avtaler der selskapets ytelse er under 100 000 kr, og avtaler som inngås som ledd i vanlig virksomhet på vanlige vilkår (aksjeloven § 3-8). Om din låneavtale er omfattet, er et spørsmål for en regnskapsfører.</p>
<h2>Rente på lånet</h2>
<p>Lånet kan være rentefritt eller ha rente. Renter til eier er utenfor modellen, så {NAME} stopper ved dem og spør deg.</p>""",
        ["Fører penger inn fra deg som lån fra aksjonær når teksten i banken sier lån eller du bekrefter det, og spør ellers om det var lån eller egenkapital.",
         "Spør hva en utbetaling var, når selskapet både har avsatt utbytte og skylder deg penger.",
         "Sperrer en nedbetaling som er større enn lånet.",
         "Krever låneavtalen som bilag.",
         "Stopper veiviseren ved lån fra selskapet til deg."],
        ["Om avtalen må behandles av styret etter aksjeloven § 3-8.", "Rente på lånet, og din skatt av renten.", "Alt som ligner et lån fra selskapet til deg eller dine nærstående."],
        [("asl", "8-7", "kreditt til aksjeeiere"), ("asl", "3-6", "hva som regnes som utdeling"), ("asl", "3-8", "avtaler med aksjeeiere"), ("sktl", "10-11", "kreditt til personlig aksjonær regnes som utbytte, fjerde ledd")])

chapter("utbytte-og-dekning", "Hvor mye utbytte selskapet kan dele ut",
        "Utbytte fra holdingselskap: hvor mye kan selskapet dele ut? Aksjeloven § 8-1",
        "Hvor mye et holdingselskap kan dele ut, hvem som vedtar det, avsatt utbytte mot utbytte vedtatt i året, og hvorfor et vedtak aldri dateres tilbake.",
        "Her står hvor mye selskapet kan dele ut til deg, og hvordan utbyttet vedtas. Utbytte er den ene posten som ikke begynner i banken: først kommer en beslutning, så en betaling, og loven setter grenser for begge.",
        f"""<h2>Hvor mye selskapet kan dele ut</h2>
<p>Selskapet kan bare dele ut utbytte så langt det etter utdelingen har igjen netto eiendeler som dekker aksjekapitalen og den øvrige bundne egenkapitalen. Beregningen skal bygge på <strong>balansen i sist godkjente årsregnskap</strong> (aksjeloven § 8-1 første ledd).</p>
<p>For et lite holdingselskap betyr det i praksis at det som står som overkurs og annen egenkapital, kan deles ut, så lenge summen ikke blir negativ.</p>
<p>I tillegg kommer et krav som ikke kan regnes ut: selskapet må ha <strong>forsvarlig egenkapital og likviditet</strong> etter utdelingen (§ 8-1 fjerde ledd, jf. § 3-4). Det er styret som må vurdere det.</p>
<h2>Hvem som bestemmer</h2>
<p>Generalforsamlingen vedtar utbytte etter forslag fra styret, og den kan ikke vedta høyere utbytte enn styret har foreslått eller godtar (§ 8-2). Er du eneste aksjonær og eneste styremedlem, er det fortsatt to roller og to steg: først forslaget, så vedtaket.</p>
<h2>To måter å dele ut på</h2>
<h3>Utbytte for regnskapsåret</h3>
<p>Styret foreslår utbyttet når regnskapet settes opp. Det står da som <strong>avsatt utbytte</strong>, en kortsiktig gjeld per 31.12, og reduserer egenkapitalen i det året utbyttet gjelder. Generalforsamlingen vedtar det når den godkjenner årsregnskapet, og utbetalingen etterpå gjør bare opp gjelden.</p>
<p>Det er dette som gjør protokollen til et ekte bilag: den vedtar noe som ennå ikke er utbetalt.</p>
<h3>Utbytte vedtatt i løpet av året</h3>
<p>Selskapet kan også vedta utbytte senere i året, på grunnlag av sist godkjente årsregnskap. Da må utbyttet ha dekning i <em>den</em> balansen, og årets resultat kan ikke brukes til å dekke det. Vedtaket må være datert senest den dagen pengene går.</p>
<p>Loven har også regler om styrefullmakt (§ 8-2 andre ledd) og mellombalanse. Dem fører ikke {NAME}.</p>
<h2>Når pengene må betales ut</h2>
<p>Utbetalingsdagen kan ikke settes senere enn seks måneder etter at utbyttet ble vedtatt (§ 8-3).</p>
<h2>Et vedtak dateres aldri tilbake</h2>
<p>Har pengene allerede gått uten at det fantes et vedtak, kan du ikke reparere det med en protokoll som later som om det fantes. Da er utbetalingen noe annet: en nedbetaling av et lån du har gitt selskapet, et lån til deg, eller en ulovlig utdeling. Er det delt ut noe i strid med loven, skal mottakeren som hovedregel tilbakeføre det som er mottatt (aksjeloven § 3-7).</p>
<h2>Skatten på din side</h2>
<p>Utbytte til en personlig aksjonær er skattepliktig inntekt for deg etter fradrag for skjerming, og det oppjusteres før det skattlegges (skatteloven § 10-11). Selskapet rapporterer utdelingen i aksjonærregisteroppgaven. Din egen skatt er utenfor denne guiden.</p>""",
        ["Regner ut om et foreslått utbytte har dekning, og sperrer valget, med begrunnelse, når det ikke har det.",
         "Behandler en avsetning som en utdeling etter § 8-1, på samme måte som en utbetaling.",
         "Krever dekning i sist godkjente balanse, og ikke i årets, for utbytte som vedtas i løpet av året.",
         "Lager aldri et vedtak i ettertid. Er utbyttet allerede utbetalt, omtaler protokollen det som noe som har skjedd.",
         "Tar vare på møtedatoen, fordi aksjonærregisteroppgaven året etter trenger datoen utbyttet ble vedtatt."],
        ["Om egenkapitalen og likviditeten er forsvarlig etter utdelingen.", "Utbytte etter mellombalanse eller styrefullmakt.", "Hva du gjør når det er tatt ut penger uten vedtak.", "Din personlige skatt."],
        [("asl", "8-1", "hva som kan deles ut"), ("asl", "8-2", "beslutning om utbytte"), ("asl", "8-3", "utbetaling innen seks måneder"), ("asl", "3-4", "forsvarlig egenkapital og likviditet"),
         ("asl", "3-7", "ulovlige utdelinger"), ("sktl", "10-11", "skatteplikt for utbytte")], pic="dividend")

chapter("fritaksmetoden", "Fritaksmetoden og de tre prosentene",
        "Fritaksmetoden og 3 %-regelen for holdingselskap, forklart med eksempel",
        "Hvorfor utbytte og aksjegevinster er skattefrie for et holdingselskap, når tre prosent av utbyttet likevel skattlegges, og unntaket ved eierandel over 90 prosent.",
        "Fritaksmetoden er regelen som gjør at et selskap i hovedsak ikke betaler skatt av gevinst og utbytte på aksjer, og den er grunnen til at holdingselskaper finnes. Her ser du hvordan den virker, og hvorfor tre prosent av utbyttet likevel blir skattepliktig.",
        f"""<h2>Hovedregelen: ingen skatt på aksjeinntekt</h2>
<p>Aksjeselskaper er fritatt for skatt på gevinst ved realisasjon av aksjer og på utbytte som er lovlig delt ut, og de har ikke fradragsrett for tap (skatteloven § 2-38 første og andre ledd). Pengene kan derfor bli stående i holdingselskapet og investeres videre uten å bli skattlagt på veien.</p>
<h2>Unntaket: tre prosent av utbyttet</h2>
<p>Tre prosent av utbytte som er fritatt etter fritaksmetoden, skal likevel anses som skattepliktig inntekt (§ 2-38 sjette ledd bokstav a). Regelen gjelder <strong>utbytte</strong>. Bokstav a nevner ikke gevinst.</p>
<h2>Ingen tre prosent når selskapet eier mer enn 90 %</h2>
<p>Treprosentregelen gjelder ikke for utbytte som et selskap mottar fra et annet selskap i samme konsern, når vilkårene i § 10-4 første ledd er oppfylt (§ 2-38 sjette ledd bokstav c). § 10-4 krever at morselskapet eier mer enn ni tideler av aksjene og har en tilsvarende del av stemmene, og at kravene er oppfylt ved utgangen av inntektsåret.</p>
{table(["Eierandel", "Utbytte på 100 000 kr gir skattepliktig inntekt på"], [("Mer enn 90 %", "0 kr"), ("90 % eller lavere", "3 000 kr")])}
<h2>Et regneeksempel</h2>
<p>Tenk deg at selskapet eier 40 % av et norsk aksjeselskap og får 100 000 kr i utbytte. Det har 1 500 kr i kostnader og 300 kr i renter fra banken.</p>
{table(["", "Beløp"], [("3 % av utbyttet", "3 000 kr"), ("Renteinntekter", "300 kr"), ("Driftskostnader", "− 1 500 kr"), ("Skattepliktig inntekt", "1 800 kr"), (f"Skatt, med de 22 % {NAME} regner med", "396 kr")])}
<p>I regnskapet viser året et overskudd på 98 404 kr, det vil si utbyttet og rentene minus kostnadene og skatten. Forskjellen mellom det regnskapsmessige resultatet og den skattepliktige inntekten er nettopp de 97 % av utbyttet som er fritatt.</p>
<h2>Det fritaksmetoden ikke dekker</h2>
<ul>
<li>Inntekt på eierandeler i selskaper i lavskatteland utenfor EØS, og på visse eierandeler i lavskatteland innenfor EØS.</li>
<li>Utbytte og gevinst på eierandeler utenfor EØS når selskapet ikke har eid minst ti prosent av kapitalen og stemmene i to år.</li>
<li>Utbytte i den utstrekning selskapet som deler ut, får fradrag for utdelingen.</li>
</ul>
<p>Alt dette står i § 2-38 tredje ledd, og det er grunnen til at utenlandske aksjeposter bør til en regnskapsfører.</p>
<h2>Renter, kostnader og din egen skatt</h2>
<p>Renter fra banken er vanlig inntekt og fullt skattepliktige, og kostnadene gir fradrag. Fritaksmetoden gjelder selskapet og ikke deg: tar du pengene videre ut til deg selv, blir de skattlagt hos deg.</p>""",
        ["Regner treprosentregelen ut fra eierandelen du har oppgitt: mer enn 90 % gir ingen skattepliktig del, 90 % eller lavere gir tre prosent.",
         "Holder gevinst og tap ved salg av en aksjepost utenfor skatteberegningen.",
         "Fører skattekostnad og betalbar skatt når den skattepliktige inntekten blir positiv.",
         "Viser skatteberegningen steg for steg i gjennomgangen, fila du sender til regnskapsføreren."],
        ["Utenlandske aksjeposter og unntakene i tredje ledd.", "Når stemmeandelen er en annen enn eierandelen.", "Skattesatsen for året. Den fastsettes i Stortingets skattevedtak, og den bør du få bekreftet for året du fører."],
        [("sktl", "2-38", "fritaksmetoden, treprosentregelen i sjette ledd"), ("sktl", "10-4", "mer enn ni tideler av aksjene og stemmene")], pic="dividend")

chapter("skatt-og-underskudd", "Skatten, og underskudd fra tidligere år",
        "Skattemelding for holdingselskap uten drift: skatt og fremførbart underskudd",
        "Slik regnes skatten for et passivt holdingselskap: renter og tre prosent av utbytte, minus kostnader og underskudd fra tidligere år. Og hvorfor et stille år gir null.",
        "Her ser du hvordan skatten regnes ut. I et stille år er rentene mindre enn gebyrene, så den skattepliktige inntekten blir negativ og skatten null, og underskuddet tar selskapet med seg til senere år.",
        f"""<h2>Slik regnes skatten</h2>
<ol>
<li>Tre prosent av utbyttet selskapet har mottatt, hvis eierandelen er 90 % eller lavere</li>
<li>pluss renteinntektene</li>
<li>minus driftskostnadene og rentekostnadene</li>
<li>minus underskudd som er fremført fra tidligere år</li>
<li>ganget med skattesatsen, hvis summen er positiv</li>
</ol>
<p>{NAME} regner med 22 % og runder skatten ned til hele kroner: «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste hele krone» (skattebetalingsforskriften § 10-4-4). Satsen fastsettes av Stortinget for hvert år, så få den bekreftet for året du fører.</p>
<h2>Et stille år i tall</h2>
{table(["", "Beløp"], [("Renteinntekter", "38 kr"), ("Bankgebyrer", "− 125 kr"), ("Skattepliktig inntekt", "− 87 kr"), ("Skatt", "0 kr"), ("Underskudd til fremføring", "87 kr")])}
<h2>Underskudd du tar med deg</h2>
<p>Det gis fradrag for underskudd skattyteren har hatt i et tidligere år, og eldre underskudd skal være trukket fra i sin helhet før nyere (skatteloven § 14-6). Underskuddene hoper seg altså opp, og de blir brukt den dagen selskapet får skattepliktig inntekt, for eksempel tre prosent av et utbytte.</p>
<p>Derfor må du vite hvor stort det fremførbare underskuddet, summen av underskudd fra tidligere år, var da det første året du fører selv begynte. Tallet står i fjorårets skattemelding.</p>
<h2>Når det faktisk blir skatt</h2>
<p>Blir den skattepliktige inntekten positiv, skal skattekostnaden stå på en egen linje i resultatregnskapet, etter resultat før skattekostnad og før årsresultatet (regnskapsloven § 6-1). I balansen står den som <strong>betalbar skatt</strong> per 31.12. Når skatten betales året etter, gjør betalingen opp gjelden og er ikke en ny kostnad.</p>
<h2>Hvorfor regnskapet og skattemeldingen viser ulike tall</h2>
<p>Utbytte selskapet mottar, er hele inntekten i regnskapet, men bare tre prosent av det (eller null) i skattemeldingen. Gevinst ved salg av aksjer står i resultatet, men ikke i skattegrunnlaget. Skattemeldingen forklarer forskjellen.</p>
<h2>Kostnader som ikke gir fradrag</h2>
<p>Forsinkelsesgebyr, tvangsmulkt, tilleggsskatt, bøter og gaver er kostnader i regnskapet, men gir normalt ikke fradrag i skatten. Svarer du i veiviseren at en betaling er en slik kostnad, står den i resultatet, og skattemeldingen legger den til igjen, så skatten ikke blir lavere av den. {NAME} avgjør det ikke for deg: en betaling til det offentlige som er ført som en vanlig kostnad, blir merket, og om den gir fradrag, er et spørsmål for regnskapsføreren.</p>
<h2>Verdien av aksjene</h2>
<p>Skattemeldingen skal også ha med formuesverdien av aksjene selskapet eier, altså deres skattemessige verdi. Den står i aksjeoppgaven (RF-1088) fra Skatteetaten, og kan ikke regnes ut fra banken.</p>""",
        ["Spør om fremførbart underskudd det første året, og fører det videre fra år til år.",
         "Regner ut skatten etter regnestykket over, og viser hvert steg i gjennomgangen.",
         "Viser beregnet skatt ved siden av ført skattekostnad når filene til skattemeldingen lages.",
         "Fører skattemeldingen i hele kroner, og avviser en balanse som ikke går opp.",
         "Merker betalinger til det offentlige som er ført som kostnad."],
        ["Skattesatsen for året.", "Om gebyrer og mulkt til det offentlige gir fradrag.", "Fremførbart underskudd når du tar over etter noen andre.", "Formuesverdien, hvis den ikke står i aksjeoppgaven (RF-1088)."],
        [("sktl", "14-6", "fremføring av underskudd"), ("sktl", "2-38", "tre prosent av utbytte"), ("rskl", "6-1", "skattekostnad som egen linje"), ("sktfvl", "8-2", "skattemeldingen")])

chapter("arsregnskapet", "Årsregnskapet",
        "Årsregnskap for holdingselskap: hva det inneholder, og hvem som signerer",
        "Årsregnskapet for et lite holdingselskap: resultatregnskap, balanse og noter, reglene for små foretak, hvem som signerer, og innsendingen til Brønnøysund.",
        "Årsregnskapet er dokumentet hvem som helst kan slå opp i Brønnøysund, og det er det styret skriver under på. Her står hva det består av, og hvilke deler av det et holdingselskap faktisk fyller ut.",
        f"""<h2>Hva årsregnskapet består av</h2>
<p>Årsregnskapet skal inneholde et resultatregnskap, en balanse og noteopplysninger. En kontantstrømoppstilling kreves bare av mellomstore og store foretak (regnskapsloven § 3-2).</p>
<h2>Hvorfor selskapet ditt regnes som et lite foretak</h2>
<p>Et holdingselskap med noen aksjeposter er nesten alltid et lite foretak etter tersklene i regnskapsloven § 1-5, og ofte et mikroforetak. Mikroforetak er de som ikke overskrider mer enn én av disse grensene: balansesum på 5 millioner kroner, salgsinntekter på 10 millioner kroner og 10 årsverk. For små foretak er tersklene 84 millioner, 168 millioner og 50 årsverk. Små foretak kan følge lovens unntaksregler (§ 3-1), og mikroforetak følger reglene for små foretak med mindre annet er fastsatt.</p>
<h2>Resultatregnskapet</h2>
<p>Oppstillingsplanen, lista over linjene resultatregnskapet skal ha, står i § 6-1. Et passivt holdingselskap bruker bare noen få av dem:</p>
{table(["Linje", "Hva som står der"], [
    ("Annen driftskostnad", "Bankgebyrer, gebyrer til Brønnøysund og honorar til regnskapsfører"),
    ("Inntekt på investering i datterselskap og tilknyttet selskap", "Utbytte fra aksjeposter på 20 % eller mer"),
    ("Inntekt på andre investeringer", "Utbytte fra mindre aksjeposter"),
    ("Annen finansinntekt", "Renter fra banken"),
    ("Annen finanskostnad", "Renter banken belaster kontoen"),
    ("Gevinst eller tap ved salg av aksjer", "En finanspost, når en aksjepost er solgt"),
    ("Skattekostnad", "Når den skattepliktige inntekten er positiv"),
    ("Årsresultat", "Det som legges til eller trekkes fra egenkapitalen"),
])}
<p class="fine">Har selskapet solgt en aksjepost i året, så se i gjennomgangen hvilken linje gevinsten eller tapet havner på i fila til Brønnøysund, og be en regnskapsfører bekrefte at den er riktig.</p>
<h2>Balansen</h2>
<p>På den ene siden står det selskapet eier: aksjer i datterselskap, investeringer i tilknyttet selskap, andre aksjer og pengene i banken. På den andre siden står aksjekapital, overkurs og annen egenkapital, og gjeld som lån fra aksjonær, avsatt utbytte, betalbar skatt og leverandørgjeld. De to sidene skal være like store. Er de ikke det, er noe feil, og feilen skal finnes før noe sendes.</p>
<h2>Notene</h2>
<p>Notene er tilleggsopplysningene i årsregnskapet, og de er en del av det. Sender du med {NAME}, fylles det ut som skjemaet har felt for, som antall årsverk (null). Eier selskapet «andre aksjer», skal årsregnskapet ha en note om aksjene som vedlegg. {NAME} lager den med bokført verdi og opplysning om at aksjene er vurdert til kostpris, og sender den med årsregnskapet. Hvilke noter et lite foretak ellers må ha, er noe du bør gå gjennom med en regnskapsfører det første året.</p>
<h2>Hvem som signerer, og når regnskapet er endelig</h2>
<p>Årsregnskapet skal signeres av samtlige styremedlemmer, og av daglig leder hvis selskapet har en (§ 3-5). Det fastsettes, det vil si vedtas endelig, av generalforsamlingen innen seks måneder etter at året er slutt, og sendes til Regnskapsregisteret senest én måned etter at det er fastsatt (§§ 3-1 og 8-2).</p>""",
        ["Lager årsregnskapet til Brønnøysund (RR-0002) som fil, ut fra det kontrollerte regnskapet.",
         "Henter datoen årsregnskapet ble fastsatt fra møtedatoen i protokollen, og sier fra når protokollen mangler.",
         "Lager ikke filene når regnskapet ikke lenger stemmer med grunnlaget, altså bankfila og svarene dine.",
         "Sender årsregnskapet når du ber om det (<code>ekorn send &lt;år&gt; aarsregnskap</code>). Det er levert når du har signert i Altinn med BankID.",
         "Lager aksjenoten når selskapet eier «andre aksjer», og sender den som vedlegg."],
        ["Notene, og hva et holdingselskap må opplyse om.", "Om selskapet trenger årsberetning."],
        [("rskl", "1-5", "mikroforetak og små foretak"), ("rskl", "3-1", "plikt til å utarbeide årsregnskap"), ("rskl", "3-2", "årsregnskapets innhold"), ("rskl", "3-5", "signering"),
         ("rskl", "6-1", "oppstillingsplanen"), ("rskl", "8-2", "innsending")])

chapter("protokollen", "Generalforsamlingen og protokollen",
        "Protokoll for generalforsamling i holdingselskap med én aksjonær",
        "Hva protokollen fra ordinær generalforsamling skal inneholde, forenklet behandling når du er eneste aksjonær, hvem som signerer, og tre feil som er lette å gjøre.",
        "Også et selskap med én eier skal holde generalforsamling hvert år, og protokollen fra den er beviset for det som ble vedtatt. Den skal oppbevares så lenge selskapet finnes, så det lønner seg å skrive den riktig første gang.",
        f"""<h2>Hva generalforsamlingen skal gjøre</h2>
<p>Innen seks måneder etter at regnskapsåret er slutt, skal selskapet holde ordinær generalforsamling. Den skal behandle og avgjøre godkjenningen av årsregnskapet, herunder utdeling av utbytte, og andre saker som hører under den (aksjeloven § 5-5).</p>
<h2>Uten møte: forenklet behandling</h2>
<p>Dersom ingen aksjeeiere motsetter seg det, kan en sak behandles uten fysisk møte, også elektronisk (§ 5-7). Alle aksjeeierne skal få mulighet til å delta, og styremedlemmene skal få mulighet til å uttale seg. For en eneaksjonær som også er styret, er dette den praktiske måten å gjøre det på.</p>
<p>Protokollen skal da angi at saken er behandlet etter § 5-7, og når, gjengi beslutningen, <strong>dateres og signeres av styrets leder</strong> eller den generalforsamlingen utpeker, og sendes til samtlige aksjeeiere (§ 5-7 a). Har selskapet flere enn én aksjeeier, skal den også angi stemmetallene.</p>
<h2>Med møte</h2>
<p>Holdes generalforsamlingen som et møte, skal protokollen angi tid og møteform, gjengi beslutningene med utfallet av avstemningene, og signeres av møtelederen og minst én annen som er valgt blant dem som deltar (§ 5-16).</p>
<h2>Hvor lenge den skal tas vare på</h2>
<p>Protokollen skal oppbevares så lenge selskapet finnes, og holdes tilgjengelig for aksjeeierne (§§ 5-7 a og 5-16). Det er lenger enn noe annet i regnskapsmaterialet.</p>
<h2>Hva en protokoll vanligvis inneholder</h2>
<ul>
<li>hvem som deltok, og at saken ble behandlet forenklet</li>
<li>at årsregnskapet for året ble godkjent</li>
<li>hvordan årsresultatet disponeres</li>
<li>om det deles ut utbytte, hvor mye, og når det betales</li>
<li>dato og signatur</li>
</ul>
<h2>Tre feil som er lette å gjøre</h2>
<ul>
<li><strong>Feil dato.</strong> Skriv datoen møtet faktisk ble holdt. Den brukes som datoen årsregnskapet ble fastsatt, og som vedtaksdato for utbyttet året etter.</li>
<li><strong>Mer utbytte enn balansen tillater.</strong> Se {c("utbytte-og-dekning", "hvor mye utbytte selskapet kan dele ut")}.</li>
<li><strong>Protokollen skrevet etter at pengene gikk.</strong> Et vedtak kan ikke dateres tilbake.</li>
</ul>""",
        ["Spør hvilken dato generalforsamlingen ble holdt, og skriver protokollen ut fra det kontrollerte regnskapet.",
         "Daterer aldri fram i tid, og lager ikke filer til myndighetene hvis møtedatoen er før årsslutt.",
         "Skriver ikke over en protokoll du har rettet i. Den er din.",
         "Oppdager når protokollen ble laget før regnskapet eller møtedatoen ble endret, og stopper låsingen av året.",
         "Du må selv lese protokollen, rette det som ikke stemmer med det som skjedde, og signere den."],
        ["Andre saker enn regnskap og utbytte, som valg av styre, endring av vedtektene eller fravalg av revisjon.", "Selskap med flere aksjonærer som ikke er enige."],
        [("asl", "5-5", "ordinær generalforsamling"), ("asl", "5-7", "forenklet generalforsamling"), ("asl", "5-7a", "protokoll ved forenklet behandling"), ("asl", "5-16", "protokoll")])

chapter("saf-t", "SAF-T og regelendringene fra 2027",
        "SAF-T for holdingselskap: hva det er, og hva som endres fra 2027",
        "SAF-T er standardformatet regnskapet utleveres i. Hva som gjelder små aksjeselskaper i dag, hva som endres fra 2027 og 2030, og hva som ennå er uavklart.",
        "SAF-T er en standard fil med hele regnskapet, den du skal kunne levere når noen ber om den. Ingen spør før det er kontroll, og da spør de fort, så her står hva som gjelder for et lite selskap i dag, og hva som endres fra 2027.",
        f"""<h2>Hva SAF-T er</h2>
<p>SAF-T Financial er Skatteetatens standardformat for utveksling av regnskapsdata: en XML-fil med kontoplanen, saldoene og hver eneste postering. Det er dette regnskapssystemer eksporterer, og det andre systemer kan lese inn.</p>
<h2>Hva som gjelder i dag</h2>
<p>Bokførte opplysninger som i utgangspunktet er tilgjengelige elektronisk, skal være det i tre år og seks måneder etter at regnskapsåret er slutt (bokføringsloven § 13 b). De som skal ha opplysningene elektronisk tilgjengelig, skal kunne gjengi dem i standardisert form, det vil si som SAF-T (bokføringsforskriften § 7-8).</p>
<p>Slik forskriften lød {LOOKED_UP}, er bokføringspliktige med under 5 millioner kroner i omsetning unntatt fra kravet om elektronisk tilgjengelighet (forskriften § 7-7 tredje ledd). De som likevel har opplysningene elektronisk, er omfattet av formatkravet (§ 7-8).</p>
<h2>Det som er vedtatt endret</h2>
{table(["Fra", "Hva som endres", "Hva det betyr for et holdingselskap"], [
    ("1. januar 2027", "Unntaket for omsetning under 5 millioner kroner faller bort. Et nytt unntak for svært lav omsetning gjelder ikke regnskapspliktige, og dermed ikke et AS", "Selskapet må kunne levere SAF-T når det blir bedt om det"),
    ("1. januar 2027", "Elektronisk faktura mellom bokføringspliktige, med overgangstid ut 2029", "Selskapet sender ikke fakturaer, men det mottar noen. Om det trenger mottak for elektronisk faktura, er uavklart"),
    ("1. januar 2030", "Bokføringen skal skje i et elektronisk regnskapssystem", f"Om {NAME} oppfyller lovens definisjon, er uavklart"),
])}
<p class="fine">Tabellen er en tolkning av endringene slik de er kunngjort i Norsk Lovtidend, og ikke av tekst som har trådt i kraft, og tolkningen er ikke gjort av en regnskapsfører. Få den bekreftet før du legger den til grunn.</p>
<h2>Sikkerhetskopi er også et krav</h2>
<p>Det skal foreligge en sikkerhetskopi av elektronisk regnskapsmateriale. Den skal oppbevares adskilt fra originalen og testes minst én gang i året (bokføringsforskriften § 7-2). {c("sikkerhetskopi", "Om sikkerhetskopien")}.</p>
<h2>Hvorfor fila er nyttig uansett</h2>
<p>SAF-T-fila er regnskapet ditt i et format som ikke tilhører noen leverandør. Bytter du verktøy, eller tar en regnskapsfører over, kan fila leses inn i det nye systemet.</p>""",
        ["Skriver hovedboken, alle posteringene, som SAF-T Financial hver gang året kontrolleres: versjon 1.30 til og med regnskapsåret 2026, og 1.40 fra 2027.",
         "Tar med kontoene, eierne, leverandørene når det er ført leverandørgjeld, og hvert bilag med en henvisning til dokumentasjonen.",
         "Skriver aldri fødselsnummer i fila.",
         "Appen kontrollerer ikke selv fila mot Skatteetatens skjema. Det gjør et skript for utviklerne og prosjektets automatiske tester."],
        ["Hva endringene fra 2027 betyr for selskapet ditt.", "Om selskapet trenger mottak for elektronisk faktura.", f"Om {NAME} er et «elektronisk regnskapssystem» i lovens forstand fra 2030."],
        [("bokfl", "13b", "elektronisk tilgjengelighet"), ("bokff", "7-7", "elektronisk tilgjengelighet og unntaket"), ("bokff", "7-8", "gjengivelse i standardisert form"), ("bokff", "7-2", "sikkerhetskopi")])

chapter("lasing-og-oppbevaring", "Å låse og ta vare på året",
        "Oppbevaring av regnskap i fem år: slik låser du et ferdig år",
        "Regnskapet skal oppbevares i fem år, sikret mot endring. Hva du må ta vare på, hvor det kan ligge, og hvordan en lås med sjekksummer gjør enhver endring synlig.",
        "Et år som er sendt inn, skal ikke endres, og det skal kunne legges fram slik det var i fem år. Her står hva loven krever av oppbevaringen, og hva det betyr at {N} låser et ferdig år.",
        f"""<h2>Hva loven krever</h2>
<p>To av de grunnleggende bokføringsprinsippene handler om dette: <strong>oppbevaring</strong>, i en form som gjør at materialet fortsatt kan leses, og <strong>sikring</strong> mot urettmessig endring, sletting eller tap (bokføringsloven § 4).</p>
<p>Årsregnskapet, spesifikasjonene og dokumentasjonen skal oppbevares i Norge i fem år etter at regnskapsåret er slutt. Materialet skal være ordnet, betryggende sikret mot ødeleggelse, tap og endring, og kunne legges fram for kontrollmyndighetene i hele perioden i en form som gjør etterkontroll mulig (§ 13).</p>
<h2>Hvor regnskapet kan ligge</h2>
<p>Hovedregelen er at det ligger i Norge. Elektronisk regnskapsmateriale kan oppbevares i et annet EØS-land, i Storbritannia eller i Sveits, men da skal skattekontoret informeres skriftlig om hva som oppbevares hvor, og materialet skal kunne skrives ut i Norge (bokføringsforskriften § 7-5). Legger du regnskapet i en skytjeneste, er det derfor verdt å vite hvor den lagrer dataene. {NAME} spør hvilket land hvert lagringssted, hvert sted du har valgt å legge kopier, ligger i, skriver brevet til skattekontoret når det er et annet EØS-land, Storbritannia eller Sveits, og avviser alle andre land.</p>
<h2>Hva som skal tas vare på</h2>
<ul>
<li>regnskapet og spesifikasjonene</li>
<li>bankfila og årsoppgaven fra banken</li>
<li>hvert eneste bilag</li>
<li>protokollen, som skal tas vare på så lenge selskapet finnes</li>
<li>det som ble sendt inn, og kvitteringene for det</li>
</ul>
<h2>Hva det betyr at året er låst</h2>
<p>En lås er en liste med sjekksummen til hver fil i året, et fingeravtrykk regnet ut av innholdet, sammen med utgående balanse og sjekksummen til forrige års lås. Endres en fil med så mye som ett tegn, stemmer ikke sjekksummen lenger. Og fordi hver lås viser til den forrige, henger årene sammen i en kjede, slik at du ikke kan bytte ut ett år uten at det neste avslører det.</p>
<p>Låsen hindrer ingenting. Den gjør bare endringer <em>synlige</em>.</p>
<h2>Når du finner en feil i et låst år</h2>
<p>Ikke endre det låste året. Rett feilen med et bilag i det året som er åpent, med en forklaring som viser til det opprinnelige. Påvirker feilen skattemeldingen eller årsregnskapet som allerede er sendt inn, kan det være nødvendig å sende inn på nytt, og det bør du avklare med en regnskapsfører.</p>
<h2>Git, hvis du bruker det</h2>
<p>Du trenger ikke git, verktøyet utviklere bruker til å holde historikk over filer. Men legger du mappa i et <strong>privat</strong> git-repo, får du en historikk over hva regnskapet sa når. Bilagene, bankfila og filene med fødselsnummer holdes utenfor git, så git blir arbeidsboka di og ikke arkivet.</p>""",
        ["<code>ekorn laas</code> låser året med en SHA-256-sjekksum av hver fil, utgående balanse og forrige års lås. Den spør først, fordi en lås ikke kan angres.",
         "Låser ikke før filene til myndighetene finnes, og advarer om påkrevde bilag som mangler.",
         "<code>ekorn kontroller</code> regner ut alt på nytt og sier fra hvis en fil er endret, slettet eller lagt til, eller hvis neste år ikke åpner med det forrige sluttet med.",
         "Skriver aldri nye filer i et låst år.",
         f"Legger krypterte kopier av det låste året på lagringsstedene dine, og kontrollerer dem hvert år. {c('sikkerhetskopi', 'Om sikkerhetskopien')}.",
         "Fører en logg over alt som er gjort, med sjekksummen til hver fil som ble skrevet."],
        ["En feil i et år som er sendt inn.", "Om måten du oppbevarer regnskapet på, oppfyller kravene, særlig i en utenlandsk skytjeneste."],
        [("bokfl", "4", "oppbevaring og sikring, nr. 8 og 9"), ("bokfl", "13", "oppbevaring i fem år"), ("bokff", "7-5", "oppbevaring i andre EØS-land"), ("asl", "5-16", "protokollen")], pic="lock")

chapter("sikkerhetskopi", "Sikkerhetskopi",
        "Sikkerhetskopi av regnskapet: kryptert, adskilt og testet",
        "Regnskapet skal ha en sikkerhetskopi, adskilt fra originalen og testet hvert år. Slik legger {N} krypterte kopier på minst tre steder du velger, og sjekker dem årlig.",
        "En maskin kan bli stjålet, og en disk kan slutte å virke. Regnskapet skal overleve begge deler i fem år, og her står hva loven krever av sikkerhetskopien, og hvordan {N} lager og sjekker den.",
        f"""<h2>Hva loven krever</h2>
<p>Det skal foreligge en sikkerhetskopi av elektronisk regnskapsmateriale. Den skal oppbevares <strong>adskilt fra originalen</strong>, og kopien skal testes <strong>minimum en gang i året</strong>. Det skal også finnes en fortegnelse over hva som er kopiert, hvor ofte, og hvor original og kopi oppbevares (bokføringsforskriften § 7-2). Reglene om hvor materialet kan oppbevares og hvordan det skal sikres, gjelder for kopien på samme måte som for originalen.</p>
<h2>Tre ting å bestemme</h2>
<h3>Hva skal med?</h3>
<p>Alt fra året: regnskapet, bankfila, bilagene, protokollen, SAF-T-fila og det som ble sendt inn. Bruker du git, så husk at bilagene og bankfila ikke ligger der.</p>
<h3>Hvor skal den ligge?</h3>
<p>Et annet sted enn på maskinen din, og helst på flere steder. {NAME} kaller dem lagringssteder og ber om minst tre: med bare to kan det ene forsvinne og det andre svikte før du merker noe. Et lagringssted kan være:</p>
<ul>
<li><strong>en mappe</strong>, for eksempel på en USB-disk eller en NAS, eller en mappe som Jottacloud eller Syncthing speiler</li>
<li><strong>S3-lagring</strong> hos en leverandør i Norge</li>
<li><strong>en venns lagringssted</strong>, som du får tilgang til med en invitasjonskode</li>
</ul>
<p>Er kopien kryptert, trenger du ikke stole på stedet med innholdet. Stedet må likevel ligge der reglene om oppbevaring tillater, og {NAME} avviser steder utenfor EØS, Storbritannia og Sveits.</p>
<h3>Kan den leses?</h3>
<p>En kopi som aldri er prøvd, er bare et håp. Åpne den minst én gang i året, og det er nettopp det årskontrollen gjør.</p>
<h2>Nøkkelen til kopiene</h2>
<p>En kryptert kopi er verdiløs uten nøkkelen. Mister du både maskinen og nøkkelen, kan ingen lese kopiene, og det er i seg selv et problem for oppbevaringsplikten. Skriv ut gjenopprettingsarket, legg det et trygt sted, og legg det aldri sammen med kopiene.</p>
<h2>Når regnskapsføreren skal kunne lese kopiene</h2>
<p>Skal regnskapsføreren kunne lese kopiene, legger du til regnskapsførerens offentlige nøkkel. Da kan nye kopier leses av dere begge, men bare du kan endre lista over dem uten at det oppdages.</p>""",
        ["<code>ekorn ny-nokkel</code> lager krypteringsnøkkelen. Det gjør du bare én gang.",
         "<code>ekorn lager</code>, eller «Lagring» i vinduet, tar deg gjennom tre steg: du velger hvor kopiene skal ligge, prøver stedet og lager den første kopien.",
         "Lager kopiene når året er låst. Hele året kommer med, også bilagene og bankfila, kryptert med krypteringsverktøyet age, og hver kopi leses tilbake og sjekkes.",
         "Årskontrollen (<code>ekorn lager kontroller</code>, «Kontroller nå») henter hver kopi, låser den opp og sjekker den, og kopierer på nytt der en kopi mangler eller er endret. Den minner deg på det når det er gått et år.",
         "Skriver fortegnelsen <code>fortegnelse.md</code>: hva som er kopiert, hvor ofte, hvor originalen og kopiene ligger, og når de sist ble testet.",
         "Lager gjenopprettingsarket (<code>ekorn lager gjenopprettingsark</code>), og gir regnskapsføreren lesetilgang (<code>ekorn lager regnskapsforer</code>).",
         "Sletter aldri en kopi før det er gått fem år etter regnskapsårets slutt."],
        ["Om en bestemt skytjeneste er et lovlig sted å oppbevare regnskapet.", "Om brevet til skattekontoret er riktig fylt ut, når et lagringssted ligger utenfor Norge."],
        [("bokff", "7-2", "sikkerhetskopi"), ("bokfl", "13", "oppbevaring"), ("bokff", "7-5", "oppbevaring utenfor Norge")], pic="private")

chapter("sporsmal-til-regnskapsforer", "Hva du spør regnskapsføreren om",
        "Hva bør jeg spørre regnskapsføreren om? Liste for holdingselskap",
        "Spørsmålene som gir mest for timen når en regnskapsfører ser over holdingselskapet ditt: åpningsbalanse, underskudd, utbetalinger til eier, fradrag og lovendringer.",
        "En god gjennomgang med en regnskapsfører er en time med de riktige spørsmålene. Her er de, ordnet etter tema, og det er nettopp disse spørsmålene appen ikke kan svare på for deg.",
        f"""<h2>Før møtet</h2>
<p>Send gjennomgangsfila, den ene fila {NAME} lager med alt regnskapsføreren trenger å se, sammen med fjorårets fastsatte årsregnskap og fjorårets skattemelding. Si at regnskapet er ført etter en fast modell, og legg ved lenken til {a(u("accountant"), "siden for regnskapsføreren")}.</p>
<h2>Det første året</h2>
<ul>
<li>Stemmer åpningsbalansen, tallene jeg begynte året med, med fjorårets fastsatte regnskap?</li>
<li>Hvor stort er det fremførbare underskuddet ved inngangen til året?</li>
<li>Er kostprisen på hver aksjepost riktig, også der aksjene ble skutt inn da selskapet ble stiftet?</li>
<li>Har selskapet valgt bort revisjon, og er det registrert?</li>
<li>Er selskapet et passivt holdingselskap, eller er det noe i det som faller utenfor?</li>
</ul>
<h2>Penger mellom deg og selskapet</h2>
<ul>
<li>Er utbetalingene til meg klassifisert riktig?</li>
<li>Må låneavtalen behandles av styret etter aksjeloven § 3-8?</li>
<li>Er egenkapitalen og likviditeten forsvarlig etter utbyttet jeg vil ta?</li>
<li>Hvis jeg har tatt ut penger uten vedtak, hva gjør vi nå?</li>
</ul>
<h2>Skatt</h2>
<ul>
<li>Er skatteberegningen riktig, og er satsen riktig for året?</li>
<li>Gir kostnadene som er merket, fradrag?</li>
<li>Er treprosentregelen brukt riktig for eierandelene mine?</li>
<li>Er det noe ved aksjepostene, for eksempel at de er utenlandske, nylig kjøpt eller solgt, som faller utenfor fritaksmetoden?</li>
<li>Er formuesverdien av aksjene riktig?</li>
</ul>
<h2>Årsregnskapet</h2>
<ul>
<li>Hvilke noter må selskapet ha, og hva skal stå i dem?</li>
<li>Står datterselskap, tilknyttet selskap og andre aksjer på riktig plass?</li>
</ul>
<h2>Det som kommer</h2>
<ul>
<li>Hva betyr endringene i bokføringsreglene fra 2027 for selskapet?</li>
<li>Må selskapet kunne ta imot elektronisk faktura?</li>
<li>Er måten jeg oppbevarer regnskapet på, god nok?</li>
<li>Hva må vi gjøre før regnskapsåret 2030, når bokføringen skal skje i et elektronisk regnskapssystem?</li>
</ul>
<h2>Og til slutt</h2>
<p>Spør: «Er det noe her du ville ført annerledes?» Svaret er verdt å høre, også når det er nei.</p>""",
        [f"Lager fila med <code>ekorn gjennomgang &lt;år&gt; --til &lt;fil&gt;</code>. {a(u('review'), 'Om gjennomgangsfila')}.",
         "Merker det appen selv mener en regnskapsfører bør se på.",
         "Lar deg rette grunnlaget og kjøre veiviseren på nytt når regnskapsføreren finner noe."],
        [], [], pic="accountant")

GLOSS = [
    ("Aksjonærregisteroppgaven", "Den årlige meldingen til Skatteetaten om hvem som eier aksjene i selskapet, hvilke endringer det har vært, og hvilket utbytte som er delt ut. Skjemaet heter RF-1086."),
    ("Avsatt utbytte", "Utbytte styret har foreslått for regnskapsåret. Det står som kortsiktig gjeld 31.12 til det er vedtatt og utbetalt."),
    ("Betalbar skatt", "Skatten for året, som står som gjeld i balansen 31.12 og betales året etter."),
    ("Bilag", "Dokumentet som viser at en postering er berettiget, for eksempel en faktura, en avtale, en protokoll eller en utskrift fra banken."),
    ("Bundet egenkapital", "Aksjekapitalen og den andre egenkapitalen som ikke kan deles ut som utbytte."),
    ("Datterselskap", "Et selskap holdingselskapet har bestemmende innflytelse over, som regel fordi det har flertallet av stemmene."),
    ("Eierpost", "En aksjepost holdingselskapet eier i et annet selskap."),
    ("Formuesverdi", "Den skattemessige verdien av aksjene selskapet eier. Den står i aksjeoppgaven (RF-1088) fra Skatteetaten."),
    ("Fremførbart underskudd", "Skattemessig underskudd fra tidligere år, som trekkes fra den dagen selskapet får skattepliktig inntekt."),
    ("Fri egenkapital", "Det som kan deles ut. I et lite selskap er det i praksis overkurs og annen egenkapital, så lenge summen ikke blir negativ."),
    ("Fritaksmetoden", "Regelen om at et selskap er fritatt for skatt på aksjegevinster og utbytte (skatteloven § 2-38)."),
    ("Leverandørgjeld", "En regning for året som ikke var betalt 31.12."),
    ("Lån fra aksjonær", "Penger eieren har satt inn i selskapet, og som selskapet skal betale tilbake."),
    ("Næringsspesifikasjonen", "Vedlegget til skattemeldingen der regnskapet settes opp slik Skatteetaten vil ha det. Skjemaet heter RF-1167."),
    ("Passivt holdingselskap", "Et selskap som eier aksjer i andre selskaper og ellers bare har bankkostnader og bankrenter."),
    ("Protokoll", "Det skriftlige referatet av det generalforsamlingen har besluttet."),
    ("RF-1028", "Skattemeldingen for selskaper."),
    ("RF-1088", "Aksjeoppgaven, som Skatteetaten sender hver aksjonær. Som eier av aksjene henter du formuesverdien derfra."),
    ("RR-0002", "Skjemaet årsregnskapet sendes til Regnskapsregisteret på."),
    ("SAF-T", "Standardformatet for å utlevere regnskapet elektronisk, som én fil."),
    ("Sjablonregelen (tre prosent)", "Regelen om at tre prosent av fritatt utbytte likevel er skattepliktig, unntatt i konsern der eierandelen er over 90 %."),
    ("Spesifikasjoner", "Oversiktene regnskapet skal kunne gi: alle posteringer i rekkefølge, per konto og per leverandør, og uttakene til eierne."),
    ("Åpningsbalanse", "Det som sto i balansen 31.12 året før det første året du fører selv, altså tallene du begynner med."),
]

chapter("ordliste", "Ordliste",
        "Ordliste for holdingselskap: avsatt utbytte, fritaksmetoden, RF-1086 og resten",
        "Ordene du møter når du fører regnskap for et holdingselskap, forklart på vanlig norsk: avsatt utbytte, betalbar skatt, fritaksmetoden, RF-1086 og SAF-T.",
        "Her er ordene du møter, forklart på vanlig norsk. Du trenger ikke kunne dem for å bruke appen, men de står i papirene du skriver under på.",
        '<dl class="facts">' + "".join(f"<div><dt>{k}</dt><dd>{v}</dd></div>" for k, v in GLOSS) + "</dl>")


# The words around a chapter, in each language; guide_en.py holds the English chapters themselves.
FRAME = {
    "no": dict(guide="Regnskapsguiden", chapters="Kapitler", crumb="Slik fører du regnskapet for et holdingselskap", of="kapittel {i} av {n}",
               does=f"Dette gjør {NAME} for deg", ask="Avklar med regnskapsfører", laws="Paragrafene kapitlet bygger på",
               read=f"Lest i gjeldende tekst fra Lovdatas åpne data {LOOKED_UP}. ", advice="Dette er en forklaring og ikke rådgivning, og lovene kan endres.",
               limits="Grenser og ansvar", prev="Forrige", next="Neste", onward="Videre", fit="Passer selskapet ditt?"),
    "en": dict(guide="Bookkeeping guide", chapters="Chapters", crumb="How to keep the books of a holding company", of="chapter {i} of {n}",
               does=f"What {NAME} does for you", ask="Check with an accountant", laws="The provisions this chapter rests on",
               read=f"Read in the current text from Lovdata’s open data on {LOOKED_UP_EN}. The laws are Norwegian, so their names and quotations are given in Norwegian. ",
               advice="This is an explanation, not advice, and the law can change.",
               limits="Limits and responsibility", prev="Previous", next="Next", onward="Next", fit="Does it fit your company?"),
}


def nav(chs, current, lang="no"):
    items = "".join(f'<li><a href="{url(lang, "guide:" + ch["slug"])}"{" aria-current=\"page\"" if ch["slug"] == current else ""}>{ch["short"]}</a></li>' for ch in chs)
    return f'<nav aria-label="{FRAME[lang]["chapters"]}"><p class="chapters-h">{a(url(lang, "guide"), FRAME[lang]["guide"])}</p><ol class="chapters">{items}</ol></nav>'


def page(i, chs=None, lang="no"):
    chs, f = (CH if chs is None else chs), FRAME[lang]
    ch = chs[i]
    out = f'<p class="crumbs">{a(url(lang, "guide"), f["crumb"])} · {f["of"].format(i=i + 1, n=len(chs))}</p>'
    out += page_head(ch["short"], ch["lede"], ch["pic"], "") if ch["pic"] else page_head(ch["short"], ch["lede"])
    body = ch["body"]
    if ch["does"]:
        body += f'<h2>{f["does"]}</h2>' + box("", ch["does"], "does").replace("<h3></h3>", "")
    if ch["ask"]:
        body += box(f["ask"], ch["ask"], "warn")
    if ch["laws"]:
        # A chapter that says it has not looked something up does not also say it has read everything.
        unread = re.search(r"[Vv]i har ikke (slått|gått|kontrollert)|har vi ikke kontrollert", ch["body"] + " ".join(ch["ask"]))
        read = "" if unread else f["read"]
        body += (f'<h2>{f["laws"]}</h2><ul class="laws">{"".join(law(*x) for x in ch["laws"])}</ul>'
                 f'<p class="fine">{read}{f["advice"]} {a(url(lang, "limits"), f["limits"])}.</p>')
    link = lambda c: url(lang, "guide:" + c["slug"])
    prev = f'<a href="{link(chs[i - 1])}"><span>{f["prev"]}</span>{chs[i - 1]["short"]}</a>' if i else ""
    nxt = (f'<a class="next" href="{link(chs[i + 1])}"><span>{f["next"]}</span>{chs[i + 1]["short"]}</a>' if i + 1 < len(chs)
           else f'<a class="next" href="{url(lang, "check")}"><span>{f["onward"]}</span>{f["fit"]}</a>')
    body += f'<p class="pager">{prev}{nxt}</p>'
    return out + f'<div class="article">{nav(chs, ch["slug"], lang)}<article class="prose">{body}</article></div>' + closing(lang)


def index():
    toc = "".join(f'<li><a href="/{BASE}{ch["slug"]}/"><b>{ch["short"]}</b><span>{ch["lede"]}</span></a></li>' for ch in CH)
    return page_head("Slik fører du regnskapet for et holdingselskap", f"Det du trenger for å føre regnskapet til et passivt holdingselskap selv, i {len(CH)} kapitler som følger året. Hvert kapittel sier hva du må gjøre, hvilken regel som ligger bak, og hva {NAME} gjør for deg.",
                     "guide", "Ekornet leser i en oppslått bok, med en stabel bøker, en liten ugle og tre permer på hylla") + f"""
<section class="more wide"><h2>Kapitlene</h2><ol class="toc">{toc}</ol></section>
<section class="more"><h2>Slik er guiden laget</h2><dl class="facts">
<div><dt>Hver paragraf er slått opp</dt><dd>Hver lovhenvisning er slått opp i gjeldende tekst fra Lovdatas åpne data {LOOKED_UP}, og står med lenke nederst i kapitlet.</dd></div>
<div><dt>Der loven ikke gir svaret, sier guiden det</dt><dd>Der lovteksten ikke avgjør saken, eller kilden ikke er lest, står det «avklar med regnskapsfører». Satser og gebyrbeløp gjengis ikke, så dem leser du hos myndighetene selv.</dd></div>
<div><dt>Den gjelder passive holdingselskaper</dt><dd>Guiden er skrevet for selskaper som eier aksjer og har en bankkonto. Driftsselskaper har mange regler som ikke er nevnt her.</dd></div>
<div><dt>Den er ikke rådgivning</dt><dd>Guiden forklarer hvordan prosjektet har forstått reglene, og du har selv ansvaret for regnskapet ditt.</dd></div>
</dl></section>
<section class="more"><h2>Før du tar den i bruk</h2><div>{limits_line()}</div></section>""" + closing()


META[("no", "guide")] = ("Slik fører du regnskapet for et holdingselskap selv: en guide i 16 kapitler",
                         "En guide til å føre regnskapet for et passivt holdingselskap selv, fra bankfila i januar til årsregnskapet i juli, med lovhenvisninger i hvert kapittel.",
                         "Slik fører du regnskapet for et holdingselskap")


def build(chs=None, lang="no", front=None):
    """The guide's front page and one page per chapter, as (path, page, body)."""
    chs = CH if chs is None else chs
    out = [(SLUG[lang]["guide"], "guide", (front or index)())]
    for i, ch in enumerate(chs):
        key = "guide:" + ch["slug"]
        META[(lang, key)] = (ch["title"] + f" | {NAME}", ch["desc"], ch["short"])
        out.append((SLUG[lang][key], key, page(i, chs, lang)))
    return out
