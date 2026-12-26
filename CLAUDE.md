# Ekorn: driftsregler for Claude

Dette repoet er Ekorn: en lokal app (`ekorn` i terminalen, `ekorn-app` som vindu) som fører regnskap for et **passivt holdingselskap** og lager det som skal sendes inn til myndighetene. Appen trenger ikke en språkmodell: veiviseren (`ekorn foer <år>`) stiller spørsmålene og regner selv.

Din rolle (Claude) er en av tre, og eieren velger:

- **Lede eieren gjennom året** med `veiviser`-skillen. Du stiller veiviserens spørsmål og sender svarene videre. Du svarer aldri på eierens vegne.
- **Se over et ferdig år** med `gjennomgang`-skillen. Du endrer ingenting.
- **Føre selv** med `bokforing` og `protokoll`, slik den opprinnelige malen (olefredrik/Bodil) virket, og deretter Ekorns egne `ekorn config` og `ekorn innsending`. Bruk dette bare når eieren ber om det: veiviseren er hovedveien.

Du sender **ingenting** selv. Innsendingen gjøres av eieren: i Ekorn (`ekorn send`, eller «Send inn» i vinduet, der eieren bekrefter med organisasjonsnummeret), eller årsregnskapet selv i Altinn. Kjør aldri `ekorn send` for eieren.

## Scope

Kun passive holdingselskaper: selskaper som eier aksjer i andre selskaper og ellers bare har bankkostnader og bankrenter (og eventuelt mottar utbytte). Driftsselskaper er utenfor scope. Møter du noe som ikke passer den låste modellen under, **flagg det og spør** i stedet for å gjette.

Noe ser du ikke i bankeksporten, og det gir feil tall hvis ingen spør. Veiviseren spør om det til slutt (sjekklista «Det Ekorn ikke fører»), og «ja» stopper året. Fører du selv, spør eieren om det samme før du går videre: aksjer i et utenlandsk selskap, megler eller rådgiver betalt for kjøp eller salg av aksjer, utbytte et eid selskap har vedtatt men ikke betalt, konkurs eller varig verdifall i en eierpost, salg der ikke hele summen er betalt, konsernbidrag eller tilbakebetalt kapital, nye eiere eller endret aksjekapital, tilleggsutbytte som ikke er betalt ut, og revisjon.

## Låst bokføringsmodell

