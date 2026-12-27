---
name: bokforing
description: Bokfør et regnskapsår for et passivt holdingselskap. Leser bankeksport (CSV) og stamdata, kategoriserer hver transaksjon etter den låste modellen, og produserer <år>/regnskap.md med resultatregnskap, balanse og transaksjonslogg. Bruk når brukeren vil føre regnskapet for et år.
---

# Skill: bokforing

Fører ett regnskapsår for et passivt holdingselskap fra en bankeksport. Du produserer `<år>/regnskap.md`. Du sender ingenting.

## Input

- `selskap.yaml` (stamdata, åpningsbalanse, eierposter). Finnes bare `selskap.example.yaml`, be brukeren kopiere den til `selskap.yaml` først.
- `<år>/bankeksport.csv` med kolonnene `dato,beskrivelse,belop` (positivt = inn, negativt = ut). En ekstra kolonne `folio_id` fra en eldre Folio-import er kjent: la den stå i fila og ignorer den. Ser eksporten ellers annerledes ut, spør hvilke kolonner som er dato/beskrivelse/beløp i stedet for å gjette.
- Forrige års `<år-1>/regnskap.md` hvis det finnes. Da brukes fjorårets utgående balanse som åpningsbalanse (overstyrer `aapningsbalanse` i `selskap.yaml`), og fjorårets tall fylles inn som sammenligningstall. Står en eierpost på en annen balanselinje i fjorårets fil enn den skal stå på i år, se «Overgang» under «Datterselskap eller andre aksjer».
- **Første år i Ekorn for et eldre selskap** (fjorårets `regnskap.md` finnes ikke, men selskapet ble stiftet før regnskapsåret): fjorårets balanse per 31.12 er `aapningsbalanse` i `selskap.yaml` sammen med eierpostene til kostpris. Fjorårets resultatregnskap finnes ikke i noen fil. **Spør brukeren** om det, linje for linje, fra fjorårets innsendte årsregnskap (det finnes også i Regnskapsregisteret hos Brønnøysundregistrene). Ikke sett 0 uten at brukeren bekrefter det. Skriv tallene i sammenligningskolonnen, så `ekorn config` kan hente dem.

## Den låste modellen (gjelder hver transaksjon)

| Transaksjon | Konto |
|---|---|
| Penger inn fra eier | Lån fra aksjonær (øker gjeld). Se «Innbetaling fra eier» under |
| Utbytte mottatt fra en eierpost | Utbytte fra datterselskap eller utbytte fra andre aksjer (finansinntekt), etter eierandelen. Se «Utbytte fra eierposter» under |
| Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12 (ikke en banktransaksjon) | Finansinntekt i vedtaksåret, med kortsiktige fordringer som motpost. Se «Utbytte til gode» under |
| Penger inn fra en eierpost, bekreftet som betaling av utbytte selskapet hadde til gode, opp til fordringen | Reduserer kortsiktige fordringer. Ikke en ny inntekt. Se «Utbytte til gode» under |
| Penger ut til eier, opp til utestående avsatt utbytte | Reduserer avsatt utbytte (gjeld). Utbetalingen gjør opp en forpliktelse og rører ikke egenkapitalen. Har selskapet også utestående lån fra aksjonær, **spør** om det er utbytte eller nedbetaling, se «Utbytte eller nedbetaling» under |
| Penger ut til eier, bekreftet som nedbetaling, opp til utestående lån fra aksjonær | Reduserer lån fra aksjonær (gjeld). Rører verken resultat eller egenkapital |
| Penger ut til eier utover utestående avsatt utbytte | **Flagg og spør.** Se «Utbetaling uten avsetning» under |
| Renteinntekt fra banken (kreditrenter) | Andre finansinntekter. Fullt skattepliktig, verken fritaksmetode eller sjablon |
| Renter belastet av banken på kontoen (debetrenter) | Rentekostnader |
| Penger inn fra et annet selskap, bekreftet som lån | Andre langsiktige lån (øker gjeld). Se «Lån fra selskap» under |
| Penger ut til långiveren, bekreftet som nedbetaling, opp til utestående lån fra selskap | Reduserer andre langsiktige lån (gjeld). Rører verken resultat eller egenkapital |
| Renter på lån fra selskap, betalt fra kontoen | Rentekostnader. Er långiveren i samme konsern som selskapet: rentekostnad til foretak i samme konsern (konto 8130). Se «Lån fra selskap» under |
| Renter långiveren har lagt til lånet (ikke en banktransaksjon) | Rentekostnader, eller rentekostnad til foretak i samme konsern når långiveren er i konsernet, med andre langsiktige lån som motpost. Se «Lån fra selskap» under |
| Utbytte eller salgssum til gode hos långiveren, gjort opp mot lånet (motregning, ikke en banktransaksjon) | Reduserer fordringen og andre langsiktige lån like mye. Verken inntekt eller kostnad. Se «Lån fra selskap» under |
| Penger ut til et annet selskap, bekreftet som lån | Fordring (anleggsmiddel), ikke en kostnad. Se «Lån til selskap» under |
| Penger inn fra låntakeren, bekreftet som nedbetaling, opp til utestående lån til låntakeren | Reduserer fordringen. Ikke en inntekt |
| Renter på lån selskapet har gitt, betalt inn på kontoen | Finansinntekt, fullt skattepliktig. Se «Lån til selskap» under |
| Renter selskapet har lagt til lånet det har gitt (ikke en banktransaksjon) | Finansinntekt, med fordringen som motpost. Se «Lån til selskap» under |
| Penger inn fra banken, bekreftet som utbetalingen av et nedbetalingslån | Gjeld til kredittinstitusjoner (øker gjeld). Se «Lån i banken» under |
| Penger ut til banken, bekreftet som betaling på lånet i banken | Avdrag, renter og gebyrer i ett beløp. Fordeles ved årets slutt. Se «Lån i banken» under |
| Renter og gebyrer banken har belastet lånet i året, og renter som er påløpt 31.12 (ikke banktransaksjoner) | Rentekostnader. Resten av det som er betalt, er avdrag. Se «Lån i banken» under |
| Renter Skatteetaten har lagt på skatten: rentetillegg på restskatt som ikke er betalt innen 31. mai året etter inntektsåret, eller renter fordi skatten er økt ved en endring. Brukeren bekrefter det mot skatteoppgjøret | Renter på skatt uten fradrag: rentekostnad i regnskapet, men ikke med i fradraget i skattepliktig inntekt (skatteloven § 6-40 femte ledd bokstav b og c, slå opp med `ekorn lov sktl 6-40`). Er betalingen til Skatteetaten større enn betalbar skatt i balansen, **spør** om resten er renter etter skatteoppgjøret: da føres betalingen som to linjer, skatten mot betalbar skatt og resten som renter på skatt. Krevde Skatteetaten en annen skatt enn den i balansen, se «Skatt fastsatt til et annet beløp» under. Skatteoppgjøret er påkrevd bilag |
| Forsinkelsesrenter til Skatteetaten fordi skatten ble betalt etter forfall. Brukeren bekrefter det mot kravet fra Skatteetaten | Rentekostnader, med fradrag som andre renter av gjeld: forsinkelsesrenter er ikke blant unntakene i skatteloven § 6-40 femte ledd (slå opp med `ekorn lov sktl 6-40`). Er de betalt sammen med skatten, **spør** hvor mye de er: betalingen føres som skatten mot betalbar skatt, forsinkelsesrentene som rentekostnader, og det som er igjen som renter på skatt uten fradrag. Kravet fra Skatteetaten er påkrevd bilag |
| Renter betalt til eier (f.eks. på aksjonærlån) | **Flagg og spør.** Renter til eier forutsetter en låneavtale. Renter på lånet i banken er en del av betalingen på lånet |
| Betaling av en regning som sto som leverandørgjeld 01.01 | Reduserer leverandørgjeld (gjeld), er ikke en ny kostnad. Er betalingen større enn leverandørgjelden, **spør** om det er samme regning: da føres den som to linjer, leverandørgjelden mot gjelden og resten som andre driftskostnader i år. Se «Ubetalte regninger» under |
| Penger ut til eier for noe eieren har betalt for selskapet, med kvittering | Andre driftskostnader (utlegg). Flagg linja for regnskapsføreren. Lønn og honorar til eier er utenfor modellen |
| Penger inn for arbeid, leie eller et styreverv, også fra et selskap på lista | Utenfor modellen: ikke utbytte, og fullt skattepliktig. Flagg og stopp |
| Konsernbidrag, eller innbetalt kapital betalt tilbake fra en eierpost | Utenfor modellen: ikke utbytte (skatteloven § 10-3 andre ledd og § 10-11 andre ledd). Flagg og stopp |
| Lønn eller honorar til en person, for eksempel styrehonorar | Utenfor modellen. Flagg og stopp |
| Alle andre utbetalinger | Andre driftskostnader |
| Utbetaling eieren bekrefter ikke gir fradrag i skatten (tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bot, gave) | Andre driftskostnader uten fradrag: kostnad i regnskapet, men ikke med i fradraget i skattepliktig inntekt. Spør eieren, ikke avgjør det selv. Renter på skatt har sin egen rad |
| Kjøp av eierpost | Aksjer i datterselskap, investeringer i tilknyttet selskap eller andre aksjer (finansielt anleggsmiddel) til kostpris. Se «Datterselskap, tilknyttet selskap eller andre aksjer» under |
| En eierpost som har krysset grensen for datterselskap (kontroll, normalt over 50 % av stemmene) eller tilknyttet selskap (20 %), ved kjøp eller salg | Flagg og stopp. Aksjene skal til en annen linje i balansen, og den flyttingen er utenfor modellen. Etter et delsalg av et datterselskap eller tilknyttet selskap: spør om selskapet fortsatt er det 31.12 |
| Kjøp av andeler i et fond, eller penger flyttet til en konto hos en megler (for eksempel Nordnet) | Flagg og stopp, til fila med bevegelsene hos megleren eller forvalteren er lagt ved (raden under). Pengene hos megleren er en konto til. For andre fond enn norske aksjefond gjelder fritaksmetoden bare aksjeandelen (skatteloven § 10-20), og de er utenfor modellen |
| Børsnoterte aksjer i selskaper i Norge og andre EØS-land, og andeler i norske aksjefond, på en konto hos en megler | Modellen har reglene (`docs/modellen.md`, «Børsnoterte aksjer»): pengene hos megleren er innskudd, aksjene står til den laveste av kostpris og markedsverdi (rskl. § 5-2, og § 5-8 andre ledd for små foretak), og nedskrivning og reversering endrer ikke skattepliktig inntekt. Føres med veiviseren fra fila med bevegelsene hos megleren (`<år>/megler.csv`, `docs/megler.md`), som holder orden på beholdningen. Fører Claude selv og møter en konto hos megler: flagg og stopp, og be eieren føre året med veiviseren. Oversikten fra megleren over årets transaksjoner og oppgaven over innskudd og beholdning 31.12 er påkrevde bilag. Andeler i norske aksjefond føres som aksjene når eieren bekrefter at aksjeandelen i fondet har vært over 80 % ved inngangen til hvert år selskapet har eid dem (skatteloven § 10-20): gevinst og tap følger fritaksmetoden, og en utdeling er utbytte. Aksjer i selskaper som hører hjemme i et annet EØS-land som ikke er lavskatteland, føres som de norske (skatteloven § 2-38 annet ledd a): eieren bekrefter landet for hvert verdipapir. Andre fond, verdipapirer utenfor EØS og i lavskatteland, depotbevis, valutakonto og kreditt hos megleren, og splitt, emisjon og annet som endrer antall aksjer uten kjøp eller salg, er utenfor modellen: flagg og stopp. I innsendingen står aksjene som markedsbaserte aksjer blant omløpsmidlene og innskuddet hos megleren sammen med bankinnskuddene, nedskrivning og reversering er permanente forskjeller i skattemeldingen, og markedsverdien 31.12 teller i formuen bak aksjene (skatteloven § 4-12) |
| Kildeskatt trukket i utlandet på utbytte fra en aksje hos megleren | Skattekostnad, ut av innskuddet hos megleren. Utbyttet står med hele beløpet, og 3 % regnes av det. Kildeskatten gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20 første ledd), og er aldri større enn årets utbytte. Tilbakebetaling av for mye trukket kildeskatt er utenfor modellen: flagg og spør |
| Salg av eierpost | Kostprisen ut av balansen, differansen mot salgssummen er gevinst eller tap ved realisasjon av aksjer. Utbetalingen når et selskap er oppløst, er også oppgjør for aksjene og ikke utbytte (skatteloven § 10-37). Se «Salg av eierpost» under |
| Salg av eierpost der hele eller en del av salgssummen ikke er betalt per 31.12 | Salget føres i salgsåret, med kortsiktige fordringer som motpost for det kjøperen skylder. Se «Salgssum til gode» under |
| Penger inn fra kjøperen, bekreftet som betaling av salgssum selskapet hadde til gode, opp til fordringen | Reduserer kortsiktige fordringer. Ikke en ny gevinst. Se «Salgssum til gode» under |
| Aksjer i et annet selskap som har falt i verdi, når fallet ikke ventes å gå over (ikke en banktransaksjon) | Nedskrivning av finansielle eiendeler (finanskostnad), ned til virkelig verdi, mot linjen aksjene står på. Endrer ikke skattepliktig inntekt. Se «Nedskrivning av aksjer» under |
| Aksjer som er skrevet ned, og der grunnen til nedskrivningen er borte (ikke en banktransaksjon) | Reversering av nedskrivning av finansielle eiendeler (finansinntekt), høyst opp til kostprisen. Ikke skattepliktig inntekt |
| Salg av aksjer som er skrevet ned | Nedskrivningen på aksjene som selges, går ut ved salget, som reversering av nedskrivning: samme del av nedskrivningen som av kostprisen, og alt når resten selges. Gevinst eller tap regnes mot kostprisen, så summen er den samme som mot det aksjene sto til. Ingen av delene virker på skatten. Kan det ikke avgjøres om aksjene som selges, er de som er skrevet ned: flagg og stopp |
| Betaling av skatt til Skatteetaten | Reduserer betalbar skatt (gjeld), er ikke en kostnad |
| Forskuddsskatt til Skatteetaten som er større enn betalbar skatt i balansen. Brukeren bekrefter at det er forskuddsskatt | Betalbar skatt gjøres opp, og resten er skatt til gode (kortsiktig fordring), ikke en kostnad. Forskuddsskatten settes lik skatten ved forrige skattefastsetting, og betales 15. februar og 15. april året etter inntektsåret (skattebetalingsloven §§ 6-5 og 10-20). Føres som to linjer i loggen |
| Penger tilbake fra Skatteetaten når selskapet har skatt til gode | **Spør** hvor mye skatteoppgjøret viser som renter. Det som kommer tilbake uten rentene, reduserer skatt til gode og skal være hele beløpet selskapet har til gode: er det noe annet, har Skatteetaten fastsatt en annen skatt enn regnskapet har (se «Skatt fastsatt til et annet beløp» under). Rentene er andre finansinntekter, og ikke skattepliktig inntekt (skatteloven § 5-60, slå opp med `ekorn lov sktl 5-60`). Skatteoppgjøret er påkrevd bilag |
| Skatt til gode 31.12 | **Spør** hva skatteoppgjøret viste. Kommer ingenting tilbake, fordi beløpet er under 100 kr eller skatten ble fastsatt høyere enn avsatt, går det mot skattekostnaden (se «Skatt fastsatt til et annet beløp» under). Ellers **flagg og stopp**: skatt til gode som ikke er kommet tilbake i året, er utenfor modellen |
| Skatten for fjoråret fastsatt til et annet beløp enn det som var avsatt | **Spør** hva skatteoppgjøret viser. Forskjellen føres mot årets skattekostnad, uten å endre skattepliktig inntekt. Se «Skatt fastsatt til et annet beløp» under |
| Betalbar skatt for fjoråret som ikke kreves inn (ikke en banktransaksjon) | Reduserer betalbar skatt mot årets skattekostnad. Se «Skatt som ikke kreves inn» under |
| Utsatt skattefordel av underskudd til fremføring, som sto i balansen 01.01 (ikke en banktransaksjon) | Eieren velger ved årets slutt om den skal følge underskuddet, stå uendret eller føres ut. Endringen er skattekostnad. Se «Utsatt skattefordel» under |
| Utsatt skatt (gjeld), og utsatt skattefordel av andre forskjeller enn underskudd til fremføring | **Flagg og stopp.** Utenfor den låste modellen |

