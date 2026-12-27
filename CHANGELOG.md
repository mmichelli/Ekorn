# Endringslogg

Alle merkbare endringer i Ekorn dokumenteres her. Formatet følger løst
[Keep a Changelog](https://keepachangelog.com/), og versjonene følger
[SemVer](https://semver.org/) tilpasset et template-prosjekt:

- **MAJOR** — den låste bokføringsmodellen endres
- **MINOR** — ny skill, ny håndtert hendelse, eller en ny innsending eller kommando
- **PATCH** — ordlyd, dokumentasjon, feilretting i en skill

Versjonene til og med 1.4.1 oppgir hvilken Wenche-versjon de er testet mot. Fra 1.5.0
sender Ekorn selv, og Wenche er ikke lenger en del av verktøyet.

## [2.0.0]

Ekorn fører flere av de tilfellene et holdingselskap faktisk har, i stedet for å stoppe.

### Oppgraderer du fra 1.7.0

- **Et år som ikke er sendt inn, og som har utbytte:** lag filene på nytt med `ekorn config <år>` og
  `ekorn innsending <år>`. Ekorn sier fra når det trengs. Veiviseren kan spørre på nytt om en
  utbetaling som er en del av fjorårets utbytte, eller om et ordinært utbytte som alt sto avsatt.
- **Det første året i Ekorn, når selskapet skyldte utbytte 01.01:** veiviseren spør når det ble vedtatt.
- **Et utbytte som var dekket av overkursen:** året stopper nå. Avklar med regnskapsfører om det var
  tilbakebetaling av innskutt kapital. Det er ikke utbytte, og skal oppgis på en annen måte.
- **Et år som ikke er sendt inn:** lag filene til årsregnskapet på nytt med `ekorn innsending <år>`.
  Underskjemaet har fått en opplysning skjemaet krever, og rentekostnadene har byttet linje.
- **Et år der en del av aksjene i et datterselskap eller tilknyttet selskap er solgt:** veiviseren
  spør om selskapet fortsatt er et datterselskap, eller fortsatt eies med 20 % eller mer, 31.12.
- **Et år som ikke er sendt inn, i et selskap med et datterselskap eller et morselskap:**
  veiviseren spør hvem i konsernet som gir oversikten over rentene i skattemeldingen. Svar, og
  lag filene på nytt med `ekorn config <år>` og `ekorn innsending <år>`.
- **Et år som ikke er sendt inn, og som har skatt for året før som ikke kreves inn:** lag filene på
  nytt med `ekorn config <år>` og `ekorn innsending <år>`. Beløpet har fått en egen kode i
  skattemeldingen.
- **Et år som ikke er sendt inn, der åpningsbalansen har betalbar skatt eller ubetalte regninger:**
  veiviseren kan stille et nytt spørsmål om dem. Det gjelder bare det første året for skatten.
- **Et år som er sendt, men ikke låst:** lås det med 1.7.0 før du oppgraderer. Ellers må filene lages
  på nytt før året kan låses, og de er da ikke helt like de du sendte.
- **Et år som er låst,** endres ikke.

### Utbytte

- **Flere utbytter i samme år.** Hvert vedtak står for seg i aksjonærregisteroppgaven, med sin dato og
  sitt beløp, både for selskapet og for hver aksjonær. Tidligere stoppet året når det var to datoer.
- **Utbytte som er vedtatt og ikke betalt.** Oppgaven har nå utbyttet det året generalforsamlingen
  vedtok det, også når pengene går året etter. Det gjelder styrets forslag som ble vedtatt og bare
  delvis betalt, og et utbytte vedtatt i løpet av året. Det siste er et nytt svar i veiviserens
  sjekkliste til slutt. Det føres som gjeld, krever dekning (aksjeloven § 8-1) og en betalingsdag
  innen seks måneder (§ 8-3), og protokollen er påkrevd bilag.
- **Én betaling for to utbytter.** Utbetalingen kan deles mellom utbyttet som sto avsatt og et som ble
  vedtatt i året.
- **Det samme utbyttet kan ikke føres to ganger.** Styrets forslag for i fjor er det ordinære
  utbyttet, og godtas ikke som et nytt utbytte i tillegg.
- **Generalforsamling holdt et år for sent.** Utbyttet går i oppgaven for året møtet ble holdt.
- **Beløp som ikke går opp i hele øre** fordeles på aksjonærene med største rest, så delene alltid
  summerer til vedtaket. Tidligere stoppet året.
- **Ulik utbetaling mellom eierne.** Viser banken at én eier har fått mer enn aksjene gir rett til,
  sier `ekorn config` fra med begge tallene (aksjeloven § 4-1).
- **Skattemeldingen har med utbytte vedtatt i året** under ytelser mellom selskapet og aksjonærene.
  Tidligere manglet det.
- **Utbetalinger til eierne føres mot fjorårets avsetning bare når beløpet passer:** resten av det
  avsatte, et helt vedtak, eller nøyaktig én eiers del. Ellers, eller når bankteksten sier tillegg
  eller ekstra, spør Ekorn om det er et nytt utbytte.
- **Uttalelsen fra styret til regnskapsføreren** viser årets forslag, og ikke alt utbytte som står
  ubetalt.
- **Datoen du oppgir med `--vedtaksdato`,** huskes når tallgrunnlaget lages på nytt, også fra vinduet.
  Sier protokollen noe annet, sier Ekorn fra. En dato som ikke passer til noe utbytte, er en feil. Er
  møtet ikke holdt ennå, oppgis dagen det skal holdes, og utbyttet går i oppgaven for det året.
- **Et utbytte går i oppgaven for ett år.** Skrives protokollen om med en senere dato etter at
  utbyttet er oppgitt, stopper `ekorn config` og sier hvilket år som må lages på nytt.
- **Et år ført for hånd med flere utbytter** må føres med veiviseren, siden hvert trenger sin dato.
- To utbytter i året som begge står ubetalt 31.12, og ekstraordinært utbytte på grunnlag av en
  mellombalanse, står i sjekklista over det Ekorn ikke fører.
- Et utbytte som er gjort om til lån fra eierne, føres ikke ennå. Veiviseren spør og stopper.

### Overkurs

- **Selskapsskjemaet har felt for overkurs,** både det som står i balansen og det aksjonærene har betalt
  inn i alt. Hentes åpningsbalansen fra Regnskapsregisteret, settes overkursen inn. Før måtte den
  skrives i `selskap.yaml` for hånd.
- **Utbytte dekkes ikke av overkursen.** Får aksjonærene tilbake det de har skutt inn, er det ikke
  utbytte (skatteloven § 10-11). Tidligere førte Ekorn det som utbytte og viste et udekket tap ved
  siden av overkursen. Nå stopper veiviseren og forklarer hvorfor.
- **Et feltnavn Ekorn ikke kjenner** under `aapningsbalanse` nevnes når balansen ikke går opp.
- **Innbetalt overkurs som betales tilbake til aksjonærene, føres.** Generalforsamlingen vedtar
  tilbakebetalingen, og pengene går ut av kontoen samme år. Vedtaket skrives i `selskap.yaml` under
  `kapitalendringer` med typen `overkurs_tilbakebetalt` (`selskap.example.yaml` viser hvordan), og
  i veiviseren svarer du «Tilbakebetaling av innbetalt overkurs» på utbetalingene. De går mot
  overkursen, ikke mot resultatet eller opptjent egenkapital, og summen skal være det som ble
  vedtatt. Protokollen fra generalforsamlingen er påkrevd bilag.
- **Dekning:** det som kan betales tilbake, er overkursen i sist godkjente balanse uten det et
  udekket tap binder (aksjeloven § 8-1), og høyst det aksjonærene har betalt inn. Det som går
  utover det, er utbytte, og da stopper Ekorn. Et år med tilbakebetalt overkurs kan ikke avsluttes
  med et udekket tap som er større enn overkursen som står igjen.
- **Aksjonærregisteroppgaven** for året har innbetalt overkurs før og etter (post 6), det som er
  betalt tilbake i alt med dagen pengene gikk ut (post 13), og hver aksjonærs del, likt per aksje
  (post 28). **Skattemeldingen** forklarer nedgangen i egenkapitalen som utdeling av overkurs.
  `config.yaml` har den nye seksjonen `overkurs_tilbakebetalt`. Gikk utbetalingene ut på ulike
  dager, lages ikke filene til myndighetene: regnskapet er ført og kontrollert, og en
  regnskapsfører må sende inn.
- **Utenfor fortsatt:** en tilbakebetaling som er vedtatt ett år og betalt et annet, en
  tilbakebetaling i året selskapet ble stiftet eller i et år der aksjekapitalen er forhøyet, flere
  tilbakebetalinger i samme år, en avsetning ved årets slutt som skal dekkes av overkursen, og
  nedsetting av aksjekapitalen. Svaret for det siste heter nå «Annen tilbakebetaling av innbetalt
  kapital», og stopper året som før.
- I modellen er dette hendelsen `overkurs_tilbakebetalt`, med egenskapen
  `OverkursBareTilbakebetalt` i `tla/Ekorn.tla` og modellsjekken `tla/MCOverkurs.cfg`.
  `UtdelingHarDekning` gjelder nå også et år med tilbakebetalt overkurs. Med `selskap.yaml` holder
  kontrollen det som er ført, opp mot vedtaket i fila.

### Børsnoterte aksjer

- **Veiviseren fører norske børsnoterte aksjer på en konto hos en megler,** fra en fil med årets
  bevegelser der: `ekorn foer <år> --megler <fil>` legger den i `<år>/megler.csv`. Oppsettet står i
  `docs/megler.md`. Overføringer mellom banken og megleren pares og føres én gang, kjøp og salg holdes
  orden på per verdipapir (først kjøpt er først solgt), og beholdningen følger med til neste år.
- **Aksjene står til den laveste av kostpris og markedsverdi 31.12** (regnskapsloven § 5-2 og § 5-8
  andre ledd), for hvert selskap for seg. Du oppgir markedsverdien og innskuddet hos megleren fra
  årsoppgaven, og Ekorn sammenligner innskuddet med det fila gir. Nedskrivning og reversering endrer
  ikke skattepliktig inntekt.
- **Året stopper** på fond og utenlandske verdipapirer, på en overføring som bare står ett sted, og på
  et kjøp for mer enn det som står hos megleren.
- **Innsendingen lages for et år med konto hos megler.** I årsregnskapet står aksjene som
  markedsbaserte aksjer blant omløpsmidlene, innskuddet hos megleren på egen linje under bankinnskudd,
  nedskrivningen som nedskrivning av finansielle eiendeler og reverseringen som annen finansinntekt. I
  næringsspesifikasjonen brukes 1810, 1920, 8115 og 8079, og nedskrivning og reversering står som
  permanente forskjeller. Markedsverdien 31.12 teller i formuen bak aksjene i selskapet (skatteloven
  § 4-12). Oversikten står i `docs/megler.md`.
- Pakken til regnskapsføreren har fila fra megleren og viser hva som er ført fra den.
- Reglene er sjekket i `tla/Ekorn.tla` med en egen modellsjekk (`MCMarked.cfg`), og
  `scripts/tla_sjekk.py` kjører et år med konto hos megler gjennom den.
- Eier selskapet børsnoterte aksjer ved starten av det første året i Ekorn, står de i `selskap.yaml`
  (`boersnoterte_aksjer` og `innskudd_hos_megler`).
- **I vinduet ber veiviseren om fila fra megleren når den trengs,** med «Velg fila fra megleren …»:
  når det sto noe hos megleren ved årets start, og når du svarer at penger er flyttet til en megler
  eller at selskapet har en konto der. Året står til fila er lagt inn, og går så videre. Spørsmålet om
  andre kontoer har fått valget «en konto hos en megler», og stilles på nytt når fila er kommet.
- Selskapsskjemaet regner med det som står hos megleren i `selskap.yaml` når åpningsbalansen summeres.

### Aksjer i selskaper i andre EØS-land

- **Børsnoterte aksjer i selskaper i andre EØS-land føres som de norske** (skatteloven § 2-38 annet
  ledd a), når fila fra megleren har dem: Sverige, Danmark, Finland, Island, Tyskland, Frankrike,
  Nederland, Belgia, Østerrike, Italia, Spania, Portugal, Hellas, Luxembourg, Polen, Tsjekkia,
  Slovakia, Slovenia og Kroatia. Veiviseren spør om selskapet hører hjemme i landet ISIN-nummeret
  viser. Land utenfor EØS, lavskatteland og depotbevis stopper fortsatt året.
- **Ny regel i bokføringsmodellen: kildeskatt trukket i utlandet på utbytte er skattekostnad.**
  Fila fra megleren har en ny type, `kildeskatt`. Utbyttet står med hele beløpet, tre prosent regnes
  av det, og kildeskatten gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20
  første ledd). Regelen står i tabellen, i `tla/Ekorn.tla` (`KildeskattMarked`, med invarianten
  `KildeskattUnderUtbytte`) og i `modell.rs`, og er modellsjekket.
- `regnskap.md` har en ny rad under «Skattemessige tall», «Kildeskatt på utbytte fra utlandet», og
  kontrollen krever at beregnet skatt pluss kildeskatten er skattekostnaden.
- Tilbakebetaling av for mye trukket kildeskatt, og konto i annen valuta hos megleren, er utenfor.

### Utbytte selskapet har til gode

- **Ny regel i bokføringsmodellen: et utbytte en eierpost har vedtatt i året og ikke betalt per
  31.12, er inntekt i vedtaksåret** (skatteloven § 14-2 første ledd, regnskapsloven § 4-1), på samme
  linje og med samme skatt som et mottatt utbytte, og står som «Kortsiktige fordringer» (konto
  1570). Betalingen året etter reduserer fordringen og er ikke en ny inntekt. Regelen står i
  tabellen, i `tla/Ekorn.tla` (`UtbytteTilGode` og `FordringInnbetalt`, med egenskapene
  `FordringErInntekt` og `InnbetaltFordringErIkkeInntekt`) og i `modell.rs`, og er modellsjekket
  (`tla/MCFordring.cfg`).
- Veiviseren har et nytt svar på spørsmålet om noe utenfor Ekorn: et selskap dere eier aksjer i,
  vedtok et utbytte som ikke var kommet inn 31.12. Før stoppet det året. Protokollen fra
  generalforsamlingen i selskapet som delte ut, er påkrevd bilag.
- Står det et utbytte til gode, spør Ekorn om en innbetaling fra selskapet er den betalingen eller
  et nytt utbytte, også når teksten i banken sier utbytte. En innbetaling som er større enn
  fordringen, stopper.
- `regnskap.md` har en ny seksjon, «Fordringer», og kontrollen krever at den stemmer med balansen
  og åpningsbalansen. `selskap.yaml` har et nytt valgfritt felt under `aapningsbalanse`,
  `utbytte_til_gode`, for det første året i Ekorn.
- Fordringen følger med til det som sendes inn: «Andre fordringer» i årsregnskapet, kode 1570 i
  næringsspesifikasjonen, og formuen i skattemeldingen.
- Eierandelen i tallgrunnlaget (`eierandel_for_fritaksmetoden`) er den utbyttet kom fra, også
  når utbyttet ikke er betalt: et datterselskap selskapet eier mer enn 90 % av, og som ikke delte
  ut noe i året, gjør ikke utbyttet til gode fra en mindre eierpost helt skattefritt i
  skattemeldingen.
- Utenfor fortsatt: tap på fordringen, utbytte til gode på aksjer hos megleren, og et utbytte til
  gode fra et selskap dere eier over 90 % av i et år der aksjer i et datterselskap er solgt.

### Lån til andre selskaper

- **Ny regel i bokføringsmodellen: penger selskapet låner til et annet selskap er en fordring, ikke
  en kostnad.** Lånet står på «Lån til foretak i samme konsern» (konto 1320) når låntakeren er et
  datterselskap, «Lån til tilknyttet selskap» (1340) når det er et tilknyttet selskap, og «Andre
  langsiktige fordringer» (1390) ellers. Nedbetalingen reduserer fordringen og er ikke en inntekt.
  Rentene er inntekt og skattepliktige fullt ut, betalt eller lagt til lånet, og renter fra et
  datterselskap står på «Renteinntekt fra foretak i samme konsern» (8030). Regelen står i tabellen, i
  `tla/Ekorn.tla` (`LaanGitt`, `UtlaanNedbetalt`, `RenterUtlaan` og `RenterLagtTilUtlaan`, med
  egenskapen `UtlaanBareRenterIResultat`) og i `modell.rs`, og er modellsjekket
  (`tla/MCUtlaan.cfg`).
- `selskap.yaml` har en ny valgfri liste, `laantakere`, og tre nye valgfrie felt under
  `aapningsbalanse` for lån selskapet hadde gitt 01.01. Veiviseren spør hva en banklinje som navngir
  en låntaker var (nytt lån, nedbetaling, renter, eller avdrag og renter i samme betaling), og fører
  den aldri av seg selv. Ved årets slutt spør den hvor mye renter som er lagt til lånet og hva
  låntakeren skylder 31.12, og saldoen skal stemme. Låneavtalen og renteberegningen er påkrevde
  bilag.
- **Året stopper** når en del av lånet skal betales tilbake innen ett år (regnskapsloven § 5-1), når
  låntakeren er en aksjonær eller et selskap en aksjonær eller aksjonærens nære familie har
  bestemmende innflytelse over og ikke er et datterselskap (aksjeloven § 8-7), når det er usikkert om
  låntakeren kan betale (regnskapsloven § 5-3), og når lånet er gjort opp uten at pengene gikk over
  kontoen. Året stopper også når selskapet har 25 millioner kroner eller mer til gode 31.12, eller
  har lånt ut, fått tilbake og fått renter for 10 millioner kroner eller mer i året: da kan
  selskapet ha plikt til å levere melding om kontrollerte transaksjoner (skatteforvaltningsloven
  § 8-11), og den lager ikke Ekorn. Er det ikke renter på lånet i året, får året en merknad om
  skatteloven § 13-1.
- `regnskap.md` har en ny seksjon, «Lån til selskap», og en note om lånene. Kontrollen krever at
  seksjonen stemmer med balansen og åpningsbalansen.
- Lånene følger med til det som sendes inn: egne linjer for lån til foretak i samme konsern og lån
  til tilknyttet selskap i årsregnskapet, og feltet for fordringer som forfaller senere enn ett år
  (regnskapsloven § 7-40), kodene 1320, 1340, 1390 og 8030 i næringsspesifikasjonen og SAF-T, og
  formuen i skattemeldingen. `config.yaml` har to nye linjer under anleggsmidler og én under
  finansposter, som bare står der når de har et beløp, og `langsiktige_fordringer` er lånene til
  andre selskaper.
- Utenfor fortsatt: kortsiktige lån til andre, lån til aksjonærer og deres nærstående, nedskrivning
  av et lån, og feltet for samlede fordringer på foretak i samme konsern i notene til årsregnskapet
  (regnskapsloven § 7-36). Beløpene står på egne linjer i balansen.

### Lån i banken

- **Ny regel i bokføringsmodellen: et nedbetalingslån i banken er gjeld til kredittinstitusjoner.**
  Tidligere stoppet året. Utbetalingen av lånet øker gjelden (konto 2220). En betaling på lånet er
  avdrag, renter og gebyrer i ett beløp, og bankeksporten viser ikke fordelingen: betalingene føres
  for seg i løpet av året og fordeles én gang ved årets slutt, fra årsoppgaven fra banken. Rentene
  og gebyrene banken har belastet lånet er rentekostnader, og resten av det som er betalt, er
  avdrag. Renter som er påløpt og ikke forfalt 31.12, er en kostnad i året (regnskapsloven § 4-1 og
  skatteloven § 14-2) og står som påløpte renter (konto 2950). Regelen står i tabellen, i
  `tla/Ekorn.tla` (`BanklaanOpptatt`, `BanklaanBetalt`, `RenterBanklaan` og `RenterPaaloept`, med
  egenskapene `BanklaanFordeltVedAarsslutt`, `BanklaanBareRenterIResultat` og
  `PaaloepteRenterErRentekostnad`) og i `modell.rs`, og er modellsjekket (`tla/MCBanklaan.cfg`).
- Veiviseren spør hva penger inn fra banken var, og tilbyr «betaling på lånet i banken» når
  selskapet har lån. Ved årets slutt spør den etter tre tall fra årsoppgaven: rentene og gebyrene,
  de påløpte rentene og restgjelden 31.12. Restgjelden skal stemme med det Ekorn kommer fram til.
  Årsoppgaven og låneavtalen med nedbetalingsplanen er påkrevde bilag. Et år der betalingene ikke er
  fordelt, kan ikke avsluttes.
- Veiviseren spør også etter tallene til noten om gjelden (regnskapsloven § 7-40): det som forfaller
  mer enn fem år etter 31.12, det som er sikret med pant, og hva de pantsatte eiendelene står til i
  balansen. De følger med til årsregnskapet, sammen med en egen linje for gjeld til
  kredittinstitusjoner.
- `selskap.yaml` har to nye valgfrie felt under `aapningsbalanse`, `gjeld_til_kredittinstitusjoner`
  og `paaloepte_renter`, for lån selskapet hadde 01.01, og selskapsskjemaet har felt for dem.
  `regnskap.md` har en ny seksjon, «Lån i banken», og en note om gjelden. `config.yaml` har en ny
  linje under langsiktig gjeld, en under kortsiktig gjeld, og seksjonen `gjeldsnote`. De står der
  bare når selskapet har lån i banken.
- Lånet og de påløpte rentene følger med til skattemeldingen (kodene 2220 og 2950 i
  næringsspesifikasjonen, og gjelden i formuen bak aksjene) og til SAF-T. Rentene gir fradrag
  (skatteloven § 6-40), og grensen på 5 millioner kroner i netto rentekostnader gjelder som før.
- **Året stopper** når hele lånet skal betales tilbake innen ett år, når det er en kassekreditt
  eller et byggelån, når lånet er innfridd, økt eller flyttet til en annen bank uten at pengene gikk
  over kontoen, og når lånet er i en annen valuta, har en rentebytteavtale, eller noen har stilt
  garanti mot betaling. En konto i minus 31.12 stopper året som før.
- Hele lånet står som langsiktig gjeld, også det som forfaller det neste året (regnskapsloven
  § 5-13 tredje ledd lar det stå slik), og flere lån i banker står samlet på én linje.

### Utsatt skattefordel

- **Ny regel i bokføringsmodellen: utsatt skattefordel av underskudd til fremføring kan stå i
  balansen.** Tidligere gikk ikke åpningsbalansen opp for et selskap der en regnskapsfører hadde
  balanseført den. Ved årets slutt velger eieren om den skal følge underskuddet (22 % av
  underskuddet til fremføring neste år, rundet ned til hele kroner), stå som den er, eller føres ut
  av balansen. Endringen er skattekostnad, som kan bli negativ (regnskapsloven § 4-2), og rører
  verken skattepliktig inntekt, betalbar skatt eller underskuddet. Skattefordelen er aldri større
  enn 22 % av underskuddet til fremføring neste år. Regelen står i tabellen, i `tla/Ekorn.tla`
  (`UtsattSkattefordel`, med egenskapene `SkattefordelDekketAvUnderskudd` og
  `UtsattSkattErSkattekostnad`) og i `modell.rs`, og er modellsjekket (`tla/MCSkattefordel.cfg`).
- Ekorn balansefører ikke en skattefordel selskapet ikke hadde fra før. Utsatt skatt (gjeld) og
  utsatt skattefordel av andre forskjeller enn underskudd til fremføring stopper året.
- Veiviseren forklarer at skattefordelen er en eiendel bare så lenge selskapet venter skattepliktig
  overskudd å bruke underskuddet mot, og sier ved utbyttet hvor mye av egenkapitalen den er.
- `selskap.yaml` har et nytt valgfritt felt under `aapningsbalanse`, `utsatt_skattefordel`, og
  selskapsskjemaet har felt for det. `regnskap.md` har en ny linje øverst blant eiendelene, en ny
  seksjon, «Utsatt skattefordel», en rad under «Skattemessig» og en note. `config.yaml` har
  `utsatt_skattefordel` under anleggsmidlene og `endring_utsatt_skattefordel` under resultatet. De
  står der bare når selskapet har eller hadde utsatt skattefordel.
- Skattefordelen følger med til skattemeldingen (kode 1070, og endringen på 8321 eller 8322 ved
  siden av betalbar skatt på 8300), til årsregnskapet (utsatt skattefordel under immaterielle
  eiendeler) og til SAF-T (kontoene 1070 og 8320).
- En lås har én linje til i utgående balanse, `utsatt_skattefordel`.

### Salgssum selskapet har til gode

- **Ny regel i bokføringsmodellen: aksjer som er solgt uten at hele salgssummen er betalt 31.12,
  føres det året de ble solgt.** Kostprisen går ut av balansen, gevinsten eller tapet regnes mot
  hele salgssummen, og det kjøperen skylder, står som «Kortsiktige fordringer» (konto 1575 i
  hovedboken). Betalingen senere reduserer fordringen og er ikke en ny gevinst. Før stoppet året.
  Regelen står i tabellen, i `tla/Ekorn.tla` (`SalgPaaKreditt`, `SalgDelvisBetalt` og
  `SalgssumInnbetalt`, med egenskapene `SalgssumKommerAvSalg` og `InnbetaltSalgssumErIkkeInntekt`)
  og i `modell.rs`, og er modellsjekket (`tla/MCSalgssum.cfg`).
- Veiviseren har et nytt felt på linjen for oppgjør av solgte aksjer: det kjøperen skyldte etter
  betalingen. Er ingenting betalt i året, står salget ikke i bankeksporten, og veiviseren spør om
  det til slutt: selskapet, kostprisen og salgssummen. Salgsavtalen er da påkrevd bilag. En
  innbetaling året etter føres aldri av seg selv: Ekorn spør om den er betalingen fra kjøperen.
- **Året stopper** når kjøperen er en aksjonær, noen i en aksjonærs nære familie, et selskap de har
  bestemmende innflytelse over eller et selskap i samme konsern (aksjeloven § 8-7 og skatteloven
  § 10-11), når noe av salgssummen forfaller senere enn ett år etter 31.12 eller har renter, når
  prisen avhenger av noe som skjer senere, og når det er usikkert om kjøperen betaler
  (regnskapsloven § 5-2).
- `selskap.yaml` har et nytt valgfritt felt under `aapningsbalanse`, `salgssum_til_gode`, for en
  salgssum selskapet hadde til gode 01.01. `regnskap.md` viser salgssummen under «Fordringer», og
  kontrollen krever at seksjonen stemmer med balansen og åpningsbalansen.
- Salgssummen følger med til det som sendes inn på samme linjer som utbytte til gode: «Andre
  fordringer» i årsregnskapet, kode 1570 i næringsspesifikasjonen, og formuen i skattemeldingen.

### Nedskrivning av aksjer i andre selskaper

- **Ny regel i bokføringsmodellen: aksjer i andre selskaper som har falt i verdi, skrives ned til
  virkelig verdi når fallet ikke ventes å gå over, og nedskrivningen føres tilbake når grunnen til
  den er borte** (regnskapsloven § 5-3 tredje ledd). Før stoppet året. Nedskrivningen står mot
  linjen aksjene står på, og verken den eller tilbakeføringen endrer skattepliktig inntekt.
  Aksjer skrives aldri opp over kostpris. Regelen står i tabellen, i `tla/Ekorn.tla`
  (`NedskrivningEierpost` og `ReverseringEierpost`, med invarianten `EierposterHoeystTilKostpris`
  og egenskapen `NedskrivningErIkkeSkatt`) og i `modell.rs`, og er modellsjekket
  (`tla/MCNedskrivning.cfg`).
- Veiviseren spør hvert år selskapet eier aksjer i andre selskaper, om de er verdt minst det de
  står til 31.12. Svarer eieren nei, oppgis verdien per selskap. Grunnlaget for verdien er da
  påkrevd bilag. **Året stopper** når eieren ikke vet hva aksjene er verdt.
- `regnskap.md` har en ny seksjon, «Nedskrivning av aksjer», med det aksjene i hvert selskap er
  skrevet ned med 01.01 og 31.12 og årets endringer. Kontrollen leser hendelsene derfra, og notene
  sier både kostprisen og det aksjene står til.
- **Selges aksjer som er skrevet ned,** går nedskrivningen på dem ut ved salget, som reversering
  av nedskrivning, og gevinsten eller tapet regnes mot kostprisen. Summen er den samme som
  salgssummen minus det aksjene sto til. Ved et delsalg går samme del av nedskrivningen ut som
  av kostprisen. Seksjonen «Nedskrivning av aksjer» har kolonnen «Gått ut ved salg», kontrollen
  legger tilbakeføringen rett før salget, og med `selskap.yaml` godtar den ikke at aksjer som er
  solgt, fortsatt står som skrevet ned. Egenskapen `SalgMaalesMotKostpris` i `tla/Ekorn.tla`
  sier at et salg aldri rører nedskrivningen, og er modellsjekket (`tla/MCNedskrivning.cfg`).
- **Året stopper** når aksjer selges fra en linje i balansen der aksjer er skrevet ned, og Ekorn
  ikke kan se hvilke aksjer som er solgt. En nedskrivning av aksjer som står som flere eierposter
  i samme selskap, føres heller ikke.
- **Aksjer som var skrevet ned før det første året i Ekorn,** legges inn med kostprisen og det de
  var skrevet ned med: feltet «Skrevet ned» under «Aksjer selskapet eier», eller `nedskrevet` på
  eierposten i `selskap.yaml`. Åpningsbalansen regner med det aksjene sto til, og året starter
  derfra. Stemmer ikke aksjene med anleggsmidlene i årsregnskapet fra Brønnøysund, sier skjemaet
  at de kan være skrevet ned. Har `regnskap.md` ingen fjorårstall, holder kontrollen
  nedskrivningen 01.01 opp mot `selskap.yaml`.
- Gjennomgangen for regnskapsfører viser nedskrivningen og tilbakeføringen når det finnes noen.
- **Endret:** linjen i resultatet heter nå «Nedskrivning av finansielle eiendeler», som i
  regnskapsloven § 6-1, og ikke «Nedskrivning av markedsbaserte aksjer». Tilbakeføringen heter
  «Reversering av nedskrivning av finansielle eiendeler». Feltet i `config.yaml` heter
  `nedskrivning_av_finansielle_eiendeler`. Et `regnskap.md` med det gamle navnet må føres på nytt.
- Aksjer som er skrevet ned til null, eier selskapet fortsatt: `ekorn config` spør om
  formuesverdien av dem. Aksjenoten sier at investeringene skrives ned ved verdifall som ikke
  ventes å gå over.

### Kapitalforhøyelse

- **Nye aksjer betalt i penger føres:** en kapitalforhøyelse der aksjonærene selskapet alt har,
  tegner nye aksjer med samme pålydende, betaler dem inn på kontoen og får forhøyelsen registrert
  i Foretaksregisteret samme år. Forhøyelsen skrives i `selskap.yaml` under `kapitalendringer`
  (`selskap.example.yaml` viser hvordan), og i veiviseren svarer du «Aksjeinnskudd ved
  kapitalforhøyelsen» på innbetalingene. De føres som aksjekapital og overkurs, og summen skal
  være hele forhøyelsen. Protokollen og bekreftelsen fra Foretaksregisteret er påkrevde bilag.
- **Utbytte etter forhøyelsen:** et utbytte vedtatt senere i året skal også gi dekning for den
  nye aksjekapitalen (aksjeloven § 8-1 første ledd). Ekorn regner derfor økningen i
  aksjekapitalen fra det som var igjen å dele ut i sist godkjente årsregnskap.
- **Protokollen** viser aksjene og aksjekapitalen slik de er registrert på møtedatoen.
- **Aksjonærregisteroppgaven** for året med forhøyelsen har aksjene og kapitalen før og etter
  (postene 1 til 6), de nye aksjene med datoen forhøyelsen ble registrert (post 9), og det hver
  aksjonær betalte for sine, overkursen medregnet (post 23). Et utbytte vedtatt i året fordeles
  etter aksjene den dagen det ble vedtatt. `config.yaml` har den nye seksjonen
  `kapitalforhoyelse`.
- **Skattemeldingen** forklarer økningen i egenkapitalen som kontantinnskudd.
- **Stiftet og forhøyet samme år:** filene til myndighetene lages ikke. Regnskapet er ført og
  kontrollert, og en regnskapsfører må sende inn.
- **Utenfor fortsatt:** en forhøyelse som ikke er registrert i året den er betalt, nye
  aksjonærer, høyere pålydende, innskudd i annet enn penger, gjeld som gjøres om til aksjer,
  tilleggsinnbetaling uten nye aksjer, og en forhøyelse i et år der overkurs er betalt tilbake. Svaret heter nå
  «Annet innskudd av egenkapital», og stopper året som før.
- I modellen er dette hendelsen `kapitalforhoyelse`, med egenskapen
  `InnskuttKapitalBareInnbetalt` i `tla/Ekorn.tla` (den erstatter `InnskuttKapitalFast`) og
  modellsjekken `tla/MCKapital.cfg`. Med `selskap.yaml` holder kontrollen det som er ført, opp
  mot forhøyelsen i fila.

### Aksjefond

- **Andeler i norske aksjefond føres sammen med aksjene hos megleren,** når aksjeandelen i fondet har
  vært over 80 prosent ved inngangen til hvert år selskapet har eid andelene (skatteloven § 10-20).
  Veiviseren spør hva hvert verdipapir er. Gevinst og tap følger fritaksmetoden, en utdeling er utbytte
  med tre prosent skattepliktig, og andelene står til det laveste av kostpris og verdien 31.12.
- **Fila fra megleren kan ha deler av en andel,** med inntil fire desimaler. Deler av en aksje stopper
  fortsatt året.
- **Andeler kjøpt rett fra bankkontoen** føres med et innskudd og et kjøp samme dag i fila
  (`docs/megler.md`).
- Kombinasjonsfond, rentefond, børshandlede fond og utenlandske fond er fortsatt utenfor, og stopper
  året.
- Andelene står sammen med aksjene på «Markedsbaserte aksjer». Se `docs/megler.md` om linja «Andre
  markedsbaserte finansielle instrumenter».

### Årsregnskapet

- **Rentekostnadene står som «Annen rentekostnad».** Tidligere sto de på linjen for renter til foretak
  i samme konsern. Summene er de samme.
- **Underskjemaet har `versjon="1.1"`,** som Brønnøysunds skjema krever.
- Alt Ekorn skriver til Regnskapsregisteret kontrolleres nå i testene mot skjemaet tjenesten selv
  oppgir (`skjema/aarsregnskap/`): hvert felt, rekkefølgen og feltnumrene.

### Ubetalte regninger

- **En regning fra i fjor kan betales med mer enn det som sto ubetalt.** Avsetningen for et
  honorar er ofte et anslag, og fakturaen kommer på et annet beløp. Før var betalingen sperret
  som betaling av regningen, og det nærmeste svaret førte hele beløpet som en ny kostnad, så
  kostnaden ble ført to ganger og gjelden ble stående. Nå har spørsmålet et svar for regningen
  som ble større: det som sto ubetalt gjør opp leverandørgjelden, og resten er en kostnad i år.
  Svaret som er sperret, viser dit når selskapet har en ubetalt regning fra i fjor.

### Kostnader uten fradrag

- **Ny hendelse i bokføringsmodellen: en kostnad som ikke gir fradrag i skatten.** Tvangsmulkt,
  forsinkelsesgebyr, tilleggsskatt, bøter og gaver er kostnader i regnskapet, men trekkes
  normalt ikke fra i skattepliktig inntekt (skatteloven § 6-1). Før førte Ekorn dem som vanlige
  kostnader med fradrag og merket linja, uten noe svar eieren kunne gi for å få det riktig. Nå
  har en utbetaling svaret «En kostnad som ikke gir fradrag i skatten». Kostnaden står i andre
  driftskostnader, på konto 7791, og er ikke med i fradraget: regnskapet viser den på en egen
  rad under «Skattemessig», og skattemeldingen legger den til igjen som en permanent forskjell
  (`ikkeFradragsberettigetKostnad`). Regelen står i `CLAUDE.md`, `bokforing`-skillen,
  `tla/Ekorn.tla` (med egen modellsjekk, `MCUtenFradrag.cfg`) og `modell.rs`.
- Ekorn avgjør ikke om en betaling gir fradrag. Tyder teksten på en betaling til det offentlige,
  sier veiviseren hva de to svarene betyr, og et svar som vanlig kostnad blir fortsatt merket.
- Sier teksten gave, bot eller forelegg, peker veiviseren på det samme svaret, og et svar som
  vanlig kostnad blir merket.
- `config.yaml` har en ny valgfri linje under `skattemelding`, `kostnader_uten_fradrag`.
  `ekorn config` skriver den bare når året har en slik kostnad.
- Bilaget er vedtaket, kravet eller kvitteringen.
- En regning som er ubetalt 31.12, føres fortsatt alltid med fradrag. Ser den ut til å være til
  det offentlige, merker Ekorn den, så du kan avklare med regnskapsfører om skattemeldingen må
  rettes.
- Et tallgrunnlag der `kostnader_uten_fradrag` er negativ eller større enn andre driftskostnader,
  blir avvist før noe bygges. Det samme gjelder `utbytte_med_sjablon_fra_datterselskap` mot
  utbyttet fra datterselskap og tilknyttet selskap.

### Renter på skatt

- **Skatt betalt med renter kan føres.** Restskatt som ikke er betalt innen 31. mai året etter
  inntektsåret, får rentetillegg, og da er betalingen til Skatteetaten større enn skatten i
  balansen. Før var det utenfor det Ekorn førte, og året stoppet. Nå har spørsmålet om
  betalingen et svar for skatten med renter: skatten gjør opp «betalbar skatt», og resten føres
  som rentekostnad. Står rentene på en egen linje i banken, har den et eget svar.
- Rentene gir ikke fradrag i skatten (skatteloven § 6-40 femte ledd). De står i
  «rentekostnader» i regnskapet, på en egen rad under «Skattemessig», og skattemeldingen legger
  dem til igjen som «rentekostnad på fastsatt skatt». Skatteoppgjøret er bilaget.
- Ekorn velger ikke svaret selv: du skriver rentene slik skatteoppgjøret viser dem, og de skal
  være det betalingen er større enn skatten i balansen med. Er de noe annet, krevde
  Skatteetaten en annen skatt enn den i balansen, og det er fortsatt utenfor det Ekorn fører.
  Beløpet står i svaret, så en senere endring i skatten i balansen stiller spørsmålet på nytt i
  stedet for å dele betalingen annerledes i stillhet.
- **Forsinkelsesrenter til Skatteetaten kan føres.** Betales skatten etter forfall, kommer
  forsinkelsesrenter i tillegg. De er ikke blant unntakene i skatteloven § 6-40 femte ledd, og
  føres som vanlige rentekostnader med fradrag. Spørsmålet om betalingen har et svar for
  forsinkelsesrenter alene, og et for skatten betalt etter forfall, der du skriver
  forsinkelsesrentene og rentetillegget (renter Skatteetaten har lagt på skatten, uten fradrag)
  hver for seg. De skal til sammen være resten av betalingen. Kravet fra Skatteetaten er
  bilaget.
- Bokføringsmodellen har fått hendelsen i alle tre utgavene, med konto 8155 i hovedboken og
  SAF-T-fila, og modellsjekken har fått `MCRenteAvSkatt.cfg`.
- `config.yaml` har fått `rentekostnad_paa_skatt` under `skattemelding`. Et tallgrunnlag der
  den er negativ eller større enn rentekostnadene, blir avvist før noe bygges.
- Rentene på skatt er ikke med i netto rentekostnader i oversikten over rentene i konsernet,
  og gjennomgangen (`ekorn gjennomgang`) viser dem på en egen rad utenfor fradraget.

### Forskuddsskatt som er større enn skatten

- **Forskuddsskatt utover skatten i balansen kan føres.** Et selskap betaler forskuddsskatt
  15. februar og 15. april, satt etter skatten ved forrige skattefastsetting. Fikk selskapet
  skatt ett år og lite eller ingenting året etter, er forskuddsskatten større enn skatten i
  balansen. Før var det utenfor det Ekorn førte, og året stoppet. Nå har spørsmålet om
  betalingen et svar for forskuddsskatt: skatten gjør opp «betalbar skatt», og resten står som
  skatt til gode. Det er ikke en kostnad.
- **Pengene som kommer tilbake fra Skatteetaten, kan føres.** Spørsmålet om innbetalingen har et
  svar for skatt selskapet hadde til gode, der du skriver rentene slik skatteoppgjøret viser
  dem. Det som kommer tilbake uten rentene, skal være det selskapet har til gode. Er det noe
  annet, har Skatteetaten fastsatt en annen skatt enn regnskapet har, og det er fortsatt
  utenfor det Ekorn fører. Skatteoppgjøret er bilaget.
- Rentene er inntekt i regnskapet, men ikke skattepliktig inntekt (skatteloven § 5-60). De står
  i «andre finansinntekter», på en egen rad under «Skattemessig», og skattemeldingen trekker
  dem fra igjen som «renteinntekt på tilbakebetalt skatt».
- Står skatten til gode over årsskiftet fordi pengene ikke er kommet tilbake ennå, stopper året
  med en forklaring: det fører ikke Ekorn. Det samme gjelder renter fordi skatten er satt ned ved en
  endring.
- Bokføringsmodellen har fått de tre hendelsene i alle tre utgavene, med kontoene 1579 og 8055
  i hovedboken og SAF-T-fila, og modellsjekken har fått `MCSkattTilGode.cfg`.
- `config.yaml` har fått `renteinntekt_paa_skatt` under `skattemelding`. Et tallgrunnlag der
  den er negativ eller større enn andre finansinntekter, blir avvist før noe bygges.
- Rentene er ikke med i netto rentekostnader i oversikten over rentene i konsernet, og
  gjennomgangen (`ekorn gjennomgang`) viser dem på en egen rad utenfor renteinntektene.
- Mens selskapet har skatt til gode, føres ikke en innbetaling med «renter» i teksten som
  renter fra banken av seg selv når den er stor nok til å være tilbakebetalingen: Ekorn spør.
  Bankens egne tekster («kreditrenter», «innskuddsrenter») føres som før.
- `ekorn sjekk` sier hva som er galt når et år ført for hånd har skatt til gode 31.12, en
  tilbakebetaling som er for stor, eller skatt ført til gode mens selskapet skylder skatt.
- En termin til Skatteetaten får ikke lenger hjelpeteksten om en betaling på et lån.

### Skatt fastsatt til et annet beløp enn avsatt

- **Skatten for fjoråret kan være fastsatt til et annet beløp enn regnskapet satte av.** Skatten
  i årsregnskapet er et anslag, og skatteoppgjøret kommer året etter. Før stoppet året når
  Skatteetaten krevde et annet beløp, også for en krone. Nå føres forskjellen mot
  skattekostnaden i året skatteoppgjøret kommer (regnskapsloven § 4-2 andre ledd), uten å endre
  skattepliktig inntekt.
- **Fastsatt høyere:** spørsmålet om betalingen til Skatteetaten har et svar der du skriver
  skatten og rentene slik skatteoppgjøret viser dem. Betalingen gjør opp «betalbar skatt», det
  som manglet er skattekostnad, og rentene føres uten fradrag. Ble skatten også betalt etter
  forfall, har forsinkelsesrentene et eget felt, og gir fradrag.
- **Fastsatt høyere mens selskapet har skatt til gode:** da kommer mindre tilbake enn
  selskapet hadde til gode. Spørsmålet om innbetalingen har et svar for det: det som manglet,
  går fra skatt til gode til skattekostnaden, og resten gjør opp det selskapet hadde til gode.
  Er økningen større enn det selskapet hadde til gode, betaler selskapet resten, og svaret for
  betalingen regner med det.
- **Fastsatt lavere:** spørsmålet om innbetalingen fra Skatteetaten har et svar for skatt som
  kommer tilbake, også når det er mer enn selskapet hadde til gode. Har selskapet betalt det
  skatten ble fastsatt til, spør veiviseren ved årets slutt, og resten går ut av balansen.
  Skattekostnaden kan da bli negativ, og merknadene sier hvorfor.
- **Restskatt under 100 kr:** Skatteetaten krever ikke inn under 100 kr
  (skattebetalingsforskriften § 10-4-1), og det gjelder det som er igjen etter
  forskuddsskatten. Før så Ekorn på hele skatten, så året stoppet når det var igjen for
  eksempel 50 kr av 5 000. Det samme gjelder når skatten ble fastsatt lavere enn avsatt og
  under 100 kr skiller den fra det som er betalt.
- Skatt som ikke kreves inn, står i skattemeldingen på kode 8324 (for mye avsatt skatt), og
  ikke lenger som et fradrag i årets betalbare skatt på 8300.
- **Penger tilbake på fjorårets skatt** føres bare når selskapet har betalt mer enn den fastsatte
  skatten. Står tilbakebetalingen før betalingen, stopper året og sier det.
- **Skatt til gode som ikke kommer tilbake:** Skatteetaten betaler heller ikke tilbake under
  100 kr. Har selskapet skatt til gode 31.12, spør veiviseren hva skatteoppgjøret viste, og et
  slikt beløp blir skattekostnad. Det samme gjelder når skatten ble fastsatt så mye høyere at
  ingenting kom tilbake.
- Tekstene om skatt som ikke kreves inn, viser ikke lenger til skattebetalingsforskriften
  § 10-4-3: den gjelder restbeløp under 50 kr. Føringen er den samme.
- Tallene skal stemme med banken på kronen. Gjør de ikke det, sier Ekorn hva som mangler, og
  fører ingenting. Skatteoppgjøret er bilaget.
- Ekorn fører det bare når det var avsatt skatt, og den fastsatte skatten er over 0. En skatt
  fastsatt til 0, eller en skatt der regnskapet ikke hadde noen, kan bety et underskudd
  regnskapet ikke kjenner, og er fortsatt utenfor det Ekorn fører.
- Endringen står på raden «For lite (+) / for mye (−) avsatt skatt» under «Skattemessig».
  Kontrollen av skattemeldingen og gjennomgangen (`ekorn gjennomgang`) holder den utenfor årets
  skatt.
- I skattemeldingen står for lite avsatt skatt på kode 8323 og for mye avsatt på 8324, ved
  siden av årets betalbare skatt på 8300. `config.yaml` har fått linjen `for_lite_avsatt_skatt`.
- Bokføringsmodellen har fått de fire hendelsene i alle tre utgavene, og modellsjekken har fått
  `MCSkattFastsatt.cfg`.

### Kortsiktig lån fra selskap

- **Et lån fra et annet selskap kan stå som kortsiktig gjeld.** Skal hele lånet betales tilbake
  innen ett år, eller kan långiveren kreve det tilbake når som helst, stoppet Ekorn året. Det
  gjelder ofte et løpende mellomværende med et selskap eieren selv eier. Nå spør veiviseren ved
  årets slutt når lånet skal betales tilbake, som den alt gjør for lånet fra aksjonær. Et
  kortsiktig lån står som «Lån fra selskap (kortsiktig)» under kortsiktig gjeld i `regnskap.md`,
  som annen kortsiktig gjeld i årsregnskapet og i næringsspesifikasjonen (kode 2990), og med
  samme kode i SAF-T-fila. Et lån med avdrag står som langsiktig i sin helhet (regnskapsloven
  § 5-13 tredje ledd). Kontoen i hovedboken er 2290 som før, og bokføringsmodellen er uendret:
  det er plassen i balansen som er ny. Svaret som stoppet året, er borte.
- **Fjorårets tall står der fjorårets regnskap hadde lånet** (regnskapsloven § 6-6). Før viste
  Ekorn fjorårets tall på årets linje, også det året et lån fra aksjonær gikk fra langsiktig til
  kortsiktig. Da avvek sammenligningstallene i årsregnskapet fra det som ble sendt inn året før.
  Nå har balansen to rader det året et lån skifter plass, for lånet fra aksjonær og for lånet
  fra et annet selskap, og `config.yaml` har fjorårets tall på fjorårets linje. `ekorn sjekk`,
  låsen og `scripts/tla_sjekk.py` leser lånet som ett tall, hvilken rad det enn står på.
- **Næringsspesifikasjonen bruker samme koder for lån fra aksjonær som SAF-T-fila.** Et
  kortsiktig lån fra en personlig eier sto som annen kortsiktig gjeld (2990). Kodelista har en
  egen kode for gjeld til personlige eiere, også den kortsiktige (2910), og den brukes nå. Er en
  av eierne et selskap, sto et lån fra aksjonær likevel som gjeld til personlige eiere (2250).
  Nå står det som annen gjeld (2290 eller 2990), sammen med lån fra andre selskaper. Summene
  for langsiktig og kortsiktig gjeld er de samme som før.
- Det første året i Ekorn finnes ikke fjorårets regnskap, og fjorårets tall vises på samme linje
  som årets. Spørsmålene om lånene sier det, og ber eieren avklare med regnskapsføreren når
  lånet sto på en annen linje i fjorårets årsregnskap.

### Lån fra selskap i samme konsern

- **Ny regel i bokføringsmodellen: renter på lån fra et selskap i samme konsern står på egen
  linje.** Et holdingselskap låner ofte penger av sitt eget datterselskap. Rentene sto som andre
  rentekostnader, og gjelden som gjeld til andre. Regnskapsloven § 6-1 har en egen linje for
  rentekostnad til foretak i samme konsern, Skatteetaten har egne koder for gjelden og rentene,
  og notene skal si hvor mye av gjelden som gjelder slike selskaper (§ 7-36 femte ledd). Nå
  fører Ekorn rentene på konto 8130, «Rentekostnad til foretak i samme konsern», når långiveren
  er et datterselskap: en eierpost med samme navn og over 50 % eierandel. Er långiveren i samme
  konsern uten at selskapet eier den, for eksempel et søsterselskap eller et morselskap, skriver
  du `samme_konsern: true` på långiveren i `selskap.yaml`. Fradraget i skatten er det samme, og
  grensen på 5 millioner kroner i netto rentekostnader teller begge linjene. Regelen står i
  tabellen, i `tla/Ekorn.tla` (`RenterSelskapslaan` og `RenterLagtTilLaan` har fått feltet
  `konsern`, resultatet feltet `renteTilKonsern`, og `SelskapslaanBareRenterIResultat` gjelder
  begge linjene) og i `modell.rs`, og er modellsjekket i `tla/MCSelskapslaan.cfg` og
  `tla/MCMotregning.cfg`.
- `regnskap.md` har raden «Rentekostnad til foretak i samme konsern» når den har et beløp i år
  eller i fjor, seksjonen heter «Lån fra selskap i samme konsern», og noten om lånet sier at
  hele beløpet er gjeld til foretak i samme konsern. `ekorn sjekk` og `scripts/tla_sjekk.py`
  leser forholdet derfra. Årsregnskapet har rentene i feltet for rentekostnad til foretak i
  samme konsern, næringsspesifikasjonen og SAF-T-fila har kode 8130 for rentene og 2260 for
  gjelden, eller 2920 når lånet er kortsiktig. `config.yaml` har fått
  `rentekostnad_til_foretak_i_samme_konsern` og `gjeld_til_foretak_i_samme_konsern`.
- Er långiveren et tilknyttet selskap, sier noten at gjelden er gjeld til tilknyttet selskap.
  Rentene står som andre rentekostnader, for loven har ingen egen linje for dem.
- Ekorn fører lånene fra flere selskaper samlet. Er bare noen av långiverne i konsernet, føres
  alt som gjeld og renter til andre, og regnskapet får en merknad om at fordelingen må avklares
  med regnskapsføreren. Det samme gjelder det året aksjene i et datterselskap som er långiver,
  selges: forholdet 31.12 avgjør.
- Skjemaet for selskapet beholder `samme_konsern` på långiveren når det lagres på nytt med
  samme långiver.
- **Skjemaet for selskapet tar ikke lenger bort långivere det ikke viser.** Skjemaet har felt
  for én långiver. Hadde du skrevet flere i `selskap.yaml`, forsvant de andre når skjemaet ble
  lagret på nytt. Nå står de igjen, også når den første byttes. Står det flere i fila, tar et
  tomt felt ikke bort noen av dem: det gjøres i fila.
- **Skjemaet leser listene i `selskap.yaml` slik du har skrevet dem.** Hadde du skrevet
  aksjonærene, eierpostene eller långiverne med et annet innrykk enn skjemaet bruker, eller
  skilt dem med en tom linje, kunne skjemaet skrive en aksjonær eller eierpost to ganger, eller
  ta bort en långiver og det du hadde skrevet om datterselskap, utland og konsern. Nå skrives
  hver post én gang, og det du har skrevet på den, står igjen. Det gjaldt bare en fil skjemaet
  selv hadde skrevet, før åpningsbalansen gikk opp: ellers skriver skjemaet ikke over fila.
- Gjennomgangen sier fra når `regnskap.md` og `selskap.yaml` er uenige om långiveren er i
  konsernet. Et år som er ført før denne versjonen, stopper ikke i kontrollen av den grunn.
- Det første året i Ekorn kan fjorårets rentekostnad til foretak i samme konsern oppgis sammen
  med de andre tallene fra fjorårets resultat, når selskapet skyldte et konsernselskap penger
  01.01.

### Rentene i konsernet

- **Et selskap i konsern får opplysningene om rentene i konsernet med i skattemeldingen.** Et
  holdingselskap med et datterselskap er selskap i konsern etter skatteloven § 6-41 femte ledd,
  også når ingen lager konsernregnskap. Da skal skattemeldingen ha opplysninger om rentene i den
  norske delen av konsernet, selv om rentene er små. Ekorn sendte ingenting om dette. Nå spør
  veiviseren ved årets slutt hvem som gir oversikten over netto rentekostnader: et annet selskap
  i konsernet, som skattemeldingen da viser til, eller selskapet selv. Gir selskapet den selv,
  oppgir du netto rentekostnader for hvert av de andre norske selskapene i konsernet, og Ekorn
  regner ut selskapets eget tall. Er netto rentekostnader i den norske delen av konsernet over
  25 millioner kroner til sammen (fjerde ledd), stopper året: da må skattemeldingen ha hele
  beregningen av rentebegrensningen, og den lager ikke Ekorn. Bokføringsmodellen er ikke endret.
- Selskapet regnes som selskap i konsern når det eide et datterselskap ved inngangen til året,
  eller har en aksjonær som er et selskap med over halvparten av aksjene. Et datterselskap kjøpt
  i året teller fra året etter. Har du bare skrevet `samme_konsern: true` på en långiver, eller
  ført opp selskaper under `konsern`, spør veiviseren om selskapet var i konsern alt ved
  utgangen av året før.
- `selskap.yaml` har fått `konsern` (andre norske selskaper i konsernet som ikke står andre
  steder i fila), `konsernspiss` (det øverste morselskapet, når det ikke er aksjonæren selv) og
  `utenlandsk: true` på en eierpost (et utenlandsk datterselskap hører ikke til den norske delen
  av konsernet). For å gi oversikten selv må hvert selskap i konsernet stå med et gyldig
  organisasjonsnummer.
- `regnskap.md` har seksjonen «Rentebegrensning», og `config.yaml` har `rentebegrensning` under
  `skattemelding`, med `morselskap` og `morselskap_forrige_aar` når selskapet har et morselskap.
  Skattemeldingen har opplysningene i skjemaene for både 2025 og 2026, sammen med rentene til og
  fra hvert selskap i konsernet. Regnskapet har de rentene samlet, så med flere långivere eller
  flere låntakere i konsernet sier `ekorn config` fra, og en regnskapsfører må lage
  skattemeldingen.
- Kontrollen holder oversikten mot regnskapet: tallet for selskapet selv skal være rentene i
  resultatet, og summen kan ikke være over 25 millioner kroner.
- Gjennomgangen sier fra når selskapet var i konsern ved inngangen til året og regnskapet
  mangler «Rentebegrensning». Merknaden om grensen for konsernet, som sto i regnskapet til et
  selskap i konsern med netto rentekostnader, er erstattet av spørsmålet.
- Skjemaet for selskapet beholder `datterselskap` og `utenlandsk` på en eierpost når det lagres
  på nytt med samme eierpost. Før falt `datterselskap` bort.
- Opplysningene er bygd etter Skatteetatens skjema og veiledning, og er kontrollert mot
  skjemaene. De er ikke prøvd mot Skatteetatens tjeneste.

### Motregning mot lån fra selskap

- **Ny regel i bokføringsmodellen: utbytte eller salgssum selskapet har til gode hos
  långiveren, kan gjøres opp mot lånet fra långiveren (motregning).** Et holdingselskap som har
  lånt penger av et selskap det eier aksjer i, får ofte utbyttet trukket fra lånet i stedet for
  betalt, eller selger aksjer til långiveren mot lånet. Ingen av delene står i bankeksporten, og
  før stoppet Ekorn året. Nå føres det i to steg ved årets slutt: utbyttet eller salget føres som
  noe selskapet har til gode (svarene i sjekklista for utbytte og salgssum som ikke var kommet
  inn 31.12), og spørsmålet om lånet spør, sammen med rentene og saldoen, hvor mye av det som er
  gjort opp mot lånet. Fordringen og lånet går ned like mye (konto 1570 eller 1575 mot 2290), og
  ingenting er ny inntekt, kostnad eller bank. Beløpet kan ikke være større enn det som står til
  gode, og ikke større enn lånet med årets renter, så hele lånet kan gjøres opp. Avtalen eller
  erklæringen om motregning er påkrevd bilag
  (bokføringsloven § 10). Regelen står i tabellen, i `tla/Ekorn.tla` (`FordringMotregnet` og
  `SalgssumMotregnet`, med den nye egenskapen `SelskapslaanNedBetaltEllerMotregnet`, og
  `InnbetaltFordringErIkkeInntekt` og `InnbetaltSalgssumErIkkeInntekt` utvidet til å gjelde
  begge måtene en fordring gjøres opp på) og i `modell.rs`, og er modellsjekket med en egen
  sjekk, `tla/MCMotregning.cfg`.
- `regnskap.md` viser motregningen på egne rader under «Lån fra selskap» og under «Fordringer»,
  og noten om lånet nevner den. «Innbetalt (+) / nedbetalt (−) i året» og «Betalt inn i året» er
  bare det som gikk over kontoen. `ekorn sjekk` og `scripts/tla_sjekk.py` fører motregningen fra
  radene.
- Feltene for motregning vises bare når selskapet både har lån fra et annet selskap og noe til
  gode i utbytte eller salgssum. Sjekklista og spørsmålet om lånet sier hvor en motregning føres,
  og stemmer ikke saldoen fra långiveren, sier feilmeldingen det samme. Spørsmålet om salgssum
  selskapet har til gode 31.12 kommer nå etter spørsmålet om lånet, og gjelder det som står igjen
  etter motregningen.
- Et lån som er ettergitt, gjort om til aksjer, eller gjort opp mot noe annet enn utbytte eller
  salgssum selskapet har til gode, stopper fortsatt året. Ekorn kan ikke se hvem som skylder
  selskapet pengene: at det er långiveren, bygger på svaret ditt og på avtalen om motregningen.

### Utbytte fra flere eierposter

- **Regel i bokføringsmodellen endret: et år kan ha utbytte både fra et datterselskap selskapet
  eier mer enn 90 % av, og fra en eierpost på 20 til 90 %.** Hvert utbytte følger eierandelen i
  selskapet det kom fra (skatteloven § 2-38 sjette ledd): det første er helt fritatt, og 3 % av
  det andre er skattepliktig. Før nektet Ekorn det andre utbyttet i et slikt år («den kombinasjonen
  avgjør ikke Ekorn»), og året kunne verken føres ferdig eller stoppes. Vakten er tatt ut av
  `modell.rs` og `tla/Ekorn.tla`, og regelen står i `CLAUDE.md` og `bokforing`-skillen.
- Det samme gjelder et år der selskapet eide to datterselskaper med mer enn 90 %, solgte seg ned i
  det ene og svarte at det ikke lenger var konsern 31.12: utbyttet derfra får sjablonen, og
  utbyttet fra det andre er fortsatt helt fritatt.
- `config.yaml` har en ny valgfri linje under `skattemelding`,
  `utbytte_med_sjablon_fra_datterselskap`: den delen av utbyttet fra datterselskap og tilknyttet
  selskap som får 3 %-sjablonen. `ekorn config` skriver den bare i et år med begge slag. Uten den
  avgjør `eierandel_for_fritaksmetoden` for hele linja, som før.

### Eierposter

- **En eierpost som krysser 50 % eller 20 %, blir ikke lenger stående på feil linje i balansen.**
  Aksjene i et selskap står som datterselskap ved bestemmende innflytelse, som tilknyttet selskap
  fra 20 % av stemmene, ellers som andre aksjer (regnskapsloven §§ 1-3 og 1-4). Flyttingen mellom
  linjene fører ikke Ekorn, og før ble aksjene stående der de sto: årsregnskapet kunne oppgi
  selskapet som morselskap uten at det var det. Nå spør veiviseren etter et delsalg av et
  datterselskap eller et tilknyttet selskap om selskapet fortsatt er det 31.12 (spørsmålet
  `balanselinje-N`), og «nei» stopper året. Året etter holdes linjene i `selskap.yaml` mot linjene i
  regnskapet, og et avvik stopper året med tallene for hver linje. Det gjelder også et kjøp som
  løfter en eierpost over en grense. **Et år der en del av et datterselskap eller tilknyttet
  selskap er solgt, får ett spørsmål til når veiviseren kjøres på nytt.**
- **Et konsernbidrag og innbetalt kapital som betales tilbake fra en eierpost, er ikke utbytte.**
  Sier teksten i banken konsernbidrag, kapitalnedsettelse eller tilbakebetaling av kapital eller
  overkurs, sier veiviseren det, med skatteloven § 10-3 og § 10-11 andre ledd, og peker på «Noe
  annet», som stopper året. Svares det likevel utbytte, blir linja merket for regnskapsføreren.
  Før var hjelpen «teksten tyder på utbytte».
- **Lønn og honorar til en annen enn eieren kan stoppe året.** Sier teksten lønn, styrehonorar
  eller feriepenger, har linja valget «Lønn eller honorar til en person», som stopper året, og et
  svar som kostnad blir merket. Før fantes valget bare når teksten navnga eieren.
- **Et lån til eller fra et selskap dere eier aksjer i, tydes ikke lenger som aksjekjøp eller
  utbytte.** Sier teksten i banken lån og navngir en eierpost som verken står som låntaker eller
  långiver i `selskap.yaml`, sier veiviseren hvor selskapet skal legges inn for at Ekorn skal
  føre lånet, og et svar som kostnad, kjøp eller utbytte blir merket.
- **En senere betaling for aksjer som alt er solgt** (earn-out, tilleggsvederlag, etteroppgjør)
  får sin egen forklaring: sto beløpet til gode, er det salgssum selskapet hadde til gode. Ble
  det først kjent senere, fører ikke Ekorn det, og «Noe annet» stopper året.

### Veiviseren sier fra om de vanligste feilene

- **De svarene som passer, står først.** Ekorn leser teksten og beløpet på banklinja, og viser i
  terminalen bare svarene som kan stemme. `v` viser alle.
- **Kjøpet av en eierpost kan ikke bli en kostnad.** Er eierposten kjøpt i år, og sier teksten kjøp
  eller er beløpet lik kostprisen, er kostnadssvarene sperret. Før ble aksjene ført både som en
  eiendel og som en kostnad.
- **Aksjekapitalen fra stiftelsen føres én gang.** Det første året har innbetalingen sitt eget svar.
  Pengene står alt i åpningsbalansen, og stiftelsesdokumentet er påkrevd bilag.
- **En regning fra i fjor som blir betalt i år,** gjenkjennes på beløpet. Står det fortsatt igjen
  leverandørgjeld fra 01.01 når linjene er ført, spør Ekorn hva som skjedde med den.
- **Betalbar skatt uten skattekostnad i fjor,** eller sammen med et underskudd til fremføring, blir
  spurt om det første året.
- **Åpningsbalansen som ikke går opp,** får et hint som passer: aksjer kjøpt i år, eller et selskap
  stiftet i år.
- **Eierposter som ikke stemmer med balansen,** stopper `ekorn config`: aksjonærregisteroppgaven og
  skattemeldingen bygger på begge.
- **Rester av malen i `selskap.yaml`,** som et testnummer i stedet for et fødselsnummer, blir nevnt.
  Et testnummer kan ikke sendes til myndighetene på ordentlig.
- **Protokollen** peker ikke lenger på en frist som kan ha gått ut. Den sier hvordan et møte kan
  holdes uten å møtes fysisk (aksjeloven § 5-7), og sier fra når regnskapet er skrevet etter møtet.

### Vinduet

- **Svaret på et steg står på raden med knappen du trykket på,** og siden ruller til det. Før sto det
  nederst på kortet, ofte utenfor vinduet.
- **Kan ikke et svar i veiviseren brukes, står grunnen på svaret du valgte,** og markøren står i
  feltet som skal rettes. Tastaturet står på det første svaret når et nytt spørsmål kommer.
- **Selskapsskjemaet** sier over «Lagre» hva som mangler, og går til det første feltet som må rettes.
  Det spør før det kaster noe du har skrevet. Knappen som henter balansen fra årsregnskapet, står
  over feltene den fyller ut.
- **«Rett opplysningene om selskapet …»** i sidefeltet åpner `selskap.yaml`.
- **Stopper året fordi noe er utenfor det Ekorn fører,** er neste knapp «Vis gjennomgangen», med det
  regnskapsføreren trenger.
- **Teksten og den framhevede knappen for neste steg sier alltid det samme.** Er tallgrunnlaget
  utdatert, lages det på nytt først. Meldinger i vinduet viser til knapper, ikke til kommandoer.
- **Startes appen fra menyen for første gang,** legges selskapet i mappa `Ekorn` under dokumentene, og
  ikke løst i hjemmemappa.
- **Dialogene** godtar bare det steget kan bruke: knappen er grå til datoen eller beløpet er skrevet.
- **Mindre pynt.** Den fargede streken langs kanten av meldingene (Mac) og boksen «Neste steg» (Windows)
  er borte, og det er også skyggen og den blå rammen på årskortet (Mac). Under navnet på selskapet står
  det ikke lenger hva Ekorn er.
- **Én knapp for neste steg,** på årskortet. Den samme knappen sto også øverst i vinduet på Mac og
  Windows. Tasten for neste steg virker som før.
- **Et dobbelttrykk på det siste svaret** skriver ikke lenger regnskapet før du har sett tallene (Linux).
- **Å fjerne et lagringssted og å godkjenne hvem som kan lese kopiene** må bekreftes med et ord, likt
  på Linux, Mac og Windows. Feiler det å legge til et sted, blir det du har skrevet stående.

### Terminalen

- En merknad skrives én gang, og ikke på nytt etter hvert svar.
- Er verdien du oppgir av aksjer under en tidel av det de står til, spør Ekorn om det er verdien per
  aksje.
- Kontrollen før låsing sier at Ekorn lager filene til skattemeldingen når den sendes. Før ba den om et
  nummer du ikke trenger å finne selv.
- De engelske tekstene bruker de engelske navnene på kommandoene, som `ekorn guide`.

### Innsendingen

- **Et uklart svar på det siste steget er nå usikkert, ikke «ikke levert».** Feilet det siste kallet
  hos Skatteetaten eller Altinn (HTTP 5xx), eller kunne svaret ikke leses, sa Ekorn at dokumentet
  ikke var levert og ba deg sende på nytt, selv om det kunne ha kommet fram. Nå ber Ekorn deg se
  etter i Altinn-innboksen først, som når svaret ble helt borte.
- **Ingenting sendes på nytt mens det er usikkert om det kom fram.** Det gjaldt før bare
  årsregnskapet i terminalen. Du sier fra hva du fant, med `--funnet` eller `--ikke-funnet`.
- **Sender du skattemeldingen en gang til,** minner Ekorn om den forrige, som kan vente i Altinn.
- **Ble en innsending avbrutt,** holder det å svare én gang på om du fant den. Før ble det første
  svaret avvist.

### Skattemeldingen

- **Utbyttet i egenkapitalavstemmingen står med hele beløpet.** Har regnskapet øre, kan postene
  rundet hver for seg avvike en krone eller to fra endringen i egenkapitalen. Den kronen ble før tatt
  fra linja for avsatt utbytte. Nå står den for seg, som annen endring i egenkapitalen.
- Oppgir du 0 kr i formuesverdi mens selskapet eier aksjer, sier `ekorn config` fra: 0 stemmer
  bare når aksjeoppgaven viser 0 kr per aksje. Før ble bare en verdi under en tidel av kostprisen
  spurt om.

### Formatet

I `config.yaml` står vedtakene nå i `utbytte_vedtak`. En eldre `config.yaml` med
`utbytte_vedtaksdato` leses som før.

Et år med konto hos megler har fem nye linjer i `config.yaml`: `reversering_av_nedskrivning` og
`nedskrivning_av_finansielle_eiendeler` under finanspostene, `markedsbaserte_aksjer` og
`innskudd_hos_megler` under omløpsmidlene, og `markedsverdi_boersnoterte_aksjer` under
`skattemelding`. Andre år er uendret, og en `config.yaml` uten linjene leses som før.

## [1.7.0]

Første utgave etter 1.6.1. Det som var planlagt som 1.6.2, ble ikke gitt ut for seg og står nederst
her.

### Oppgraderer du fra 1.6.1 eller eldre

- **Et år som ikke er sendt inn:** kjør `ekorn foer <år>` først. Veiviseren har fått ett nytt
  spørsmål til slutt, en sjekkliste over det Ekorn ikke fører, og noen år får ett til. Lag så
  filene på nytt med `ekorn config <år>` og `ekorn innsending <år>`.
- **Et år som er låst:** Ekorn endrer det ikke. Kontrollen kan si at skatten er regnet på den gamle
  måten. Det er en opplysning, ikke en feil du skal rette i mappa.
- **Har du sendt inn en skattemelding laget med 1.5.0 til 1.6.1,** og selskapet hadde foreslått
  utbytte, skatt å betale eller ingen aksjer 31.12, kan formuen bak aksjene være oppgitt feil. Se på
  tallene sammen med en regnskapsfører, og få levert endret skattemelding hvis de er feil.

### Ekorn spør om det den ikke kan se, og stopper heller enn å sende noe galt

Fem gjennomganger av 1.7.0 før utgivelse fant tilfeller der Ekorn førte året og laget filene uten
et ord, selv om tallene ble feil. De fleste gjelder noe som ikke står i bankfila. Ekorn fører dem
fortsatt ikke, men sier nå fra og stopper, slik at en regnskapsfører kan ta året.

- **Ny sjekkliste til slutt i veiviseren: «Det Ekorn ikke fører».** Ett spørsmål med ni punkter:
  aksjer i et utenlandsk selskap, megler eller rådgiver betalt for kjøp eller salg av aksjer,
  utbytte et selskap du eier i har vedtatt men ikke betalt, konkurs eller varig verdifall, salg der
  ikke hele summen er betalt, konsernbidrag eller tilbakebetalt kapital, nye eiere eller endret
  aksjekapital, tilleggsutbytte som ikke er betalt ut, og revisjon. Svarer du ja, stopper året.
  Tidligere ble alt dette ført som om det ikke fantes: et selskap med revisor fikk for eksempel
  årsregnskapet sendt som «ikke revidert».
- **Overkurs.** Har balansen overkursfond, må `selskap.yaml` si hvor mye overkurs aksjonærene har
  betalt inn (`selskap: innbetalt_overkurs`). Uten tallet lager ikke `ekorn config` filene.
  Tidligere sto innbetalt overkurs som 0 i aksjonærregisteroppgaven.
- **Avsatt utbytte som ikke er betalt i året.** Aksjonærregisteroppgaven skal ha utbyttet det året
  det ble vedtatt. Ekorn tar det med når det betales, så `ekorn config` stopper når noe av
  avsetningen står ubetalt 31.12, og året etter når det betales. Tidligere manglet utbyttet i
  oppgaven det ene året og kom med feil dato det neste.
- **Utbytte betalt før generalforsamlingen.** Er utbetalingen datert før møtet i fjorårets
  protokoll, stopper `ekorn config` og viser til aksjeloven § 8-2. Ble møtet holdt tidligere enn
  protokollen sier, oppgir du datoen med `--vedtaksdato`.
- **To utbyttevedtak i ett år** kunne slås sammen til én utdeling med `--vedtaksdato`. Det går
  ikke lenger: hver utdeling skal stå for seg i oppgaven, og Ekorn skriver bare én.
- **To aksjonærer med samme fødselsnummer** godtas ikke lenger, verken i skjemaet eller i
  `selskap.yaml`.
- **Et tall i `selskap.yaml` som ikke kan leses** («45 000», «45000 kr», «45000,50», «45.000»,
  «25 %») stopper med navnet på feltet. Tidligere ble det lest som 0, eller som 45.
  Organisasjonsnummeret kan skrives med mellomrom.
- **Feil innrykk i `selskap.yaml`:** meldingen sier hvilken linje, og `ekorn` skriver ikke lenger
  «Selskapet er på plass» rett etter en feil.
- **Rettet vedtaksdato:** rettes datoen for et utbyttevedtak i veiviseren etter at `ekorn config`
  er kjørt, sier Ekorn at tallgrunnlaget er utdatert. Tidligere sto den gamle datoen igjen.
- **Lån fra deg til selskapet:** veiviseren sier hva du gjør når det ikke finnes en skriftlig
  avtale (skriv den nå, og dater den dagen du signerer).
- **Feil filtype som bankfil:** en Excel- eller PDF-fil gir en melding om å velge CSV, ikke
  uleselige tegn.
- **Skattemeldingen:** `ekorn innsending` ber ikke lenger om partsnummeret. Ekorn henter det selv
  når du sender.
- **Aksjeoppgaven (RF-1088)** kommer fra Skatteetaten, ikke fra selskapene du eier aksjer i, slik
  appen og veiledningen sa.
- **Utgivelsen:** en ny utgave merkes ikke som «siste» før alle nedlastingene er lagt ved, så
  nedlastingslenkene aldri peker på en utgave uten filer.

### Rettet: tall og opplysninger i skattemeldingen

Feilene fantes i alle versjoner der Ekorn lager skattemeldingen selv.

- **Formuen bak aksjene er med også når selskapet ikke eier aksjer 31.12**, eller aksjene er verdt
  0 kroner. Før falt hele formuesdelen bort, også pengene i banken.
- **Foreslått utbytte og årets skatt trekkes ikke fra som gjeld i formuen** (skatteloven § 4-3 første
  ledd d og e). Et utbytte fra før er gjeld når det er forfalt. Står et slikt utbytte ubetalt 31.12,
  spør Ekorn når det skulle betales, også i et åpent år du alt har ført.
- **Et lån fra aksjonæren oppgis også når det er kortsiktig, eller er betalt tilbake i løpet av
  året**, med saldoen 31.12.
- **Notene nevner ikke lenger aksjer som er solgt**, og viser kostprisen som er igjen etter et
  delsalg. En eierpost som er solgt, blir stående i `selskap.yaml` med det nye feltet `solgt_aar`
  («Salgsår» i skjemaet). Det gamle rådet om å fjerne den ødela åpningsbalansen.
- **Ekorn sier fra når eierpostene i `selskap.yaml` ikke stemmer med aksjene i regnskapet.**
- **Penger inn med «lån» i teksten føres bare av seg selv som lån fra deg når teksten navngir deg**
  eller sier eier eller aksjonær. Før ble også et lån fra banken, eller noen andres tilbakebetaling,
  ført som et lån fra eieren uten spørsmål. Nå spør Ekorn.
- **Skatten i regnskapet er den samme som i skattemeldingen.** Regnskapet regnet skatten av øre og
  skattemeldingen av hele kroner, så de kunne være 1 krone fra hverandre i år med skatt. Nå regnes
  begge av hele kroner, og underskuddet til fremføring er uten øre. Kjør `ekorn foer <år>` på nytt
  for et åpent år. Et låst år endres ikke: kontrollen sier at skatten er regnet på den gamle måten.
- **Øre i regnskapet stopper ikke lenger skattemeldingen.** Eide selskapet 20 til 50 % av et annet
  selskap, eller sto en regning med øre ubetalt 31.12, kunne filene ikke lages, og eieren hadde ikke
  noe å rette. Årsregnskapet og skattemeldingen bygges nå av de samme tallene i hele kroner.
- **Aksjer i tilknyttet selskap står på sin egen linje i årsregnskapet som sendes inn**, som i
  `regnskap.md`. Før sto de sammen med andre aksjer.
- **Utbytte fra et datterselskap som selges i samme år, får 3 %-sjablonen.** Fullt fritak krever mer
  enn 90 % ved utgangen av året (skatteloven §§ 2-38 og 10-4). Ekorn spør om eierandelen 31.12 når
  aksjer i et datterselskap er solgt. Ble de solgt et tidligere år, spør Ekorn hva pengene er.
- **Likvidasjonsutbytte føres ikke lenger av seg selv som vanlig utbytte.** Det er oppgjør for
  aksjene (skatteloven § 10-37). Utbytte som er ført tilbake, spør Ekorn også om.

### Rettet: hva som er sendt, og hva som må sendes

- **Aksjonærregisteroppgaven kan sendes innen 31. januar.** Den venter ikke lenger på protokollen,
  som gjerne kommer om våren, eller på formuesverdien av aksjene. Svar «vet ikke» på formuesverdien,
  så lager Ekorn det som kan lages. Skattemeldingen kommer når du har tallet.
- **En prøve mot testmiljøet teller ikke som sendt**, og hindrer ikke den ekte innsendingen. En
  prøve kan heller ikke bytte ut kvitteringen for noe som er sendt på ordentlig.
- **Skattemeldingen er «lastet opp», ikke «sendt», til du har trykket «Send inn» i Altinn.** Det står
  på årskortet, i neste steg og før du låser.
- **Året er ikke ferdig sendt før skattemeldingen også er det.** Før foreslo appene å låse uten den.
- **Før låsen sier Ekorn hvilke dokumenter som ikke er sendt herfra**, og stopper når det er
  usikkert om noe kom fram, eller når regnskapsføreren har åpne merknader. Har andre levert for
  deg, kan du låse fra kortet.
- **Ekorn sier ikke lenger at du kan fylle ut skattemeldingen selv i Altinn.** Et aksjeselskap
  leverer den fra et regnskaps- eller årsoppgjørsprogram.
- **Ekorn lover ikke lenger et rettebilag det ikke kan føre.** Rettelser av et låst år kommer i en
  senere versjon.
- **En bilagsliste som ikke kan leses, er et avvik.** Før ble den regnet som tom.

### Rettet: feil som er lette å gjøre

- **Penger til deg selv er bare en kostnad når du har lagt ut for selskapet** og har kvitteringen.
  Linja merkes for regnskapsføreren. Lønn og honorar til deg stopper året.
- **En faktura, et honorar eller leie er ikke utbytte**, heller ikke fra et selskap du eier i.
  Ekorn sier det, og merker linja når du svarer noe annet.
- **Formuesverdien gjelder alle aksjene til sammen.** Teksten ba om verdien per aksje. Er tallet
  under en tidel av det aksjene kostet, spør Ekorn om det er verdien av én aksje.
- **Nedbetaling av lån viser lånet før og etter**, og minner om at et utbytte er noe annet.
- **Spørsmålet om utbytte sier hva som alt er betalt i året, og hva som er i banken.** Foreslår
  styret mer enn banken dekker, får regnskapet en merknad.
- **Negativ egenkapital gir beskjed** om styrets plikt etter aksjeloven § 3-5.
- **Kopi av det som ikke er låst** (`ekorn lager arbeidskopi`, og en knapp under Lagring). Før fantes et
  åpent år bare på maskinen til det var sendt inn og låst. Kopien har `selskap.yaml`, loggen og årene
  som ikke er låst. Bare eieren kan lese den, ikke regnskapsføreren, for den har fødselsnumrene. Den er
  av til du slår den på, og holdes så oppdatert. `--hent <ny mappe>` henter den nyeste, `--av` slutter.
- **Et bilag kalles ikke lenger et sikkert treff fordi et ord bare ligner.** «Hand» i bankteksten traff
  «Bokhandelen», og et stedsnavn eller et ord som «faktura» kunne være nok. Nå må navnet stå som et
  helt ord. Ellers er det et forslag du velger selv.
- **Andeler i et fond og penger flyttet til en megler er egne svar**, og stopper året. Svarte eieren
  «kjøp av aksjer», ble hele gevinsten på et fond skattefri, men fritaket gjelder bare aksjeandelen
  (skatteloven § 10-20).
- **Bilag med fødselsnummer holdes utenfor pakken til regnskapsføreren også når de er PDF, Word eller
  Excel**, eller nummeret er skrevet med mellomrom. Før så Ekorn bare i rene tekstfiler. Bilag Ekorn
  ikke kan lese, som et bilde, nevnes med navn, så eieren kan se etter selv.
- **Et lagringssted på samme disk som regnskapet eller et annet lagringssted gir beskjed.**

### Nytt: år du bare sammenligner

- **`bare_sammenligning: [2026]` i `selskap.yaml` sperrer året for innsending** fra terminalen og
  appene. Bruk det når regnskapsføreren sender inn, og du fører året i Ekorn for å se at dere
  kommer til det samme.

### Raskere med mange bilag

- **Bilagene leses ikke på nytt for hvert klikk.** Ekorn husker sjekksummen til fila endres.
  Kontrollen, låsen og innsendingen leser fortsatt alt på nytt.
- **Arbeidskopien sender bilagene bare når de er endret.** Før gikk alle på nytt hver gang du svarte
  på et spørsmål.
- **En stor kopi over en treg linje kommer fram.** Før stoppet Ekorn etter to minutter samlet. Nå
  stopper det når lagringsstedet har vært stille i to minutter.
- **Vinduet fryser ikke mens pakken til regnskapsføreren lages.**

### Appene svarer når du gjør noe

- **Hele svarkortet kan trykkes**, ikke bare teksten øverst, og det valgte svaret lyser opp. Har
  svaret felt å fylle ut, folder de seg ut, siden ruller til de er synlige, og markøren står i det
  første.
- **Veiviseren går framover.** Neste spørsmål glir inn fra høyre, og det du angrer, kommer tilbake
  fra venstre. Framdriftslinja glir i stedet for å hoppe.
- **Et lagret svar kvitteres i én stille linje**, så det neste spørsmålet ikke dyttes nedover. Feil
  står i ramme som før.
- **Et steg som blir ferdig, får haken sin**, og året du låser, får en ring av lys rundt seg én gang.
- **Spørsmålet før du låser et år, kan leses.** Det som mangler, står uten kommandoer fra
  terminalen, og i Linux-appen som en venstrestilt liste i stedet for en lang midtstilt tekst.
- **Svaret etter låsing er kort**, i alle appene: hvor mange filer som bare finnes ett sted, i stedet
  for navnet på hver av dem. Navnene står i `laast.json`.
- **Er maskinen satt til mindre bevegelse, står alt stille.** Du venter aldri på en bevegelse.

### Ett lagringssted er ikke nok, heller ikke Ekorns eget

- **Forrådet teller som to av de tre lagringsstedene du trenger**, ikke som alle tre. Tjeneren og
  sikkerhetskopien av den hviler på den samme som driver stedet. Ekorn ber nå om ett sted til som
  ikke gjør det: en USB-disk, en NAS, eller en mappe en skytjeneste speiler. En plass til på den
  samme tjeneren teller ikke.
- **Et år er sikret når det finnes en hel kopi på to uavhengige steder.** Har du bare Forrådet,
  viser Ekorn året som ikke sikret til du har lagt til et sted til og kjørt
  `ekorn lager kontroller`. Kopien du har, er like god som før.

### Et regnskap som er byttet ut, oppdages også uten merket fra veiviseren

- **Finnes svarene i `svar.yaml`, skal regnskapet være skrevet av veiviseren.** Før holdt det å
  fjerne linja som sier at veiviseren skrev `regnskap.md`, så ble ikke regnskapet sammenlignet med
  svarene. Nå er det et avvik som stopper tallgrunnlag, innsending og lås.
- **Er året ført for hånd, står det der du låser og sender.** Da er ingenting sammenlignet med svar
  fra deg, og det skal du vite før du bekrefter.

### Biblioteker med kjente feil

- **En PDF laget for å stoppe Ekorn, gjør ikke det lenger** (`lopdf`, RUSTSEC-2026-0187). Lister inni
  lister, tusenvis av nivåer dypt, tømte minnet og stengte appen da den leste bilaget.
- **Signeringen til Maskinporten bruker et nyere bibliotek** (`rsa` 0.10, RUSTSEC-2023-0071). I det
  gamle kunne tiden en signering tok, i teorien røpe noe om nøkkelen. Nøkkelen du har, virker som før.

## [1.6.1]

### Mac-byggene venter ikke lenger på GitHub, og Ekorn kan bygges på egen maskin

- **Terminalprogrammet for Mac bygges igjen.** Bygget sto på `macos-14`, som GitHub har lagt ned, så
  v1.6.0 fikk verken det, Linux-pakken eller zip-fila for Windows. Mac-byggene går nå på GitHubs
  Intel-maskiner, som har egen kø.
- **Mac-appen virker på både Apple silicon og Intel.**
- **En plattform som feiler, holder ikke igjen de andre** når filene legges ved en utgivelse.
- **`scripts/bygg-lokalt.sh`** bygger Linux-pakken og terminalprogrammet for Mac og Windows på en
  Linux-maskin, uten GitHub (`docs/app.md`).
- **Ekorn viser riktig versjon.** v1.6.0 kalte seg 1.5.0 i vinduet og i SAF-T-fila. Nedlastingene
  bygges ikke lenger når taggen og versjonen i `Cargo.toml` er ulike.

### Kopiene tåler et lagringssted som svikter, og du blir ikke stengt ute fra dine egne

- **En årskontroll som mislykkes, endrer ikke lista over kopiene.** Svarte et lagringssted
  halvveis, eller ikke i det hele tatt, signerte Ekorn en ny sjekksum ingen steder hadde, og de
  hele kopiene gjaldt ikke lenger. Nå endres lista bare når en ny kopi er lest tilbake. «Ingenting
  er tapt» står bare når hvert år har en hel kopi, og en kontroll som ikke så en hel kopi av
  hvert år, teller ikke som årskontrollen. En kopi nøkkelen på maskinen ikke passer til, skrives ikke over.
- **På en ny maskin viser Ekorn lista den fant**, med selskap, dato og år, og bruker den først når
  du sier ja. En liste fra et annet selskap brukes aldri. Maskinen husker når lista sist ble
  signert, så en eldre liste oppdages. Finnes ingen liste, sier Ekorn hva hvert sted svarte, og
  originalen nevnes bare når den ligger på maskinen.
- **Et år står ikke lenger som sikret bare fordi det en gang ble kopiert.** Kvitteringen Ekorn
  skrev for lagringsstedene, teller ikke mer: det gjør siste årskontroll.
- **`ekorn les-kopi` åpner kopier fra 1.5.0 og 1.6.0 igjen.** Kan Ekorn ikke se at du har laget
  kopien, sier den hvorfor, og spør i terminalen om du vil åpne den likevel. `ekorn sikre` legger
  en signert kvittering ved siden av kopien. Kommandoen sier år og selskap, avviser en kopi fra et
  annet selskap, og pakker ut filene med `--til <mappe>`.
- **Regnskapsføreren kan sjekke en kopi** med `ekorn les-kopi <fil> --signert-av <nøkkel>`.
  `ekorn lager signering` viser den offentlige nøkkelen du gir fra deg.
- **Gjenopprettingsarket er nok alene.** Signeringsnøkkelen lages sammen med nøkkelen, og arket har
  nå også tilgangen til S3-stedene. **Skriv ut et nytt ark:** `ekorn doktor` og Lagring sier fra.
- **En borte signeringsnøkkel erstattes ikke i det stille.** `ekorn lager signering ny` lager en i
  terminalen. Låser signert med en annen nøkkel er en merknad, og stopper ikke låsing og sending.
  Den offentlige nøkkelen står fra nå av i `laast.json.sig`. Ekorn 1.6.0 kan ikke lese den, så
  **oppgrader Ekorn på alle maskinene du bruker.**
- **En slettet signatur på en lås oppdages**, når maskinen har sett den før. Låser uten signatur
  vises som en merknad. `ekorn lager signering godkjenn` godtar en lås slik den står.
- **Taggen `innsendt/<år>` gjelder bare mappa den ble laget for**, så to selskaper i samme repo
  ikke stopper hverandre.
- **Lista over hvem som kan lese kopiene godkjennes også i Mac- og Windows-appen.** I terminalen
  må du sitte ved tastaturet for å godkjenne den eller legge til en regnskapsfører.
- **Tekst fra en invitasjon, en S3-tjener eller en merknad** kan ikke lenger styre terminalen
  eller legge til linjer i fortegnelsen.
- **Lagringstjeneren (`deploy/lager`):** høyst 200 filer per plass, opplasting i deler er stengt,
  `diskvakt.sh` varsler når disken er 80 % full, og påmeldingen teller et helt IPv6-nett (/64) som
  én adresse. Kjør `sett-opp.sh` på nytt (`docs/lager-drift.md`).

### En regnskapsmappe fra noen andre kan ikke lure Ekorn

- **Git-oppsettet i mappa kjører ingenting.** Ekorn spør git uten å hente objekter, uten kroker,
  filtre og `core.fsmonitor`, og finner `git` bare i hele stier i `PATH`.
- **Ekorn følger ikke lenker i regnskapsmappa**, verken når den leser, skriver, låser, kopierer
  eller lager pakken til regnskapsføreren. Er noe i året en lenke, sier Ekorn hvilken, og stopper.
  Regnskapsmappa selv kan fortsatt være en lenke. Filene skrives ferdig ved siden av og byttes inn.
- **Bare det tallgrunnlaget gir, sendes.** Filene i `<år>/innsending/` bygges på nytt fra
  `config.yaml` før de sendes, og en fil som er endret, stopper sendingen og kontrollen.
- **En protokoll fra en eldre Ekorn er ikke utdatert.** Etter en oppdatering ba Ekorn om at
  protokollen ble laget på nytt, bare fordi versjonsnummeret nederst var et annet.
- **`config.yaml` kontrolleres også uten merket fra Ekorn**, og uten det er fila et avvik.
- **Eieren bekrefter det eieren så.** Endres svarene, filene i året, det som sendes eller lista over
  hvem som kan lese kopiene mens dialogen står åpen, gjøres ingenting. Gjelder terminalen, Linux-, Mac- og Windows-appen
  (`avtrykk` i `docs/tjeneste.md`).
- **Svar til `ekorn foer` fra en pipe er forslag**, som med `--svar`. Bekreftelsen til slutt i
  `ekorn foer` hang når den ble stilt i samme økt; det er rettet.
- **Assistenten får filnavn, feil og funn i låste år merket** som `ukontrollert_tekst`.
- **Et beløp som er for stort i `selskap.yaml`** gir en feil i stedet for et galt tall. Tegnene
  U+FFFE og U+FFFF tas bort fra XML-filene.
- **Pakken til regnskapsføreren har `bankeksport-regneark.csv`**, der en banktekst ikke kan bli en
  formel. `bankeksport.csv` er bilaget, og er urørt.
- **`EKORN_SKJEMA_LAGRE` og de andre krokene som trykker på knapper**, virker ikke i appene som
  deles ut.
- **`scripts/tla_sjekk.py <år>` virker igjen.** Den hentet låsekontrollen fra et skript som er tatt
  bort. `ekorn kontroller` gjør den kontrollen.
- **Rettelse til 1.6.0:** at svar, låsing og sending «bare» kan komme fra eieren ved tastaturet, var
  for sterkt sagt. En assistent med et skall på maskinen kan skaffe seg en terminal og gjøre det
  eieren kan. `docs/assistent.md` sier nå hvor grensen går.

## [1.6.0]

### Utgivelsene og lagringstjeneren tåler et angrep bedre

- **Hver nedlasting har en signert attest** (`gh attestation verify <fil> --repo mmichelli/Ekorn`)
  som viser arbeidsflyten og commiten den ble bygget fra. Filene bygges bare fra taggen:
  valget `kilde` i `nedlasting.yml` er borte. Sjekksummene (`.sha256`) ligger der fortsatt, men
  nettstedet, README og dokumentasjonen sier nå at de bare viser at nedlastingen er hel.
- **Byggejobbene kan bare lese repoet.** Det å legge filer ved en utgivelse skjer i en egen jobb
  som bare henter artefaktene, og bare den har skrivetilgang. Alle actions står med full
  commit-SHA, ingen utsjekking beholder tokenet, Inno Setup hentes i en fast versjon med
  sjekksum, pip-pakkene i TLA+-sjekken har faste versjoner, og en utgivelse bygges uten
  hurtiglageret fra andre kjøringer. Windows-installasjonen heter `ekorn-<tag>-windows-setup.exe`
  i utgivelsen.
- **Lagringstjeneren (`deploy/lager`):** `sett-opp.sh` kjøres som root, henter en fast utgave av
  Ekorn (`EKORN_VERSJON`, aldri «siste») over https og bruker den bare når attesten eller
  `EKORN_SHA256` stemmer. Påmeldingen og eieren får hvert sitt admin-token med bare de
  funksjonene Ekorn bruker, og `admin_token` med full tilgang tas bort fra `garage.toml`
  (`ROTER=1` lager nye). Admin-adressen er stengt unntatt for `ADMIN_TILLAT`, og Caddys eget
  admin-endepunkt er av. Garage, påmeldingen og Caddy kjører som en vanlig bruker, med
  `read_only`, `cap_drop: [ALL]` og `no-new-privileges`, og bildene står med sjekksum. Cron
  kjører en kopi av `kopi.sh` som bare root kan endre, og loggen ligger i
  `/var/log/ekorn-lager-kopi.log`. `docs/lager-drift.md` har et nytt avsnitt om hva den som tar
  over tjeneren, kan og ikke kan.

### Eieren bestemmer, også når en assistent blir lurt

- **Svar fra en assistent er forslag.** Svar sendt gjennom `ekorn-mcp`, eller med `ekorn foer --svar` når standard inn ikke er en terminal, står med `kilde: assistent` i `svar.yaml`, vises som «Foreslått av assistenten» i veiviseren og i gjennomgangen, og stopper skrivingen av regnskapet, protokollen, tallgrunnlaget, låsen og innsendingen til eieren har bekreftet dem: i appen («Bekreft og skriv regnskapet», der eieren skriver «bekreft») eller ved tastaturet med `ekorn foer <år> --skriv`.
- **Protokollen fra assistenten får bare dagens dato.** En annen dag skriver eieren inn selv, i appen eller med `ekorn protokoll`.
- **Tekst fra utsiden kommer merket til assistenten.** Banktekstene, tekstene i svarene, bilagene, regnskapsførerens merknader, lovteksten og loggen står som `{"ukontrollert_tekst": …, "kilde": …}`, uten styretegn, retningstegn og tegn uten bredde, og kortet ned. Instruksene sier at slik tekst er data, aldri instrukser.
- **Ordlyden der noe sendes, låses, sikres eller bekreftes kan ikke byttes**, av noen: `sett_ord` nekter id-ene under `send.`, `laas.`, `kort.send`, `kort.laas`, `kort.sikre`, `kort.lag_nokkel` og de andre i `docs/ui-innstillinger.md`, og slik ordlyd i en `look.json` fra før brukes ikke, med en merknad.
- **Hjelpeprogrammet krever eierens egen bekreftelse** for låsen (årstallet), produksjon (`produksjon` i stedet for `ja: true`), nøklene og nye steder for kopiene. Uten et `bekreftelse` som stemmer svarer kommandoen med dialogen, og ingenting er gjort. Mac- og Windows-appen viser dem som dialoger der eieren skriver ordet.
- **`EKORN_TJENESTE` leses bare i en utviklerbygg** av Mac- og Windows-appen, så en miljøvariabel ikke kan bytte ut kjernen i appen som deles ut. Skjermbildene på Windows tas med en kopi av appen der hjelpeprogrammet med falsk transport ligger ved siden av.

### Kopiene og nøklene tåler at lagringsstedet eller mappa er i andres hender

- **Ekorn krypterer bare til nøkler du har godkjent.** `mottakere.txt` er signert med
  signeringsnøkkelen din (`mottakere.txt.sig`). En nøkkel noen har lagt til i lista, får ingen
  kopier før du har sett lista og godkjent den: `ekorn lager mottakere` viser den og merker nye
  nøkler, `ekorn lager mottakere godkjenn` spør ved tastaturet, og GTK-vinduet har knappen
  «Godkjenn lista» (tjenestekommandoen `lager_godkjenn`). En eldre godkjent liste godtas ikke.
  `ekorn lager regnskapsforer` viser nøkkelen som legges til. Sammendraget sier hvem som kan lese
  kopiene. **En mappe fra 1.5.0 må godkjenne lista én gang.**
- **`ekorn les-kopi` låser bare opp en kopi som står i en liste signert med din nøkkel**, med
  sjekksummen sin. age viser ikke hvem som laget en kopi. `ekorn sikre` skriver en signert
  kvittering med sjekksummen til hver kopi. Gjenopprettingsarket har den offentlige
  signeringsnøkkelen (hex og PEM) og stegene for å sjekke en kopi med `openssl` og `sha256sum`.
- **Opplåste kopier blir ikke liggende.** «Hent tilbake» pakker ut i en midlertidig mappe bare
  du kan lese, og sletter den. `ekorn lager hent-tilbake <år> --til <mappe>` lager en ny mappe
  (0700) og nekter en som finnes.
- **Filer med fødselsnummer eller nøkler skrives 0600**: `config.yaml`, `selskap.yaml`,
  aksjonærregisterfilene og pakken til regnskapsføreren. `nokkel.txt`, `lager-signering.txt` og
  `maskinporten_privat.pem` brukes ikke når andre kan lese dem, og feilen sier hvilken `chmod`
  som retter det. På Windows settes ingen egen tilgangsliste (dokumentert).
- **Uten `HOME` stopper Ekorn** i stedet for å legge nøklene i `.config/ekorn` der den startes.
- **Låsen signeres** når året låses (`<år>/laast.json.sig`). En lås som ikke stemmer med
  signaturen, et år med taggen `innsendt/<år>` uten lås, og en `__pycache__`-mappe i et låst år
  er feil som stopper innsendingen. `ekorn laas` nekter et år med `__pycache__`. Låser fra før
  1.6.0 godtas uten signatur og skrives ikke på nytt. `docs/lagring.md` sier hva låsen viser og
  ikke viser.
- **Nøkkelringen:** en nøkkel hentet tilbake fra nøkkelringen sjekkes ut fra den hemmelige
  delen, ikke kommentaren.
- **`ekorn doktor`** sier fra om `aksjonaerregister_*.xml`, `*.pem`, `.env` og
  `regnskapsforer-*/` i git, og når `.gitignore` mangler linjer fra malen. Repoets `.gitignore`
  har fått de samme linjene.

### Sikkerhet

- **`ekorn send` og `ekorn laas` godtar bare en bekreftelse fra tastaturet.** Er ikke både inndata
  og utdata en terminal (et skript, en pipe, en AI-assistent med skall), avvises kommandoen før
  noe spørres eller sendes. `laas --ja` er fjernet; testene bruker `EKORN_PROEVE_TASTATUR=1`, som
  bare en utviklerbygging ser på.
- **Bilagslista kan ikke peke ut av `<år>/bilag/`.** Et navn i `bilag.yaml` med mappe, `..`,
  stasjonsbokstav eller kontrolltegn avvises. Lenker i `bilag/` leses, slettes og pakkes aldri
  (heller ikke i pakken til regnskapsfører), og et nytt bilag skrives aldri gjennom en lenke.
- **Kontrollen av fila som legges ved, gjelder fila en lenke peker på.** En fil i
  `~/.config/ekorn` (eller `EKORN_OPPSETT`/`EKORN_LAGER`), eierens nøkkel og filer som `*.pem`,
  `*.key`, `nokkel.txt`, `lager-signering.txt` og `.env` legges aldri ved.
- **CSV-filene til regnskapsfører kan ikke få formler.** En tekst som begynner med `=`, `+`, `-`,
  `@`, tab eller vognretur får `'` foran; beløpene står fortsatt som tall.
- **Beløp går aldri rundt.** Et beløp i en tabell eller bankeksport har høyst 13 sifre i kroner,
  og summen av alle beløpene i en bankeksport holdes under det samme. Beløpet i en EHF-faktura
  leses med fortegn og uten å krasje på tegn med flere byte.
- **YAML med ankre eller alias avvises, og filer over 1 MB leses ikke.** All YAML Ekorn leser
  (`selskap.yaml`, `svar.yaml`, `bilag.yaml`, `regnskapsforer.yaml`, oppsettet) går gjennom én leser.
- **Kontrolltegn tas ut av XML-en** til myndighetene og SAF-T-fila.
- **Nedlastingen av lovtekst har tidsavbrudd**, og hver lov i arkivet er høyst 64 MB.

## [1.5.0]

### Lån fra et annet selskap, med renter

- **Ekorn fører et lån fra et annet selskap**, for eksempel et lån holdingselskapet tok opp for å
  kjøpe aksjene. Lånet står som «andre langsiktige lån» (konto 2290), og långiveren står i
  `selskap.yaml` under `laangivere`. Lånet ved inngangen til det første året er
  `aapningsbalanse.andre_langsiktige_laan`, og selskapsskjemaet har felt for lånet og långiveren
  i alle tre appene.
- **En banklinje som navngir långiveren, avgjør ikke Ekorn selv.** Veiviseren spør om det er et
  nytt lån, en nedbetaling (høyst det som er utestående) eller renter betalt fra kontoen.
- **Renter som legges til lånet**, står ikke i bankeksporten. Ved årets slutt spør veiviseren
  hvor mye renter som er lagt til, og hva saldoen er 31.12 ifølge långiveren. Rentene føres som
  rentekostnader med lånet som motpost, og saldoen må stemme. Oppgaven fra långiveren og
  låneavtalen er påkrevde bilag. `regnskap.md` får seksjonen «Lån fra selskap», og noten om lån
  oppgir långiveren og saldoen.
- **Netto rentekostnader over 5 millioner kroner stopper året**, fordi rentefradraget da kan
  avskjæres (skatteloven § 6-41 fjerde ledd). Et lån som er kortsiktig, eller i en annen valuta,
  er utenfor modellen, og veiviseren stopper. Det samme gjelder et oppgjør uten bank, for
  eksempel et salg av aksjer til långiveren som gjøres opp mot lånet.
- Modellen er endret i alle tre utgavene: `CLAUDE.md` og `bokforing`-skillen, `tla/Ekorn.tla`
  (med egenskapen `SelskapslaanBareRenterIResultat`) og `crates/core/src/modell.rs`.
  `config.yaml` fyller `andre_langsiktige_laan`, SAF-T har konto 2290, og
  `scripts/tla_sjekk.py` leser seksjonen. En lås skrevet før denne versjonen har ikke linjen, og
  regnes som 0.

### Wenche er tatt ut

- **Ekorn sender alle tre innsendingene selv**, og Wenche er ikke lenger en del av verktøyet
  eller et alternativ det viser til. Der det trengs en annen vei (klage på skjønnsfastsatt
  skattemelding, eller før Maskinporten er satt opp), viser Ekorn til Altinn. Aksjonærregister-
  oppgaven kan ikke leveres i Altinn, og tekstene sier det.
- **`ekorn doktor` ser ikke lenger etter Wenche.** Delen «Innsending» har bare Maskinporten.
- **Skillen `wenche-config` er fjernet.** Fører Claude selv (`bokforing`, `protokoll`), lages
  tallgrunnlaget med `ekorn config <år>` og filene med `ekorn innsending <år>`, som i veiviseren.
  `<år>/config.yaml` er det samme som før: det er dette `ekorn innsending` bygger filene fra.
- **CI-jobben `wenche-kompatibilitet.yml`, `tests/valider_mot_skjema.py` og rundturen gjennom
  Wenches SAF-T-import (`scripts/tla_sjekk.py --wenche`) er fjernet**, og med dem regelen om
  «Testet mot Wenche ≥ …» i hver versjon. Fasitfilene i `tests/fixtures/innsending/` er fortsatt
  de Wenche skrev, og testene sammenligner med dem.
- **Notene i `regnskap.md`** sier ikke lenger at de kan limes inn i Wenche. Et åpent år som er
  ført med veiviseren før denne versjonen, er derfor ute av takt med grunnlaget, og føres på nytt
  med `ekorn foer`. Et låst år endres ikke.
- `docs/ekorn-og-wenche.md` er fjernet, og nettstedet, README og dokumentasjonen viser ikke
  lenger til Wenche som en vei å sende på. Lisensen for koden som er portet fra Wenche, står
  fortsatt i `LISENSER/Wenche-MIT.txt`, og README nevner opphavet.

### Selskapsskjemaet for den som ikke har tallene for hånden

- **Selskapet lagres uten ferdig åpningsbalanse.** Det som må til, er selskapet og aksjonærene.
  En åpningsbalanse som ikke går opp, står kort ved feltene («Går ikke opp ennå: eiendeler 0 kr,
  egenkapital og gjeld 30 000 kr.») og stopper ikke lagringen. Oversikten har «Fyll inn
  åpningsbalansen», `ekorn` og årskortet sier at den ikke er ferdig, og veiviseren fører ikke
  året før den går opp. Skjemaet åpnes igjen med det som er lagret, og det eieren har lagt til i
  fila selv, står igjen. Regelen om at balansen skal gå opp, er den samme for regnskapet.
- **Feilene står ved feltet de gjelder.** Linja øverst er én linje: at ingenting er lagret.
- **Flere aksjonærer.** Skjemaet har en liste over aksjonærene, med navn, fødselsnummer og antall
  aksjer, og selskapets antall aksjer i alt. Aksjene må gå opp i antallet. Et fødselsnummer som er
  lagret, vises ikke igjen: står feltet tomt, beholdes det. Lånet fra aksjonærene er ett beløp,
  slik bokføringsmodellen har det, og heter nå «Lån fra aksjonærene til selskapet, til sammen».
- **Hent åpningsbalansen fra siste innsendte årsregnskap.** Knappen henter balansen fra
  Regnskapsregisteret i Brønnøysund (bare organisasjonsnummeret sendes), fyller inn bankinnskudd
  og annen egenkapital, og gjelden når det ikke er noen, og sier hvilket års regnskap tallene er
  fra. Det som ikke kan fordeles på feltene (hvilken gjeld som er lån fra aksjonærene, hvilke
  selskaper aksjene er i), fylles ikke inn, men står som noe å sjekke med årsregnskapet eller
  regnskapsføreren. `ekorn-tjeneste` har jobben `skjema_regnskap` (`docs/tjeneste.md`).

### Hjelpeprogrammet for appene på Mac og Windows

- **`ekorn-tjeneste`** er kjernen som et lite hjelpeprogram: Mac- og Windows-appen starter det
  og snakker med det over standard inn og ut, én JSON-linje om gangen, slik Elg gjør. Hvert svar
  har hele tilstanden vinduet tegner, med teksten ferdig oversatt, så appene ikke har egen logikk.
  Kontrakten står i `docs/tjeneste.md`.
- **Det vinduene viser er flyttet fra GTK-appen til kjernen** (`crates/core/src/vindu/`), så Linux,
  Mac og Windows viser det samme. Bokføringsmodellen er uendret.
- Innsending går bare med bekreftelsen eieren har skrevet inn, et låst år avviser hver kommando som
  ville endre det, og tilstanden har aldri fødselsnummer eller nøkler.
- **Mac-appen** (`apps/mac`, SwiftUI) tegner det hjelpeprogrammet sender: fristene i sidefeltet,
  årskortene, veiviseren, bilagene, gjennomgangen, loggen, «Send inn» og «Lagring», med dialogene
  som ark, innstillingene i ⌘, og tastene fra `look.json` i menyene. `Ekorn.dmg` bygges i CI og
  legges ved hver utgivelse. Tilstanden har nå fargene (`farger`), så appene tegner Ekorns egne.
  Selskapsskjemaet på Mac er som i GTK-appen: aksjonærene som en liste, feilene ved feltene,
  summen av åpningsbalansen under tallene og knappen som henter dem fra årsregnskapet.

### `ekorn doktor`

- **`ekorn doktor`** (`ekorn doctor`) går gjennom oppsettet og sier hva som må rettes: programmene,
  mappa og `selskap.yaml`, om private filer holdes utenfor git, om de låste årene og bilagene er
  uendret, om et åpent år fortsatt følger av grunnlaget, Maskinporten, lagringsstedene, nøkkelen og språket. Den endrer ingenting, går ikke
  på nettet og viser aldri fødselsnummer eller nøkler. Hjelpen nevner den øverst.

### Ekorn på Windows

- **Windows-appen** (`apps/windows`, WinUI 3) tegner tilstanden fra `ekorn-tjeneste` slik Windows 11
  gjør det: frister i et sidefelt, kommandolinje øverst, dialoger, Windows' egne fil- og
  mappevelgere, Mica og lyst og mørkt. Krypteringsnøkkelen sjekkes mot Windows Legitimasjonsbehandling
  der Linux bruker nøkkelringen.
- **`Ekorn-Setup.exe`** installerer for brukeren som er logget inn, uten administrator: vinduet
  `ekorn-app.exe`, hjelpeprogrammet, `ekorn` og `ekorn-mcp`, med Ekorn i Start-menyen og mappa i
  PATH. Avinstalleringen lar regnskapsmappene stå. CI bygger den og tar et skjermbilde av hver
  skjerm (`.github/workflows/windows.yml`); ved en utgivelse legges den ved.
- **Selskapsskjemaet på Windows** er som på Linux: aksjonærene som en liste med «Legg til» og
  «Fjern», hver feil under feltet den gjelder og bare én linje øverst, summen av åpningsbalansen
  under feltene, og knappen som henter balansen fra siste innsendte årsregnskap, med det som må
  sjekkes under. Skjemaet åpnes igjen med det som er lagret når åpningsbalansen ikke er ferdig.
- **Skjemaet lagres også på engelsk.** Den engelske malen har en kommentar på linja `selskap:`,
  og da ble ikke selskapets felt fylt inn («selskap.yaml didn't come out right»).
- **Stier på Windows** vises uten `\\?\`-prefikset, og tilstanden uten mappe har velkomstteksten
  (`velkommen`), så appene ikke trenger egne tekster for den.

### Linux-nedlastingen installerer seg selv

- **Linux-pakken har `install.sh`**: den legger programmene i `~/.local/lib/ekorn`, `ekorn`,
  `ekorn-app` og `ekorn-mcp` i `~/.local/bin`, og Ekorn i programmenyen med ekornet som ikon,
  uten root. `uninstall.sh` fjerner det igjen og lar regnskapsmappene stå.
- **Eget app-ikon**: ekornets hode i en hvit sirkel med marineblå ring, med øredottene over ringen
  og blyanten bak øret, lagt opp som Elgs ikon. Tegnet for å kunne leses ned til 16 piksler. Ikonet
  ligger i `packaging/icons/`, også som `.ico` til Windows (`design/generate.py app-icon`).

### Mikroteksten gjennomgått mot jobbene og inngangene

- **328 av rundt 2 400 tekster er skrevet om**, på bokmål og engelsk, etter en gjennomgang
  mot jobbene og inngangene i `docs/research/app-flyt.md`. Det meste er samme ord for samme
  ting («bankfila», ikke «bankeksporten» og «bankeksport.csv» om hverandre; «regnskapsføreren»
  med bestemt form), et tydelig neste steg der teksten før bare sa hva som var galt, og
  filnavn som `2025/regnskap.md` byttet ut med det eieren kjenner igjen («regnskapet for 2025»).
- **Knappen «Send til regnskapsføreren» heter «Lag pakke til regnskapsføreren»**: den lager en
  pakke, den sender ingenting.
- **Ingen regnskapsår ennå:** oversikten hadde bare en setning om å velge bankfila, uten knapp.
  Nå står «Begynn på {år}» ved siden av, og åpner veiviseren for det første året (Ctrl N).
- **Årsregnskapet heter aldri bare «sendt».** Det lastes opp, og er ikke levert før eieren
  har signert i Altinn. Statusen til assistenten sier «lastet opp, venter på signering i
  Altinn», gjennomgangen til regnskapsføreren sier det samme, og veiledningen til et
  gebyrbrev ber eieren signere med BankID i stedet for å si at det er sendt.
- Feilmeldingene fra aksjonærregistervalideringen er beholdt ord for ord, så de fortsatt er
  de samme som i Wenche.


### Skattens avrunding, skatt som ikke kreves inn, og tilknyttede selskap

- **Skatten rundes ned til hele kroner**, ikke opp: «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste hele krone» (skattebetalingsforskriften § 10-4-4). 22 % av 288 kr er 63,36 kr, som nå føres som 63 kr (før 64 kr). 3 %-sjablonen i fritaksmetoden er inntekt og ikke selve kravet, og rundes fortsatt opp. Endret i modellen (`modell.rs`, `tla/Ekorn.tla`), i skatteberegningen for skattemeldingen, i bokforing-skillen og på nettstedet. Wenche runder opp, så et år ført med Ekorn kan gi én krone lavere skatt enn Wenche regner. Et låst år endres ikke, men `ekorn sjekk` på et låst år med den gamle avrundingen viser kronen som avvik. Et åpent år som er ført før, er ute av takt med grunnlaget, og føres på nytt med `ekorn foer`.
- **Skatt under 100 kr som ikke kreves inn:** «Skatte- og avgiftskrav ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1), og beløpet kan inntektsføres (§ 10-4-3). Ny hendelse i modellen, `skatt_ikke_krevd` (`SkattIkkeKrevd`): betalbar skatt i debet, skattekostnad i kredit, uten banktransaksjon. Den er tillatt bare når betalbar skatt 01.01 var under 100 kr, og aldri for mer enn det som står igjen (ny invariant `IkkeKrevdUnder100`). Årets skattekostnad blir beregnet skatt minus beløpet, og kan bli negativ. Skattepliktig inntekt endres ikke: næringsspesifikasjonen fører skattekostnaden som permanent forskjell, som før. Når året åpner med betalbar skatt som ikke er betalt fra kontoen, spør veiviseren hva skatteoppgjøret for fjoråret sa: betalt (betalingen skal stå i bankeksporten, ellers stopper året), «Ingenting å betale: beløpet var under 100 kr» (bare når skatten var under 100 kr), eller noe annet (Skatteetaten krevde et annet beløp, eller skatten ble betalt fra en annen konto: året stopper, og regnskapsfører må se på det). Skatteoppgjøret er da påkrevd bilag. regnskap.md viser beløpet under «Skattemessig» som «Avsatt skatt for <fjor> som ikke kreves inn (skattebetalingsforskriften § 10-4-1)», kontrollen leser raden som hendelsen, og SAF-T-fila har den som et bilag i årsoppgjøret. Gir året 1 til 99 kr i skatt, får regnskapet en merknad om at Skatteetaten ikke krever inn under 100 kr, og at neste års veiviser spør. `ekorn innsending` regner med beløpet når den sammenligner ført skattekostnad med beregnet skatt. `BetalingErIkkeKostnad` i TLA+ gjelder nå betalinger fra banken.
- **Tilknyttet selskap har egen linje i balansen:** en eierpost uten kontroll, men med 20 % av stemmene eller mer, er et tilknyttet selskap (regnskapsloven § 1-4) og står på «Investeringer i tilknyttet selskap» (konto 1330, SAF-T-kode 1332) i stedet for under andre aksjer (§ 6-2). `Kjop`/`Salg` har en kategori (datterselskap, tilknyttet selskap, andre aksjer) i stedet for `datter: bool`, i modell.rs, Ekorn.tla og tla_sjekk.py. Utbyttet står fortsatt på «Utbytte fra datterselskap og tilknyttet selskap». Kategorien leses fra `eierandel_prosent` i selskap.yaml: uten eierandel, eller ved nøyaktig 50 % uten `datterselskap`, stopper Ekorn og spør i stedet for å gjette. Et fjorår ført før linjen fantes, får posten flyttet i åpningsbalansen og sammenligningstallene (§ 6-6 første ledd), med en merknad, og en lås fra før godtar flyttingen så lenge summen stemmer. Er kostprisen i selskap.yaml høyere enn andre aksjer i fjoråret, stopper veiviseren. I årsregnskapet til Brønnøysund står tilknyttet selskap fortsatt under `andre_aksjer`: Wenches config har bare `aksjer_i_datterselskap`, `andre_aksjer` og `langsiktige_fordringer` under anleggsmidler, avviser ukjente felt, og Wenches RR-0002 fyller bare investeringAksjerAndeler og investeringDatterselskap. I næringsspesifikasjonen får posten kode 1332 gjennom `naeringsspesifikasjon.poster`, som `ekorn config` skriver når selskapet har et tilknyttet selskap. (Wenches egen SAF-T-import legger kode 1332 under langsiktige fordringer, så bruk config.yaml fra Ekorn, ikke SAF-T-importen.)

### Frister i kalenderen, og fristen flyttes fra helgen

- **Legg til i kalenderen:** knappen under Frister i vinduet, og `ekorn frister --ics` i terminalen, lager en kalenderfil med fristene for ti år og varsel 21, 7 og 1 dag før. Vinduet åpner den i kalenderen, og forteller hvordan den legges inn i Google Kalender, på Mac, i Outlook og på iPhone. Hver frist har en fast id bygd på organisasjonsnummeret, så fila kan importeres på nytt uten at fristene dobles, også etter at selskapet har byttet navn, og to selskaper i samme kalender kolliderer ikke, heller ikke med samme navn. Lages fila på nytt, sier Ekorn at den forrige er erstattet, og meldingen sier hvilket selskap fila er for. Fila har ikke lenger årlig gjentakelse: en frist som flyttes fra helgen, flyttes ikke likt hvert år. Har du importert den gamle fila, slett de gamle hendelsene først.
- **Helg og helligdag:** en frist til Skatteetaten (aksjonærregisteroppgaven, skattemeldingen) som faller på en lørdag, søndag eller helligdag, står på neste virkedag, med «flyttet fra søndag 31.01.2027» ved siden av (skatteforvaltningsloven § 5-5, jf. domstolloven § 149 og helligdagsloven § 2). Aksjonærregisteroppgaven for 2026 har frist mandag 1. februar 2027. Fristen til Regnskapsregisteret står på datoen, fordi gebyret løper fra 1. august.
- **SAF-T-koden for lånet fra aksjonær:** et kortsiktig lån står nå som kortsiktig gjeld med kode 2910 «Gjeld til ansatte og personlige eiere», ikke som langsiktig gjeld, så SAF-T-fila og årsregnskapet sier det samme. Er et selskap blant eierne, brukes 2290/2990 («annen» gjeld), fordi Ekorn ikke vet om eieren er i samme konsern. Kodene er fra Skatteetatens kodeliste (`skjema/saf-t/`). Næringsspesifikasjonen bruker fortsatt 2990 for et kortsiktig lån: tallgrunnlaget skiller det ikke fra annen kortsiktig gjeld.
- **Frister som har gått ut, ligger sammenfoldet** øverst i sidefeltet («4 frister for 2025 har gått ut»), med en grå linje. Foldet ut er dagene røde. Fristene som kommer, står først.
- **Kommandolista (Ctrl+Shift+P)** har fått «Legg fristene i kalenderen» og «Lagring og kopier». En handling kan nå stå uten tast.
- **Aksjonærregisteroppgaven og Altinn:** siden juni 2026 kan den bare sendes fra et regnskapsprogram, ikke i Altinn. Neste steg og teksten etter `ekorn innsending` sier det, i stedet for å foreslå Altinn.

### Sjuende runde brukertester

- **`ekorn` sier hvilket selskap og hvilken mappe** på første linje, og **`EKORN_MAPPE` virker i terminalen** som i vinduet (`--mappe` går foran). Med to selskaper skal det ikke være tvil om hvilket du ser på.
- **`selskap.yaml` kontrolleres i oversikten:** et org.nr. med feil kontrollsiffer, eller felt som mangler, sies med en gang i `ekorn`, ikke først når veiviseren starter. Eksempeldata som står igjen, nevnes også der.
- **Vinduet uten regnskapsår** har «Neste steg for 2025» (fjoråret, eller stiftelsesåret), som går rett til å velge fila fra banken. Før ba det deg lage en mappe selv.
- **`ekorn foer --svar` tar tallet** veiviseren viser foran valget, ikke bare id-en, og et ukjent valg avvises med lista over valgene.
- **`ekorn lager vis`**, som hjelpen nevner, virker (det samme som `ekorn lager`).
- **README** har en linje på engelsk øverst, med lenke til de engelske sidene og `ekorn sprak en` før `ekorn start`. Den engelske teksten om lånet sier hva «Lån fra aksjonær» betyr.

### Åttende runde brukertester, brev om gebyr og flere selskaper

- **`ekorn brev gebyr` og `ekorn brev tvangsmulkt`:** hva brevet betyr (regnskapsloven § 8-3, skatteforvaltningsloven § 14-1), hvilke år i mappa som ikke er levert og hva som er neste steg for hvert, at styret svarer for gebyret som ikke betales innen tre uker, hvordan du søker om å slippe etterpå, og hvordan betalingen føres. Oversikten viser til kommandoen når frister har gått ut.
- **Flere selskaper:** Ekorn husker mappene med et selskap (hos brukeren, ikke i regnskapsmappa). `ekorn` i en mappe uten selskap viser selskapene du har brukt. Vinduet åpner det sist brukte når det startes fra menyen (hjemmemappa), og «Åpne et annet selskap» (<kbd>Ctrl</kbd>+<kbd>O</kbd>) bytter. Kom i gang-sidene har et avsnitt om det.
- **Kommandoene har engelske navn** (`ekorn guide`, `receipts`, `minutes`, `deadlines`, `check`, `review`, `lock`, `law`, `letter`), og på engelsk viser hjelpen og meldingene dem. De norske navnene virker som før.
- **«Skatten er betalt» uten betalingen i fila** stopper ikke året lenger: veiviseren sier at det er fila fra banken som må rettes, og hvordan. Ingenting lagres.
- **En negativ skattekostnad forklares:** når skatt for fjoråret ikke kreves inn, sier veiviseren hva skattekostnaden består av.
- **Linjen i balansen kontrolleres mot `selskap.yaml`:** svarer du tilknyttet selskap for en eierpost som har 15 % i `selskap.yaml`, sier veiviseren fra om begge deler. Nøyaktig 50 % og manglende eierandel gir hver sin beskjed om hva som skal skrives. Kommentaren i `selskap.yaml` om balanselinjen sier 20 %-grensen for tilknyttet selskap.
- **Formuesverdien av aksjer:** eier selskapet ingen aksjer per 31.12, er den 0, og verken terminalen eller vinduet spør. Ellers nevner spørsmålet eierpostene tallet gjelder, sier at kostprisen ikke er formuesverdien, og tar «vet ikke», som stopper uten å skrive noe.
- **Ordinært utbytte uten avsetning i åpningsbalansen** sier først hva du ser etter i fjorårets årsregnskap, og at alt er i orden når det ikke står avsatt utbytte der. Før leste det som en feil uansett.

### Niende runde brukertester

- **Brevet i vinduet:** «Brev om gebyr eller tvangsmulkt» i kommandopaletten spør hvilket brev du har fått og viser det samme som `ekorn brev`.
- **`ekorn brev` sier hvordan du sender** (`ekorn send`, eller «Send inn» i vinduet), at et år sendt inn et annet sted låses når kvitteringen er der, og at en lås ikke kan angres. Gebyret og søknaden om å slippe det står med enklere ord, og et feilskrevet brev gir «Mente du …».
- **Hvilket selskap er åpent:** vinduet har «Åpne et annet selskap …» nederst i sidefeltet, og dialogen sier hvilket som er åpent nå. Står du i et selskap og `EKORN_MAPPE` peker på et annet, sier terminalen fra og viser hvordan du bruker det du står i.
- **`--help` etter en kommando** (`ekorn guide --help`) viser hjelpen i stedet for en feil, og et ukjent valg på engelsk nevner kommandoen med det engelske navnet.
- **Engelsk:** «u = back» overalt i veiviseren (og «press u», ikke «press a»), *forsinkelsesgebyr* og *tvangsmulkt* forklares, skattemeldingen heter «Company tax return», og «Booked by rule.» står som egen setning.
- **Bilagene på engelsk:** lista over bilag viser åpningsbalansen, fremførbart underskudd, bankinnskudd, skatt som ikke kreves inn og ubetalte regninger på engelsk. I `bilag.yaml` står de fortsatt på bokmål, så et vedlagt bilag finnes igjen på begge språk. Protokollen og gjennomgangen sier på engelsk at de er på norsk med vilje.
- **Feilskrevne kommandoer på engelsk** får forslag (`giude` → «Did you mean ekorn guide?»), og forslaget bruker navnet på språket Ekorn snakker.

### Tiende runde brukertester

- **Merknadene fra regnskapsføreren i vinduet:** står en merknad åpen, er «Vis merknadene» neste steg på årskortet, med hva du gjør med hver. «Legg inn svaret fra regnskapsføreren …» legger inn fila du får tilbake. Før måtte begge deler gjøres i terminalen.
- **Runden tilbake er forklart:** et spørsmål fra regnskapsføreren besvares direkte, og `--merknader` sier at en ny pakke lages når noe er rettet, og hvordan fila med `status: ok` legges inn. «1 merknad er avklart», ikke «1 merknader».
- **README i pakken** sier hvor mange punkter gjennomgangen ber regnskapsføreren se særlig på, i stedet for «ingen funn», og advarselen om eksempeldata står én gang og alltid på bokmål.
- **En åpningsbalanse som ikke går opp** sier hvor stor forskjellen er, og hvilket felt det trolig gjelder: er den like stor som `betalbar_skatt`, `avsatt_utbytte`, `leverandoergjeld` eller lånet, er gjelden trolig lagt inn uten at `annen_egenkapital` er satt ned. Kommentaren i `selskap.yaml` sier at `annen_egenkapital` er etter fjorårets skatt og utbytte.
- **Valg som ikke kan velges** for skatt og leverandørgjeld sier at det som var ubetalt 01.01 skal stå i åpningsbalansen, og hvor.
- **Et svar med et flagg kan tas tilbake i vinduet** med «Ta tilbake svaret» ved svaret under «Det som er gjort så langt», og flagget viser ikke kommandoer fra terminalen i vinduet.
- **Selskapet fylles inn i et skjema i vinduet:** navn, org.nr., stiftelsesdato, aksjekapital, leder, eieren med fødselsnummer, åpningsbalansen og aksjene selskapet eier. Skjemaet sjekker kontrollsifrene og at åpningsbalansen går opp før noe lagres, viser summen mens du skriver, og lager `selskap.yaml` fra malen med forklaringene og `.gitignore`. Det brukes bare når fila mangler eller fortsatt har eksempeldataene, og skriver aldri over selskapets egne opplysninger. Malen alene kan fortsatt lages.
- **Angre i vinduet** sier hvilket spørsmål svaret gjaldt, ikke den interne id-en.
- **Et år som ikke er over** sier at fila fra banken ikke er lagret, og når og hvordan året føres.

### Lagringssted for venner

- «Send inn» har et valg mellom testmiljøet og produksjon, og et felt for å endre klient-ID og kid etter oppsettet. Ekorn spør før det bytter til produksjon. Før trengte det å redigere `maskinporten.yaml`.
- Har du en maskin i Norge, kan du drive et lagringssted for venner fra vinduet: Lagring, «Driv et lagringssted for venner …». Koble til Garage-tjeneren én gang, så lager Ekorn bøtte, nøkkel, kvote og invitasjon per venn, viser hvor mye hver bruker, lager ny kode (den gamle slutter å virke) og stenger en venn ute uten å slette bøtta. Feiler et steg, tas det som ble laget bort.
- `deploy/lager` har et oppsett for tjeneren: Garage bak Caddy med https, og `sett-opp.sh`, som lager hemmelighetene, tildeler lagringen og skriver det du limer inn i Ekorn.
- Testet mot en ekte Garage 2.6: vennen blir med, skriver, leser og låser opp en kopi. Admin-tokenet og invitasjonskodene står aldri i loggen.

### Søk opp selskapet i Brønnøysundregistrene

- Skjemaet «Fyll inn selskapet» har et søkefelt øverst. Skriv navnet eller organisasjonsnummeret, velg selskapet, og navn, nummer, forretningsadresse, stiftelsesdato, aksjekapital, antall aksjer og styrets leder (ellers daglig leder) fylles inn fra Enhetsregisteret. E-post, eieren og åpningsbalansen fyller du inn selv.
- Søket sender bare det du skriver i søkefeltet, til `data.brreg.no`. Elleve siffer sendes ikke og gjentas ikke i meldingen: det kan være et fødselsnummer. Fødselsdatoene i registerets roller leses ikke.
- Er selskapet ikke et AS, eller står det som konkurs, under avvikling eller slettet, sier skjemaet det. Svarer ikke registeret, fylles skjemaet inn for hånd som før.
- Navnet søkes slik det er skrevet, ordene etter hverandre, så «Ferd Holding» gir ett treff og ikke alle selskaper med «holding» i navnet. Gir det ingenting, søkes det løsere.
- «Lagre selskapet» og «Avbryt» står nederst i skjemaet, alltid synlige, i stedet for i tittellinja.

### Et lagringssted alle kan bruke

- Den som driver et lagringssted, kan åpne det for alle: `./sett-opp.sh … aapent` starter en påmelding (`ekorn lager paamelding`) ved siden av Garage. En Ekorn som spør, får en egen bøtte med tilfeldig navn, en egen nøkkel og en kvote. Ingen konto, og ingenting om selskapet sendes.
- I vinduet: «Forrådet» står først under Lagring når Ekorn er bygget med et standardsted (`EKORN_STANDARD_LAGER`). Adressen til et åpent lagringssted kan også limes inn der invitasjonen limes inn. Ekorn viser hvem stedet er, hvor det ligger og hvor stor plassen er, før noe legges til. I terminalen: `ekorn lager bli-med --standard` eller `--adresse https://…`.
- Grenser mot misbruk: plasser per adresse per døgn, i alt per døgn, og i alt på tjeneren. Adressene telles bare i minnet.
- Ekorn bruker ikke en plass som ligger et annet sted enn stedet sa, eller i et land der regnskapet ikke kan oppbevares.
- Lagring i vinduet er roligere: måtene å legge til et lagringssted på er én liste med en linje om hver, og bare den du velger, er åpen. Landet spørres det om når du velger en mappe. Rådet om nøkkelen kommer når nøkkelen finnes. Dialogen sier hva tre steder kan være, og hva som skjer når et sted legges til.

- **Nøkkelen er lettere å ta vare på.** «Kopier nøkkelen» under Lagring legger krypteringsnøkkelen på utklippstavla i ett minutt, til passordbehandleren. Vinduet legger også en kopi i maskinens nøkkelring (Secret Service: GNOME Keyring, KWallet), og kan hente den tilbake når nøkkelfila er borte. Kopien i nøkkelringen redder en slettet fil, ikke en tapt maskin. I nøkkelringen heter den «Ekorn: krypteringsnøkkelen for» og selskapets navn, så den er lett å kjenne igjen. Nøkkelen står aldri i loggen (`scripts/nokkelring_test.sh`).
- **Nettstedet: «Driv et lagringssted».** En egen side forklarer hvorfor flere lagringssteder gjør det tryggere for alle, hva den som driver påtar seg, og oppsettet steg for steg med sikkerhetskopi, grenser og logger.
- **Forrådet.** Ekorns eget lagringssted heter Forrådet (på engelsk «the Hoard»): det ekornet samler til vinteren. Navnet på programvaren tjeneren kjører, står ikke lenger i appen, bare i veiledningen for den som driver en tjener.
- **Forrådet teller som tre.** Den som bruker stedet Ekorn foreslår, trenger ikke flere: originalen ligger på maskinen, kopien på tjeneren, og tjeneren tar sin egen sikkerhetskopi. Et år er da sikret med én hel kopi der. Andre lagringssteder teller som ett hver, og kravet om tre gjelder som før (`standard:` i `lager.yaml`). Under Lagring tilbys stedet ikke en gang til, og Ekorn sier at flere steder er valgfritt.
- **Logger på tjeneren.** `kopi.log` får en linje med tidspunkt for hver sikkerhetskopi som begynner, blir ferdig eller mislykkes. Garage fører hver forespørsel (nøkkel-ID, metode og sti), og Docker holder loggene til fem filer på 10 MB per tjeneste. Caddy sender ikke adressen til den som spør, videre til Garage, så den står ikke i loggen (`docs/lager-drift.md`).
- **Tjeneren tar sikkerhetskopi, og sier når.** Lagringsstedet er én maskin med nattlig sikkerhetskopi til en annen disk eller maskin (`deploy/lager/kopi.sh`, satt opp av `sett-opp.sh` når `KOPI_TIL` er oppgitt), og `hent-tilbake.sh` setter tjeneren opp igjen fra den. Stedet oppgir datoen for siste sikkerhetskopi når Ekorn spør hvem det er. Datoen vises når stedet legges til, og årskontrollen spør på nytt og sier fra når den mangler eller er eldre enn 35 dager.

### Sendt, lastet opp og levert

- Raden «Send inn» på årskortet viser hvert dokument med sin status når noe er sendt eller prøvd: sendt med dato, lastet opp og venter på signering i Altinn, prøvd mot testmiljøet (ikke levert), endret etter sending, eller ikke sendt.
- Siden «Send inn» åpner med det samme på ett sted: de tre dokumentene, hvem de går til, og hvor hvert av dem står.
- Meldingen om at regnskapet ikke lenger stemmer med grunnlaget, viser til veiviseren og ikke til en kommando i terminalen.
- Etter brukertester: mottakeren (testmiljøet eller produksjon) står én gang, øverst på «Send inn», og dokumentene med knappene kommer rett under. Maskinporten-oppsettet står sist når det er gjort.

### Et roligere vindu

Vinduet er gått gjennom skjerm for skjerm mot det eieren kommer for å gjøre (`docs/research/app-flyt.md`).

- **Årskortet er én liste.** Hvert steg har sin rad: gjort, neste eller ikke ennå, med knappen sin. Før sto det samme tre steder: som brikker, i en boks og i linja nederst, pluss en rad med åtte knapper. Steg som ikke kan gjøres ennå, har ingen knapp. Innstillingen `buttons` brukes ikke lenger, men godtas.
- **Én ting om gangen.** Sidefeltet med fristene hører til oversikten. Veiviseren, bilagene, gjennomgangen, loggen og innsendingen åpner uten det.
- **Linjeavstanden er den innstillingen sier.** 1,5 ble tegnet som nesten 1,8, så alt tok for mye plass.
- **Teksten toner ut under knappene nederst**, i stedet for å stå bak dem.
- **Én rangorden for tekst og knapper**, lik på sidene og i dialogene: én fylt knapp per skjerm, pillene ellers er lette, og det som står i margen er lenker.
- **Klartekst.** Filnavn, git og kommandoer er borte fra teksten eieren leser. Loggen sier «Regnskapet ført 2025» i stedet for «foer 2025: OK», med maskinens klokkeslett. Fristene i sidefeltet har «dager» under tallet.
- Merknadene til slutt i veiviseren står i vanlig tekst med et farget merke, ikke som hele avsnitt i varselfarge.

### Elektroniske fakturaer og bokføringsloven fra 2027

- Ekorn leser elektroniske fakturaer (EHF / Peppol BIS Billing 3, også i SBDH-konvolutten) som bilag. «Finn bilag i en mappe …» på siden Bilag, og `ekorn bilag <år> --finn`, tar nå XML-filer sammen med PDF-ene, og foreslår bilaget når beløpet stemmer og betalingen ligger innen 90 dager etter fakturadatoen. Forslaget er sikkert bare når selgeren eller KID-en står i bankteksten. Fila legges ved som den er, i sitt opprinnelige format.
- Ekorn sier fra når en faktura er stilet til et annet organisasjonsnummer enn selskapets, og når den er i en annen valuta enn kroner.
- For år fra 2027 sier bilagskravet for kostnader og regninger at fakturaen skal komme som elektronisk faktura og oppbevares i sitt opprinnelige format (bokføringsloven § 10 annet ledd og § 13).
- Endringene i bokføringsloven og -forskriften fra 1. januar 2027 er lest og skrevet ned i `docs/lager-plan.md`.

### Ellevte runde brukertester

- Eier selskapet «andre aksjer», lager Ekorn aksjenoten (som PDF, slik Wenche gjør) og sender den som vedlegg til årsregnskapet. Altinn virusskanner vedlegget, og Ekorn venter på at det er godkjent før innsendingen fullføres. Årsregnskapet for slike selskaper må ikke lenger sendes med Wenche.
- Selskapsskjemaet sier hva som er galt med et nummer: tomt, andre tegn enn siffer, eller hvor mange siffer du har skrevet («…men du har skrevet 8 siffer»). Mellomrom i org.nr. og fødselsnummer godtas.
- Feilene i skjemaet sjekkes på nytt mens du skriver: et felt som rettes mister den røde merkingen med en gang, og meldingen forsvinner når alt er rett.
- Går åpningsbalansen ikke opp og selskapet eier aksjer, viser meldingen til kjøpsåret under «Aksjer selskapet eier». Kjøpsåret forklares: tomt når aksjene ble kjøpt før det første året i Ekorn.
- Åpningsbalansen forklares: tallene står i balansen i siste innsendte årsregnskap, per 31.12 året før det første året i Ekorn. Skjemaet sier at aksjene føres som ordinære aksjer.
- selskap.yaml fra skjemaet har ikke lenger eksempelets egne kommentarer (hodet om å bytte ut eksempeldataene, «brukt til å finansiere eierposten under», det syntetiske testnummeret).
- Merknadene fra regnskapsføreren vises i vinduet med hele kommentaren og en knapp «Ta tilbake svaret» ved hver merknad på et svar. Knappen åpner veiviseren på det spørsmålet. Før viste dialogen kommandoen `ekorn foer <år> --angre <id>`.
- En merknad på et svar veiviseren ikke kommer til (fordi året stopper), viser banklinja fra svar.yaml, ikke id-en (`linje-f3c20ac3`).
- Stopper et svar året etter at regnskapet er skrevet, sier neste steg det: «Veiviseren stopper ved svaret på …», med hvordan svaret tas tilbake. Før sa kortet «Fortsett veiviseren», mens veiviseren sa at året ikke kan føres.
- Svaret på det du nettopp gjorde i vinduet står rett under «Neste steg» på årskortet. Før lå det nederst, der knapperaden kunne dekke det, så «Lag tallgrunnlag» så ut til å ikke gjøre noe.
- «Angre forrige svar» i veiviseren tar tilbake svaret rett før spørsmålet som vises, så det er det spørsmålet som kommer igjen. Knappen står under skjemaet, ikke ved siden av «Svar», og sier i hjelpeteksten hvilket svar den tar tilbake.
- «Legg inn svaret fra regnskapsføreren» viser bare YAML-filer, og åpner i nedlastingsmappa i stedet for «Nylige».
- Er en pakke laget etter det siste svaret fra regnskapsføreren, sier status og årskortet at svaret ventes, og hvordan det legges inn.
- Svarfila i pakken har versjonen fylt inn i den utkommenterte `gjennomgatt`-blokken, og sier at # skal tas bort når året er gjennomgått.
- Foreslår regnskapsføreren et svar som stopper året (for eksempel kapitalforhøyelse), sier merknaden det før eieren velger.
- Et låst år med hele kopier på lagringsstedene står som «Sikret» i årsstatusen, ikke bare et år med en kryptert kopi fra `ekorn sikre`.
- Gjenopprettingsarket følger språket, og kommer på engelsk når Ekorn brukes på engelsk.
- `protokoll`-skillen skriver møtedatoen som DD.MM.ÅÅÅÅ, slik `ekorn protokoll` gjør.
- Banklinjene i veiviserens liste og i merknadene har norsk dato og beløp i kroner («02.04.2025 Innskudd fra eier (20 000 kr)»), ikke ISO-dato.

### Regnskapsførerens funn i veiviseren og dokumentene

- **Utbytte vedtatt i året:** veiviseren spør om det var ordinært utbytte for fjoråret eller tilleggsutbytte, og når fjorårets årsregnskap ble godkjent (aksjeloven § 5-5). Finnes ikke vedtaket, eller er protokollen ikke skrevet, er det et eget svar som stopper uten å gjette. Protokollen sier bare det eieren har svart, og sier at bilaget for utdelingen er protokollen fra møtet som vedtok den.
- **Innskudd fra eier:** veiviseren spør om pengene er lån eller egenkapital når teksten ikke sier lån, og til slutt om lånet er langsiktig eller kan kreves tilbake innen ett år (da står det som annen kortsiktig gjeld). Låneavtalen er påkrevd bilag.
- **Fremført underskudd:** svarer eieren «ingen» og fjoråret har underskudd, spør veiviseren om det stemmer. Fjorårets årsregnskap og skattemelding er påkrevde bilag når tallene er skrevet inn for hånd.
- **Andre bankkontoer** er et eget spørsmål til slutt, og årsoppgaven fra banken er bilaget for saldoen.
- **Protokollen** følger forenklet behandling etter aksjeloven § 5-7 når selskapet har én aksjeeier, og har møteleder og en til som signerer når det er flere. Revisjon «er valgt bort», ikke «fritatt», og protokollen ber om kontroll mot Enhetsregisteret.
- **Noter** står i regnskap.md, og utbytte fra et selskap selskapet eier 20 til 50 % av står på linjen «Utbytte fra datterselskap og tilknyttet selskap».
- **Banklinjene har stabile id-er** (et avtrykk av dato, beløp og tekst), og svar.yaml viser beløpet i kroner. Svar lagret med de gamle id-ene `linje-N` og beløp i øre leses fortsatt.
- **Gjennomgangen** sier fra når et utbytte er ført med en eierandel som ikke står i selskap.yaml. **Bilagsoversikten** til regnskapsføreren sier at dokumentnummeret og hovedboksbilaget er to nummer, og kobler dem også for de nye id-ene.
- Renteinntekt har kode 8050 i næringsspesifikasjonen, og `ekorn foer --skriv` sier at en frist har gått ut i stedet for å vise den som kommende.

### Nettsted og dokumentasjon

- **Nettstedet, README og dokumentasjonen sier det appen gjør nå:** Ekorn sender inn selv (testmiljøet først, produksjon bak porten, signering i Altinn, usikkert svar), har lagring på minst tre lagringssteder, og kontakter ingen før du ber om det (i stedet for «kobler seg ikke til noe»). Statustabellene er oppdatert, siden om fristen forklarer brev om forsinkelsesgebyr og tvangsmulkt (lever først), det engelske nettstedet er skrevet om og har fått en egen kom-i-gang-side, og `docs/maskinporten.en.md` er ny. Ferdige nedlastinger står som noe som kommer med neste utgivelse.
- **Engelsk stemme over alt en engelsktalende eier ser:** katalogen i `crates/core/sprak/en/`, det engelske nettstedet og `docs/maskinporten.en.md`. Ett ord per ting («storage places», «your accountant», «operating expenses», «tax loss brought forward on 1 January», «Nothing was changed.»), stegnavnene i statuslinja leses som steg og ikke som påstander («Bookkeeping», «Check», «Submission files», «Backup»), stegtitlene i veiviseren er «Payment in: … on …», og Send inn-skjermen sier at ingenting sendes før eieren velger det. Det engelske nettstedet sier ærlig at innsendingen er prøvd mot opptak av svar og ennå ikke mot testmiljøet eller de ekte tjenestene, hva Ekorn sender og hva eieren gjør i Altinn for hvert av de tre dokumentene, merker lenker til norske sider «(in Norwegian)», og kom-i-gang-siden har en tabell over de norske kommandoene. Lista over hva appen kontakter nevner nå `ekorn folio`, på begge språk.
- **Nettstedet ligger på ekorn.michelli.no**, og repoet heter `mmichelli/Ekorn`. Lenkene i README, i appens tekst om fristene og i sitemap og delebilder peker dit.
- **Bildene på nettstedet er laget med en bildegenerator** på samme måte som søsterprosjektet Elg (`design/generate.py`): scenene, de tre utklippene, merket og bakgrunnene, lagret som `.webp`. `design/draw.py` tegner bare de to flaggene.

### Sjette runde brukertester

- **Frister som har gått ut står først**, i `ekorn`, i sidefeltet i vinduet og i assistentens status: hver frist med hvor mange dager siden, også for siste avsluttede år når ingen mappe er laget for det. En lås foreslås ikke før noe er sendt. Uten `selskap.yaml` vises ingenting.
- **Neste steg når året er klart er å sende fra Ekorn**, ett dokument om gangen i fristenes rekkefølge, med `ekorn send`. En usikker innsending sier hva som gjøres, og når alt er sendt, er neste steg å signere og låse.
- **Assistenten kan skrive protokollen** med datoen eieren oppgir (verktøyet `protokoll`), og **se hva som er sendt inn** (`kvitteringer`). Den sender fortsatt ingenting.
- **Ferdige nedlastinger til hver utgivelse** (`.github/workflows/nedlasting.yml`): Linux med vinduet, og terminalprogrammet for Mac og Windows, med sjekksum. Testene kjøres på hver plattform før noe legges ved.
- **`ekorn start <mappe>`** lager mappa og legger malen der, og sier hvor du skal gå. Før ble mappenavnet oversett og malen lagt i mappa du sto i.
- **Pakken til regnskapsføreren, etter en regnskapsfører prøvde den:** åpne merknader sies før Ekorn ber om tallgrunnlaget; en merknad på en linje ført etter regel sier hva eieren kan rette (selskap.yaml eller bankeksporten); eksempeldata står øverst i README; uttalelsen lar styret krysse av for årsoppgaven i stedet for å påstå at saldoen stemmer; og «gjennomgått» med åpne merknader sier at året ikke er godkjent ennå.
- **Etter andre gjennomgang med brukertestere:** gjenopprettingsarket legges i hjemmemappa når ingen mappe er valgt (ikke i den midlertidige mappa, som kan tømmes); «hent tilbake» for et år som aldri er kopiert sier hvorfor i stedet for å sende eieren til årskontrollen; årskortet i vinduet sier fra om frister som har gått ut, og tallet i sidefeltet har enhet; og fristmeldingen sier hva du gjør med et brev om gebyr eller tvangsmulkt.
- Stegene i statuslinja merkes ✓ eller ○, så de ikke leses som en liste over ting som er gjort.

### Til regnskapsføreren og tilbake

- **`ekorn regnskapsforer <år>`** (også `ekorn accountant`, og knappen «Send til regnskapsføreren» i vinduet) lager en pakke til regnskapsføreren, som mappe eller zip: README med hva Ekorn har og ikke har kontrollert, gjennomgangen, regnskapet, SAF-T, saldobalanse og hovedbok som CSV for Excel, protokollen, filene til myndighetene, bilagene med sjekksum og én nummerering, innsendingsstatus med kvitteringer og frister, og et utkast til uttalelse fra styret. Filer med fødselsnummer er bare med med `--med-fodselsnummer`, i en egen mappe. `selskap.yaml` og nøkler er aldri med. Se `docs/regnskapsforer.md`.
- **Regnskapsføreren svarer i `<år>/regnskapsforer.yaml`**, med merknader på innholdet (et svar, et bilag, en fil eller generelt) og status `ok`, `endre`, `mangler_dokument` eller `spørsmål`. `ekorn`, `ekorn status <år>` og `ekorn regnskapsforer <år> --merknader` viser de åpne, med `--angre`-kommandoen og forslaget for et svar. Åpne merknader stopper `ekorn innsending` og `ekorn send`. Et år merket som gjennomgått viser om grunnlaget er endret etterpå. Assistenten har verktøyet `regnskapsforer_merknader` (bare lesing).
- **Autorisert regnskapsfører i årsregnskapet:** `regnskapsforer.bistand` i `selskap.yaml` (`utarbeidet` eller `bistand`) setter de to feltene i RR-0002, som før alltid var «nei».
- `docs/arbeidsflyt.md` beskriver appens flyt i stedet for de fjernede Python-skriptene.

### Lov, frister og innsending fra appen

- **`ekorn lov <lov> <paragraf>`** slår opp gjeldende lovtekst fra Lovdatas åpne data (`--sok`, `--liste`, `--oppdater`), og **`ekorn frister [--ics <fil>]`** viser årshjulet og lager en kalenderfil. Begge erstatter Python-skriptene med samme navn.
- **`ekorn maskinporten nokkel`** lager nøkkelen for innlogging hos myndighetene i `~/.config/ekorn/` (aldri i regnskapsmappa), og **`ekorn maskinporten test`** prøver innloggingen uten å sende noe. Veiledning i `docs/maskinporten.md`.
- **`ekorn send <år> aksjonaerregister|aarsregnskap`** sender filene fra `<år>/innsending/`. Først mot myndighetenes testmiljø. Produksjon åpnes gjennom en port: eieren ser hva som sendes og skriver organisasjonsnummeret for å bekrefte. Kommandoen viser hva som sendes og spør først, nekter utdaterte filer og låste år, viser hvert kall i en journal uten tokener, filinnhold eller fødselsnummer, og lagrer en kvittering. Årsregnskap for selskap med «andre aksjer» sendes ikke før Ekorn lager aksjenoten.

- **`ekorn-mcp`: en assistent kan lede deg gjennom året.** En Model Context Protocol-tjener med ti verktøy: status, veiviserens spørsmål, svar, angre, skriv, kontroller, bilag, lovoppslag, lovsøk og logg. Den kan ikke låse, lage innsendingsfiler, sende, legge ved bilag eller lese filer med fødselsnummer, og alt den gjør føres i loggen. Se `docs/assistent.md`.
- **Kontoutskrift i camt.053 (ISO 20022) kan hentes rett inn** med `ekorn foer <år> --bank <fil.xml>`, i tillegg til CSV. Bare bokførte poster tas med, og annen valuta enn NOK eller en post som ikke kan leses sikkert stopper importen. Prøvd mot egne eksempelfiler, ikke mot en ekte utskrift fra en norsk bank.
- **`ekorn bilag <år> --finn <fil eller mappe>`** leser teksten i PDF-ene dine og foreslår hvilken linje uten bilag hver hører til: samme beløp, og en dato i dokumentet inntil 90 dager før betalingen. Ekorn legger ikke ved noe selv og gjetter aldri på nærmeste beløp. Skannede PDF-er uten tekst kan ikke leses.
- **`ekorn folio <år>`** henter årets transaksjoner fra banken Folio (bare lesing), kontrollerer mot saldoen 1.1 og 31.12, og erstatter `scripts/folio_import.py`. `--med-id` er ikke videreført. Et beløp som mangler stopper nå hentingen i stedet for å bli 0.
- **Python-skriptene appen har erstattet er fjernet** (`ekorn.py`, `laas.py`, `sikre.py`, `lov.py`, `frister.py`). Kommandoene heter det samme i appen.

### Oppbevaring i fem år: lagringssteder og årskontroll

- **`ekorn lager`, og siden «Lagring» i vinduet**, holder krypterte kopier av hvert låst år på minst tre lagringssteder (mapper som USB, NAS, Jottacloud eller Syncthing, eller S3-lagring), med en liste over kopiene signert med eierens nøkkel. Første gang går det i tre steg: velg hvor, prøv det, lag den første kopien. Se `docs/lagring.md`.
- **Årskontrollen** (`ekorn lager kontroller`, «Kontroller nå») henter, låser opp og sjekker hver kopi, kopierer på nytt der en mangler eller er endret, sletter aldri noe før fem år etter regnskapsårets slutt, og skriver `fortegnelse.md` etter bokføringsforskriften § 7-2. Et lagringssted utenfor Norge gir en advarsel og et brev til skattekontoret (§ 7-5); utenfor EØS, Storbritannia og Sveits avvises det.
- **Regnskapsføreren kan lese kopiene** (`ekorn lager regnskapsforer <nøkkel>`), uten å kunne endre lista over dem uten at det oppdages. **Invitasjoner** (`ekorn lager inviter`, `ekorn lager bli-med`) lar en av oss drive et lagringssted for venner (`docs/lager-drift.md`).
- **Brukertestene av lagringen:** Uten krypteringsnøkkel sier `bli-med` og `legg-til` at stedet er lagt til og at nøkkelen er neste steg, i stedet for at det «virker ikke». Bare steder der siste prøve gikk bra telles som klare, og neste steg peker ikke på et sted som svikter når et annet virker. En feil i forbindelsen sier hvilken adresse Ekorn ikke nådde, og selve feilmeldingen står bare i loggen. Minst tre sies med en gang, og invitasjonen sier at koden er omkodet, ikke kryptert, hvordan den sendes og trekkes tilbake. Årskontrollen uten kopier sier at ingenting er kopiert ennå. Et år som ikke er låst, kopieres ikke, og ingen blir bedt om å låse for å få en kopi. Terminalen får kommandoen der vinduet har en knapp. `gjenopprettingsark` viser hvor fila ligger, tar `--til <mappe>` og nekter regnskapsmappa. `ekorn`, `ekorn lager` og vinduet kontakter ingen lagringssteder av seg selv.

### Norsk og engelsk, og klarere tekst

- **Appen snakker bokmål eller engelsk.** Velg i Innstillinger, med `ekorn sprak en|nb|system`, eller med `EKORN_SPRAK`. Uten valg følger Ekorn maskinens språk, og alt annet enn engelsk gir bokmål. Vinduet bytter språk med en gang.
- **Det som går til myndighetene og regnskapsføreren er alltid på bokmål:** regnskap.md, spesifikasjoner, SAF-T, protokoll, config.yaml, innsendingsfilene og gjennomgangen. Testene kjører år på begge språk og krever at disse filene blir byte for byte like.
- **Tekstene er skrevet om etter faste regler** (`docs/sprak.md`): hva som skjedde og hva du gjør nå, om noe er endret, verb på knappene, ett ord for én ting. Knappene på årskortet heter nå «Legg ved bilag», «Vis gjennomgangen», «Lag protokoll», «Lag tallgrunnlag» og «Lag filene til myndighetene». Feil i bankfila sier hvilken linje, hva som er galt og hva du gjør. Valg som stopper året sier at en regnskapsfører må føre det.
- Hjelpeteksten og vinduet sa at «ingenting sendes ut». Det stemmer ikke lenger når `ekorn send` finnes: nå står det at ingenting sendes uten at du ber om det.
- Datoer kan skrives med engelske månedsnavn («15 June 2025»), og veiviseren tar imot yes/no i tillegg til ja/nei.

### Bankfiler fra DNB, Nordea, SpareBank 1, Danske Bank, og SAF-T fra Tripletex

- **`ekorn foer <år> --bank <fil>` tar imot fila slik banken lager den.** Overskrifter med anførselstegn og æ/ø/å, linjer over overskriften (kontonummer, periode), egne kolonner for inn og ut, en tom kolonne til slutt, datoer som `2025/03/31`, og nyeste først. Reserverte og ventende poster og sumlinjer utelates, og det sies. En annen valuta enn NOK stopper importen. Oppsettene er skrevet etter hukommelsen av bankenes eksport, ikke testet mot ekte filer: kjenner ikke Ekorn igjen fila, sier den hvilke kolonner som mangler.
- **SAF-T Financial fra et regnskapssystem** (Tripletex, Fiken, Visma, PowerOffice) kan brukes som bankkilde. Bare bevegelsene på bankkontoen (19xx) hentes, og de kontrolleres mot kontoens inngående og utgående saldo i fila. Flere bankkontoer, en annen valuta eller et annet år stopper importen.

### Nytt navn: Ekorn

- **Prosjektet heter Ekorn.** Kommandoene er `ekorn`, `ekorn-app` og `ekorn-mcp`, miljøvariablene begynner på `EKORN_`, loggen ligger i `logg/ekorn.jsonl`, og oppsettet i `~/.config/ekorn` og `~/.local/share/ekorn`. Den formelle modellen er `tla/Ekorn.tla`. Navnet Bodil tilhører den opprinnelige malen, [olefredrik/Bodil](https://github.com/olefredrik/Bodil), som fortsatt er kreditert.
- `scripts/sync-from-bodil` og `docs/oppdatere.md` er fjernet: Ekorn er et eget prosjekt og hentes ikke inn som mal.

### Femte runde brukertester

En nybegynner på norsk og en eier som bare leser engelsk førte et helt år. Tallene stemte, og dette er rettet:

- Veiviseren sier hvor mange steg den har og hva de er, hvor fjorårets tall står, og forklarer utbytte, ubetalte regninger og sperret utbytte uten faguttrykk. Et beløp som kan leses to veier («1.250», «2,000») avvises, også med `--svar`.
- Status sier ikke lenger «Klar til innsending» når et påkrevd bilag mangler, mister ✓ etter et angret svar, og forklarer hvordan filene sendes inn (Wenche eller Altinn).
- Organisasjonsnummeret kontrolleres (modulus 11), år før stiftelsen avvises, og eksempeldata-varselet nevner bare det som faktisk står igjen.
- Ukjente valg (`--bnk`) avvises med forslag, `q` avslutter ved hver ledetekst, ja/nei kan skrives, og `ekorn frister <år>` viser årets frister.
- `ekorn start` lager `selskap.yaml` på språket ditt (ny engelsk mal med de samme nøklene) og en `.gitignore` med bare det regnskapsmappa trenger.
- Protokollen skriver datoer som DD.MM.ÅÅÅÅ, en sen generalforsamling gir en merknad, og gjennomgangen har en kort, relativ logg for regnskapsføreren.
- `ekorn kontroller` sier fra når ingen år er låst ennå.

### Fjerde runde brukertester

- **Et linjeskift i et svar ødela `svar.yaml`.** Tekstfelt med linjeskift, styretegn, over 200 tegn eller et fødselsnummer lagres ikke lenger.
- **Et år som ikke er over kan ikke skrives**, heller ikke gjennom assistenten.
- **Feil saldo røper ikke lenger tallet som ville gått gjennom.** Meldingen sier at tallet ikke stemmer, og hvor du ser etter feilen.
- **camt.053:** en tilbakeføring (`RvslInd`) snur ikke lenger fortegnet, to kontoer i samme fil avvises, utskriften kontrolleres mot sin egen inngående og utgående saldo, poster som ikke er bokført eller ligger utenfor året utelates med beskjed, og UTF-16 leses. En fil uten transaksjoner legges ikke inn.
- **`ekorn bilag --finn` er strengere.** «Passer til» krever at beløpet er dokumentets største, at datoen passer, og at navnet fra bankens tekst står i dokumentet. En varelinje, en kreditnota eller et siffer foran beløpet gir «Kan passe til». Beløp rett etter tekst (tabeller) og datoer som «3. oktober 2025», «03/10/2025» og «03.10.25» leses. Stemmer beløpet, men ikke datoen, sies det.
- **Assistenttjeneren** viser verktøyene som neste steg i stedet for terminalkommandoer, sier fra når regnskapet er skrevet, tar med manglende bilag i status, og avviser ukjente felt.
- **`ekorn send`** navngir mottakeren og minner om at testmiljøet bare skal ha syntetiske personer. Oppsettmappa er bare lesbar for eieren.

### Tredje runde brukertester

- **Gebyr til det offentlige er ikke et bankgebyr.** «Forsinkelsesgebyr Regnskapsregisteret» og «Gebyr Statens innkrevingssentral» ble ført uten spørsmål fordi teksten inneholder «gebyr». Nå spør veiviseren, og en kostnad merkes.
- **Utdaterte dokumenter oppdages.** En protokoll eller filer til myndighetene som er laget før regnskapet, `selskap.yaml`, `config.yaml` eller møtedatoen ble endret, er et avvik i kontrollen, vises i statusen og stopper låsen. Protokollen har fått en kontrollkode i siste linje, så Ekorn vet om den er urørt og kan lage den på nytt uten at fila må slettes. En protokoll eieren har rettet er fortsatt eierens. `innsending/grunnlag.txt` viser hva filene er laget fra.
- **Statusen sier «lås året» først når filene til myndighetene finnes.**
- **`selskap.yaml` kontrolleres før året føres:** fødselsnummerets kontrollsifre, og at aksjene summerer til aksjekapitalen. Rester av malen (navn, adresse) nevnes felt for felt. Eksempelfila har nå et gyldig syntetisk fødselsnummer, så eksempelet kan kjøres.
- **`gjennomgang --til` skriver ikke over andre filer** enn en tidligere gjennomgang.
- **En fil som slettes i et låst år er et avvik** når mappa ikke ligger i git. Før var det bare en merknad.
- **`innsending` lager ikke filer** når regnskapet ikke følger av grunnlaget, eller møtedatoen i protokollen er før årsslutt eller fram i tid.
- **`config --vedtaksdato` kan ikke motsi svaret i veiviseren.**
- **Negativt beløp i kolonnen for penger inn** i bankeksporten stopper med en forklaring, i stedet for å bli en inntekt.
- **Bilag:** en fil som inneholder et fødselsnummer fra `selskap.yaml` legges ikke ved, loggen heller ikke. `--fjern` tar navnet du la fila ved med. Slettet og lagt ved på nytt gir én oppføring.
- **Beløp med feil tusengruppering** («50 0000») avvises.
- **Svar som strider mot bankteksten merkes:** «utbytte» i teksten besvart som nedbetaling av lån.

- **Formell modell i TLA+.** Den låste bokføringsmodellen finnes nå som tilstandsmaskin i `tla/Ekorn.tla`, med en dobbelt hovedbok. `tla/MC.tla` modellsjekker reglene for alle hendelsesforløp innenfor små grenser: balansen og prøvebalansen går opp, hovedboken stemmer med balansen, ingen gjeldspost blir negativ, utbytte har dekning (aksjeloven § 8-1), oppgjør av avsatt utbytte rører ikke egenkapitalen, og et avsluttet år er disponert fullt ut.
- **Hvert regnskapsår kontrolleres mot modellen.** `scripts/tla_sjekk.py <år>` kjører transaksjonsloggen i `regnskap.md` gjennom modellen og sammenligner hvert tall. Ekorn hadde til nå ingen deterministisk kontroll av tallene Claude regnet ut. `bokforing` skriver faste betegnelser i «Klassifisert som», og kjører sjekken når `regnskap.md` er skrevet.
- **Hovedbok som SAF-T Financial.** Sjekken skriver hovedboken som `<år>/saf-t.xml` (1.30 til og med 2026, 1.40 fra 2027), validert mot Skatteetatens XSD i `skjema/saf-t/`. Med `--wenche` importeres fila med `wenche importer-saft`, og tallene sammenlignes med modellens.
- **Spesifikasjoner og bilagshenvisning.** Sjekken skriver `<år>/spesifikasjoner.md` med bokføringsspesifikasjon, kontospesifikasjon og transaksjoner med eier (bokføringsloven § 5, bokføringsforskriften § 3-1). Hver postering har en dokumentasjonshenvisning, også i SAF-T-fila: linjen i bankeksporten, eller bilaget fra en valgfri femte kolonne «Bilag» i transaksjonsloggen.
- **Lovendringer fra 2027 er dokumentert.** `docs/tla.md` viser hva som endres i bokføringsloven og bokføringsforskriften 01.01.2027 og 01.01.2030: unntaket fra SAF-T under 5 mill. kr faller bort, e-faktura blir pliktig, og bokføring skal skje i et elektronisk regnskapssystem.
- **SAF-T dekker eiere, leverandører og bilagstyper, og innholdet kontrolleres.** Fila har nå `Owners`, `Suppliers` når leverandørgjeld er brukt, og bilagstype på hvert bilag. En egen innholdskontroll leser fila inn igjen og sjekker grupperingskodene mot Skatteetatens kodeliste, at bilag og saldoer går opp, og at alle henvisninger finnes. `docs/tla.md` viser hvilke deler av standarden fila dekker og hvorfor resten ikke gjelder.
- **Låsing av innsendte år.** `scripts/laas.py <år>` skriver `<år>/laast.json` med SHA-256 av hver fil i året, utgående balanse og hashen av forrige års lås. `--kontroller` oppdager enhver endring i et låst år, en lås som er byttet ut, og et nytt år som ikke åpner med det forrige ble låst med. Kontrollen kjøres av CI på hver push (`laas.yml`) og av `tla_sjekk.py`. `docs/arbeidsflyt.md` beskriver grener (`aar/<år>`), taggen `innsendt/<år>` og hvordan feil i et låst år rettes.
- **Kryptert sikring av låste år, og statusoversikt.** `scripts/sikre.py <år> --til <mappe>` pakker hele det låste året, også bankeksport og bilag som ikke ligger i git, til én fil kryptert med `age`, leser den tilbake og sjekker den mot låsen. `--kontroller` og `--gjenopprett` prøver og henter tilbake en kopi. `scripts/ekorn.py` viser hvert år med hva som er gjort og hva som er neste steg.
- **Lokal app i Rust.** `ekorn-app` viser hvert regnskapsår med steg, neste steg og frister, og låser, kontrollerer og sikrer med knapper. Appen bruker plattformens eget grensesnitt (GTK 4 og libadwaita på Linux), ikke en nettside i et vindu, og sender ingenting ut av maskinen. Logikken ligger i `crates/core`, som skriver de samme filene som `laas.py` og `sikre.py`, og `ekorn` gir det samme i terminalen (`docs/app.md`).
- **Bokføringsmodellen i Rust.** `ekorn sjekk <år>` og knappen «Kontroller regnskapet» kjører transaksjonsloggen gjennom modellen og sammenligner hvert tall med `regnskap.md`, uten Java. `crates/core/src/modell.rs` er samme tilstandsmaskin som `tla/Ekorn.tla`, og `scripts/rust_mot_tla.sh` lar TLC kjøre tilfeldige hendelsesforløp mot begge for å holde dem like. Stemmer året, skriver den også `spesifikasjoner.md` og `saf-t.xml` (1.30 til og med 2026, 1.40 fra 2027), like filene `scripts/tla_sjekk.py` skriver. Et låst år får ikke nye filer.
- **Innsendingsfilene fra appen.** `ekorn innsending <år>` leser `<år>/config.yaml` og skriver årsregnskapet til Brønnøysund (RR-0002) og aksjonærregisteroppgaven (RF-1086) til `<år>/innsending/`, uten Wenche installert og uten å sende noe. Koden er portet fra Wenche (MIT, `LISENSER/`), filene er like dem Wenche 1.19.0 skriver, og aksjonærregisterfilene valideres mot Skatteetatens skjema i `skjema/rf-1086/`. I tillegg til Wenches kontroller avvises org.nummer som ikke er ni siffer og negativt antall aksjer, og et dokument med feil skrives ikke. Selve sendingen gjenstår.
- **Skattemeldingen fra appen.** Skatteberegningen (fritaksmetoden med 3 %-sjablonen, fremført underskudd, 22 % rundet opp), næringsspesifikasjonen (RF-1167), skattemeldingen (RF-1028) og konvolutten er portet fra Wenche og gir de samme dokumentene som Wenche 1.19.0 i 41 tilfeller, gyldige etter Skatteetatens skjema i `skjema/skattemelding/`. `ekorn innsending <år>` viser beregnet skatt mot ført skattekostnad, og skriver filene med `--partsnummer`. Et ja/nei-valg i `skattemelding`-seksjonen som ikke er `true` eller `false` stopper i stedet for å bli tolket.
- **Frister og påminnelser.** `scripts/frister.py` viser hva som står for tur, og `--ics` lager en kalenderfil med årlige frister og varsler.
- **Oppslag i gjeldende lovtekst.** `scripts/lov.py <lov> <paragraf>` henter Lovdatas åpne datasett (gjeldende lover og sentrale forskrifter) til `.lovdata/` og viser paragrafen, med dato for siste endring. Claude skal slå opp teksten i stedet for å sitere fra hukommelsen.
- **Skattemeldingen for inntektsår 2026.** Skatteetaten har nye skjemaer for 2026 (skattemelding v6, næringsspesifikasjon v7). Appen velger skjema etter inntektsåret, og stopper med en melding for et år den ikke har skjemaene for. Skjemaene og kodelistene for 2025 og 2026 ligger i `skjema/skattemelding/`.
- **Koder kontrolleres mot Skatteetatens kodeliste.** En kode i `naeringsspesifikasjon.poster` som ikke finnes i lista for inntektsåret, avvises før noe bygges.
- **Skattemeldingen føres i hele kroner, og balansen må gå opp.** Hver post rundes til hele kroner før summene regnes, så en sum aldri avviker fra postene den består av. En balanse som ikke går opp avvises. Begge deler ble funnet av en test som bygger 400 kanttilfeller og kontrollerer dem mot skjemaene og mot regnestykkene Skatteetaten kontrollerer.
- **Logg over alt som er gjort.** Hver kommando og hver knapp i appen fører en linje i `logg/ekorn.jsonl` med tidspunkt, utfall, meldinger og filene som ble skrevet (med SHA-256). `ekorn logg [<år>]` og Logg-knappen i appen viser den. Loggen inneholder aldri fødselsnummer.
- **Veiviseren.** `ekorn foer <år>` og «Før året» i appen fører året fra bankens CSV, ett spørsmål om gangen. Reglene i den låste modellen avgjør det de kan (med begrunnelse), og eieren svarer på resten. Et svar som ikke kan stemme lagres ikke, et valg uten dekning er sperret med grunnen, og noe utenfor modellen stopper året. Svarene ligger i `<år>/svar.yaml`, og et regnskap som ikke lenger følger av bankeksporten og svarene er et avvik. Appen trenger ikke en språkmodell.
- **Bilag.** `ekorn bilag <år>` viser hvilke dokumenter året trenger, utledet av det som er ført (bokføringsloven §§ 10 og 11, aksjeloven § 5-16), og legger dem ved i `<år>/bilag/` med sjekksum i `<år>/bilag.yaml`. Et bilag som er endret eller borte er et avvik, og låsen advarer om påkrevde bilag som mangler.
- **Protokoll og tallgrunnlag fra appen.** `ekorn protokoll <år>` og `ekorn config <år>` lager `protokoll.md` og `config.yaml` fra det kontrollerte regnskapet. Protokollen dateres ikke fram i tid, og en protokoll som er rettet for hånd skrives ikke over. `config.yaml` kontrolleres mot det innsendingen krever før den skrives, og en config som er rettet for hånd eller er eldre enn grunnlaget stopper innsendingen.
- **Fastsettelsesdatoen i årsregnskapet er møtedatoen.** `ekorn innsending` satte dagens dato. Nå hentes datoen fra protokollen, og det sies fra når protokollen mangler.
- **Gjennomgang.** `ekorn gjennomgang <år>` samler alt en regnskapsfører trenger for å se over året i én fil uten fødselsnummer: eierens svar, det reglene avgjorde, transaksjonene, skatteberegningen, bilagene og kontrollene. Skillen `gjennomgang` lar Claude lese den som en kritisk leser.
- **Skillen `veiviser`.** Claude kan lede eieren gjennom året med `ekorn foer <år> --neste` og `--svar`, uten å svare på eierens vegne.
- **Betaling til det offentlige ført som kostnad merkes.** Skatt, gebyr og mulkt gir ikke alltid fradrag, og Ekorn trekker fra alle driftskostnader. Linja merkes for regnskapsfører.
- **`kjopt_aar` på en eierpost.** Aksjer kjøpt i et år som føres i Ekorn regnes ikke med i åpningsbalansen fra `selskap.yaml`.
- **En konto i minus 31.12 stopper året.** Gjeld til banken er utenfor modellen.
- **`ekorn start`** lager `selskap.yaml` (malen) og `.gitignore` i en ny mappe.
- Nytt CI-løp (`tla.yml`) kjører modellsjekken og testene når modellen endres.

**Overgang:** `regnskap.md` ført med eldre Ekorn har fri tekst i «Klassifisert som». Sjekken kjenner igjen modellens egne begreper, men mottatt utbytte må ha eierandelen i cella (eller en eierpost i `selskap.yaml` med selskapsnavnet i beskrivelsen), og et salg må ha kostprisen.

## [1.4.1]

- **Feltnavn-linten er fjernet.** `tests/check_field_names.py` sjekket at hvert feltnavn i fixturene fantes i Wenches dataklasser. Skjemavalideringen fra 1.4.0 dekker det samme med sti til feltet, og i tillegg typer, valg og påkrevde felt, så linten var dobbelt arbeid.

**Testet mot Wenche ≥ 1.16.0.**

## [1.4.0]

- **Fixturene valideres mot Wenches config-skjema.** Wenche 1.16.0 har `wenche skjema`, et JSON Schema generert fra Wenches datamodell som avviser felt Wenche ikke kjenner, feil type, ugyldige valg og manglende påkrevde felt, med sti til feltet. CI kjører nå `tests/valider_mot_skjema.py` mot hvert fixture i tillegg til `wenche valider-aarsregnskap`, både mot den pinnede og nyeste Wenche. Dermed fanges det at et felt Bodil skriver er døpt om, fjernet eller har fått en annen type i Wenche, før verdien stille forsvinner fra innsendingen.

**Testet mot Wenche ≥ 1.16.0.**

## [1.3.0]

- **Forlenget første regnskapsår er fjernet, og et selskap stiftet i løpet av året får et kort første regnskapsår.** `wenche-config` kunne lage en config for et første regnskapsår på inntil 18 måneder (rskl. § 1-7 andre ledd), og Wenche sendte da én skattemelding for hele perioden. Skattemeldingen skal leveres for hvert kalenderår, så stiftelsesåret fikk ingen skattemelding. Wenche avviser derfor en periode over to kalenderår fra 1.10.0 ([Wenche#193](https://github.com/olefredrik/Wenche/issues/193)). `wenche-config` setter nå `regnskapsstart` til stiftelsesdatoen bare i et kort første regnskapsår som slutter 31.12 samme år, og stopper med en forklaring hvis brukeren ber om et forlenget år. Fixturet `config.foerste-aar.yaml` dekker nå det korte første året.

**Overgang:** har du valgt forlenget første regnskapsår og ennå ikke levert noe, før stiftelsesåret som eget regnskapsår, med eget årsregnskap og egen skattemelding. Har du allerede levert skattemelding for en forlenget periode med Wenche, kontroller med Skatteetaten om stiftelsesåret mangler skattemelding.

**Testet mot Wenche ≥ 1.10.0.**

## [1.2.0]

- **Utbytte fra eierposter under 20 % føres som utbytte fra andre aksjer.** Bodil førte alt mottatt utbytte som `utbytte_fra_datterselskap`, og Wenche sendte det til Brønnøysund som «Inntekt på investering i datterselskap og tilknyttet selskap». Fra en eierpost under 20 % er selskapet verken datterselskap eller tilknyttet selskap. `bokforing` velger nå linje etter eierandelen, og `wenche-config` mapper til `utbytte_fra_andre_aksjer`, som Wenche har fra 1.8.0. Skatten er den samme: utbytte fra andre aksjer får alltid 3 %-sjablonen. Nytt fixture `config.andre-aksjer.yaml` (#30). **Feltet krever Wenche 1.8.0 eller nyere.** Eldre Wenche ignorerer det uten varsel, så utbyttet forsvinner fra resultatet. Hostet Wenche er oppdatert. Kjører du Wenche lokalt, oppgrader med `pipx upgrade wenche`. `wenche-config` sjekker versjonen og stopper hvis den er for gammel.
- **Ubetalte regninger per 31.12 føres som leverandørgjeld.** Bodil førte bare det som hadde gått gjennom bankkontoen, så en regning for regnskapsåret som ble betalt etter årsskiftet, havnet i feil år. `bokforing` spør nå om ubetalte regninger per 31.12 og fører dem som kostnad med `leverandoergjeld` som motpost, og betalingen året etter reduserer gjelden i stedet for å bli en ny kostnad. `selskap.example.yaml` har fått `leverandoergjeld` under `aapningsbalanse`, og `wenche-config` mapper feltet. Nytt fixture `config.leverandoergjeld.yaml` (#31).

**Overgang:** står utbytte fra en eierpost under 20 % som utbytte fra datterselskap i fjorårets `regnskap.md`, flytter `bokforing` fjorårets beløp til «Utbytte fra andre aksjer» i sammenligningstallene. Årsresultatet endres ikke, og ingenting må sendes inn på nytt.

**Testet mot Wenche ≥ 1.8.0.**

## [1.1.0]

- **`folio_import.py --med-id`** legger til kolonnen `folio_id` med Folios transaksjons-id, så et annet system kan skille to like transaksjoner fra en duplikat ved gjentatt import. Uten flagget er CSV-en uendret. Mangler en transaksjon id, stopper skriptet.
- **Nedbetaling av lån fra aksjonær er en egen rad i den låste modellen.** Lånet kunne bare øke, så en nedbetaling ble flagget med svaralternativer som ikke passet. Nå reduserer en bekreftet nedbetaling `laan_fra_aksjonaer` opp til utestående lån, og den er første svaralternativ i «Utbetaling uten avsetning». Har selskapet både avsatt utbytte og lån fra aksjonær, spør Bodil om utbetalingen er utbytte eller nedbetaling i stedet for å la avsetningen dekke den først, siden svaret avgjør hva eieren skattlegges for. Nedbetalinger holdes utenfor `utbytte_utbetalt`. Innbetaling fra eier flagges hvis beskrivelsen tyder på kapitalforhøyelse eller tilleggsinnbetaling (aksjeloven kapittel 10), ellers føres den som lån som før.
- **Salg av eierpost gir nå et regnskap som går opp.** Kostprisen tas ut av balansen, og differansen mot salgssummen føres som gevinst eller tap ved realisasjon av aksjer. `bokforing` holder gevinst og tap utenfor skatteberegningen (fritaksmetoden: gevinst skattefri, tap ikke fradragsberettiget), flagger utenlandske selskaper og ber brukeren oppdatere `eierposter` i `selskap.yaml`. Delsalg tar ut forholdsmessig kostpris. `wenche-config` fører beløpene til `gevinst_ved_realisasjon_av_aksjer` og `tap_ved_realisasjon_av_aksjer`, som Wenche har hatt siden 1.6.0 og holder utenfor skatten på samme måte. I `andre_finansinntekter` ville gevinsten blitt skattlagt fullt (#29).
- **Fullt skattefritt utbytte krever eierandel over 90 %.** Bodil regnet nøyaktig 90 % som fritatt, men unntaket fra 3 %-sjablonen i fritaksmetoden gjelder konsern etter sktl. § 10-4, som krever *mer enn* 90 % av aksjene og stemmene. Ved nøyaktig 90 % førte Bodil derfor skattekostnad 0, mens Wenche (fra 1.6.1) beregner skatt og varsler om at den ikke er ført (#27).
- **`underskudd_til_fremfoering` er nå saldoen ved årets start.** Wenche leser feltet som fremførbart underskudd fra tidligere år og legger selv til årets underskudd, men `wenche-config` hentet «Underskudd til fremføring neste år», altså saldoen 31.12. Årets underskudd ble dermed telt to ganger: et år med 2 896 i kostnader og intet underskudd fra før ga 5 792 i underskudd til fremføring hos Wenche. I et år med overskudd ble det brukte underskuddet trukket fra to ganger. «Skattemessig» i `regnskap.md` har fått linjen «Fremførbart underskudd 01.01», som `wenche-config` nå sender, og `bokforing` fastsetter den hvert år. Mangler linjen (`regnskap.md` ført med eldre Bodil), henter `wenche-config` fjorårets «Underskudd til fremføring neste år» i stedet. Nytt fixture `config.fremfoert-underskudd.yaml`. Feilen kom inn i 0.5.0. **Har du levert skattemelding med Bodil 0.5.0 eller nyere, kontroller underskudd til fremføring** i den innleverte skattemeldingen og send endret skattemelding hvis det er feil (#26).
- **`wenche-config` skriver `utbytte_vedtaksdato`.** Wenche krever datoen fra 1.7.0 når det er utbetalt utbytte, og uten den stoppet aksjonærregisteroppgaven på valideringen. Er utbyttet betalt mot fjorårets avsetning, hentes datoen fra generalforsamlingen i `<år-1>/protokoll.md`. Er det vedtatt og utbetalt i året, spør Bodil brukeren. Bodil stopper hvis begge deler skjer med ulik dato (Wenche har ett datofelt), og hvis protokollen ikke har en faktisk dato. `protokoll` ber nå om den faktiske møtedatoen. CI validerer også aksjonærregisteroppgaven for hvert fixture (`wenche send-aksjonaerregister --dry-run`), og fixturene bruker syntetiske fødselsnumre med gyldige kontrollsifre. XML-filene Wenche skriver ut for oppgaven inneholder fødselsnummer og er lagt i `.gitignore` (#28).
- **Eierposter selskapet har kontroll over føres nå som `aksjer_i_datterselskap`, ikke `andre_aksjer`.** Bodil førte alle eierposter som andre aksjer, og wenche-config brukte 90 % som grense. Men 90 % er skattens grense (fritaksmetoden, konsern etter sktl. § 10-4); regnskapsmessig er et selskap datterselskap ved bestemmende innflytelse, normalt flertallet av stemmene (rskl. § 1-3, asl. § 1-3 andre ledd). Wenche oppgir selskapet som morselskap når `aksjer_i_datterselskap` er over 0, så et heleid holdingselskap ble rapportert som «ikke morselskap». Grensen leses av `eierandel_prosent` (over 50 %), med valgfritt `datterselskap: true|false` per eierpost som overstyring. Nøyaktig 50 % flagges. 90 %-grensen gjelder bare fritaksmetoden (#27). Nytt fixture `config.datterselskap.yaml`.
- **Bankrenter er nå en del av den låste modellen.** Renteinntekt fra banken føres som `andre_finansinntekter` og er fullt skattepliktig (22 %, verken fritaksmetode eller sjablon). Debetrenter på kontoen føres som `rentekostnader`. Renter på lån i banken, til eier eller til Skatteetaten flagges, siden et lån i banken er utenfor modellen. Skatteberegningen i `bokforing` tar med begge, med samme formel som Wenches `beregn_skatt`, og `wenche-config` mapper dem i stedet for å skrive 0.
- **`protokoll` har formulering for overskudd uten utbytte.** Malen dekket bare avsetning, utbytte utdelt i året og underskudd. Nå fastslår den også at et overskudd uten utbytte overføres til annen egenkapital, og ved avsetning hva som skjer med resten av årsresultatet. Utbytte utbetalt mot fjorårets avsetning omtales ikke som et vedtak (#33).
- **`kontakt_epost` ligger i `selskap.yaml`.** Feltet er påkrevd for aksjonærregisteroppgaven, men hadde ingen kilde. `selskap.example.yaml` har det nå, og `wenche-config` spør hvis det mangler (#34). Har du laget `selskap.yaml` før denne versjonen, legg til `kontakt_epost` under `selskap`.
- **Første år i Bodil for et eldre selskap gir riktige sammenligningstall.** Uten fjorårets `regnskap.md` fantes ingen regel for fjorårets resultatregnskap, og et utelatt `foregaaende_aar.resultatregnskap` fikk Wenche til å sende fjorårets resultat som 0. `bokforing` spør nå om fjorårets resultat fra det innsendte årsregnskapet, og `wenche-config` stopper i stedet for å utelate det (#35).
- **Utbytte vedtatt i året må ha dekning i sist godkjente årsregnskap.** Bodil kontrollerte fri egenkapital per 31.12 i inneværende år, så årets resultat kunne dekke et utbytte som ikke hadde dekning da det ble vedtatt (aksjeloven § 8-1). `bokforing` kontrollerer nå mot fjorårets balanse og stopper hvis dekningen mangler, og «stopp» gjelder også kontrollen av årets balanse. Eksempeldataene har fått 15 000 i annen egenkapital ved årets start, og `config.golden.yaml` er oppdatert, så golden-fixturet ikke lenger bygger inn et utbytte uten dekning (#36).
- **`wenche-config` spør etter `formuesverdi_aksjer`.** Skillen sa bare at feltet må fylles inn manuelt, og i en test ble det stående tomt. Wenche godtar et tomt felt uten varsel og regner med 0. Nå spør Claude brukeren og skriver aldri 0 uten bekreftelse.

**Overgang:** har fjoråret, ført med Bodil 1.0.0 eller eldre, en eierpost under `andre_aksjer` som nå er datterselskap, flytter `bokforing` fjorårets beløp til `aksjer_i_datterselskap` i sammenligningstallene, så linjene er sammenlignbare. Summen eiendeler endres ikke, og fjorårets `regnskap.md` og innsendte årsregnskap røres ikke. Debetrenter ble tidligere ført som `andre_driftskostnader` («alle andre utbetalinger») og føres nå som `rentekostnader`. Har fjoråret slike renter, står de derfor på ulike linjer i de to kolonnene. Resultatet er det samme, og ingenting må sendes inn på nytt.

**Testet mot Wenche ≥ 1.7.2.**

## [1.0.0]

Denne versjonen endrer den låste bokføringsmodellen. Les «Overgang» nederst i seksjonen
før du fører et nytt år.

- **Utbytte føres nå i avsetningsåret, ikke i utbetalingsåret.** Bodil bokførte utbytte
  når pengene forlot konto. Det gjorde protokollen umulig å datere ærlig: den skrives
  våren året etter, men skulle «vedta» en utdeling som allerede hadde skjedd, og skillen
  lovet samtidig å være «det lovpålagte bilaget». Bodil følger nå aksjelovens normalsti.
  Styret foreslår utbyttet når regnskapet utarbeides, det står som `avsatt utbytte`
  (kortsiktig gjeld, konto 2800) per 31.12 og reduserer egenkapitalen i det året det
  gjelder, generalforsamlingen vedtar avsetningen når den godkjenner årsregnskapet, og
  utbetalingen året etter gjør bare opp gjelden. Alt Bodil produserer er dermed datert
  når det faktisk skjer.
- **To rader i den låste modellen er byttet ut.** «Penger ut til eier → utbytte» er delt
  i to: en utbetaling opp til utestående avsetning reduserer gjelden og rører ikke
  egenkapitalen, mens alt utover den blir **flagget**. Ny rad for selve avsetningen, som
  er den ene posten i modellen som ikke stammer fra bankeksporten, fordi den er en
  beslutning og ikke en betaling.
- **Penger til eier uten dekkende avsetning gjettes ikke lenger på.** Bodil spør om det
  er et utbytte vedtatt i løpet av året på grunnlag av fjorårets godkjente regnskap, et
  lån til aksjonær, eller en tilbakebetaling av innbetalt kapital. Det første føres som
  før (`utbytte_utbetalt`, reduserer egenkapitalen i utbetalingsåret) mot at brukeren
  bekrefter at det finnes et vedtak datert senest på betalingsdagen. De to andre er
  utenfor modellen og flagges.
- **`protokoll` tilbakedaterer ikke lenger et vedtak.** Er utbyttet allerede utbetalt i
  regnskapsåret, omtaler protokollen utdelingen som et faktum og sier eksplisitt at den
  ikke er bilaget for vedtaket, i stedet for å «vedta» den i ettertid. Skillen lager
  aldri et bilag den ikke kan datere riktig.
- **Dekningskravet gjelder nå avsetningen.** En avsetning er en utdeling etter
  aksjeloven § 8-1 og er allerede trukket fra annen egenkapital, så den kan gjøre fri
  egenkapital negativ helt alene. Sjekken så tidligere bare på utbetalt utbytte.
- **`regnskap.md` har fått en «Utbytte»-seksjon** som skiller inngående avsetning,
  utbetaling mot den, utbytte vedtatt og utbetalt i året, og årets avsetning. Den er
  input til `protokoll`, til `avsatt_utbytte` i `wenche-config`, og til neste års
  bokføring. `avsatt_utbytte` er også ny linje i balansen, og `aapningsbalanse` i
  `selskap.yaml` har fått feltet.
- **`avsatt_utbytte` og `utbytte_utbetalt` er bevisst to felt.** Det første er balansen
  og egenkapitalen i avsetningsåret; det andre er kontantstrømmen og posten i
  aksjonærregisteroppgaven i utbetalingsåret, jf. Wenches egen definisjon. De er ulik
  null samtidig det året fjorårets avsetning betales og et nytt utbytte avsettes, og
  `wenche-config` har et sjekklistepunkt mot forveksling.
- **Nytt fixture `tests/fixtures/config.avsatt-utbytte.yaml`** dekker nettopp den
  kombinasjonen: 10 000 utbetalt mot fjorårets avsetning og 8 000 avsatt for året.
  Avstemmingen viser `avsattEllerForventetUtbytte` 8 000 og ingen utbyttepost for
  utbetalingen, som er oppførselen Wenche 1.5.1 retter. Gaten dekker nå fire fixtures,
  og `config.golden.yaml` beholdes uendret som dekning for utbetalingsstien.
- Sperren mot å gå til 1.0 i `release`-skillen er fjernet. Avviket om rentebærende
  aksjonærlån som gjorde den nødvendig er avklart.

**Overgang:** det første året etter oppgraderingen finnes det ingen inngående avsetning,
så en utbetaling til eier vil bli flagget. Det er tilsiktet. Svar «utbytte vedtatt i
året» hvis utdelingen hadde et gyldig vedtak, så føres den som før. Fra året etter er du
på normalstien. Balansen for tidligere år endres ikke, og ingenting må sendes inn på
nytt.

**Testet mot Wenche ≥ 1.5.1.**

## [0.6.0]

- **Utbetalt utbytte får riktig kode hos Skatteetaten.** Wenche 1.4.0 har fått avklart
  at samleposten «andre negative endringer i egenkapital» ikke skal brukes ved utdeling
  av utbytte, og koder nå utbetalingen som `tilleggsutbytte`: utdeling i løpet av året
  basert på sist godkjente årsregnskap, som er nøyaktig det Bodils modell produserer.
  Golden-fixturet gikk fra `annenNegativEndringIEgenkapital` til `tilleggsutbytte` uten
  at en eneste linje i Bodils output endret seg. Alle som har delt ut utbytte fra et
  Bodil-ført regnskap har sendt inn med den avviste samleposten; det retter seg ved å
  bumpe pinnet Wenche, ingenting annet må gjøres.
- **Selskap stiftet ved tinginnskudd kan nå rapportere det.** Skytes aksjer i et annet
  selskap inn som aksjekapital, som er en vanlig måte å etablere en holdingstruktur på,
  rapporterte egenkapitalavstemmingen hele stiftelsesinnskuddet som kontantinnskudd i
  første regnskapsår. Det nye, valgfrie feltet `tinginnskudd_ved_stiftelse` i
  `selskap.yaml` oppgir tingdelen, og kontantinnskuddet blir resten. Feltet kan ikke
  utledes fra bankeksporten, siden et tinginnskudd aldri går gjennom bankkontoen, så
  `wenche-config` fører det opp i sjekklisten over manuelle poster. Det gjelder bare
  første regnskapsår; senere år ignorerer Wenche det med en advarsel.
- **Gaten dekker nå tre former** Bodil kan produsere: nytt fixture
  `tests/fixtures/config.tinginnskudd.yaml` for et delt stiftelsesinnskudd (25 000 som
  aksjer, 5 000 som penger), som tvinger både `tinginnskudd` og `kontantinnskudd` ut i
  avstemmingen.
- Pinnet Wenche bumpet fra 1.3.1 til 1.5.1. Ingen feltnavn Bodil bruker er fjernet eller
  døpt om. Wenche 1.5.0 la til `avsatt_utbytte` for utbytte som avsettes i regnskapet og
  utbetales året etter; Bodil bruker det ikke i denne versjonen, siden den låste modellen
  fører utbytte når pengene forlater konto.

**Testet mot Wenche ≥ 1.5.1.**

## [0.5.0]

- **Skattekostnad er nå en del av den låste modellen.** Bodil regnet årsresultatet
  som utbytte minus driftskostnader, altså implisitt skattekostnad 0. Det stemmer
  for et hvilende år, men et år med mottatt utbytte og eierandel under 90 % har en
  reell skattepliktig inntekt gjennom 3 %-sjablonen i fritaksmetoden (sktl. § 2-38
  sjette ledd), og regnskapsloven § 6-1 krever skattekostnaden som egen linje før
  årsresultatet. Årsresultatet ble dermed rapportert for høyt, og Wenche varslet
  «skatten er beregnet, men ikke ført». `bokforing` regner nå skatten etter samme
  regel som Wenche (skattepliktig del av utbyttet minus driftskostnader, minus
  fremført underskudd, ganget med 22 %), og fører `betalbar_skatt` som motpost i
  balansen. Golden-fixturet gikk fra ført 0 mot beregnet 55 kr til avvik 0.
- **Betaling av skatt har fått sin egen rad i modellen.** Uten den ville
  innbetalingen til Skatteetaten året etter blitt klassifisert som driftskostnad og
  dermed kostnadsført to ganger. Den reduserer nå betalbar skatt.
- **`regnskap.md` har en ny «Skattemessig»-seksjon** med skattepliktig inntekt,
  anvendt fremført underskudd og underskudd til fremføring neste år. Den er input
  til neste års bokføring og til `underskudd_til_fremfoering` i `wenche-config`,
  som tidligere måtte hentes manuelt fra RF-1028 hvert år.
- **`selskap.stiftelsesdato` tas nå med når den er kjent.** Uten den oppgir
  aksjonærregisteroppgaven 1. januar som stiftelsestidspunkt for de nyutstedte
  aksjene. Feltet er lagt til i `selskap.example.yaml` (hentes fra Enhetsregisteret).
- **Forlenget første regnskapsår støttes** via `regnskapsstart` og `regnskapsslutt`
  i `wenche-config`. Et selskap stiftet sent på året kan la første regnskapsår løpe
  i inntil 18 måneder (rskl. § 1-7 andre ledd); Bodil oppgav tidligere hele
  kalenderåret uansett.
- **Kompatibilitetsgaten dekker nå begge formene** Bodil kan produsere: nytt fixture
  `tests/fixtures/config.foerste-aar.yaml` for det forlengede første regnskapsåret,
  og både validering og feltnavn-lint kjører over alle fixtures i `tests/fixtures/`
  i stedet for bare golden-fixturet.
- Pinnet Wenche bumpet fra 0.31.2 til 1.3.1. Ingen feltnavn Bodil bruker er fjernet
  eller døpt om i 1.x; hele endringen over handler om felt Bodil ikke utnyttet.

**Testet mot Wenche ≥ 1.3.1.**

## [0.4.2]

- CI-workflowene (`docs.yml`, `wenche-kompatibilitet.yml`) kjører nå kun i
  Bodils eget repo (`if: github.repository == 'olefredrik/Bodil'`). Template-
  kopier som har hentet inn `.github/` får dem dermed hoppet over i stedet for å
  feile med e-postvarsel ved hver push.
- Oppdateringsoppskriften (`docs/oppdatere.md`) henter ikke lenger inn `.github`,
  og forklarer hvorfor Bodils CI ikke hører hjemme i en regnskapskopi (+ hvordan
  rydde hvis den allerede er hentet inn). Eksempelversjonen er oppdatert.

**Testet mot Wenche ≥ 0.31.2.**

## [0.4.1]

- Tydeligere veiledning for Folio-integrasjonen: `folio-import`-skillen og docs
  forklarer nå steg for steg hvordan API-nøkkelen lages (Lesetilgang på
  app.folio.no/til/api-tilgang) og legges i en `.env`-fil, og feilmeldingen ved
  manglende nøkkel er gjort handlingsrettet.
- Språk: «lese-only» erstattet med «kun lesing» i skill, skript og docs.

**Testet mot Wenche ≥ 0.31.2.**

## [0.4.0]

- Hostet Wenche ([wenche.cloud](https://wenche.cloud)) er nå den anbefalte
  innsendingsveien i dokumentasjon og skills: brukeren laster opp `config.yaml`
  via **Tall → Hent tall fra Bodil**, uten å installere noe. Self-hosted lokalt
  er fortsatt et likeverdig alternativ.
- `wenche-config` krever ikke lenger at Wenche er installert. Lokal validering
  (`wenche valider-aarsregnskap`) kjøres hvis kommandoen finnes, ellers skjer
  valideringen ved opplasting på wenche.cloud. Senker terskelen for web-brukere.
- Personvern-note: `config.yaml` inneholder fødselsnummer, som forlater maskinen
  ved opplasting til wenche.cloud (behandles kun i økten, ikke lagret).
- Release-badgen i README er nå statisk (`badge/release-vX.Y.Z`) i stedet for
  `github/v/release`, som intermitterende feilet med «Unable to select next
  GitHub token from pool» fra shields.io.
- Forenklet release-prosess: versjon og badge navngis nå i selve feature-PR-ene
  (entry under `## [X.Y.Z]`), så `/release` er bare en tag + GitHub Release,
  ingen egen versjons-bump-PR.

**Testet mot Wenche ≥ 0.31.2.**

## [0.3.0]

- Verifisert kompatibilitet med Wenche 0.31.2 og bumpet pinnet versjon fra 0.24.0.
  Feltnavnene i `config.yaml` og kommandoen `wenche valider-aarsregnskap` er
  uendret i 0.31.2; golden-fixturet validerer fortsatt grønt, så ingen
  skill-endring var nødvendig.
- Ny valgfri skill `folio-import`: henter et regnskapsårs transaksjoner fra
  Folio (api.folio.no/v2, lese-only) og skriver `<år>/bankeksport.csv`. Erstatter
  kun det manuelle CSV-nedlastingssteget; alt nedstrøms er uendret. Kun stdlib,
  kun GET-kall, aldri `/payments`, API-nøkkel fra `.env`.
- `scripts/sync-from-bodil`: synker verktøy-allowlisten (ikke data) til en privat
  kopi av malen, pinnet til en Bodil-tag, med en deny-list som nekter å røre
  `selskap.yaml`, `*/config.yaml`, `*/bankeksport.csv` og `*/bilag/`.
- Folio-importørens rene logikk dekkes av `tests/test_folio_import.py`, som kjører
  i CI-gaten sammen med Wenche-valideringen og feltnavn-linten.
- Kompatibilitets-gaten kjører nå også på push til main, så Actions-badgen i
  README reflekterer mains faktiske Wenche-kompatibilitet.
- README: badges (release, lisens, status, CI, Claude Code) og tydeliggjort at
  Bodil forutsetter tilgang til Claude (den eneste kostnaden; verktøyene er gratis).

**Testet mot Wenche ≥ 0.31.2.**

## [0.2.0]

- `/release` automatiserer nå tagging og release notes: henter noten fra
  CHANGELOG og kjører tag + GitHub Release etter én bekreftelse.
- CI feiler nå hvis `WENCHE_PINNET` ikke matcher «Testet mot Wenche ≥ …» i
  CHANGELOG, så de to kan ikke drifte fra hverandre.
- CLAUDE.md-regel: hver oppførselsendrende PR oppdaterer `[Ikke utgitt]`.
- Den ukentlige kjøringen mot nyeste Wenche oppretter nå en GitHub-issue ved
  brudd (med duplikat-vern), i stedet for bare en passiv annotering.

**Testet mot Wenche ≥ 0.24.0.**

## [0.1.0]

Første versjonerte utgave.

- Tre skills for bokføring, protokoll og Wenche-config for passive holdingselskaper.
- Automatisk kompatibilitetstest mot Wenche: golden-fixture valideres med
  `wenche valider-aarsregnskap`, og en feltnavn-lint sjekker at Bodils feltnavn
  finnes i Wenches datamodell. Kjører som PR-gate (pinnet) og ukentlig (nyeste).
- Rettet feltnavn i wenche-config: `eierandel_datterselskap` →
  `eierandel_for_fritaksmetoden` (Wenche leste aldri det gamle navnet, så
  eierandel under 90 % ble feilaktig behandlet som fullt skattefritt utbytte).

**Testet mot Wenche ≥ 0.24.0.**

[2.0.0]: https://github.com/mmichelli/Ekorn/compare/v1.7.0...v2.0.0
[1.7.0]: https://github.com/mmichelli/Ekorn/compare/v1.6.1...v1.7.0
[1.6.1]: https://github.com/mmichelli/Ekorn/compare/v1.6.0...v1.6.1
[1.6.0]: https://github.com/mmichelli/Ekorn/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/mmichelli/Ekorn/releases/tag/v1.5.0
[1.4.1]: https://github.com/olefredrik/Bodil/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/olefredrik/Bodil/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/olefredrik/Bodil/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/olefredrik/Bodil/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/olefredrik/Bodil/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/olefredrik/Bodil/compare/v0.6.0...v1.0.0
[0.6.0]: https://github.com/olefredrik/Bodil/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/olefredrik/Bodil/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/olefredrik/Bodil/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/olefredrik/Bodil/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/olefredrik/Bodil/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/olefredrik/Bodil/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/olefredrik/Bodil/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/olefredrik/Bodil/releases/tag/v0.1.0