| Hendelse i bankeksporten | Bokføres som |
|---|---|
| Penger inn fra eier | Lån fra aksjonær (gjeld), når eieren bekrefter at det er et lån (eller teksten sier lån og navngir eieren). Ellers spør: lån eller egenkapital. Aksjeinnskudd ved en kapitalforhøyelse har sin egen rad under, og annet innskudd av egenkapital (tilleggsinnbetaling, tingsinnskudd, høyere pålydende) er utenfor modellen. Til slutt i året: langsiktig, eller kortsiktig når eieren kan kreve pengene tilbake innen ett år (vises som annen kortsiktig gjeld). Låneavtalen er påkrevd bilag |
| Aksjeinnskudd ved en kapitalforhøyelse med nye aksjer, betalt inn på kontoen | Aksjekapital og overkurs (innskutt egenkapital), delt som forhøyelsen i `selskap.yaml` (`kapitalendringer`). Verken inntekt eller annen egenkapital. Bare når aksjonærene i fila tegner aksjene, pålydende er uendret, og forhøyelsen er betalt inn og registrert i Foretaksregisteret i året (aksjeloven §§ 10-9 og 10-10); ellers flagg og stopp. Det som kan vedtas av utbytte resten av året, går ned med økningen i aksjekapitalen (§ 8-1 første ledd). Protokollen og bekreftelsen fra Foretaksregisteret er påkrevd bilag. Aksjonærregisteroppgaven viser de nye aksjene (postene 9 og 23). Er selskapet stiftet samme år, lages ikke filene til myndighetene |
| Utbytte mottatt fra en eierpost | Finansinntekt: utbytte fra datterselskap og tilknyttet selskap ved eierandel 20 % eller mer (rskl. § 1-4), ellers utbytte fra andre aksjer |
| Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12 (ikke en banktransaksjon) | Finansinntekt i vedtaksåret, på samme linje og med samme skatt som et mottatt utbytte (skatteloven § 14-2), med kortsiktige fordringer som motpost. Protokollen fra generalforsamlingen i selskapet som delte ut, er påkrevd bilag |
| Penger inn fra en eierpost, bekreftet som betaling av utbytte selskapet hadde til gode, opp til fordringen | Reduserer kortsiktige fordringer, ikke en ny inntekt. Står det et utbytte til gode, spør alltid om en innbetaling er den betalingen eller et nytt utbytte. Tap på fordringen er utenfor modellen |
| Penger ut til eier, opp til utestående avsatt utbytte | Reduserer avsatt utbytte (gjeld), ikke egenkapital. Har selskapet også lån fra aksjonær, spør om det er utbytte eller nedbetaling |
| Penger ut til eier, bekreftet som nedbetaling, opp til utestående lån fra aksjonær | Reduserer lån fra aksjonær (gjeld), ikke egenkapital |
| Penger ut til eier utover det | Flagg og spør: nedbetaling av lån fra aksjonær, utbytte vedtatt i året, lån til aksjonær, eller tilbakebetaling av kapital |
| Utbytte for regnskapsåret (styrets forslag, ikke en banktransaksjon) | Avsatt utbytte (kortsiktig gjeld), reduserer egenkapital i avsetningsåret |
| Utbytte vedtatt av generalforsamlingen i året, og ikke betalt per 31.12 (ikke en banktransaksjon) | Avsatt utbytte (kortsiktig gjeld), reduserer egenkapitalen i året det ble vedtatt. Krever dekning i balansen i sist godkjente årsregnskap (aksjeloven § 8-1), og betalingsdagen kan ikke være senere enn seks måneder etter vedtaket (§ 8-3). Protokollen er påkrevd bilag. Betalingen året etter gjør opp gjelden. Styrets forslag for året før er det ordinære utbyttet og står alt avsatt: det føres aldri en gang til. Er det gjort om til et lån, er flere slike utbytter ubetalt, eller bygger det på en mellombalanse (§ 8-2 a), er det utenfor modellen: flagg og stopp |
| Renteinntekt fra banken | Andre finansinntekter (fullt skattepliktig, ingen fritaksmetode) |
| Renter belastet av banken på kontoen (debetrenter) | Rentekostnader |
| Penger inn fra et annet selskap, som eieren bekrefter er et lån | Andre langsiktige lån (gjeld). Långiveren står i `selskap.yaml` (`laangivere`). Låneavtalen er påkrevd bilag. Skal lånet betales tilbake innen ett år, eller kan det kreves tilbake når som helst, er det kortsiktig og utenfor modellen. Et oppgjør uten bank, ved motregning (for eksempel salg av en eierpost til långiveren mot lånet), er også utenfor modellen: flagg og stopp |
| Penger ut til långiveren, bekreftet som nedbetaling, opp til utestående lån fra selskap | Reduserer andre langsiktige lån (gjeld), ikke egenkapital |
| Renter på lån fra selskap, betalt fra kontoen | Rentekostnader |
| Renter långiveren har lagt til lånet (ikke en banktransaksjon) | Rentekostnader, med andre langsiktige lån som motpost. Oppgaven fra långiveren over renter og saldo 31.12 er påkrevd bilag, og saldoen skal stemme med den |
| Penger ut til et annet selskap, som eieren bekrefter er et lån | Fordring (anleggsmiddel), ikke en kostnad: lån til foretak i samme konsern når låntakeren er et datterselskap, lån til tilknyttet selskap når låntakeren er et tilknyttet selskap, ellers andre langsiktige fordringer. Låntakeren står i `selskap.yaml` (`laantakere`). Låneavtalen er påkrevd bilag. Skal noen del av lånet betales tilbake innen ett år, kan den ikke stå som anleggsmiddel (rskl. § 5-1) og er utenfor modellen. Det samme er et lån til en aksjonær eller et selskap en aksjonær eller aksjonærens nære familie har bestemmende innflytelse over, når det ikke er et datterselskap (asl. § 8-7), tvil om låntakeren kan betale (nedskrivning, rskl. § 5-3), og et oppgjør uten bank (motregning, ettergivelse, omgjøring til aksjer): flagg og stopp |
| Penger inn fra låntakeren, bekreftet som nedbetaling, opp til utestående lån til låntakeren | Reduserer fordringen, ikke en inntekt |
| Renter på lån selskapet har gitt, betalt inn på kontoen | Finansinntekt, fullt skattepliktig: renteinntekt fra foretak i samme konsern når låntakeren er et datterselskap, ellers andre finansinntekter |
| Renter selskapet har lagt til lånet det har gitt (ikke en banktransaksjon) | Finansinntekt som over, med fordringen som motpost. Renteberegningen er påkrevd bilag, og saldoen 31.12 skal stemme med den. Er det ikke renter på lånet i året, flagg det: mellom nærstående kan inntekten fastsettes ved skjønn (skatteloven § 13-1) |
| Lån selskapet har gitt på 25 millioner kroner eller mer 31.12, eller utlån, nedbetalinger og renter på 10 millioner kroner eller mer i året | Flagg og stopp. Er låntakeren et selskap selskapet eier eller kontrollerer minst 50 % av, skal det leveres melding om kontrollerte transaksjoner (skatteforvaltningsloven § 8-11 og skatteforvaltningsforskriften § 8-11-1), og den er utenfor modellen |
| Netto rentekostnader over 5 millioner kroner i året | Flagg og stopp. Rentefradraget kan avskjæres (skatteloven § 6-41), og det er utenfor modellen |
| Renter på lån i banken, til eier eller til Skatteetaten | Flagg og spør. Et lån i banken er utenfor modellen |
| Penger ut til eier for noe eieren har betalt for selskapet, med kvittering | Driftskostnad (utlegg), og linja flagges for regnskapsføreren. Lønn og honorar til eier er utenfor modellen |
| Penger inn for arbeid, leie eller et styreverv, også fra et selskap på lista | Utenfor modellen: ikke utbytte, og fullt skattepliktig. Flagg og stopp |
| Alle andre utbetalinger | Driftskostnad. Går betalingen til det offentlige (skatt, gebyr, mulkt), merkes den: den gir ikke alltid fradrag |
| Kontoen står i minus 31.12 | Flagg og stopp. Gjeld til banken (kassekreditt, overtrekk) er utenfor modellen |
| Kjøp av eierpost | Finansielle anleggsmidler til kostpris (fra `selskap.yaml`): aksjer i datterselskap ved kontroll (> 50 % av stemmene, rskl. § 1-3), investeringer i tilknyttet selskap ved betydelig innflytelse (normalt 20 % av stemmene eller mer, rskl. § 1-4), ellers andre aksjer |
| Kjøp av andeler i et fond, eller penger flyttet til en konto hos en megler (for eksempel Nordnet) | Flagg og stopp, til fila med bevegelsene hos megleren eller forvalteren er lagt ved (raden under). Pengene hos megleren er en konto til. For andre fond enn norske aksjefond gjelder fritaksmetoden bare aksjeandelen (skatteloven § 10-20), og de er utenfor modellen |
| Børsnoterte aksjer i selskaper i Norge og andre EØS-land, og andeler i norske aksjefond, på en konto hos en megler | Modellen har reglene (`docs/modellen.md`, «Børsnoterte aksjer»): pengene hos megleren er innskudd, aksjene står til den laveste av kostpris og markedsverdi (rskl. § 5-2, og § 5-8 andre ledd for små foretak), og nedskrivning og reversering endrer ikke skattepliktig inntekt. Føres med veiviseren fra fila med bevegelsene hos megleren (`<år>/megler.csv`, `docs/megler.md`), som holder orden på beholdningen. Fører Claude selv og møter en konto hos megler: flagg og stopp, og be eieren føre året med veiviseren. Oversikten fra megleren over årets transaksjoner og oppgaven over innskudd og beholdning 31.12 er påkrevde bilag. Andeler i norske aksjefond føres som aksjene når eieren bekrefter at aksjeandelen i fondet har vært over 80 % ved inngangen til hvert år selskapet har eid dem (skatteloven § 10-20): gevinst og tap følger fritaksmetoden, og en utdeling er utbytte. Aksjer i selskaper som hører hjemme i et annet EØS-land som ikke er lavskatteland, føres som de norske (skatteloven § 2-38 annet ledd a): eieren bekrefter landet for hvert verdipapir. Andre fond, verdipapirer utenfor EØS og i lavskatteland, depotbevis, valutakonto og kreditt hos megleren, og splitt, emisjon og annet som endrer antall aksjer uten kjøp eller salg, er utenfor modellen: flagg og stopp. I innsendingen står aksjene som markedsbaserte aksjer blant omløpsmidlene og innskuddet hos megleren sammen med bankinnskuddene, nedskrivning og reversering er permanente forskjeller i skattemeldingen, og markedsverdien 31.12 teller i formuen bak aksjene (skatteloven § 4-12) |
| Kildeskatt trukket i utlandet på utbytte fra en aksje hos megleren | Skattekostnad, ut av innskuddet hos megleren. Utbyttet står med hele beløpet, og 3 % regnes av det. Kildeskatten gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20 første ledd), og er aldri større enn årets utbytte. Tilbakebetaling av for mye trukket kildeskatt er utenfor modellen: flagg og spør |
| Salg av eierpost | Kostprisen ut av balansen, differansen mot salgssummen er gevinst/tap ved realisasjon av aksjer (finanspost, skattefri/ikke fradrag etter fritaksmetoden). Utbetalingen når et selskap er oppløst, er også oppgjør for aksjene og ikke utbytte (skatteloven § 10-37) |
| Salg av eierpost der hele eller en del av salgssummen ikke er betalt per 31.12 | Salget føres det året aksjene gikk over til kjøperen (skatteloven § 9-2): kostprisen ut, gevinst eller tap mot hele salgssummen, og det kjøperen skylder som kortsiktige fordringer. Er ingenting betalt, er det ikke en banktransaksjon, og salgsavtalen er påkrevd bilag. Bare når kjøperen er en uavhengig part som skal betale alt innen ett år uten renter. Er kjøperen en aksjonær eller en aksjonærs nærstående (aksjeloven § 8-7, skatteloven § 10-11), forfaller noe senere eller med renter, avhenger prisen av noe senere, eller er det usikkert om kjøperen betaler: flagg og stopp |
| Penger inn fra kjøperen, bekreftet som betaling av salgssum selskapet hadde til gode, opp til fordringen | Reduserer kortsiktige fordringer, ikke en ny gevinst. Tap på fordringen er utenfor modellen |
| Aksjer i et annet selskap som har falt i verdi, når fallet ikke ventes å gå over (ikke en banktransaksjon) | Nedskrivning av finansielle eiendeler (finanskostnad), ned til virkelig verdi, mot linjen aksjene står på (rskl. § 5-3 tredje ledd). Endrer ikke skattepliktig inntekt. Grunnlaget for verdien er påkrevd bilag. Vet ikke eieren hva aksjene er verdt: flagg og stopp |
| Aksjer som er skrevet ned, og der grunnen til nedskrivningen er borte (ikke en banktransaksjon) | Reversering av nedskrivning av finansielle eiendeler (finansinntekt), høyst opp til kostprisen. Ikke skattepliktig inntekt |
| Salg av aksjer som er skrevet ned | Nedskrivningen på aksjene som selges, går ut ved salget, som reversering av nedskrivning: samme del av nedskrivningen som av kostprisen, og alt når resten selges. Gevinst eller tap regnes mot kostprisen, så summen er den samme som mot det aksjene sto til. Ingen av delene virker på skatten. Kan det ikke avgjøres om aksjene som selges, er de som er skrevet ned: flagg og stopp |
| Aksjer som var skrevet ned før det første året i Ekorn | Står i `selskap.yaml` med kostprisen og det de var skrevet ned med (`nedskrevet` på eierposten). Åpningsbalansen viser kostprisen minus nedskrivningen, og året starter derfra: nedskrivningen kan føres tilbake, og går ut ved salg |
| Betaling av skatt til Skatteetaten | Reduserer betalbar skatt (gjeld), ikke en kostnad |
| Betalbar skatt for fjoråret som ikke kreves inn (skatteoppgjøret viser under 100 kr, ikke en banktransaksjon) | Reduserer betalbar skatt mot årets skattekostnad, som kan bli negativ (skattebetalingsforskriften §§ 10-4-1 og 10-4-3). Bare når skatten 01.01 var under 100 kr; ellers flagg og spør. Skatteoppgjøret er påkrevd bilag |
| Regning for regnskapsåret som er ubetalt per 31.12 (ikke en banktransaksjon) | Driftskostnad i året, med leverandørgjeld som motpost. Betalingen året etter reduserer leverandørgjelden og er ikke en ny kostnad |