**Flagg og spør, ikke gjett**, ved: en transaksjon som ikke entydig passer en rad over, uvanlig store beløp, eller innbetalinger du ikke kan knytte til verken eier eller en eierpost. Bruk beskrivelsen i CSV-en til å avgjøre, men vær eksplisitt om hva du antok.

Utbytte og ubetalte regninger per 31.12 er de to postene som **ikke** stammer fra bankeksporten. Utbytte avsettes som gjeld i det året det gjelder, og utbetalingen året etter gjør bare opp gjelden (se steg 5 «Utbytte for året» under «Beregning»). Ubetalte regninger føres som kostnad i året de gjelder, og betalingen året etter gjør bare opp leverandørgjelden (se «Ubetalte regninger» under).

### Skatt som ikke kreves inn

Står det betalbar skatt i balansen 01.01, og den ikke er betalt fra kontoen i løpet av året, **spør** hva skatteoppgjøret for fjoråret sa. «Skatte- og avgiftskrav samt tilgodebeløp, inkludert eventuelle gebyrer og renter etter skattebetalingsloven § 11-2, § 11-4 og § 11-5, som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1 første ledd). Selskapet skylder da ikke lenger beløpet, og gjelden går ut mot skattekostnaden.

- **Betalt:** betalingen skal stå i bankeksporten som betalbar skatt. Finnes den ikke der (betalt fra en annen konto), er det utenfor modellen: flagg og spør.
- **Ingenting å betale, beløpet var under 100 kr** (bare når det som er igjen å betale etter forskuddsskatten, er under 100 kr; hele skatten kan være høyere): før beløpet som står igjen, ut av betalbar skatt (debet 2500) mot skattekostnad (kredit 8300), datert 31.12. Det er ikke en banktransaksjon, og skal ikke i transaksjonsloggen: skriv det under «Skattemessig» (se malen). Årets skattekostnad blir beregnet skatt minus beløpet, og kan bli negativ. Skattepliktig inntekt endres ikke: skattekostnaden er en permanent forskjell. Skatteoppgjøret er påkrevd bilag.
- **Skatten ble fastsatt lavere enn avsatt (men over 0), og under 100 kr er igjen å betale:** to føringer 31.12, begge debet 2500 og kredit 8300. Avsatt minus fastsatt skatt står på raden «For lite (+) / for mye (−) avsatt skatt», og det som er igjen å betale, på raden for skatt som ikke kreves inn. Har selskapet betalt inntil 100 kr for mye, kommer det ikke tilbake: da står hele resten i balansen på den første raden.
- **Skatten ble fastsatt lavere enn avsatt, og det som ble fastsatt, er betalt:** se «Skatt fastsatt til et annet beløp» under.
- **Noe annet** (Skatteetaten krevde et annet beløp som ikke passer reglene under, eller skatten ble betalt fra eierens konto): utenfor modellen. Flagg og spør, og be brukeren avklare med regnskapsfører.

Blir årets beregnede skatt mellom 1 og 99 kr, skriv en merknad om at Skatteetaten ikke krever inn krav under 100 kr, og at neste års veiviser spør om det.

### Skatt fastsatt til et annet beløp

Skatten i årsregnskapet er et anslag, og skatteoppgjøret året etter kan vise et annet beløp. Forskjellen er for lite eller for mye avsatt skatt, og føres mot skattekostnaden i året skatteoppgjøret kommer: «Ved endring av regnskapsestimat skal virkningen resultatføres i den perioden estimatet endres, med mindre resultatføringen kan utsettes i samsvar med god regnskapsskikk» (regnskapsloven § 4-2 andre ledd, slå opp med `ekorn lov rskl 4-2`). Skyldes forskjellen en feil i fjorårets regnskap og ikke et anslag, kan et lite foretak føre den over resultatet på samme måte (regnskapsloven § 4-3 tredje ledd). I skattemeldingen står den på kode 8323 (for lite avsatt) eller 8324 (for mye avsatt). Skattepliktig inntekt og underskuddet til fremføring endres ikke. **Spør** alltid hva skatteoppgjøret viser som skatt og som renter, og før bare når tallene stemmer med banken på kronen.

- **Fastsatt høyere, og betalt:** betalingen er større enn betalbar skatt i balansen. Det som står igjen i balansen, er `Betalbar skatt`. Fastsatt skatt minus avsatt skatt er `Skatt fastsatt høyere enn avsatt` (debet 8300, kredit 1920). Resten er renter Skatteetaten har lagt på, `Renter på skatt uten fradrag`, og forsinkelsesrenter hvis skatten også ble betalt etter forfall, `Rentekostnader`: kravet fra Skatteetaten viser dem, og er da også bilag. Alt skal til sammen være betalingen.
- **Fastsatt høyere mens selskapet har skatt til gode:** mindre kommer tilbake. Fastsatt skatt minus avsatt skatt går fra skatt til gode til skattekostnaden (debet 8300, kredit 1579) uten en linje i loggen, og er høyst det selskapet har til gode. Det som kommer tilbake uten rentene, er `Skatt til gode`, og rentene er `Renter på tilbakebetalt skatt`. Er økningen større enn det selskapet har til gode, går hele beløpet til gode mot skattekostnaden, og selskapet betaler resten (`Skatt fastsatt høyere` i loggen).
- **Ingenting kommer tilbake av skatt til gode:** enten er beløpet under 100 kr, eller så ble skatten fastsatt høyere enn avsatt, og er mindre enn 100 kr fra det selskapet har betalt (skattebetalingsforskriften § 10-4-1). Hele beløpet går fra skatt til gode til skattekostnaden (debet 8300, kredit 1579), datert 31.12, uten en linje i loggen.
- **Fastsatt lavere, og penger tilbake:** det som kommer tilbake uten rentene, skal være det selskapet har betalt minus den fastsatte skatten. Har selskapet skatt til gode, gjøres den opp først (`Skatt til gode`). Resten er `Skatt fastsatt lavere enn avsatt` (debet 1920, kredit 8300), og rentene er `Renter på tilbakebetalt skatt`. Står det fortsatt betalbar skatt i balansen, skal den ikke betales, og går ut mot skattekostnaden (debet 2500, kredit 8300) uten en linje i loggen.
- **Fastsatt lavere, og det som ble fastsatt, er betalt:** det som står igjen i balansen ved årets slutt, går ut mot skattekostnaden (debet 2500, kredit 8300), datert 31.12. Det er ikke en banktransaksjon, og skal ikke i transaksjonsloggen. Det selskapet har betalt, skal være den fastsatte skatten.

Skriv hele endringen på raden «For lite (+) / for mye (−) avsatt skatt for <år-1> (skatteoppgjøret)» under «Skattemessig», positiv når skatten ble fastsatt høyere. Årets skattekostnad er beregnet skatt pluss raden, og kan bli negativ. Kontrollen leser raden: det av endringen som ikke står i transaksjonsloggen, er det som går ut av betalbar skatt (`skatt_fastsatt_lavere`) når skatten ble fastsatt lavere, og ut av skatt til gode (`skatt_fastsatt_mot_til_gode`) når den ble fastsatt høyere. Skatteoppgjøret er påkrevd bilag.

**Flagg og stopp** når det ikke var avsatt skatt 01.01, når skatten ble fastsatt til 0, når en betaling som er lavere enn skatten i balansen har renter i seg, og når endringen gjelder et år lenger tilbake enn fjoråret. Da kan skattepliktig inntekt eller underskuddet til fremføring være et annet enn regnskapet har.

