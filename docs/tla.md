# Formell kontroll (TLA+) og SAF-T

Claude fører regnskapet, men tallene skal ikke hvile på at Claude regnet riktig. Ekorn har derfor en formell modell av den [låste bokføringsmodellen](modellen.md) i [TLA+](https://lamport.azurewebsites.net/tla/tla.html), og et skript som kjører hvert ført regnskapsår gjennom den.

Det gir tre kontroller:

| Kontroll | Hva den svarer på | Hvor |
|---|---|---|
| Modellsjekk | Er reglene selv konsistente, for alle tenkelige forløp? | `tla/MC.tla` |
| Sporsjekk | Følger *ditt* `regnskap.md` reglene, og stemmer tallene? | `scripts/tla_sjekk.py` |
| SAF-T | Er hovedboken gyldig i Skatteetatens standardformat? | `<år>/saf-t.xml` |
| Spesifikasjoner | Kan hver postering følges fra bilag til konto og tilbake? | `<år>/spesifikasjoner.md` |

## Kjør sjekken for et år

```bash
python3 scripts/tla_sjekk.py 2025
```

Skriptet regner ikke selv. Det leser `2025/regnskap.md`, gjør transaksjonsloggen om til en rekke hendelser, og lar modellsjekkeren TLC kjøre dem gjennom `tla/Ekorn.tla`. Modellen avgjør om hver hendelse er tillatt, fører en dobbelt hovedbok, og regner ut skatt, årsresultat og balanse. Deretter sammenlignes hver linje i `regnskap.md` med det modellen kom fram til.

- **Exit 0:** transaksjonsloggen er et lovlig forløp, og alle tall stemmer.
- **Exit 1:** avvik. Skriptet sier hvilken linje som er feil, eller hvilken transaksjon modellen ikke tillater og hvorfor (for eksempel en nedbetaling større enn lånet, eller utbytte uten dekning etter aksjeloven § 8-1).
- **Exit 2:** sjekken kunne ikke kjøres (mangler Java, `tla2tools.jar` eller input).

### Dette trenger du

- **Java** 11 eller nyere.
- **TLA+-verktøyene** (`tla2tools.jar`), lastet ned én gang til `tla/` (fila er gitignored):

    ```bash
    curl -L -o tla/tla2tools.jar https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar
    ```

- **PyYAML** for å lese `selskap.yaml`, og **lxml** eller `xmllint` for å validere SAF-T-fila.

## SAF-T Financial

[SAF-T Financial](https://www.skatteetaten.no/saf-t) er Skatteetatens standardformat for utveksling av regnskapsdata, og det regnskapssystemer eksporterer. Når sporsjekken går gjennom, skriver skriptet hovedboken modellen førte som `<år>/saf-t.xml` og validerer den mot Skatteetatens XSD (bundlet i `skjema/saf-t/`, hentet fra [Skatteetaten/saf-t](https://github.com/Skatteetaten/saf-t)).

- Versjon 1.30 brukes til og med regnskapsåret 2026, og 1.40 fra 2027, slik Skatteetaten krever. Overstyr med `--saft-versjon`.
- Fila er gitignored: den inneholder alle transaksjonene dine.
- Hver konto har grupperingskode mot næringsspesifikasjonen, slik 1.30 krever. Kontoplanen står i `tla/Ekorn.tla` og `scripts/tla_sjekk.py`.

### Hva fila dekker

SAF-T Financial har flere deler enn et passivt holdingselskap bruker. Dette er hele standarden, del for del:

| Del av SAF-T | I fila | Merknad |
|---|---|---|
| `Header` | Ja | Selskap, periode, valuta, programvare |
| `GeneralLedgerAccounts` | Ja | Hver konto med grupperingskode og inngående og utgående saldo |
| `Suppliers` | Når konto 2400 er brukt | Én samlepost «Diverse leverandører»: modellen fører leverandørgjeld uten navn. Har selskapet flere ubetalte regninger fra ulike leverandører, er leverandørspesifikasjonen ikke fullstendig |
| `Owners` | Ja | Aksjonærene fra `selskap.yaml` med kontoene for lån og avsatt utbytte. Fødselsnummer skrives aldri ut, org.nr. bare for eiere som er selskap |
| `GeneralLedgerEntries` | Ja | Hvert bilag med bilagstype, dato, dokumentasjonshenvisning og leverandør på reskontrolinjer |
| `Customers` | Nei | Selskapet har ikke salg |
| `TaxTable` og `TaxInformation` | Nei | Selskapet er ikke registrert i Merverdiavgiftsregisteret. Blir det registrert, er det utenfor Ekorns modell |
| `AnalysisTypeTable` | Nei | Ingen avdelinger eller prosjekter |
| `Assets`, `Products`, `PhysicalStock`, `UOMTable`, `MovementTypeTable` | Nei | Ingen driftsmidler eller varelager |
| `SourceDocuments` | Nei | Ingen fakturering |

### Innholdskontroll

Skjemaet sjekker formen. I tillegg leses den ferdige fila inn igjen av en egen kontroll, uavhengig av koden som skrev den:

- hver grupperingskode finnes i Skatteetatens kodeliste for året (`skjema/saf-t/naeringsspesifikasjon.<år>.csv`). Finnes ingen liste for året ennå, brukes den nyeste
- hvert bilag går i null, bilagsnumrene er unike, og datoene ligger i perioden
- hver linje viser til en konto, leverandør og eier som finnes, og har dokumentasjonshenvisning
- inngående saldo pluss bevegelse er utgående saldo for hver konto, og summene i fila stemmer
- leverandørreskontroen stemmer med konto 2400

Den samme kontrollen kjøres mot Skatteetatens egne eksempelfiler i testene.

Sendes fila til Skatteetaten ved en kontroll, skal den hete `SAF-T Financial_<orgnr>_<ååååmmddttmmss>_1_1.xml`.

!!! warning "Hva dette ikke beviser"
    XSD-valideringen sjekker formatet, ikke innholdet: at en konto har fått *riktig* grupperingskode, og at en transaksjon er klassifisert riktig i utgangspunktet, kan ingen av kontrollene avgjøre. Sporsjekken beviser at regnskapet følger modellen, ikke at modellen passer selskapet ditt eller at loven er tolket riktig. La regnskapsfører se over, særlig første år.

## Spesifikasjoner og bilag

Samme kjøring skriver `<år>/spesifikasjoner.md` med de pliktige spesifikasjonene etter bokføringsloven § 5 og bokføringsforskriften § 3-1, laget fra hovedboken modellen førte:

- **Bokføringsspesifikasjon:** hvert bilag med nummer, dato, dokumentasjonshenvisning, konto og beløp.
- **Kontospesifikasjon:** hver konto med inngående saldo, alle posteringer og utgående saldo.
- **Transaksjoner med eier:** innskudd, nedbetaling av lån og utbytte. Spesifikasjonen av uttak til eiere i § 3-1 nr. 5 gjelder uttak av eiendeler og tjenester, som den låste modellen ikke har. Oversikten er likevel det regnskapsfører og aksjonærregisteroppgaven trenger.

Hver postering får en dokumentasjonshenvisning, også i SAF-T-fila (`SourceDocumentID`, høyst 35 tegn). Uten annet er det linjen i bankeksporten («Bankeksport 2025 nr. 3»). Har du et bilag, for eksempel en faktura, legg stien i en femte kolonne «Bilag» i transaksjonsloggen, så brukes den. Bankeksporten, bilagene og `spesifikasjoner.md` er oppbevaringspliktig regnskapsmateriale (bokføringsloven § 13): ta vare på dem i fem år, også de som ikke ligger i git.

## Lovendringer fra 2027

Slått opp i Norsk Lovtidend 18.12.2026. `lov.py` viser gjeldende tekst, så endringene under vises først der når de har trådt i kraft. Tolkningen er Ekorns, ikke en regnskapsførers: få den bekreftet.

| Fra | Endring | Kilde | Følge for Ekorn |
|---|---|---|---|
| 01.01.2027 | Unntaket fra SAF-T for bokføringspliktige under 5 mill. kr i omsetning faller bort. Alle som skal ha bokførte opplysninger elektronisk tilgjengelig etter bokføringsloven § 13b, skal kunne gjengi dem i standardisert form. Det nye unntaket for lav omsetning (høyst 50 000 kr) gjelder ikke regnskapspliktige etter regnskapsloven § 1-2, altså ikke et AS | Forskrift 29.09.2026 nr. 1933, bokføringsforskriften §§ 1-2, 7-7 og 7-8 | Selskapet må kunne levere SAF-T på forespørsel. `saf-t.xml` lages hvert år, i versjon 1.40 fra regnskapsåret 2027 |
| 01.01.2027 | Salgs- og kjøpsdokumentasjon mellom bokføringspliktige skal utstedes og tas imot som elektronisk faktura (EHF/Peppol BIS 3.0), med overgangstid ut 2029. E-fakturaer oppbevares i originalformatet | Lov 19.06.2026 nr. 39, bokføringsloven §§ 10 og 13 | Et passivt holdingselskap utsteder ikke fakturaer, men mottar noen (regnskapsfører, Brønnøysund). Avklar med regnskapsfører om selskapet må ha et mottak for e-faktura. Ekorn har ikke det |
| 01.01.2030 | Bokføring skal skje i et elektronisk regnskapssystem, med mindre departementet har bestemt noe annet | Lov 19.06.2026 nr. 39, bokføringsloven §§ 3 og 7 fjerde ledd | Åpent om Ekorn, altså git, markdown og en modell, oppfyller lovens definisjon av «elektronisk regnskapssystem». Det må avklares før regnskapsåret 2030

## Hva modellen sier

`tla/Ekorn.tla` er lesbar også uten å kunne TLA+: hver hendelse i den låste modellen er én navngitt aksjon med vilkårene sine, og hver egenskap er én navngitt formel. Egenskapene som sjekkes:

- **Balansen går opp**, også midt i året, og hovedbokens prøvebalanse går i null.
- **Hovedboken stemmer med balansen** konto for konto.
- **Ingen negative poster:** lån fra aksjonær, lån fra selskap, leverandørgjeld, betalbar skatt, avsatt utbytte, eierposter og fremførbart underskudd.
- **Utbytte har dekning** i opptjent egenkapital, uten overkursen (aksjeloven § 8-1, skatteloven § 10-11), både en avsetning og et utbytte vedtatt i løpet av året. Etter et år med utbytte eller tilbakebetalt overkurs står det aldri et udekket tap som er større enn overkursen.
- **Oppgjør av avsatt utbytte rører ikke egenkapitalen**, og bevegelser i lån fra aksjonær rører verken resultat eller egenkapital. Lån fra selskap endres bare av innbetaling og nedbetaling, som ikke rører resultat eller egenkapital, og av renter lagt til lånet, som er en rentekostnad like stor som økningen.
- **Betaling av skatt og leverandørgjeld er ikke en ny kostnad.**
- **Innskutt kapital øker bare med det som er betalt inn:** aksjekapitalen faller aldri, en økning er lik pengene som kom inn og har alltid aksjekapital i seg, og den er verken inntekt, annen egenkapital eller gjeld. Det som kan vedtas av utbytte resten av året, går ned med økningen i aksjekapitalen (aksjeloven § 8-1 første ledd).
- **Overkursen faller bare når den betales tilbake til aksjonærene:** like mye går ut av banken, og verken aksjekapitalen, opptjent egenkapital, resultatet eller gjelden endres. Det som betales tilbake, er høyst overkursen i sist godkjente balanse uten det et udekket tap binder (aksjeloven § 8-1), og ingenting betales tilbake i et år der aksjekapitalen er forhøyet.
- **Skatt betales ikke** så lenge det står fremførbart underskudd igjen.
- **Et avsluttet år er disponert fullt ut:** resultatkontoene går i null.
- **Et utbytte vedtatt i året og ikke betalt er gjeld** 31.12, og er med i det som er vedtatt.
- **Et utbytte selskapet har til gode er inntekt det året det ble vedtatt**, like stor som fordringen, og betalingen senere er ikke en ny inntekt. Fordringen står aldri i minus.
- **En salgssum selskapet har til gode oppstår bare ved et salg**, der kostpris går ut av en eierpost og egenkapitalen endres med gevinsten eller tapet, og betalingen senere er ikke en ny gevinst. Fordringen står aldri i minus.
- **Et lån selskapet har gitt, endres bare av utbetaling og nedbetaling,** som ikke rører resultat eller egenkapital, og av renter lagt til lånet, som er en inntekt like stor som økningen. Lånet står aldri i minus.
- **Børsnoterte aksjer står aldri over kostpris og aldri under null**, og kontoen hos megleren står aldri i minus.
- **Penger flyttet mellom banken og megleren, og kjøp av børsnoterte aksjer, er verken inntekt eller kostnad.**
- **Nedskrivning og reversering endrer aldri skattepliktig inntekt**, og resultatet krone for krone.
- **Aksjer i andre selskaper står aldri over kostpris og aldri under null.** En nedskrivning eller en tilbakeføring rører verken banken, kostprisen eller skattepliktig inntekt, og endrer egenkapitalen krone for krone. Et salg kan ikke etterlate mer nedskrivning enn kostpris på linjen. Et salg rører aldri nedskrivningen: gevinsten eller tapet måles mot kostprisen, og nedskrivningen på aksjene som selges, går ut som en tilbakeføring før salget.

Modellsjekken prøver alle hendelsesforløp innenfor små grenser (to år, noen få hendelser per år, små beløp valgt for å treffe avrunding og tak):

```bash
cd tla && java -cp tla2tools.jar tlc2.TLC -config MC.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCSelskapslaan.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCUtbytte.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCMarked.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCFordring.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCUtlaan.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCSalgssum.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCNedskrivning.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCKapital.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCOverkurs.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCBanklaan.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCSkattefordel.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCUtenFradrag.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCMotregning.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCRenteAvSkatt.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCSkattTilGode.cfg MC.tla
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCSkattFastsatt.cfg MC.tla
```

Den andre sjekken tar med lån fra et annet selskap (innbetaling, nedbetaling, renter betalt og renter lagt til lånet), med færre hendelser per år. Den tredje tar med utbytte vedtatt i året og ikke betalt. Den fjerde tar med børsnoterte aksjer hos en megler: overføringer, kjøp, salg, utbytte, renter, gebyr, nedskrivning og reversering, fra en åpningsbalanse der aksjene alt er skrevet ned. Den femte tar med utbytte selskapet har til gode: vedtatt og ikke betalt, sammen med mottatt utbytte, og innbetalingen, fra en åpningsbalanse der det alt står et utbytte til gode. Den sjette tar med lån selskapet har gitt andre selskaper: utbetaling, nedbetaling, renter betalt og renter lagt til lånet, på linjene for datterselskap, tilknyttet selskap og andre, fra en åpningsbalanse der selskapet alt har lånt penger til et datterselskap. Den sjuende tar med salgssum selskapet har til gode: salg uten betaling og salg der en del er betalt, med gevinst og med tap, og innbetalingen, fra en åpningsbalanse der det alt står en salgssum til gode. Den åttende tar med aksjer i andre selskaper som skrives ned og føres tilbake, på alle tre linjene, sammen med salg, fra en åpningsbalanse der aksjer alt er skrevet ned. Den niende tar med en kapitalforhøyelse med nye aksjer, med og uten overkurs, sammen med utbytte vedtatt i året, fra en åpningsbalanse med overkurs og lån fra aksjonær. Den tiende tar med innbetalt overkurs som betales tilbake: hele overkursen og en del av den, før og etter en kapitalforhøyelse, ved siden av et utbytte, og etter et tap som binder en del av overkursen året etter. Den ellevte tar med lån i banken: et nytt lån, betalinger på lånet, fordelingen på avdrag og renter ved årets slutt og renter som er påløpt 31.12, fra en åpningsbalanse der selskapet alt har lån i banken og påløpte renter. Den tolvte tar med utsatt skattefordel: den settes opp, ned og til null ved årets slutt, i år med underskudd og i år der underskuddet brukes, fra en åpningsbalanse der selskapet har underskudd til fremføring og utsatt skattefordel av det. Den trettende tar med kostnader uten fradrag ved siden av kostnader med fradrag, med en krone på 4 så beløpene er kvarte og halve kroner og avrundingen av linja og tillegget treffes begge veier. Den fjortende tar med motregning mot lånet fra et annet selskap: utbytte og salgssum selskapet har til gode, gjøres opp mot lånet i deler, til taket i fordringen og til taket i lånet, ved siden av innbetaling og nedbetaling over kontoen, fra en åpningsbalanse der selskapet skylder et annet selskap penger og har utbytte til gode. Den femtende tar med renter på skatt ved siden av renter banken belaster, fra en åpningsbalanse der selskapet skylder skatt, igjen med en krone på 4: rentekostnadene i resultatet og tillegget for rentene på skatt rundes hver for seg, og skatten betales med og uten renter. Den sekstende tar med forskuddsskatt som er større enn skatten: skatten gjøres opp, resten står til gode og kommer tilbake i en eller to betalinger, med renter som ikke er skattepliktige, fra den samme åpningsbalansen og med en krone på 4, så finansinntektene i resultatet og fradraget for de skattefrie rentene rundes hver for seg. Året kan ikke avsluttes med skatt til gode. Den syttende tar med fjorårets skatt fastsatt til et annet beløp enn avsatt: høyere og betalt, lavere med penger tilbake, lavere med en rest som går ut av balansen, og høyere mens selskapet har skatt til gode, ved siden av betaling av skatten, forskuddsskatt som er for stor, og skatt under 100 kr som ikke kreves inn, fra den samme åpningsbalansen. Det andre året er den avsatte skatten over 100 kr, så grensen prøves også når noe først er betalt, eller skatten er fastsatt lavere. Vaktene prøves begge veier: skatten kan ikke fastsettes til 0, og endringen går bare én vei i året. Med alle hendelsene i ett søk blir det for stort.

Den går gjennom rundt 3,6 millioner tilstander og tar et kvarters tid, og kjøres i CI når modellen endres. **Endres den låste modellen i `CLAUDE.md` eller i `bokforing`-skillen, skal `tla/Ekorn.tla` endres i samme PR.**

## Hjemmel for hver regel

Hver egenskap i modellen bygger på en bestemmelse du kan slå opp i gjeldende lovtekst:

| Regel i modellen | Hjemmel | Slå opp |
|---|---|---|
| Utbytte bare innenfor opptjent egenkapital, regnet fra sist godkjente balanse | Aksjeloven § 8-1 | `lov.py asl 8-1` |
| Utbytte vedtas av generalforsamlingen etter styrets forslag | Aksjeloven § 8-2 | `lov.py asl 8-2` |
| Innbetalt overkurs kan bare deles ut etter reglene om utbytte | Aksjeloven § 3-6 | `lov.py asl 3-6` |
| Tilbakebetaling av innbetalt overkurs er ikke utbytte for aksjonæren, og reduserer aksjens inngangsverdi | Skatteloven § 10-11 andre ledd og § 10-35 | `lov.py sktl 10-35` |
| Ordinær generalforsamling innen seks måneder | Aksjeloven § 5-5 | `lov.py asl 5-5` |
| Renter på lånet i banken er en kostnad i året de er påløpt, også når de ikke er forfalt 31.12 | Regnskapsloven § 4-1 og skatteloven § 14-2 | `lov.py sktl 14-2` |
| Gjeldsrenter gir fradrag | Skatteloven § 6-40 | `lov.py sktl 6-40` |
| Renter på skatt som betales tilbake etter skatteoppgjøret, er ikke skattepliktig inntekt | Skatteloven § 5-60 | `lov.py sktl 5-60` |
| Utsatt skattefordel er en egen linje i balansen, og en endring i den føres over resultatet | Regnskapsloven § 6-2 og § 4-2 | `lov.py rskl 4-2` |
| Underskudd fremføres mot senere års inntekt | Skatteloven § 14-6 | `lov.py sktl 14-6` |
| Noten om gjelden: det som forfaller mer enn fem år fram, det som er sikret med pant, og verdien av det pantsatte | Regnskapsloven § 7-40 | `lov.py rskl 7-40` |
| Datterselskap ved bestemmende innflytelse | Regnskapsloven § 1-3 | `lov.py rskl 1-3` |
| Skattekostnad som egen linje før årsresultatet | Regnskapsloven § 6-1 | `lov.py rskl 6-1` |
| Årsregnskapet sendes inn senest én måned etter fastsetting | Regnskapsloven § 8-2 | `lov.py rskl 8-2` |
| Tre prosent av fritatt utbytte er skattepliktig, unntatt i konsern | Skatteloven § 2-38 | `lov.py sktl 2-38` |
| Utbytte er inntekt når selskapet får en ubetinget rett til det, altså når det vedtas | Skatteloven § 14-2 og regnskapsloven § 4-1 | `lov.py sktl 14-2` |
| Konsern krever mer enn 90 % | Skatteloven § 10-4 | `lov.py sktl 10-4` |
| En fordring som skal betales tilbake innen ett år, er ikke et anleggsmiddel | Regnskapsloven § 5-1 | `lov.py rskl 5-1` |
| Kreditt til en aksjonær eller aksjonærens nærstående krever dekning i fri egenkapital og betryggende sikkerhet | Aksjeloven § 8-7 og § 1-5 | `lov.py asl 8-7` |
| Hovedbok med bokførings- og kontospesifikasjon | Bokføringsloven § 5 | `lov.py bokfl 5` |
| Dokumentasjonsdato og dokumentasjonshenvisning på hver postering | Bokføringsforskriften § 3-1 | `lov.py bokff 3-1` |
| Oppbevaring av regnskapsmateriale | Bokføringsloven § 13 | `lov.py bokfl 13` |
| Gjengivelse i standardisert form (SAF-T) | Bokføringsforskriften § 7-8 | `lov.py bokff 7-8` |

```bash
python3 scripts/lov.py asl 8-1            # én paragraf
python3 scripts/lov.py --sok "utbytte" asl # søk
python3 scripts/lov.py --oppdater          # hent ny tekst før årsoppgjøret
```

Skriptet henter [Lovdatas åpne datasett](https://api.lovdata.no) (gjeldende lover og sentrale forskrifter, ajourført) til `.lovdata/`, som er gitignored, og viser når teksten sist ble endret. Det dekker lov og forskrift, ikke forarbeider, rettspraksis, Skatteetatens uttalelser eller regnskapsstandardene.

!!! note "Modellen er en tolkning"
    TLA+-modellen er Ekorns lesning av disse bestemmelsene for ett snevert tilfelle, et passivt holdingselskap. Den er ikke en formalisering av loven, og noe slikt finnes ikke. Bokføringsloven § 5 krever for eksempel også spesifikasjon av uttak til eiere, som Ekorn ikke lager som egen rapport.

## Betegnelser i transaksjonsloggen

Sporsjekken leser kolonnen «Klassifisert som» i transaksjonsloggen. `bokforing` skriver derfor en av disse betegnelsene først i cella (fri tekst kan følge etter):

| Betegnelse | Hendelse |
|---|---|
| `Lån fra aksjonær (innskudd)` / `(nedbetaling)` | Penger inn fra / ut til eier som lån |
| `Avsatt utbytte (utbetaling)` | Utbetaling av tidligere avsatt utbytte |
| `Utbytte vedtatt i året` | Utbytte vedtatt og utbetalt i året |
| `Utbytte fra datterselskap (NN %)` | Mottatt utbytte, eierandel 20 % eller mer |
| `Utbytte fra andre aksjer (NN %)` | Mottatt utbytte, eierandel under 20 % |
| `Utbytte selskapet hadde til gode` | Betaling av et utbytte som ble vedtatt og inntektsført et tidligere år |
| `Lån til datterselskap (utbetaling)` / `(nedbetaling)` | Penger ut til / inn fra en låntaker. I stedet for `datterselskap` står `tilknyttet selskap` eller `annet selskap` |
| `Renter på lån til datterselskap` | Renter låntakeren har betalt inn. Samme tre forhold som over |
| `Andre finansinntekter` | Renteinntekt fra banken |
| `Rentekostnader` | Renter belastet av banken |
| `Andre driftskostnader` | Alle andre utbetalinger |
| `Kjøp av eierpost (datterselskap)` / `(andre aksjer)` | Kjøp av aksjer |
| `Salg av eierpost (datterselskap, kostpris N)` / `(andre aksjer, kostpris N)` | Salg av aksjer |
| `Salg av eierpost (andre aksjer, kostpris N, til gode M)` | Salg der en del av salgssummen er betalt. M er det kjøperen skyldte etter betalingen |
| `Salgssum selskapet hadde til gode` | Betaling av salgssum for aksjer som ble solgt, og der salget alt er ført |
| `Lån i banken (nytt lån)` / `(betaling)` | Utbetalingen av et nedbetalingslån fra banken, og en betaling på lånet (avdrag, renter og gebyrer i ett beløp) |
| `Betalbar skatt` | Betaling av skatt |
| `Leverandørgjeld` | Betaling av fjorårets ubetalte regning |

## Frister og påminnelser

```bash
ekorn frister          # hva som står for tur nå
ekorn frister --ics    # lag frister.ics til kalenderen din
```

Kalenderfila har fristene for ti år, hver med sin dato og varsel 21, 7 og 1 dag før. En frist til Skatteetaten som faller på en lørdag, søndag eller helligdag, står på neste virkedag (skatteforvaltningsloven § 5-5, jf. domstolloven § 149). Hver frist har en fast id, så fila kan importeres på nytt uten at fristene dobles. I vinduet: «Legg til i kalenderen» under Frister.

## Rust-modellen mot TLA+

Appen kjører ikke TLC. Den har modellen som Rust-kode i `crates/core/src/modell.rs`, og brukere trenger verken Java eller TLA+. For at de to utgavene ikke skal gli fra hverandre, sammenlignes de under utvikling og i CI:

```bash
scripts/rust_mot_tla.sh          # 10 forløp à 40 hendelser
```

Rust lager tilfeldige hendelsesforløp over flere år og skriver ned tilstanden etter hvert steg. I hver tilstand prøver den også seks tilfeldige hendelser og noterer om den ville tillatt dem. TLC kjører det samme forløpet gjennom `tla/Ekorn.tla` (`tla/Rust.tla`) og krever to ting: tilstanden er den samme felt for felt, medregnet hovedboken, og Rust tillater en hendelse hvis og bare hvis modellen gjør det.

Til slutt legger skriptet inn to feil med vilje, én i en tilstand og én i en vakt, og krever at TLC fanger begge. En kontroll som ikke kan feile, sier ingenting.