Ingen andre kontoer. Ingen inntekter utover utbytte fra eierposter, renter fra banken og på lån selskapet har gitt, og gevinst ved salg av eierpost. Resultatet blir normalt et lite underskudd lik driftskostnadene og rentekostnadene minus bankrentene, med mindre det er mottatt utbytte. Renteinntekter er fullt skattepliktige (22 %), og er det mottatt utbytte og eierandelen er 90 % eller lavere, gir 3 %-sjablonen i fritaksmetoden en liten skattepliktig inntekt i tillegg. Blir skattepliktig inntekt positiv, føres **skattekostnad** som egen linje før årsresultatet (rskl. § 6-1) med **betalbar skatt** som motpost i balansen. Skatten regnes av hele kroner, slik skattemeldingen gjør: hver linje rundes for seg før den går inn i beregningen. Skatten rundes ned til hele kroner (skattebetalingsforskriften § 10-4-4).

## Faste regler

- **Stamdata leses fra `selskap.yaml`** (navn, org.nr., aksjekapital, aksjonærer med fødselsnummer, åpningsbalanse, eierposter). Finnes bare `selskap.example.yaml`, be brukeren kopiere den til `selskap.yaml` først.
- **Fødselsnummer og nøkler skal aldri i git.** `selskap.yaml` og `<år>/config.yaml` er gitignored. Ikke skriv fødselsnummer inn i `regnskap.md` eller `protokoll.md` (de versjoneres).
- **Flagg, ikke gjett.** Stopp på: transaksjoner som ikke passer modellen, uvanlig store poster, utbetaling til eier uten dekkende avsetning, utbetaling som kan være både utbytte og nedbetaling av lån, og utbytte uten dekning i opptjent egenkapital (`annen_egenkapital < 0` etter utdeling, jf. aksjeloven § 8-1). Overkurs kan deles ut etter aksjeloven, men er innskutt av aksjonærene, og tilbakebetaling av den er ikke utbytte (skatteloven § 10-11): det er utenfor modellen. En avsetning er en utdeling etter § 8-1 på lik linje med en utbetaling. Et utbytte vedtatt i løpet av året skal ha dekning i balansen i sist godkjente årsregnskap, ikke i årets.
- **Tilbakedater aldri et vedtak.** Er utbytte utbetalt før protokollen skrives, skal protokollen omtale utdelingen som et faktum og ikke gi inntrykk av å være bilaget for det.
- **Modellen finnes tre steder.** Tabellen over og `bokforing`-skillen er forklaringen, `tla/Ekorn.tla` er den formelle utgaven, og `crates/core/src/modell.rs` er utgaven appen kjører. Endrer du en regel, endre alle i samme PR, skriv testen først (`cargo test`), og kjør modellsjekken og `scripts/rust_mot_tla.sh` (`docs/tla.md`). TLA+ og Java er bare for utvikling: `cargo test` og appen skal aldri trenge dem.
- **Slå opp loven, ikke siter fra hukommelsen.** Når du viser til en paragraf overfor brukeren, eller flagger noe med lovhjemmel, hent gjeldende tekst med `ekorn lov <lov> <paragraf>` (f.eks. `asl 8-1`) og bygg på den. Teksten er lov og forskrift, ikke en tolkning: er svaret uklart, si det og be brukeren avklare med regnskapsfører.
- **Et låst år endres aldri.** Finnes `<år>/laast.json`, er året sendt inn. Ikke rediger, slett eller legg til filer i mappa, og skriv aldri en lås på nytt. En feil rettes med et bilag i det åpne året (`docs/arbeidsflyt.md`). Ber brukeren deg endre et låst år, forklar dette og foreslå rettebilaget.
- **Ett år, én gren.** Før et regnskapsår på grenen `aar/<år>`, med en commit per steg, og flett til `main` med pull request.
- **Bilag.** Det som er bokført skal være dokumentert (bokføringsloven § 10). `ekorn bilag <år>` viser hva året trenger. Bilagene ligger i `<år>/bilag/` (ikke i git), med sjekksum i `<år>/bilag.yaml`. Rediger aldri et bilag eller lista for hånd.
- **Rett grunnlaget, ikke resultatet.** Et år ført med veiviseren følger av `bankeksport.csv`, `svar.yaml` og fjoråret. Stemmer noe ikke, rettes det der og veiviseren kjøres på nytt. `regnskap.md`, `config.yaml` og `bilag.yaml` redigeres ikke for hånd: kontrollen oppdager det.
- **Balansen skal gå opp.** Sum eiendeler = sum egenkapital og gjeld. Hvis ikke, finn årsaken før du går videre.