### Utsatt skattefordel

Bare når selskapet hadde utsatt skattefordel i balansen 01.01: fjorårets «Utsatt skattefordel», eller `aapningsbalanse.utsatt_skattefordel` i `selskap.yaml` det første året. Den er skatten selskapet sparer når underskuddet til fremføring brukes mot senere overskudd, og føres på konto 1070. Ekorn balansefører ikke en skattefordel selskapet ikke hadde fra før.

- **Spør brukeren** ved årets slutt, etter at årets skattepliktige inntekt og underskuddet til fremføring neste år er regnet ut: skal skattefordelen følge underskuddet, stå som den er, eller føres ut av balansen?
- **Følger underskuddet:** utsatt skattefordel 31.12 = 22 % av underskuddet til fremføring neste år, rundet **ned** til hele kroner.
- **Står som den er:** bare når 22 % av underskuddet til fremføring neste år er minst like mye. Er det mindre, må den ned til det.
- **Føres ut:** utsatt skattefordel 31.12 = 0. Underskuddet til fremføring står som før.
- Endringen føres mot skattekostnad (konto 8320), datert 31.12: en nedgang er en kostnad, og en økning trekker skattekostnaden ned, så den kan bli negativ (regnskapsloven § 4-2, slå opp med `ekorn lov rskl 4-2`). Den rører verken skattepliktig inntekt, betalbar skatt eller underskuddet til fremføring, og er ikke en banktransaksjon: skriv den under «Utsatt skattefordel» og «Skattemessig» (se malen), ikke i transaksjonsloggen.
- **Si til brukeren** at skattefordelen er en eiendel bare så lenge det er sannsynlig at selskapet får skattepliktig overskudd å bruke underskuddet mot, at et holdingselskap som bare har skattefritt utbytte og kostnader sjelden får det, og at regnskapsføreren bør se over vurderingen. Den teller med i egenkapitalen og dermed i dekningen for utbytte (aksjeloven § 8-1), men er ikke penger.
- **Flagg og stopp** når utsatt skattefordel 01.01 er større enn 22 % av underskuddet til fremføring 01.01, når den kommer av andre forskjeller mellom regnskapet og skatten, og når balansen har utsatt skatt (gjeld).

### Innbetaling fra eier

Penger inn fra eier føres som lån fra aksjonær når eieren bekrefter at det er et lån. Sier ikke teksten både lån og hvem eieren er, spør om det er lån eller egenkapital, og om lånet kan kreves tilbake innen ett år (da er det kortsiktig gjeld, rskl. § 6-2). Låneavtalen er bilaget (bokføringsloven § 10). Tyder beskrivelsen på en **kapitalforhøyelse** eller en **tilleggsinnbetaling** (for eksempel «kapitalforhøyelse», «aksjeinnskudd», «emisjon», «tilskudd»), skal du flagge og spørre i stedet. En kapitalforhøyelse krever vedtak i generalforsamlingen og registrering i Foretaksregisteret (aksjeloven kapittel 10) og endrer aksjekapitalen, ikke gjelden.

**Aksjeinnskudd ved en kapitalforhøyelse** føres bare når forhøyelsen står i `selskap.yaml` under `kapitalendringer` (type `nye_aksjer`, datoene den ble vedtatt og registrert, økningen i aksjekapitalen, overkursen og de nye aksjene til hver aksjonær), er registrert i Foretaksregisteret i året, og hele beløpet er betalt inn på kontoen før registreringen (aksjeloven §§ 10-9 og 10-10). Hver innbetaling er én linje i transaksjonsloggen, klassifisert som `Kapitalforhøyelse (aksjekapital <kroner>, overkurs <kroner>)`: de to beløpene er til sammen innbetalingen, og summen over året er forhøyelsen i `selskap.yaml`. Aksjekapitalen og overkursfondet øker, og det er verken inntekt eller annen egenkapital. Et utbytte vedtatt senere i året skal også gi dekning for den nye aksjekapitalen (aksjeloven § 8-1 første ledd): det som var igjen å dele ut i sist godkjente årsregnskap, går ned med økningen i aksjekapitalen. Protokollen fra generalforsamlingen og bekreftelsen fra Foretaksregisteret er bilaget. Alt annet er utenfor den låste modellen, og brukeren må avklare med regnskapsfører: en forhøyelse som ikke er registrert i året, nye aksjonærer, høyere pålydende, innskudd i annet enn penger, konvertering av gjeld og tilleggsinnbetaling uten nye aksjer. `ekorn config` tar forhøyelsen med i tallgrunnlaget (`kapitalforhoyelse`), så aksjonærregisteroppgaven viser de nye aksjene i postene 9 og 23 og fordeler et utbytte etter aksjene den dagen det ble vedtatt. Er selskapet stiftet samme år som kapitalen forhøyes, lager Ekorn ikke filene til myndighetene.

### Utbytte eller nedbetaling

Har selskapet både utestående avsatt utbytte og utestående lån fra aksjonær, kan en utbetaling til eier være begge deler. **Ikke la avsetningen dekke den først automatisk.** Spør brukeren, selv om beskrivelsen peker én vei, og si hva beskrivelsen tydet på. Utbytte er skattepliktig for eieren og går i aksjonærregisteroppgaven, mens en nedbetaling av lån ikke gjør det, så en feil gjetning her slår ut hos eieren og ikke bare i selskapets regnskap. En utbetaling kan også deles mellom de to; før da hver del etter sin rad.

### Utbetaling uten avsetning

Går det penger til eier uten at det står en avsetning fra i fjor å dekke dem med, skal du **stoppe og spørre**, ikke føre det som utbytte. Det er fem mulige svar, og bare brukeren vet hvilket som gjelder:

1. **Nedbetaling av lån fra aksjonær**, opp til utestående lån (inngående lån + årets innskudd − det som allerede er nedbetalt). Reduserer `laan_fra_aksjonaer` og rører ikke egenkapitalen. Er utbetalingen større enn utestående lån, er resten ikke en nedbetaling: spør om resten på nytt.
2. **Utbytte vedtatt i løpet av året** på grunnlag av sist godkjente årsregnskap (aksjeloven § 8-2 andre ledd). Da føres beløpet som `utbytte_utbetalt` og reduserer egenkapitalen i utbetalingsåret. Krev at brukeren bekrefter at det finnes et vedtak datert senest på betalingsdagen. **Ekorn lager ikke det bilaget:** protokollen for dette året skrives våren etter og kan ikke tilbakedatere et vedtak. Mangler bilaget, si det rett ut i stedet for å produsere et. **Krev dekning i sist godkjente balanse:** utdelingsgrunnlaget er balansen i sist godkjente årsregnskap, ikke årets (aksjeloven § 8-1). Opptjent egenkapital (`annen_egenkapital`, uten overkursen) i fjorårets balanse per 31.12, minus andre utdelinger som allerede er vedtatt i år på grunnlag av samme balanse, må dekke beløpet. Årets resultat teller ikke med. Dekker den ikke, **stopp**: utdelingen kan være ulovlig (aksjeloven § 3-7), med mindre den bygger på en godkjent mellombalanse (§ 8-2 a). Be brukeren avklare med regnskapsfører.
3. **Lån til aksjonær.** Da er det en fordring, ikke en utdeling. Utenfor den låste modellen: flagg og be brukeren avklare med regnskapsfører.
4. **Tilbakebetaling av innbetalt overkurs.** Føres bare når generalforsamlingen vedtok tilbakebetalingen i året og vedtaket står i `selskap.yaml` under `kapitalendringer` (type `overkurs_tilbakebetalt`, datoen det ble vedtatt og beløpet i alt). Banklinjen klassifiseres som `Tilbakebetaling av innbetalt overkurs`, og reduserer `overkursfond`. Den rører verken resultatet eller `annen_egenkapital`, og er ikke utbytte for aksjonæren (skatteloven § 10-11 andre ledd): det de har betalt for aksjene, går ned like mye (§ 10-35). Selskapsrettslig er det en utdeling etter reglene om utbytte (aksjeloven §§ 3-6 og 8-1). **Krev** at utbetalingen er datert på eller etter vedtaket (§ 8-2), at summen av utbetalingene er det som ble vedtatt, og at beløpet har dekning: høyst overkursen i sist godkjente balanse, minus et udekket tap der, og høyst det aksjonærene har betalt inn (`innbetalt_overkurs` pluss overkursen i kapitalforhøyelsene, minus det som er betalt tilbake før). Protokollen fra generalforsamlingen er bilaget. Flagg og stopp når tilbakebetalingen er vedtatt ett år og betalt et annet, når aksjekapitalen er forhøyet samme år, når selskapet ble stiftet samme år, og når året ville sluttet med et udekket tap større enn overkursen som står igjen. `ekorn config` tar tilbakebetalingen med i tallgrunnlaget (`overkurs_tilbakebetalt`), så aksjonærregisteroppgaven viser den i postene 6, 13 og 28, fordelt likt per aksje. Gikk utbetalingene ut på ulike dager, lager `ekorn config` ikke tallgrunnlaget, og en regnskapsfører må sende inn.
5. **Annen tilbakebetaling av innbetalt kapital,** for eksempel en nedsetting av aksjekapitalen (aksjeloven kapittel 12). Utenfor modellen. Flagg.

Dette er den vanligste situasjonen det året et selskap går over fra utbetalingsmodellen (Ekorn ≤ 0.6.0) til avsetningsmodellen, siden det ikke finnes noen inngående avsetning å dekke utbetalingen med.

### Datterselskap, tilknyttet selskap eller andre aksjer

Hver eierpost i `selskap.yaml` står på én av tre balanselinjer (rskl. § 6-2 A III nr. 1, 4 og 6), og skillet er **kontroll** og **betydelig innflytelse**, ikke skattens 90 %-grense. Et selskap er datterselskap når holdingselskapet har bestemmende innflytelse over det, og det har det alltid med flertallet av stemmene eller rett til å velge eller avsette flertallet av styret (regnskapsloven § 1-3, aksjeloven § 1-3 andre ledd).

- Har eierposten `datterselskap: true` eller `false`, bruk det. Feltet er valgfritt og overstyrer eierandelen, for tilfeller der stemmeandelen avviker fra eierandelen eller kontrollen følger av avtale.
- Ellers: `eierandel_prosent` over 50 gir `aksjer_i_datterselskap`.
- Er det ikke datterselskap, er det **tilknyttet selskap** ved betydelig innflytelse. Den «skal normalt anses å foreligge når den regnskapspliktige eier så mange aksjer eller andeler at de representerer minst 20 prosent av stemmene i foretaket» (rskl. § 1-4). `eierandel_prosent` på 20 eller mer gir `investeringer_i_tilknyttet_selskap` (konto 1330, linjen «Investeringer i tilknyttet selskap»), under 20 gir `andre_aksjer`.
- **Flagg og spør** når linjen ikke kan avgjøres: eierandel på nøyaktig 50 % uten `datterselskap`, manglende `eierandel_prosent`, eller flere aksjeklasser med ulik stemmerett. Spør om selskapet har flertallet av stemmene eller rett til å velge flertallet av styret, og be brukeren sette `datterselskap` og `eierandel_prosent` på eierposten. Tyder noe på at innflytelsen avviker fra stemmeandelen (avtale, styreplass), flagg det også: «normalt» i § 1-4 er en presumsjon, ikke en regel.

I årsregnskapet til Brønnøysund (`config.yaml`, som `ekorn config` skriver) finnes ingen egen linje for tilknyttet selskap: anleggsmidlene er bare `aksjer_i_datterselskap`, `andre_aksjer` og `langsiktige_fordringer`, og ukjente felt avvises. Investeringer i tilknyttet selskap føres derfor under `andre_aksjer` der, og med egen kode 1332 i næringsspesifikasjonen (`naeringsspesifikasjon.poster`, som `ekorn config` skriver).

