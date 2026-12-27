# Formell kontroll (TLA+) og SAF-T

Tallene i regnskapet skal ikke hvile på at veiviseren, eller den som førte for hånd, regnet riktig. Ekorn har derfor en formell modell av den [låste bokføringsmodellen](modellen.md) i [TLA+](https://lamport.azurewebsites.net/tla/tla.html). Appen har den samme modellen i Rust, og bruker den til å kontrollere hvert år.

| Kontroll | Hva den svarer på | Hvor |
|---|---|---|
| Kontroll av året | Følger *ditt* `regnskap.md` reglene, og stemmer hvert tall? | `ekorn sjekk <år>` |
| Modellsjekk | Holder reglene det de lover, for alle tenkelige forløp? | `tla/MC.tla` og oppsettene `tla/MC*.cfg` |
| Rust mot TLA+ | Er modellen i appen den samme som den formelle? | `scripts/rust_mot_tla.sh` |
| Sporsjekk | Det samme som kontrollen av året, men gjennom den formelle modellen | `scripts/tla_sjekk.py` |

Bare den første trengs for å føre et regnskap. De tre andre er for utvikling, og trenger Java. I tillegg er innsendingen og de krypterte kopiene [modellert for seg](#innsendingen-og-kopiene).

## Sporsjekk av et år

```bash
python3 scripts/tla_sjekk.py 2025
```

Skriptet regner ikke selv. Det leser `2025/regnskap.md`, gjør transaksjonsloggen om til en rekke hendelser, og lar modellsjekkeren TLC kjøre dem gjennom `tla/Ekorn.tla`. Modellen avgjør om hver hendelse er tillatt, fører en dobbelt hovedbok, og regner ut skatt, årsresultat og balanse. Deretter sammenlignes hver linje i `regnskap.md` med det modellen kom fram til.

- **Exit 0:** transaksjonsloggen er et lovlig forløp, og alle tall stemmer.
- **Exit 1:** avvik. Skriptet sier hvilken linje som er feil, eller hvilken transaksjon modellen ikke tillater og hvorfor (for eksempel en nedbetaling større enn lånet, eller utbytte uten dekning etter aksjeloven § 8-1).
- **Exit 2:** sjekken kunne ikke kjøres (mangler Java, `tla2tools.jar` eller input).

`ekorn sjekk` ser også på det som ikke er bokføring, og som skriptet ikke har: fila fra megleren, at nedskrivningene hører til eierposter i `selskap.yaml`, og oversikten over rentebegrensningen.

### Dette trenger du

- **Java** 11 eller nyere.
- **TLA+-verktøyene** (`tla2tools.jar`), lastet ned én gang til `tla/` (fila er gitignored):

    ```bash
    curl -L -o tla/tla2tools.jar https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar
    ```

- **PyYAML** for å lese `selskap.yaml`, og **lxml** eller `xmllint` for å validere SAF-T-fila.

## SAF-T Financial

[SAF-T Financial](https://www.skatteetaten.no/saf-t) er Skatteetatens standardformat for utveksling av regnskapsdata, og det regnskapssystemer eksporterer. Når året er kontrollert, skrives hovedboken modellen førte som `<år>/saf-t.xml`. `scripts/tla_sjekk.py` validerer den også mot Skatteetatens XSD (bundlet i `skjema/saf-t/`, hentet fra [Skatteetaten/saf-t](https://github.com/Skatteetaten/saf-t)).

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

Slått opp i Norsk Lovtidend 18.12.2026. `ekorn lov` viser gjeldende tekst, så endringene under vises først der når de har trådt i kraft. Tolkningen er Ekorns, ikke en regnskapsførers: få den bekreftet.

| Fra | Endring | Kilde | Følge for Ekorn |
|---|---|---|---|
| 01.01.2027 | Unntaket fra SAF-T for bokføringspliktige under 5 mill. kr i omsetning faller bort. Alle som skal ha bokførte opplysninger elektronisk tilgjengelig etter bokføringsloven § 13b, skal kunne gjengi dem i standardisert form. Det nye unntaket for lav omsetning (høyst 50 000 kr) gjelder ikke regnskapspliktige etter regnskapsloven § 1-2, altså ikke et AS | Forskrift 29.09.2026 nr. 1933, bokføringsforskriften §§ 1-2, 7-7 og 7-8 | Selskapet må kunne levere SAF-T på forespørsel. `saf-t.xml` lages hvert år, i versjon 1.40 fra regnskapsåret 2027 |
| 01.01.2027 | Salgs- og kjøpsdokumentasjon mellom bokføringspliktige skal utstedes og tas imot som elektronisk faktura (EHF/Peppol BIS 3.0), med overgangstid ut 2029. E-fakturaer oppbevares i originalformatet | Lov 19.06.2026 nr. 39, bokføringsloven §§ 10 og 13 | Et passivt holdingselskap utsteder ikke fakturaer, men mottar noen (regnskapsfører, Brønnøysund). Avklar med regnskapsfører om selskapet må ha et mottak for e-faktura. Ekorn har ikke det |
| 01.01.2030 | Bokføring skal skje i et elektronisk regnskapssystem, med mindre departementet har bestemt noe annet | Lov 19.06.2026 nr. 39, bokføringsloven §§ 3 og 7 fjerde ledd | Åpent om Ekorn, en app som fører lesbare filer etter en fast modell, oppfyller lovens definisjon av «elektronisk regnskapssystem». Det må avklares før regnskapsåret 2030 |

## Hva modellen lover

`tla/Ekorn.tla` er lesbar også uten å kunne TLA+: hver hendelse i den låste modellen er én navngitt aksjon med vilkårene sine, og hver egenskap er én navngitt formel med en forklaring over. De står samlet under «Egenskaper» nederst i fila. Dette er det de sier til sammen:

**Hovedboken**

- Balansen går opp, også midt i året. Hovedbokens prøvebalanse går i null, og hver konto stemmer med balansen og resultatet.
- Et avsluttet år er disponert fullt ut: resultatkontoene går i null.
- Ingen post er negativ. Et år avsluttes aldri med minus i banken: det er gjeld til banken, og utenfor modellen.

**Eierne**

- Utbytte har dekning i opptjent egenkapital, uten overkursen (aksjeloven § 8-1, skatteloven § 10-11), både en avsetning og et utbytte vedtatt i løpet av året.
- Oppgjør av avsatt utbytte rører ikke egenkapitalen. Et utbytte som er vedtatt og ikke betalt, er gjeld.
- Bevegelser i lån fra aksjonær rører verken resultat eller egenkapital.
- Innskutt kapital øker bare med det som er betalt inn, og er verken inntekt, annen egenkapital eller gjeld. Overkursen faller bare når den betales tilbake til aksjonærene, og aldri mer enn det et udekket tap lar være igjen.

**Lån**

- Lån fra selskap går ned bare når det betales fra kontoen, eller gjøres opp mot utbytte eller salgssum selskapet har til gode. Renter lagt til lånet er en rentekostnad like stor som økningen.
- For lån i banken er rentekostnaden nøyaktig det som ble betalt og ikke gikk til å redusere lånet, pluss endringen i påløpte renter.
- Et lån selskapet har gitt, er verken kostnad når det betales ut eller inntekt når det kommer tilbake. Renter lagt til lånet er inntekt.

**Aksjer**

- Et utbytte selskapet har til gode, er inntekt det året det ble vedtatt. En salgssum til gode oppstår bare ved et salg. Betalingen senere er ikke en ny inntekt.
- Et salg måles mot kostprisen, også når aksjene er skrevet ned.
- Aksjer står aldri over kostpris og aldri under null. En nedskrivning eller en tilbakeføring endrer egenkapitalen krone for krone, og aldri skattepliktig inntekt.
- Penger flyttet mellom banken og megleren, og kjøp av børsnoterte aksjer, er verken inntekt eller kostnad.

**Skatt**

- Betaling av skatt og leverandørgjeld er ikke en ny kostnad. Skatten som gjenstår, er aldri mer enn skatten slik den er fastsatt.
- Skatt betales ikke så lenge det står fremførbart underskudd igjen, og forutsetter positiv skattepliktig inntekt.
- Kostnader uten fradrag og renter på skatt gir ikke fradrag. Renter på skatt som er betalt tilbake, er ikke skattepliktige.
- Fjorårets skatt fastsatt til et annet beløp enn avsatt er skattekostnad, krone for krone. Skatt som ikke kreves inn, er under 100 kroner.
- Skatt til gode er penger flyttet mellom banken og Skatteetaten. Selskapet skylder ikke skatt og har skatt til gode på samme tid.
- Utsatt skattefordel er skattekostnad uten bevegelse i banken, og aldri mer enn 22 % av underskuddet til fremføring.

## Modellsjekken

Modellsjekken prøver alle hendelsesforløp innenfor små grenser: to år, noen få hendelser per år, og små beløp valgt for å treffe avrunding og tak. Med alle hendelsene i ett søk blir det for stort. Derfor er det flere oppsett, og hvert av dem sjekker alt modellen lover:

| Oppsett | Hva det prøver |
|---|---|
| `MC` | De vanlige hendelsene: lån fra eier, utbytte inn og ut, kostnader, kjøp og salg av eierposter, skatt og leverandørgjeld |
| `MCSelskapslaan` | Lån fra et annet selskap: innbetaling, nedbetaling, renter betalt og renter lagt til lånet |
| `MCMotregning` | Utbytte og salgssum til gode gjort opp mot lånet fra et annet selskap, i deler og til taket på begge sider |
| `MCBanklaan` | Lån i banken: nytt lån, betalinger, fordelingen på avdrag og renter, og påløpte renter 31.12 |
| `MCUtlaan` | Lån selskapet har gitt, på linjene for datterselskap, tilknyttet selskap og andre |
| `MCUtbytte` | Utbytte vedtatt i året og ikke betalt |
| `MCFordring` | Utbytte selskapet har til gode, og innbetalingen |
| `MCSalgssum` | Salg uten betaling og salg der en del er betalt, med gevinst og med tap |
| `MCMarked` | Børsnoterte aksjer hos en megler: overføringer, kjøp, salg, utbytte, renter, gebyr, nedskrivning og reversering |
| `MCNedskrivning` | Aksjer i andre selskaper som skrives ned og føres tilbake, sammen med salg |
| `MCKapital` | Kapitalforhøyelse med nye aksjer, med og uten overkurs, sammen med utbytte vedtatt i året |
| `MCOverkurs` | Overkurs som betales tilbake, før og etter en kapitalforhøyelse og etter et tap som binder en del av den |
| `MCSkattefordel` | Utsatt skattefordel som settes opp, ned og til null |
| `MCUtenFradrag` | Kostnader uten fradrag ved siden av kostnader med fradrag |
| `MCRenteAvSkatt` | Renter på skatt ved siden av renter banken belaster |
| `MCSkattTilGode` | Forskuddsskatt som er større enn skatten, og pengene tilbake med renter |
| `MCSkattFastsatt` | Fjorårets skatt fastsatt høyere eller lavere enn avsatt, også under grensen på 100 kroner |

De fire siste regner med en krone på 4, så beløpene er kvarte og halve kroner og avrundingen treffes begge veier. Oppsettene for det selskapet kan ha fra før, starter fra en åpningsbalanse der det alt står der.

```bash
cd tla && java -cp tla2tools.jar tlc2.TLC -config MCUtbytte.cfg MC.tla
```

Til sammen er det rundt 12 millioner tilstander. `MC` tar over en time, de fleste andre noen minutter. På GitHub går de ved siden av hverandre når modellen endres (`.github/workflows/tla.yml`).

**Endres den låste modellen i `CLAUDE.md` eller i `bokforing`-skillen, skal `tla/Ekorn.tla` og `crates/core/src/modell.rs` endres i samme PR.** En ny egenskap skal stå i alle oppsettene, og et nytt oppsett skal kjøres på GitHub. `cargo test` sier fra når en liste mangler noe (`crates/core/tests/tla_lister.rs`), uten Java.

## Hjemmel for hver regel

Hver egenskap i modellen bygger på en bestemmelse du kan slå opp i gjeldende lovtekst:

| Regel i modellen | Hjemmel | Slå opp |
|---|---|---|
| Utbytte bare innenfor opptjent egenkapital, regnet fra sist godkjente balanse | Aksjeloven § 8-1 | `ekorn lov asl 8-1` |
| Utbytte vedtas av generalforsamlingen etter styrets forslag | Aksjeloven § 8-2 | `ekorn lov asl 8-2` |
| Innbetalt overkurs kan bare deles ut etter reglene om utbytte | Aksjeloven § 3-6 | `ekorn lov asl 3-6` |
| Tilbakebetaling av innbetalt overkurs er ikke utbytte for aksjonæren, og reduserer aksjens inngangsverdi | Skatteloven § 10-11 andre ledd og § 10-35 | `ekorn lov sktl 10-35` |
| Ordinær generalforsamling innen seks måneder | Aksjeloven § 5-5 | `ekorn lov asl 5-5` |
| Renter på lånet i banken er en kostnad i året de er påløpt, også når de ikke er forfalt 31.12 | Regnskapsloven § 4-1 og skatteloven § 14-2 | `ekorn lov sktl 14-2` |
| Gjeldsrenter gir fradrag | Skatteloven § 6-40 | `ekorn lov sktl 6-40` |
| Renter på skatt som betales tilbake etter skatteoppgjøret, er ikke skattepliktig inntekt | Skatteloven § 5-60 | `ekorn lov sktl 5-60` |
| Utsatt skattefordel er en egen linje i balansen, og en endring i den føres over resultatet | Regnskapsloven § 6-2 og § 4-2 | `ekorn lov rskl 4-2` |
| Underskudd fremføres mot senere års inntekt | Skatteloven § 14-6 | `ekorn lov sktl 14-6` |
| Noten om gjelden: det som forfaller mer enn fem år fram, det som er sikret med pant, og verdien av det pantsatte | Regnskapsloven § 7-40 | `ekorn lov rskl 7-40` |
| Datterselskap ved bestemmende innflytelse | Regnskapsloven § 1-3 | `ekorn lov rskl 1-3` |
| Skattekostnad som egen linje før årsresultatet | Regnskapsloven § 6-1 | `ekorn lov rskl 6-1` |
| Årsregnskapet sendes inn senest én måned etter fastsetting | Regnskapsloven § 8-2 | `ekorn lov rskl 8-2` |
| Tre prosent av fritatt utbytte er skattepliktig, unntatt i konsern | Skatteloven § 2-38 | `ekorn lov sktl 2-38` |
| Utbytte er inntekt når selskapet får en ubetinget rett til det, altså når det vedtas | Skatteloven § 14-2 og regnskapsloven § 4-1 | `ekorn lov sktl 14-2` |
| Konsern krever mer enn 90 % | Skatteloven § 10-4 | `ekorn lov sktl 10-4` |
| En fordring som skal betales tilbake innen ett år, er ikke et anleggsmiddel | Regnskapsloven § 5-1 | `ekorn lov rskl 5-1` |
| Kreditt til en aksjonær eller aksjonærens nærstående krever dekning i fri egenkapital og betryggende sikkerhet | Aksjeloven § 8-7 og § 1-5 | `ekorn lov asl 8-7` |
| Hovedbok med bokførings- og kontospesifikasjon | Bokføringsloven § 5 | `ekorn lov bokfl 5` |
| Dokumentasjonsdato og dokumentasjonshenvisning på hver postering | Bokføringsforskriften § 3-1 | `ekorn lov bokff 3-1` |
| Oppbevaring av regnskapsmateriale | Bokføringsloven § 13 | `ekorn lov bokfl 13` |
| Gjengivelse i standardisert form (SAF-T) | Bokføringsforskriften § 7-8 | `ekorn lov bokff 7-8` |

```bash
ekorn lov asl 8-1              # én paragraf
ekorn lov --sok "utbytte" asl  # søk
```

Teksten er hentet fra [Lovdatas åpne datasett](https://api.lovdata.no), og kommandoen viser når den sist ble endret. Den dekker lov og forskrift, ikke forarbeider, rettspraksis, Skatteetatens uttalelser eller regnskapsstandardene. Skattebetalingsloven og skattebetalingsforskriften er ikke med: grensen på 100 kroner og avrundingen av skatten (§§ 10-4-1 og 10-4-4) slås opp hos Lovdata.

!!! note "Modellen er en tolkning"
    TLA+-modellen er Ekorns lesning av disse bestemmelsene for ett snevert tilfelle, et passivt holdingselskap. Den er ikke en formalisering av loven, og noe slikt finnes ikke. Bokføringsloven § 5 krever for eksempel også spesifikasjon av uttak til eiere, som Ekorn ikke lager som egen rapport.

## Betegnelser i transaksjonsloggen

Både `ekorn sjekk` og sporsjekken leser kolonnen «Klassifisert som» i transaksjonsloggen. Hver celle starter med en av betegnelsene i tabellen i [`bokforing`-skillen](https://github.com/mmichelli/Ekorn/blob/main/.claude/skills/bokforing/SKILL.md#betegnelser-i-transaksjonsloggen), og fri tekst kan følge etter.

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

## Innsendingen og kopiene

To andre deler av Ekorn må også holde når noe går galt underveis, og har hver sin modell:

- **`tla/Innsending.tla`**: hva Ekorn vet om det som er sendt, når et svar blir borte eller er uklart, når filene endres etterpå, og når året låses. Den krever blant annet at en kvittering bare finnes for det som kom fram, at det som kom fram uten kvittering alltid er merket usikkert, og at eieren aldri får to årsregnskap til signering. `crates/core/tests/innsending_modell.rs` prøver det samme på koden, mot en falsk myndighet.
- **`tla/Lager.tla`**: de krypterte kopiene hos flere lagringssteder ([planen for lageret](lager-plan.md)), når steder forsvinner, kommer til eller endrer det de har.

```bash
scripts/innsending_tla.sh
scripts/lager_tla.sh
```

Begge skriptene fjerner også hver vakt i modellen etter tur, og krever at TLC finner feilen vakta skulle hindre.