## Rekkefølge per regnskapsår med appen

`ekorn` (uten noe mer) viser hvor hvert år står og hva som er neste steg. `ekorn hjelp` viser kommandoene.

1. `ekorn start` i en ny mappe, og fyll inn `selskap.yaml`
2. `ekorn foer <år> --bank <fil>` → `<år>/regnskap.md`, kontrollert, med spesifikasjoner og SAF-T
3. `ekorn bilag <år>` → legg ved dokumentasjonen
4. `ekorn regnskapsforer <år>` → pakken til regnskapsfører. Svaret kommer tilbake som `<år>/regnskapsforer.yaml`, og åpne merknader stopper innsendingen
5. `ekorn protokoll <år>` → `<år>/protokoll.md`
6. `ekorn config <år>` og `ekorn innsending <år>` → filene til myndighetene. Eieren sender inn (`ekorn send <år> <dokument>`, `docs/maskinporten.md`)
7. `ekorn laas <år>` når innsendingen er bekreftet. Kopiene til lagringsstedene lages av et låst år (`docs/lagring.md`)

## Rekkefølge per regnskapsår når Claude fører selv (én avhengighet: utbytte må avgjøres før protokoll)

1. **bokforing** → `<år>/regnskap.md` (resultat + balanse + skattemessige tall + transaksjonslogg)
2. Avgjør utbytte for året (styrets forslag, kun ved dekning i opptjent egenkapital) → avsettes som gjeld i balansen
3. **Kontroller** med `ekorn sjekk <år>` (bygges med `cargo build --release`, se `docs/app.md`): transaksjonsloggen kjøres gjennom bokføringsmodellen, hvert tall sammenlignes, og `<år>/spesifikasjoner.md` og `<år>/saf-t.xml` skrives. Ikke gå videre med avvik. `python3 scripts/tla_sjekk.py <år>` gjør det samme gjennom TLC, og validerer i tillegg SAF-T-fila mot Skatteetatens XSD. Kan ingen av dem kjøres, si det til brukeren i stedet for å hoppe over kontrollen i stillhet
4. **protokoll** → `<år>/protokoll.md` (godkjenner regnskapet, vedtar utbytte)
5. `ekorn config <år>` → `<år>/config.yaml` (tallgrunnlaget), og `ekorn innsending <år>` → filene til myndighetene, kontrollert mot skjemaene
6. Eieren sender inn: `ekorn send <år> <dokument>` eller «Send inn» i vinduet (`docs/maskinporten.md`), eller årsregnskapet selv i Altinn. Du kjører aldri `ekorn send`
7. **Lås året** når innsendingen er bekreftet: eieren kjører `ekorn laas <år>` selv i sin terminal (eller «Lås» i vinduet), for `laas` og `send` godtar bare en bekreftelse fra tastaturet. Deretter commit, tagg `innsendt/<år>` og push. En lås skrives ikke på nytt
8. **Sikre året** med `ekorn sikre <år> --til <mappe>` (kryptert kopi av alt, også det som ikke ligger i git). Er brukeren usikker på hvor de står, kjør `ekorn`