Linjen styrer mer enn plasseringen: Ekorn oppgir selskapet som morselskap i årsregnskapet når `aksjer_i_datterselskap` er over 0. Et heleid datterselskap under `andre_aksjer` rapporterer derfor holdingselskapet som «ikke morselskap».

**Overgang fra Ekorn 1.4.x og eldre:** da sto tilknyttede selskap under `andre_aksjer`. Står en eierpost på 20 % eller mer (uten kontroll) under «Andre aksjer» i fjorårets `regnskap.md`, flytt kostprisen fra `selskap.yaml` til «Investeringer i tilknyttet selskap», både i åpningsbalansen og i sammenligningskolonnen (rskl. § 6-6 første ledd). Summen eiendeler endres ikke. Er kostprisen høyere enn andre aksjer i fjoråret, flagg og spør. Skriv flyttingen under Merknader, og ikke endre fjorårets `regnskap.md`. Veiviseren gjør dette selv.

**Overgang fra Ekorn 1.0.0 og eldre:** da sto alle eierposter under `andre_aksjer`. Er en eierpost datterselskap etter reglene over, og står den under «Andre aksjer» i fjorårets `regnskap.md`, skal du omklassifisere fjorårets beløp til «Aksjer i datterselskap» i sammenligningskolonnen. Da er linjene sammenlignbare (rskl. § 6-6). Summen eiendeler endres ikke. Skriv omklassifiseringen under Merknader, og ikke endre fjorårets `regnskap.md`.

### Utbytte fra eierposter

Utbyttet føres på én av to linjer, etter eierposten det kom fra:

- **Eierandel 20 % eller mer** (datterselskap eller tilknyttet selskap, rskl. §§ 1-3 og 1-4): `utbytte_fra_datterselskap`. I årsregnskapet heter linjen «Inntekt på investering i datterselskap og tilknyttet selskap».
- **Eierandel under 20 %:** `utbytte_fra_andre_aksjer`. I årsregnskapet heter linjen «Inntekt på andre investeringer».

Knytt hver utbyttebetaling til en eierpost ut fra beskrivelsen i bankeksporten. Kan den ikke knyttes entydig, eller tyder noe på at innflytelsen avviker fra eierandelen (for eksempel en avtale), flagg og spør. Skatten er den samme for begge linjene, se «Skattekostnad» under.

Merk at feltnavnet `utbytte_fra_datterselskap` også dekker tilknyttet selskap, slik linjen i årsregnskapet gjør. Balanselinjen skiller i tillegg datterselskap fra tilknyttet selskap (se «Datterselskap, tilknyttet selskap eller andre aksjer»). En eierpost på 30 % står derfor under `investeringer_i_tilknyttet_selskap` i balansen, og utbyttet derfra står som `utbytte_fra_datterselskap`. Det er riktig.

**Overgang fra Ekorn 1.1.0 og eldre:** da sto alt utbytte som utbytte fra datterselskap. Står utbytte fra en eierpost under 20 % på den linjen i fjorårets `regnskap.md`, skal du omklassifisere fjorårets beløp til «Utbytte fra andre aksjer» i sammenligningskolonnen. Årsresultatet endres ikke. Skriv omklassifiseringen under Merknader, og ikke endre fjorårets `regnskap.md`.

### Utbytte til gode

Et utbytte er inntekt for selskapet det året generalforsamlingen i selskapet som deler ut, vedtok det, også når pengene kommer året etter: «Fordeler som innvinnes ved overføring fra andre, tas til inntekt når skattyteren får en ubetinget rett til ytelsen» (skatteloven § 14-2 første ledd), og inntekt resultatføres når den er opptjent (regnskapsloven § 4-1).

**Spør alltid** om et selskap dere eier aksjer i, vedtok et utbytte i året som ikke var kommet inn på kontoen 31.12. Det står ikke i bankeksporten.

- Utbyttet føres som finansinntekt på samme linje og med samme skatt som et mottatt utbytte (se «Utbytte fra eierposter» og «Skattekostnad»), med **kortsiktige fordringer** som motpost.
- `regnskap.md` får seksjonen `## Fordringer` med radene `Utbytte til gode 01.01`, én rad per eierpost `Vedtatt og ikke betalt 31.12: <selskap> (eierandel <x> %)`, `Betalt inn i året` og `**Utbytte til gode 31.12**`. Den siste er lik «Kortsiktige fordringer» i balansen. Eierandelen må stå i raden: kontrollen leser den derfra.
- Protokollen fra generalforsamlingen i selskapet som delte ut, er påkrevd bilag.
- Når pengene kommer, klassifiseres banklinjen som `Utbytte selskapet hadde til gode`. Den reduserer fordringen og er ikke en ny inntekt. Står det et utbytte til gode, **spør** om en innbetaling fra eierposten er den betalingen eller et nytt utbytte, også når teksten bare sier utbytte.
- Det første året i Ekorn står utbyttet selskapet hadde til gode 01.01 som `utbytte_til_gode` under `aapningsbalanse` i `selskap.yaml`.

**Flagg og stopp:** en innbetaling som er større enn fordringen, et utbytte til gode som aldri blir betalt (tap på fordringen), et utbytte til gode fra et selskap med eierandel over 90 % i et år der aksjer i et datterselskap er solgt (fullt fritak avhenger av eierandelen 31.12), et utbytte til gode på børsnoterte aksjer hos megler, og andre fordringer enn dem modellen har regler for (utbytte til gode, salgssum til gode og lån til andre selskaper). De er utenfor modellen.

For et datterselskap finnes det en regnskapsmessig adgang til å inntektsføre utbyttet i datterselskapets regnskapsår, før vedtaket. Den bruker ikke Ekorn: utbyttet føres det året det vedtas.

### Ubetalte regninger

Bankeksporten viser bare det som er betalt. En kostnad som gjelder regnskapsåret, men som betales etter 31.12 (for eksempel en faktura fra regnskapsfører eller et gebyr fakturert i desember), skal likevel med i årets regnskap.

- **Spør brukeren** om selskapet har ubetalte regninger per 31.12 som gjelder regnskapsåret: leverandør, fakturadato og beløp. Fakturaen er bilaget.
- Før hver slik regning som andre driftskostnader i året, med `leverandoergjeld` som motpost. Bankinnskuddet påvirkes ikke.
- **Året etter:** står det leverandørgjeld 01.01 (i fjorårets `regnskap.md`, eller i `aapningsbalanse` det første året i Ekorn), skal betalingen i bankeksporten redusere leverandørgjelden og ikke føres som ny kostnad. Knytt betalingen til regningen ut fra beskrivelse og beløp. Avviker beløpet, eller kan betalingen ikke knyttes entydig, flagg og spør.
- Forskuddsbetalte kostnader og andre periodiseringer er utenfor modellen. Flagg dem.

### Lån i banken

Et holdingselskap kan ha et nedbetalingslån i en bank, for eksempel til å kjøpe aksjene. Lånet føres som `gjeld_til_kredittinstitusjoner` (konto 2220). Restgjelden ved inngangen til det første året i Ekorn er `aapningsbalanse.gjeld_til_kredittinstitusjoner`, og rentene som var påløpt og ikke forfalt 01.01, er `aapningsbalanse.paaloepte_renter`.

- **Spør brukeren** om hver banklinje til eller fra banken som kan gjelde lånet: utbetalingen av et nytt lån, eller en betaling på lånet (terminbeløp, ekstra avdrag eller innfrielse). Beskrivelsen alene avgjør det ikke. Låneavtalen med nedbetalingsplanen er påkrevd bilag.
- **En betaling på lånet er avdrag, renter og gebyrer i ett beløp,** og bankeksporten viser ikke fordelingen. Skriv linjene i loggen som `Lån i banken (betaling)`, og fordel dem én gang ved årets slutt: spør etter årsoppgaven fra banken, før rentene og gebyrene banken har belastet lånet i året som rentekostnader, og resten av det som er betalt, som avdrag. Har banken belastet mer enn det er betalt (et etableringsgebyr som er trukket fra utbetalingen, renter i en avdragsfri periode), øker lånet. Kontroller at restgjelden 31.12 stemmer med årsoppgaven. Årsoppgaven er påkrevd bilag.
- **Renter som er påløpt og ikke forfalt 31.12** står i årsoppgaven. De er en kostnad i året (regnskapsloven § 4-1 og skatteloven § 14-2, slå opp med `ekorn lov sktl 14-2`) og står som `paaloepte_renter` (konto 2950, kortsiktig gjeld). Det som sto påløpt 01.01, går ut samtidig.
- Rentene gir fradrag (skatteloven § 6-40). Grensen på 5 millioner kroner i netto rentekostnader gjelder også her (skatteloven § 6-41). Flagg og stopp.
- **Spør etter tallene til noten om gjelden** (regnskapsloven § 7-40): hvor mye av restgjelden som forfaller mer enn fem år etter 31.12, hvor mye som er sikret med pant i selskapets eiendeler, og hva de pantsatte eiendelene står til i balansen.
- **Flagg og stopp** når hele lånet skal betales tilbake innen ett år, når det er en kassekreditt eller et byggelån, når lånet er innfridd, økt eller flyttet til en annen bank uten at pengene gikk over kontoen, når det er i en annen valuta, har en rentebytteavtale, eller noen har stilt garanti mot betaling. Det samme gjelder en konto som står i minus 31.12.

### Lån fra selskap

Et holdingselskap kan ha lånt penger av et annet selskap, for eksempel til å kjøpe aksjene. Lånet føres som `andre_langsiktige_laan` (konto 2290), og långiveren står i `selskap.yaml` under `laangivere` (selskap og org.nr.). Lånet ved inngangen til det første året i Ekorn er `aapningsbalanse.andre_langsiktige_laan`.

- **Spør brukeren** om hver banklinje til eller fra långiveren: nytt lån, nedbetaling eller renter. Beskrivelsen alene avgjør det ikke. Låneavtalen er påkrevd bilag.
- **Renter som legges til lånet** i stedet for å betales, står ikke i bankeksporten. Spør etter oppgaven fra långiveren over renter og saldo 31.12, før rentene som rentekostnader med lånet som motpost, og kontroller at saldoen 31.12 stemmer med oppgaven. Oppgaven er påkrevd bilag.
- Rentene gir fradrag og øker underskuddet til fremføring. Er netto rentekostnader (rentekostnader minus renteinntekter) over 5 millioner kroner i året, kan fradraget avskjæres (skatteloven § 6-41, slå opp med `ekorn lov sktl 6-41`). Flagg og stopp.
- **Motregning.** Har långiveren vedtatt et utbytte til selskapet, eller kjøpt aksjer av selskapet, og er kravet gjort opp mot lånet i stedet for å bli betalt, står verken inntekten eller nedbetalingen i bankeksporten. Før først utbyttet eller salget som noe selskapet har til gode («Fordringer»), og før deretter motregningen: fordringen og lånet går ned like mye, og ingenting er ny inntekt. Aldri mer enn det som står til gode, og aldri mer enn lånet med årets renter. Spør brukeren om beløpet, og om det er långiveren selv som skylder pengene. Avtalen eller erklæringen om motregning er påkrevd bilag, og saldoen i oppgaven fra långiveren skal være etter motregningen.
- **Flagg og stopp** når lånet er gjort opp helt eller delvis på en annen måte uten at pengene gikk over kontoen: ettergivelse, omgjøring til aksjer, eller motregning mot noe annet enn utbytte eller salgssum selskapet har til gode.
- **Spør brukeren til slutt i året** når lånet skal betales tilbake. Skal hele lånet betales tilbake innen ett år etter 31.12, eller kan långiveren kreve det tilbake når som helst, er det kortsiktig gjeld: raden i balansen heter da `Lån fra selskap (kortsiktig)` og står under kortsiktig gjeld, etter avsatt utbytte, i stedet for `Andre langsiktige lån`. Et lån med avdrag står som langsiktig i sin helhet (regnskapsloven § 5-13 tredje ledd, slå opp med `ekorn lov rskl 5-13`). Kontoen er 2290 uansett: det er bare plassen i balansen og i innsendingen (annen kortsiktig gjeld) som endres.
- **Fjorårets tall står der fjorårets regnskap hadde lånet** (regnskapsloven § 6-6). Det året lånet skifter plass, har balansen begge radene: årets tall på den ene og fjorårets på den andre, med 0 i den andre kolonnen. Det samme gjelder `Lån fra aksjonær` og `Lån fra aksjonær (kortsiktig)`.
- **Långiver i samme konsern.** Er långiveren et datterselskap (en eierpost med samme navn og over 50 % eierandel), eller står den med `samme_konsern: true` under `laangivere` i `selskap.yaml` (et søsterselskap eller et morselskap), er rentene **rentekostnad til foretak i samme konsern** (konto 8130, regnskapsloven § 6-1, slå opp med `ekorn lov rskl 6-1`). Raden i resultatet heter `Rentekostnad til foretak i samme konsern` og står foran `Rentekostnader`, seksjonen heter `## Lån fra selskap i samme konsern`, og banklinjene med renter får betegnelsen `Renter på lån fra selskap i samme konsern`. `ekorn sjekk` leser forholdet fra overskriften og betegnelsen. Lånet står på konto 2290 som ellers, med koden for gjeld til selskap i samme konsern i SAF-T-fila og næringsspesifikasjonen (2260, eller 2920 når det er kortsiktig). Noten om lånet skal si hvor mye av gjelden som gjelder foretak i samme konsern og tilknyttet selskap (§ 7-36 femte ledd). Fradraget i skatten er det samme som for andre renter.
- **Selskap i konsern.** Et selskap som ved utgangen av året før var med i et konsernregnskap, eller kunne ha vært det, er selskap i konsern (skatteloven § 6-41 femte ledd, slå opp med `ekorn lov sktl 6-41`). Et datterselskap selskapet eide ved inngangen til året er nok, og det er også en aksjonær som er et selskap med over halvparten av aksjene. Da skal skattemeldingen ha opplysninger om rentene i den norske delen av konsernet, også når rentene er små. Spør brukeren hvem i konsernet som gir oversikten over netto rentekostnader: et annet selskap (navn og organisasjonsnummer), eller selskapet selv (da trengs netto rentekostnader for hvert av de andre norske selskapene i konsernet). Skriv svaret under `## Rentebegrensning` i `regnskap.md`. Er netto rentekostnader i den norske delen av konsernet over 25 millioner kroner til sammen (fjerde ledd), flagg og stopp: da må skattemeldingen ha hele beregningen, og den lager ikke Ekorn. Svar aldri på brukerens vegne, og gjett ikke de andre selskapenes tall.
- **Flagg og spør** når bare noen av långiverne er i konsernet, eller når aksjene i et datterselskap som er långiver, er solgt i året. Lånene fra flere selskaper føres samlet, og forholdet 31.12 avgjør: før da alt som andre rentekostnader, og si fra om at fordelingen må avklares med regnskapsføreren.
- **Flagg og spør** når lånet er i en annen valuta, eller har andre vilkår enn rente og nedbetaling. Det er utenfor modellen.

### Lån til selskap

Et holdingselskap kan ha lånt penger til et annet selskap, typisk et datterselskap. Lånet er en fordring og ikke en kostnad, og låntakeren står i `selskap.yaml` under `laantakere` (selskap og org.nr.). Forholdet til låntakeren avgjør linjen i balansen, og følger eierposten med samme navn:

| Låntakeren er | Linje i balansen | Konto | Renteinntekten |
|---|---|---|---|
| Datterselskap | Lån til foretak i samme konsern | 1320 | Renteinntekt fra foretak i samme konsern (8030) |
| Tilknyttet selskap | Lån til tilknyttet selskap | 1340 | Andre finansinntekter (8050) |
| Annet selskap | Andre langsiktige fordringer | 1390 | Andre finansinntekter (8050) |

- **Spør brukeren** om hver banklinje til eller fra låntakeren: nytt lån, nedbetaling, renter, eller avdrag og renter i samme betaling. Beskrivelsen alene avgjør det ikke. Låneavtalen er påkrevd bilag.
- **Renter som legges til lånet** i stedet for å betales, står ikke i bankeksporten. Spør etter renteberegningen for året, før rentene som finansinntekt med fordringen som motpost, og kontroller at saldoen 31.12 stemmer med det låntakeren skylder. Renteberegningen er påkrevd bilag.
- Rentene er skattepliktige fullt ut (22 %), og teller som renteinntekt når netto rentekostnader måles mot grensen på 5 millioner kroner.
- **Er det ikke renter på lånet i året, flagg det.** Mellom selskaper med samme eiere, eller når selskapet eier aksjer i låntakeren, kan Skatteetaten fastsette inntekten ved skjønn (skatteloven § 13-1, slå opp med `ekorn lov sktl 13-1`). Be brukeren avklare renten med regnskapsfører.
- Det første året i Ekorn står lånene selskapet hadde gitt 01.01 under `aapningsbalanse` i `selskap.yaml`: `laan_til_foretak_i_samme_konsern`, `laan_til_tilknyttet_selskap` og `andre_langsiktige_fordringer`.

**Flagg og stopp:**

- En del av lånet skal betales tilbake innen ett år etter 31.12. Den delen kan ikke stå som anleggsmiddel (regnskapsloven § 5-1), og kortsiktige lån til andre er utenfor modellen.
- Låntakeren er en aksjonær, eller et selskap en aksjonær eller aksjonærens nære familie har bestemmende innflytelse over, og er ikke et datterselskap (for eksempel et søsterselskap). Kreditten kan bare gis innenfor fri egenkapital og mot betryggende sikkerhet (aksjeloven § 8-7, og § 1-5 om nærstående). Slå opp med `ekorn lov asl 8-7`.
- Det er usikkert om låntakeren kan betale tilbake (nedskrivning, regnskapsloven § 5-3).
- Lånet er gjort opp helt eller delvis uten at pengene gikk over kontoen: motregning, ettergivelse eller omgjøring til aksjer.
- Selskapet har 25 millioner kroner eller mer til gode på lånene 31.12, eller utlån, nedbetalinger og renter i året er 10 millioner kroner eller mer til sammen. Er låntakeren et selskap selskapet eier eller kontrollerer minst 50 prosent av, skal det leveres melding om kontrollerte transaksjoner (skatteforvaltningsloven § 8-11, slå opp med `ekorn lov sktfvl 8-11`; grensene står i skatteforvaltningsforskriften § 8-11-1). Den er utenfor modellen.
- En nedbetaling som er større enn lånet, og et lån til et selskap det er kjøpt eller solgt aksjer i samme år (linjen i balansen ville byttet).

### Salg av eierpost

Eierposten står til kostpris. Ved salg fjernes kostprisen fra balanselinjen posten står på (`aksjer_i_datterselskap`, `investeringer_i_tilknyttet_selskap` eller `andre_aksjer`), og salgssummen kommer inn på bankkontoen. Differansen er et regnskapsmessig resultat:

- `gevinst_ved_realisasjon_av_aksjer` = salgssum − kostpris, når positiv
- `tap_ved_realisasjon_av_aksjer` = kostpris − salgssum, når positiv

Uten denne linjen går ikke balansen opp når salgssummen avviker fra kostprisen.

### Nedskrivning av aksjer

Aksjer i andre selskaper er anleggsmidler og står til kostpris: «Anleggsmidler skal vurderes til anskaffelseskost» (regnskapsloven § 5-3 første ledd). Tredje ledd sier når de skal ned og opp igjen: «Anleggsmidler skal nedskrives til virkelig verdi ved verdifall som forventes ikke å være forbigående. Nedskrivningen skal reverseres i den utstrekning grunnlaget for nedskrivningen ikke lenger er til stede.» Hent teksten med `ekorn lov rskl 5-3` før du viser til den.

**Spør alltid**, når selskapet eier aksjer i andre selskaper 31.12, om de er verdt minst det de står til. Du avgjør ikke verdien: eieren oppgir den, og grunnlaget (selskapets siste årsregnskap, en emisjonskurs eller en verdivurdering) er påkrevd bilag (bokføringsloven § 11). Vet ikke eieren hva aksjene er verdt, **flagg og stopp**.

- En nedskrivning føres som `nedskrivning_av_finansielle_eiendeler` (finanskostnad) mot linjen aksjene står på. Linjen viser kostprisen minus det som er skrevet ned.
- Er aksjer som er skrevet ned, verdt mer igjen, føres forskjellen tilbake som `reversering_av_nedskrivning` (finansinntekt), aldri til mer enn kostprisen. Aksjer som står til kostpris, skrives aldri opp.
- Verken nedskrivningen eller tilbakeføringen endrer skattepliktig inntekt: verdiendringen er ikke realisert, og gevinst og tap på aksjene er utenfor skatten etter fritaksmetoden (skatteloven § 2-38). Under `## Skattemessig` står raden `Nedskrivning (−) / tilbakeføring (+) av aksjer, uten virkning for skatten`.
- Ingen av delene er en banklinje. `regnskap.md` får seksjonen `## Nedskrivning av aksjer` med én rad per selskap, `| <selskap> (<andre aksjer, datterselskap eller tilknyttet selskap>) | Nedskrevet 01.01 | Nedskrevet i året | Ført tilbake i året | Gått ut ved salg | Nedskrevet 31.12 |`, og en rad `**Sum**`. Kontrollen leser årets hendelser og nedskrivningen 01.01 derfra, og neste år starter fra siste kolonne.
- Var aksjene skrevet ned før det første året i Ekorn, står beløpet på eierposten i `selskap.yaml` (`nedskrevet: <kroner>`, sammen med kostprisen). Det første året har raden da beløpet i «Nedskrevet 01.01», og åpningsbalansen viser kostprisen minus nedskrivningen. Har regnskapet ingen fjorårstall, holder kontrollen «Nedskrevet 01.01» opp mot `selskap.yaml`.
- Selges aksjer som er skrevet ned, går nedskrivningen på dem ut ved salget: samme del av nedskrivningen som av kostprisen, og alt når resten selges. Beløpet står i kolonnen «Gått ut ved salg» og føres som `reversering_av_nedskrivning`, og gevinsten eller tapet regnes mot kostprisen. Kontrollen legger tilbakeføringen rett før salget, og godtar ikke at aksjer som er solgt, fortsatt står som skrevet ned.

**Flagg og stopp** når aksjer selges fra en linje i balansen der aksjer er skrevet ned og det ikke kan avgjøres hvilke aksjer som er solgt (teksten navngir ikke selskapet, og flere eierposter på linjen passer), når aksjer som er skrevet ned, bytter linje i balansen, og når aksjene i selskapet som skal skrives ned, står som flere eierposter i `selskap.yaml` (nedskrivningen følges fra år til år på navnet).

### Salgssum til gode

Aksjene er realisert når eiendomsretten går over til kjøperen: «Realisasjon omfatter overføring av eiendomsrett mot vederlag» (skatteloven § 9-2 første ledd), og inntekt resultatføres når den er opptjent (regnskapsloven § 4-1). Salget føres derfor det året aksjene ble solgt, også når kjøperen betaler senere.

**Spør alltid**, når aksjer er solgt, om hele salgssummen var betalt 31.12. Et salg der ingenting er betalt, står ikke i bankeksporten.