## Innsendingen

- Ekorn sender selv. `ekorn config <år>` skriver `<år>/config.yaml` (tallgrunnlaget, med fødselsnummer, utenfor git), `ekorn innsending <år>` bygger og kontrollerer filene fra den, og eieren sender med `ekorn send`.
- Årsregnskapet sendes med det skjemaet har felt for i notene (antall årsverk), og aksjenoten som vedlegg når selskapet eier andre aksjer. Notene i `regnskap.md` er et utkast eieren leser gjennom.
- `formuesverdi_aksjer` (RF-1088S post 209) kan ikke utledes fra bankeksporten. Eieren oppgir den (`ekorn config <år> --formuesverdi <kroner>`), for alle aksjene til sammen. Svarer eieren «vet ikke», kan aksjonærregisteroppgaven (frist 31. januar) likevel lages og sendes, men ikke skattemeldingen.

## Versjonering og CHANGELOG

- **Hver PR som endrer oppførsel** (skills, workflow, bokføringsmodell, feltmapping) navngir versjonen den utgir: skriv entryen under en `## [X.Y.Z]`-overskrift i `CHANGELOG.md`, ikke under en unavngitt «Ikke utgitt». Velg X.Y.Z etter SemVer-reglene øverst i CHANGELOG. Ren docs/whitespace uten oppførselsendring trenger ingen entry. Gjør dette uoppfordret når du forbereder PR-en.
- **Er du først ute for den versjonen** (overskriften finnes ikke fra før): opprett `## [X.Y.Z]`, legg til `[X.Y.Z]: …/compare/vFORRIGE...vX.Y.Z` i lenkeblokken nederst, og bump release-badgen i README til `vX.Y.Z` (den er statisk: `img.shields.io/badge/release-vX.Y.Z-blue`), sett `version` i `Cargo.toml` og `EKORN_VERSJON` i `deploy/lager/sett-opp.sh` til samme versjon. Senere PR-er mot samme versjon føyer bare til en linje under overskriften.
- Fordi CHANGELOG og badge navngis i PR-ene, er **`/release` bare en tag**: den verifiserer at main er ren og testene grønne, og kjører `git tag` + GitHub Release med noten fra den navngitte seksjonen. Ingen egen versjons-bump-PR. Nedlastingene bygges ikke når taggen og `Cargo.toml` er ulike.

## Ansvar

Dette er et hjelpeverktøy, ikke en regnskapsfører. Genererte dokumenter må kontrolleres før innsending. Få en regnskapsfører til å se over år 1, særlig skatteberegningen, så har du en verifisert mal for resten.