- Kostprisen går ut av balanselinjen, og gevinsten eller tapet regnes mot **hele** salgssummen. Det kjøperen skylder 31.12, føres som **kortsiktige fordringer** (konto 1575 i hovedboken, samme linje i balansen som utbytte til gode).
- Er en del betalt i året, klassifiseres banklinjen som `Salg av eierpost (<slag>, kostpris N, til gode M)`, der M er det kjøperen skyldte etter betalingen.
- Er ingenting betalt, er salget ikke en banklinje. `regnskap.md` får raden `Solgt og ikke betalt 31.12: <selskap> (<slag>, kostpris N)` under `## Fordringer`, med salgssummen. Slaget og kostprisen må stå i raden: kontrollen leser dem derfra. Salgsavtalen er påkrevd bilag.
- `## Fordringer` har også radene `Salgssum til gode 01.01`, `Til gode etter salg der en del er betalt i året`, `Salgssum betalt inn i året` og `**Salgssum til gode 31.12**`. Utbytte til gode og salgssum til gode er til sammen lik «Kortsiktige fordringer» i balansen.
- Når pengene kommer, klassifiseres banklinjen som `Salgssum selskapet hadde til gode`. Den reduserer fordringen og er ikke en ny gevinst.
- Det første året i Ekorn står salgssummen selskapet hadde til gode 01.01 som `salgssum_til_gode` under `aapningsbalanse` i `selskap.yaml`.

**Spør** hvem kjøperen er og når salgssummen skal betales, og **flagg og stopp** når:

- Kjøperen er en aksjonær i selskapet, noen i en aksjonærs nære familie, et selskap de har bestemmende innflytelse over, eller et selskap i samme konsern. Kreditt til en aksjeeier eller aksjeeierens nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7, slå opp med `ekorn lov asl 8-7`), og for en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd).
- Noe av salgssummen forfaller senere enn ett år etter 31.12, eller det er avtalt renter på den. Da er det et lån til kjøperen.
- Noe av salgssummen avhenger av noe som skjer senere, eller kan bli justert.
- Det er usikkert om kjøperen betaler hele beløpet. Omløpsmidler skal vurderes til det laveste av anskaffelseskost og virkelig verdi (regnskapsloven § 5-2), og nedskrivning av en fordring er utenfor modellen.
- En innbetaling er større enn fordringen, eller aksjer er solgt mot noe annet enn penger.

- **Delsalg:** fjern en forholdsmessig del av kostprisen (kostpris × solgte aksjer / aksjer i posten før salget). Er posten kjøpt i flere omganger til ulik pris, spør hvilken kostpris som gjelder i stedet for å velge.
- **`selskap.yaml` må oppdateres av brukeren.** Helt salg: posten blir stående, med `solgt_aar: <år>`, for åpningsbalansen det første året bygger på den. Delsalg: `kostpris` og `eierandel_prosent` settes ned når året er låst, ikke før. Bekreft at kostprisen for det selskapet eier 31.12, stemmer med inngående kostpris minus det som er solgt. Ved kjøp: be brukeren legge til posten, med `kjopt_aar`.
- **Kostpris, salgssum og dato** skal fremgå av bilag (avtale eller sluttseddel). Mangler salgssummen i bankeksporten, eller er den motregnet mot noe annet, flagg og spør.

## Beregning

1. Klassifiser hver rad og før den i en **transaksjonslogg**.
2. Summer:
   - `andre_driftskostnader` = sum av alle «andre utbetalinger» + årets ubetalte regninger per 31.12. Betalinger av fjorårets leverandørgjeld er ikke med
   - `utbytte_fra_datterselskap` = sum mottatt utbytte fra eierposter på 20 % eller mer
   - `utbytte_fra_andre_aksjer` = sum mottatt utbytte fra eierposter under 20 %
   - `andre_finansinntekter` = sum renteinntekter fra banken
   - `rentekostnader` = sum renter belastet av banken
   - `utbytte_utbetalt` = sum utbetalt til eier som utbytte, ikke nedbetaling av lån fra aksjonær. Dette tallet er **bare** en kontantstrøm; det reduserer ikke egenkapitalen med mindre «Utbetaling uten avsetning» konkluderte med utbytte vedtatt i året
   - endring i `laan_fra_aksjonaer` = sum innskudd fra eier − sum nedbetalt lån til eier
3. **Skattekostnad.** Et år uten utbytte gir normalt 0, siden bankrentene sjelden overstiger gebyrene. Et år med mottatt utbytte, eller med renteinntekter større enn kostnadene, har en liten reell skattekostnad, og regnskapsloven § 6-1 krever den som egen linje før årsresultatet. Regn i denne rekkefølgen:
   - **Fremførbart underskudd 01.01** = «Underskudd til fremføring neste år» under «Skattemessig» i `<år-1>/regnskap.md`. Finnes ikke fjorårets fil (år 1, eller år ført utenfor Ekorn), **spør brukeren** om fremførbart underskudd fra fjorårets skattemelding i stedet for å anta 0. Fastsett tallet hvert år, også når årets inntekt er negativ: det er dette tallet `ekorn config` setter i skattemeldingen.
   - **Hvert tall som går inn i beregningen, rundes først til hele kroner hver for seg** (en halv krone rundes til nærmeste partall, som i skattemeldingen): utbyttet, renteinntektene, driftskostnadene og rentekostnadene. Øre i fremførbart underskudd 01.01 faller bort. Regnes skatten av øre, blir den noen ganger 1 krone en annen enn i skattemeldingen. Beløpene i resultatet og balansen beholder ørene.
   - `skattepliktig_utbytte` regnes slik (fritaksmetoden, sktl. § 2-38 sjette ledd): hvert utbytte følger eierandelen i selskapet det kom fra. Utbytte fra en eierpost på mer enn 90 % er fullt fritatt. Av alt annet utbytte, fra eierposter på 20 til 90 % og fra andre aksjer, er 3 % skattepliktig: legg sammen de to delene, hver i hele kroner, ta 3 % og rund opp til nærmeste krone. Et år kan ha begge slag. Utbyttet er fullt fritatt bare når eierandelen er mer enn 90 %: unntaket fra sjablonen gjelder konsern etter sktl. § 10-4, som krever *mer enn* 90 % av aksjene og stemmene, så nøyaktig 90 % gir 3 %. Utbytte fra andre aksjer får alltid 3 %. Eierandelen står under `eierposter` i `selskap.yaml`. Skriv eierandelen på hvert utbytte i transaksjonsloggen, slik at kontrollen kan regne det samme. Dette er en skattegrense og har ingenting med om eierposten er datterselskap å gjøre: en eierandel på 60 % er datterselskap i balansen, men utbyttet derfra er likevel 3 %-beskattet.
   - `skattepliktig_inntekt` = `skattepliktig_utbytte + andre_finansinntekter − andre_driftskostnader − rentekostnader`. Er noen av driftskostnadene ført uten fradrag, legges de til igjen: fradraget er `andre_driftskostnader` i hele kroner minus kostnadene uten fradrag i hele kroner, slik skattemeldingen regner (linja i resultatet, og så tillegget). Renter på skatt står i `rentekostnader` og legges til igjen på samme måte: fradraget er `rentekostnader` i hele kroner minus rentene på skatt i hele kroner. Renteinntektene tas med fullt ut: fritaksmetoden gjelder bare utbytte. Gevinst og tap ved realisasjon av aksjer holdes utenfor: under fritaksmetoden er gevinsten skattefri og tapet ikke fradragsberettiget (sktl. § 2-38), og 3 %-sjablonen gjelder bare utbytte, ikke gevinst. Dette gjelder aksjer i norske aksjeselskaper. Er det solgte selskapet utenlandsk, **flagg og spør**: fritaksmetoden har egne vilkår for selskaper utenfor EØS og i lavskatteland (sktl. § 2-38), og Ekorn avgjør ikke det.
   - Er `skattepliktig_inntekt` positiv, trekk fra fremførbart underskudd 01.01, høyst like mye som inntekten. Det som trekkes fra er «anvendt fremført underskudd».
   - `skattekostnad` = 22 % av det som står igjen, rundet **ned** til nærmeste hele krone: «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste hele krone» (skattebetalingsforskriften § 10-4-4). 288 kr gir 63,36 kr, som føres som 63 kr. 3 %-sjablonen over er inntekt, ikke selve kravet, og rundes fortsatt opp. Er `skattepliktig_inntekt` 0 eller negativ etter fradrag, er skattekostnaden 0. Er fjorårets skatt ført ut fordi den ikke kreves inn (se «Skatt som ikke kreves inn»), trekkes beløpet fra: `skattekostnad` = beregnet skatt − skatt som ikke kreves inn, og kan bli negativ. Er fjorårets skatt fastsatt til et annet beløp enn avsatt (se «Skatt fastsatt til et annet beløp»), legges forskjellen til: positiv når den ble fastsatt høyere, negativ når den ble fastsatt lavere.
   - **Underskudd til fremføring neste år**: er `skattepliktig_inntekt` negativ, fremførbart underskudd 01.01 pluss hele det negative beløpet. Er den positiv, fremførbart underskudd 01.01 minus anvendt fremført underskudd. Dette er saldoen 31.12. Den blir neste års 01.01-tall og skal **ikke** i `config.yaml` i år: skatteberegningen legger selv til årets underskudd, så saldoen 31.12 i feltet teller årets underskudd to ganger.
4. **Årsresultat** = `utbytte_fra_datterselskap + utbytte_fra_andre_aksjer + andre_finansinntekter + gevinst_ved_realisasjon_av_aksjer − tap_ved_realisasjon_av_aksjer − andre_driftskostnader − rentekostnader − skattekostnad`
5. **Utbytte for året.** Dette er en beslutning, ikke en transaksjon, så den kommer ikke fra bankeksporten. Spør brukeren om styret foreslår utbytte for dette regnskapsåret. Blir svaret ja:
   - `avsatt_utbytte_i_aar` = beløpet. Det avsettes som kortsiktig gjeld per 31.12 og reduserer egenkapitalen i **dette** året, ikke i året det utbetales (rskl. § 6-2, aksjeloven § 8-2 første ledd).
   - **Krev dekning.** `annen_egenkapital` etter avsetningen må være ≥ 0 (aksjeloven § 8-1). Overkursen regnes ikke med: tilbakebetaling av den er ikke utbytte (skatteloven § 10-11), og en avsetning som skal dekkes av overkursen, er utenfor modellen. En avsetning er en utdeling og kan gjøre egenkapitalen negativ helt alene. Er den negativ, stopp og be brukeren redusere beløpet.
   - Generalforsamlingen vedtar avsetningen når den godkjenner årsregnskapet, altså i `protokoll`-skillen. Ekorn foregriper ikke vedtaket, den fører styrets forslag.
6. **Balanse per 31.12:**
   - `bankinnskudd` = åpningssaldo + sum alle transaksjoner (skal stemme med faktisk saldo 31.12, sjekk mot bankutskrift)
   - `aksjer_i_datterselskap` = sum kostpris for eierposter som er datterselskap (se «Datterselskap, tilknyttet selskap eller andre aksjer») per 31.12, etter eventuelle kjøp og salg i året (se «Salg av eierpost»)
   - `investeringer_i_tilknyttet_selskap` = sum kostpris for eierposter som er tilknyttet selskap per 31.12
   - `andre_aksjer` = sum kostpris for øvrige eierposter per 31.12
   - `aksjekapital` = fra `selskap.yaml`, pluss kapitalforhøyelsene som er registrert til og med året (`kapitalendringer`). `overkursfond` øker med overkursen i dem, og går ned med innbetalt overkurs som er betalt tilbake til aksjonærene i året
   - `annen_egenkapital` = inngående annen egenkapital + årsresultat − `avsatt_utbytte_i_aar` − eventuelt utbytte vedtatt og utbetalt i året (steget «Utbetaling uten avsetning»). Merk at et utbytte utbetalt i år som gjør opp fjorårets avsetning **ikke** står her: det traff egenkapitalen i fjor.
   - `avsatt_utbytte` = inngående avsatt utbytte − utbetalt i år mot den avsetningen + `avsatt_utbytte_i_aar`
   - `laan_fra_aksjonaer` = inngående lån + årets innskudd fra eier − årets nedbetaling. Kan ikke bli negativ: da er noe feilklassifisert
   - `leverandoergjeld` = inngående leverandørgjeld − betalt i år + årets ubetalte regninger per 31.12. Kan ikke bli negativ: da er en betaling feilklassifisert
   - `betalbar_skatt` = inngående betalbar skatt − skatt betalt i år − skatt som ikke kreves inn − det som går ut fordi skatten ble fastsatt lavere + årets beregnede skatt. Skatten fastsettes og betales året etter, så årets skattekostnad står normalt ubetalt i balansen per 31.12. Dette er motposten til skattekostnaden: uten den går ikke balansen opp.
7. **Kontroller at balansen går opp:** sum eiendeler = sum egenkapital og gjeld. Hvis ikke, finn årsaken (oftest en feilklassifisert transaksjon eller feil åpningssaldo) før du går videre.
8. **Utbytte uten dekning:** hvis `annen_egenkapital < 0` per 31.12 etter at en avsetning er trukket fra, **stopp**: utbytte kan bare deles ut av fri egenkapital (aksjeloven § 8-1), og Ekorn fører ikke utdeling av overkurs. Er det bare vedtatt utbytte i året, som hadde dekning da det ble vedtatt, stopp hvis `overkursfond + annen_egenkapital < 0`. Dette gjelder avsetningen like fullt som en utbetaling, siden begge er utdelinger etter § 8-1. Kontrollen her gjelder årets balanse. Et utbytte vedtatt i året skal i tillegg ha dekning i sist godkjente balanse (valg 2 i «Utbetaling uten avsetning»), og at årets resultat dekker det, er ikke nok.

## Output: `<år>/regnskap.md`

Skriv en lesbar markdown-fil med disse seksjonene (ikke skriv fødselsnummer i denne fila, den versjoneres):

```markdown
# Regnskap <år>, <selskapsnavn>

## Resultatregnskap
| Post | <år> | <år-1> |
|---|--:|--:|
| Salgsinntekter | 0 | ... |
| Andre driftsinntekter | 0 | ... |
| Lønnskostnader | 0 | ... |
| Avskrivninger | 0 | ... |
| Andre driftskostnader | <x> | ... |
| Utbytte fra datterselskap | <x> | ... |
| Utbytte fra andre aksjer | <x> | ... |
| Gevinst ved realisasjon av aksjer | <x> | ... |
| Renteinntekt fra foretak i samme konsern | <x> | ... |
| Andre finansinntekter (renteinntekter) | <x> | ... |
| Rentekostnad til foretak i samme konsern | <x> | ... |
| Rentekostnader | <x> | ... |
| Tap ved realisasjon av aksjer | <x> | ... |
| Andre finanskostnader | 0 | ... |
| Skattekostnad | <x> | ... |
| **Årsresultat** | <x> | ... |

## Balanse per 31.12
### Eiendeler
| Post | <år> | <år-1> |
|---|--:|--:|
| Utsatt skattefordel | <x> | ... |
| Aksjer i datterselskap | <x> | ... |
| Lån til foretak i samme konsern | <x> | ... |
| Investeringer i tilknyttet selskap | <x> | ... |
| Lån til tilknyttet selskap | <x> | ... |
| Andre aksjer | <x> | ... |
| Andre langsiktige fordringer | <x> | ... |
| Langsiktige fordringer | 0 | ... |
| Kortsiktige fordringer | <x> | ... |
| Bankinnskudd | <x> | ... |
| **Sum eiendeler** | <x> | ... |

### Egenkapital og gjeld
| Post | <år> | <år-1> |
|---|--:|--:|
| Aksjekapital | <x> | ... |
| Overkursfond | 0 | ... |
| Annen egenkapital | <x> | ... |
| Lån fra aksjonær | <x> | ... |
| Andre langsiktige lån | <x> | ... |
| Leverandørgjeld | 0 | ... |
| Betalbar skatt | <x> | ... |
| Skyldige offentlige avgifter | 0 | ... |
| Avsatt utbytte | <x> | ... |
| Annen kortsiktig gjeld | 0 | ... |
| **Sum egenkapital og gjeld** | <x> | ... |

## Skattemessig
| Post | <år> |
|---|--:|
| Fremførbart underskudd 01.01 (fjorårets «Underskudd til fremføring neste år», eller fjorårets skattemelding) | <x> |
| Mottatt utbytte (datterselskap og andre aksjer) | <x> |
| Skattepliktig del av utbyttet (3 %-sjablon, 0 ved eierandel over 90 %) | <x> |
| Renteinntekter (fullt skattepliktig) | <x> |
| Driftskostnader og rentekostnader (fradrag) | <x> |
| Driftskostnader uten fradrag (tvangsmulkt, gebyr, gave), holdt utenfor | <x> |
| Renter på skatt uten fradrag (rentetillegg), holdt utenfor | <x> |
| Gevinst (+) / tap (−) ved realisasjon av aksjer, holdt utenfor (fritaksmetoden) | <x> |
| Skattepliktig inntekt før fradrag | <x> |
| Anvendt fremført underskudd | <x> |
| Skattepliktig inntekt | <x> |
| Beregnet skatt (22 %) | <x> |
| Avsatt skatt for <år-1> som ikke kreves inn (skattebetalingsforskriften § 10-4-1) | −<x> |
| For lite (+) / for mye (−) avsatt skatt for <år-1> (skatteoppgjøret) | <x> |
| Endring i utsatt skattefordel (nedgang +, økning −), uten virkning for skattepliktig inntekt | <x> |
| **Underskudd til fremføring neste år** | <x> |

Raden «Avsatt skatt for <år-1> som ikke kreves inn» står bare med når fjorårets skatt er ført ut (se «Skatt som ikke kreves inn»). `skattekostnad` i resultatregnskapet er da «Beregnet skatt (22 %)» minus beløpet. Kontrollen leser raden som en hendelse i modellen (`skatt_ikke_krevd`). Raden «For lite (+) / for mye (−) avsatt skatt for <år-1>» står bare med når fjorårets skatt er fastsatt til et annet beløp enn avsatt (se «Skatt fastsatt til et annet beløp»), og legges til «Beregnet skatt (22 %)» på samme måte.

«Fremførbart underskudd 01.01» er input til `underskudd_til_fremfoering` i `config.yaml` (`ekorn config`). «Underskudd til fremføring neste år» er saldoen 31.12 og blir neste års 01.01-tall. Uten seksjonen må tallet hentes manuelt fra fjorårets skattemelding hvert år.

Raden «Endring i utsatt skattefordel» står bare med når skattefordelen er endret i året (se «Utsatt skattefordel»). `skattekostnad` i resultatregnskapet er da «Beregnet skatt (22 %)» pluss beløpet.

## Utsatt skattefordel
Bare når selskapet har, eller hadde 01.01, utsatt skattefordel i balansen.

| Post | <år> |
|---|--:|
| Utsatt skattefordel 01.01 | <x> |
| Underskudd til fremføring etter året | <x> |
| 22 % av underskuddet, rundet ned til hele kroner | <x> |
| Endring i året, ført som skattekostnad (nedgang +, økning −) | <x> |
| **Utsatt skattefordel 31.12** | <x> |

«Utsatt skattefordel 31.12» er ikke en banklinje: `ekorn sjekk` og `scripts/tla_sjekk.py` fører den som en hendelse 31.12 når den er en annen enn 01.01. Den er `utsatt_skattefordel` i balansen, og aldri større enn 22 % av underskuddet til fremføring neste år.

## Utbytte
| Post | <år> |
|---|--:|
| Utestående avsatt utbytte 01.01 | <x> |
| Utbetalt i året mot den avsetningen | <x> |
| Utbytte vedtatt og utbetalt i året (uten forutgående avsetning) | <x> |
| Avsatt for året (styrets forslag, vedtas i protokollen) | <x> |
| **Utestående avsatt utbytte 31.12** | <x> |

Denne seksjonen er input til neste års bokføring, til `protokoll` og til `avsatt_utbytte` i `config.yaml` (`ekorn config`). De to midterste linjene er ulike ting: den første gjør opp en gjeldspost og rører ikke egenkapitalen, den andre reduserer egenkapitalen i år. Summen av dem er `utbytte_utbetalt`.

Vedtok generalforsamlingen i <år> et utbytte som ikke var betalt 31.12, legg til raden `Utbytte vedtatt i året, ikke betalt per 31.12` nederst i tabellen. Beløpet er med i «Utestående avsatt utbytte 31.12» og reduserer egenkapitalen i <år>. Det krever samme dekning som et utbytte betalt i året, en signert protokoll som bilag, og en betalingsdag senest seks måneder etter vedtaket (aksjeloven § 8-3). Kontrollen leser raden som en hendelse i modellen (`utbytte_vedtatt_ubetalt`).

Styrets forslag for fjoråret er det ordinære utbyttet, og det står alt avsatt. Før det aldri en gang til som et utbytte vedtatt i året. Gjelder én utbetaling både det avsatte og et nytt utbytte, føres den som to linjer: en del mot avsetningen, resten som utbytte vedtatt i året. Er en utbetaling verken hele resten av det avsatte, et helt vedtak eller nøyaktig én eiers del, spør om den er en del av det avsatte eller et nytt utbytte. Et utbytte bygget på en mellombalanse (aksjeloven § 8-2 a), eller flere utbytter vedtatt i året som ikke er betalt 31.12, er utenfor modellen: flagg og stopp.

Aksjonærregisteroppgaven følger vedtakene, ikke betalingene: hvert utbytte står i oppgaven for året generalforsamlingen vedtok det, med sin dato. `ekorn config` henter datoen for fjorårets forslag fra `<år-1>/protokoll.md`. For et utbytte vedtatt i løpet av et år som er ført for hånd, oppgis datoen med `--vedtaksdato`.

Står et utbytte fra et tidligere år ubetalt 31.12, spør når det skulle betales. Er betalingsdagen etter 31.12, er det ikke forfalt og ikke gjeld i formuen (skatteloven § 4-3 første ledd d): legg til raden `Vedtatt tidligere, med betalingsdag etter 31.12 (ikke gjeld i formuen)` nederst i tabellen. Balansen er den samme. Vedtok generalforsamlingen det aldri, stopp og flagg.

## Ubetalte regninger per 31.12
| Leverandør | Fakturadato | Beløp |
|---|---|--:|
| ... | ... | ... |

| Post | <år> |
|---|--:|
| Leverandørgjeld 01.01 | <x> |
| Betalt i året | <x> |
| Ubetalte regninger per 31.12 | <x> |
| **Leverandørgjeld 31.12** | <x> |

Denne seksjonen er input til neste års bokføring og til `leverandoergjeld` i `config.yaml` (`ekorn config`). Skriv «Ingen» i den første tabellen hvis brukeren bekreftet at det ikke er ubetalte regninger.

## Lån fra selskap
Bare når selskapet har lån fra et annet selskap. Er långiveren i samme konsern som selskapet, heter seksjonen `## Lån fra selskap i samme konsern`.

Långiver: <selskap> (org.nr. <org.nr.>).

| Post | <år> |
|---|--:|
| Lån fra selskap 01.01 | <x> |
| Innbetalt (+) / nedbetalt (−) i året | <x> |
| Renter lagt til lånet | <x> |
| Motregnet mot utbytte til gode | -<x> |
| Motregnet mot salgssum til gode | -<x> |
| **Lån fra selskap 31.12** | <x> |

«Renter lagt til lånet» er ikke en banklinje: `ekorn sjekk` og `scripts/tla_sjekk.py` fører den som en hendelse 31.12. Det samme gjelder de to radene om motregning, som bare er med når noe er gjort opp mot lånet: de føres etter det som er blitt til gode i året, og beløpet står også under «Fordringer», på raden «Gjort opp mot lånet fra selskap (motregning)» eller «Salgssum gjort opp mot lånet fra selskap (motregning)». «Innbetalt (+) / nedbetalt (−) i året» er bare det som gikk over kontoen. Lån fra selskap 31.12 er `andre_langsiktige_laan` i balansen.

## Lån i banken
Bare når selskapet har, eller har hatt i året, lån i en bank.

| Post | <år> |
|---|--:|
| Lån i banken 01.01 | <x> |
| Nytt lån i året | <x> |
| Betalt til banken i året (avdrag, renter og gebyrer) | <x> |
| Renter og gebyrer belastet lånet | <x> |
| **Lån i banken 31.12** | <x> |
| Påløpte renter 01.01 | <x> |
| Påløpte renter 31.12 | <x> |
| Forfaller mer enn fem år etter 31.12 | <x> |
| Sikret med pant i selskapets eiendeler | <x> |
| Balanseført verdi av pantsatte eiendeler | <x> |

«Renter og gebyrer belastet lånet» og «Påløpte renter 31.12» er ikke banklinjer: `ekorn sjekk` og `scripts/tla_sjekk.py` fører dem som hendelser 31.12, fra årsoppgaven fra banken. Lån i banken 31.12 er `gjeld_til_kredittinstitusjoner` i balansen, og påløpte renter 31.12 er `paaloepte_renter`. De tre siste radene er tallene til noten om gjelden (regnskapsloven § 7-40), og ingen av dem er større enn lånet.

## Lån til selskap
Bare når selskapet har lånt penger til et annet selskap.

Lån selskapet har gitt andre selskaper. Låntaker: <selskap> (org.nr. <org.nr.>, <datterselskap | tilknyttet selskap | annet selskap>).

| Post | <år> |
|---|--:|
| Lån til datterselskap 01.01 | <x> |
| Lånt ut til datterselskap i året | <x> |
| Nedbetalt av datterselskap i året | <x> |
| Renter lagt til lånet til datterselskap | <x> |
| **Lån til datterselskap 31.12** | <x> |

Radene gjentas for `tilknyttet selskap` og `annet selskap` når selskapet har slike lån. «Renter lagt til lånet til …» er ikke en banklinje: `ekorn sjekk` og `scripts/tla_sjekk.py` fører den som en hendelse 31.12. Saldoen 31.12 er lik linjen i balansen. De tre linjene for lån og linjen «Renteinntekt fra foretak i samme konsern» står bare i resultatregnskapet og balansen når selskapet har eller hadde slike lån, og da står ikke raden «Langsiktige fordringer».

## Rentebegrensning
Bare når selskapet var i konsern ved inngangen til året (se «Selskap i konsern» over). Gir et annet selskap i konsernet oversikten over rentene:

| Oversikten gis av | Org.nr. |
|---|---|
| <selskap> | <org.nr.> |

Gir selskapet oversikten selv, står hvert norske selskap i konsernet med netto rentekostnader (rentekostnader minus renteinntekter, negativt når renteinntektene er størst). Selskapet selv står først, med tallet fra resultatet i hele kroner:

| Selskap | Org.nr. | Netto rentekostnader <år> |
|---|---|--:|
| <selskapet selv> | <org.nr.> | <x> |
| <annet selskap> | <org.nr.> | <x> |
| **Sum** | | <x> |

`ekorn sjekk` holder oversikten mot regnskapet: tallet for selskapet selv skal være rentene i resultatet, og summen kan ikke være over 25 millioner kroner. `ekorn config` leser seksjonen og skriver `rentebegrensning` i `config.yaml`. Gjennomgangen sier fra når selskapet var i konsern og seksjonen mangler.

## Transaksjonslogg
| Dato | Beskrivelse | Beløp | Klassifisert som |
|---|---|--:|---|
| ... | ... | ... | ... |

## Merknader
- Balansekontroll: sum eiendeler = sum EK og gjeld (✓/avvik)
- Eventuelle flagg (salg av eierpost, utbytte uten dekning, utbetaling til eier uten avsetning, utbytte eller nedbetaling av lån, innskudd av egenkapital som ikke er en kapitalforhøyelse i `selskap.yaml`, tilbakebetaling av overkurs uten vedtak i `selskap.yaml` eller uten dekning, renter til eier, Skatteetaten eller på lån i banken, betaling som ikke kan knyttes til leverandørgjeld, uklare transaksjoner, store poster)
```

### Betegnelser i transaksjonsloggen

Kolonnen «Klassifisert som» leses maskinelt av `ekorn sjekk` og `scripts/tla_sjekk.py`. Start cella med nøyaktig én av betegnelsene under. Fri tekst kan følge etter.

| Betegnelse | Brukes for |
|---|---|
| `Lån fra aksjonær (innskudd)` | Penger inn fra eier |
| `Lån fra aksjonær (nedbetaling)` | Penger ut til eier, bekreftet som nedbetaling |
| `Lån fra selskap (innbetaling)` | Penger inn fra et annet selskap, bekreftet som lån |
| `Lån fra selskap (nedbetaling)` | Penger ut til långiveren, bekreftet som nedbetaling |
| `Renter på lån fra selskap` | Renter på lånet, betalt fra kontoen |
| `Renter på lån fra selskap i samme konsern` | Renter på lånet, betalt fra kontoen, når långiveren er i samme konsern som selskapet |
| `Lån i banken (nytt lån)` | Penger inn fra banken, bekreftet som utbetalingen av et nedbetalingslån |
| `Lån i banken (betaling)` | Penger ut til banken, bekreftet som betaling på lånet: avdrag, renter og gebyrer i ett beløp |
| `Lån til datterselskap (utbetaling)` | Penger ut til en låntaker, bekreftet som lån. `tilknyttet selskap` eller `annet selskap` i stedet for `datterselskap` etter forholdet til låntakeren |
| `Lån til datterselskap (nedbetaling)` | Penger inn fra låntakeren, bekreftet som nedbetaling. Samme tre forhold |
| `Renter på lån til datterselskap` | Renter låntakeren har betalt inn på kontoen. Samme tre forhold |
| `Avsatt utbytte (utbetaling)` | Penger ut til eier mot utestående avsatt utbytte |
| `Utbytte vedtatt i året` | Utbytte vedtatt og utbetalt i året, uten forutgående avsetning |
| `Tilbakebetaling av innbetalt overkurs` | Innbetalt overkurs betalt tilbake til aksjonærene etter vedtak i året (`kapitalendringer` i `selskap.yaml`) |
| `Kapitalforhøyelse (aksjekapital N, overkurs N)` | Aksjeinnskudd ved en kapitalforhøyelse som står i `kapitalendringer` i `selskap.yaml`. De to beløpene er til sammen innbetalingen |
| `Utbytte fra datterselskap (NN %)` | Mottatt utbytte, eierandel 20 % eller mer. NN er eierandelen |
| `Utbytte fra andre aksjer (NN %)` | Mottatt utbytte, eierandel under 20 % |
| `Utbytte selskapet hadde til gode` | Betaling av et utbytte som ble vedtatt og inntektsført et tidligere år |
| `Andre finansinntekter` | Renteinntekt fra banken |
| `Rentekostnader` | Renter belastet av banken på kontoen, og forsinkelsesrenter til Skatteetaten |
| `Andre driftskostnader` | Alle andre utbetalinger |
| `Andre driftskostnader uten fradrag` | Utbetaling eieren har bekreftet ikke gir fradrag i skatten: tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bot eller gave |
| `Kjøp av eierpost (datterselskap)`, `(tilknyttet selskap)` eller `(andre aksjer)` | Kjøp av eierpost |
| `Salg av eierpost (datterselskap, kostpris N)`, `(tilknyttet selskap, kostpris N)` eller `(andre aksjer, kostpris N)` | Salg. N er kostprisen som går ut av balansen |
| `Salg av eierpost (andre aksjer, kostpris N, til gode M)` | Salg der en del av salgssummen er betalt. N er kostprisen som går ut, M det kjøperen skyldte etter betalingen. Samme tre slag eierpost som over |
| `Salgssum selskapet hadde til gode` | Betaling av salgssum for aksjer som ble solgt, og der salget ble ført, et tidligere år eller tidligere i året |
| `Betalbar skatt` | Betaling av skatt til Skatteetaten |
| `Skatt til gode` | Forskuddsskatt betalt utover betalbar skatt i balansen (penger ut), og det samme beløpet når det kommer tilbake (penger inn) |
| `Renter på tilbakebetalt skatt` | Renter Skatteetaten har lagt til skatten som kom tilbake etter skatteoppgjøret |
| `Skatt fastsatt høyere enn avsatt` | Den delen av en betaling til Skatteetaten som er skatt for fjoråret utover det som var avsatt (penger ut) |
| `Skatt fastsatt lavere enn avsatt` | Skatt for fjoråret som kommer tilbake fordi den ble fastsatt lavere enn avsatt, utover det selskapet hadde til gode (penger inn) |
| `Renter på skatt uten fradrag` | Renter Skatteetaten har lagt på skatten: rentetillegg på restskatt, eller renter fordi skatten er økt ved en endring |
| `Leverandørgjeld` | Betaling av en regning som sto som leverandørgjeld 01.01 |
| `Overføring til konto hos megler`, `Overføring fra konto hos megler` | Penger flyttet mellom banken og kontoen hos megleren |

Linjene fra megleren (`<år>/megler.csv`) står i den samme loggen, med disse betegnelsene:

| Betegnelse | Brukes for |
|---|---|
| `Kjøp av børsnoterte aksjer` | Kjøp, med kurtasjen |
| `Salg av børsnoterte aksjer (kostpris N, nedskrevet M)` | Salg. N er kostprisen som går ut, og M det som var skrevet ned på de solgte aksjene |
| `Utbytte fra børsnoterte aksjer` | Mottatt utbytte før kildeskatt |
| `Kildeskatt på utbytte fra utlandet` | Skatt trukket av utbyttet i utlandet |
| `Renter på konto hos megler` | Renteinntekt fra megleren |
| `Gebyr hos megler` | Gebyr fra megleren |

En utbetaling som deles mellom to rader i modellen, føres som to linjer i loggen med hvert sitt beløp. Beløp skrives med fortegn som i bankeksporten.

Har brukeren et bilag for en transaksjon (faktura, kvittering, vedtak), legg til en femte kolonne «Bilag» i transaksjonsloggen med stien eller referansen, høyst 35 tegn. Uten den brukes linjen i bankeksporten som dokumentasjonshenvisning (bokføringsforskriften § 3-1). Spør etter bilag for alt som ikke er gebyr eller rente fra banken.

## Kontroll mot den formelle modellen

Når `regnskap.md` er skrevet, kjør:

```
ekorn sjekk <år>
```

Kommandoen kjører transaksjonsloggen gjennom bokføringsmodellen, sammenligner hvert tall i `regnskap.md` med det modellen gir, og skriver hovedboken som `<år>/saf-t.xml` og `<år>/spesifikasjoner.md` (bokførings- og kontospesifikasjon, transaksjoner med eier). `python3 scripts/tla_sjekk.py <år>` kjører loggen gjennom den formelle modellen i `tla/Ekorn.tla` i tillegg, og validerer SAF-T-fila mot Skatteetatens XSD. Den trenger Java, og ser ikke på fila fra megleren, eierpostene bak nedskrivningene eller rentebegrensningen: den erstatter ikke `ekorn sjekk`.

- **Exit 0:** si at kontrollen gikk gjennom.
- **Exit 1:** les avvikene. Et avvik i et tall betyr at du har regnet feil eller klassifisert feil: finn årsaken og rett `regnskap.md`. Nekter modellen en transaksjon, er det en situasjon som skal flagges: spør brukeren. **Rett aldri et tall bare for å få sjekken til å gå gjennom.**
- **Exit 2:** sjekken kunne ikke kjøres. Si det til brukeren, med meldingen, og pek på `docs/tla.md`. Ikke si at regnskapet er kontrollert.

Kjør sjekken på nytt hvis `regnskap.md` endres etterpå.

Feltnavnene i tabellene er bevisst de samme som i `config.yaml`, slik at `ekorn config` kan mappe dem nær mekanisk.

## Neste steg

Når `regnskap.md` er ferdig, balansen går opp og kontrollen over gikk gjennom: kjør **protokoll**-skillen, og deretter `ekorn config <år>` og `ekorn innsending <år>`.
