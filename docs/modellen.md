# Den låste modellen

Ekorn fører etter en bevisst minimal, låst bokføringsmodell. Den dekker det et passivt holdingselskap faktisk har, og ingenting mer. Det er det som gjør at en bankeksport kan bli et korrekt regnskap nesten mekanisk.

## Hver transaksjon

| Hendelse i bankeksporten | Bokføres som |
|---|---|
| Penger inn fra eier | Lån fra aksjonær (gjeld), når teksten sier lån og navngir eieren, eller eieren bekrefter at det er et lån. Tyder beskrivelsen på en kapitalforhøyelse eller tilleggsinnbetaling, spør Ekorn |
| Aksjeinnskudd ved en kapitalforhøyelse med nye aksjer, betalt inn på kontoen | Aksjekapital og overkurs, delt som forhøyelsen i `selskap.yaml`. Bare når den er registrert i Foretaksregisteret i året |
| Utbytte mottatt fra en eierpost | Finansinntekt: utbytte fra datterselskap ved eierandel 20 % eller mer, ellers utbytte fra andre aksjer. Hvert utbytte følger eierandelen i selskapet det kom fra: over 90 % er det helt fritatt for skatt, ellers er 3 % skattepliktig (sktl. § 2-38 sjette ledd), også når året har begge slag |
| Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12 (ikke en banktransaksjon) | Finansinntekt i vedtaksåret, med kortsiktige fordringer som motpost |
| Penger inn fra en eierpost, bekreftet som betaling av utbytte selskapet hadde til gode | Reduserer kortsiktige fordringer, ikke en ny inntekt |
| Penger ut til eier, opp til utestående avsatt utbytte | Reduserer avsatt utbytte (gjeld), ikke egenkapital. Flagges hvis selskapet også har lån fra aksjonær |
| Penger ut til eier, bekreftet som nedbetaling, opp til utestående lån fra aksjonær | Reduserer lån fra aksjonær (gjeld), ikke egenkapital |
| Penger ut til eier, bekreftet som tilbakebetaling av innbetalt overkurs | Reduserer overkursen, ikke resultatet og ikke opptjent egenkapital. Bare når generalforsamlingen vedtok tilbakebetalingen i året og vedtaket står i `selskap.yaml` |
| Penger ut til eier utover det | Flagges: nedbetaling av lån fra aksjonær, utbytte vedtatt i året, lån til aksjonær, tilbakebetaling av innbetalt overkurs, eller annen tilbakebetaling av kapital |
| Utbytte vedtatt av generalforsamlingen i året, og ikke betalt per 31.12 (ikke en banktransaksjon) | Avsatt utbytte (kortsiktig gjeld), reduserer egenkapitalen i året det ble vedtatt. Krever dekning i balansen i sist godkjente årsregnskap (aksjeloven § 8-1), og betalingsdagen kan ikke være senere enn seks måneder etter vedtaket (§ 8-3). Protokollen er påkrevd bilag. Betalingen året etter gjør opp gjelden. Er det gjort om til et lån, er flere slike utbytter ubetalt, eller bygger det på en mellombalanse (§ 8-2 a), er det utenfor modellen: flagg og stopp |
| Renteinntekt fra banken | Andre finansinntekter (fullt skattepliktig) |
| Renter belastet av banken på kontoen (debetrenter) | Rentekostnader |
| Penger inn fra et annet selskap, bekreftet som lån | Andre langsiktige lån (gjeld) |
| Penger ut til långiveren, bekreftet som nedbetaling, opp til utestående lån fra selskap | Reduserer andre langsiktige lån (gjeld), ikke egenkapital |
| Renter på lån fra selskap, betalt fra kontoen | Rentekostnader. Er långiveren i samme konsern som selskapet (et datterselskap, eller `samme_konsern: true` i `selskap.yaml`), er det rentekostnad til foretak i samme konsern (rskl. § 6-1) |
| Renter långiveren har lagt til lånet (ikke en banktransaksjon) | Rentekostnader, eller rentekostnad til foretak i samme konsern når långiveren er i konsernet, med andre langsiktige lån som motpost |
| Penger ut til et annet selskap, bekreftet som lån | Fordring: lån til foretak i samme konsern, lån til tilknyttet selskap eller andre langsiktige fordringer, etter forholdet til låntakeren |
| Penger inn fra låntakeren, bekreftet som nedbetaling, opp til utestående lån | Reduserer fordringen, ikke en inntekt |
| Renter på lån selskapet har gitt, betalt inn på kontoen | Finansinntekt: renteinntekt fra foretak i samme konsern fra et datterselskap, ellers andre finansinntekter |
| Renter selskapet har lagt til lånet det har gitt (ikke en banktransaksjon) | Finansinntekt, med fordringen som motpost |
| Penger inn fra banken, som eieren bekrefter er utbetalingen av et nedbetalingslån | Gjeld til kredittinstitusjoner (langsiktig gjeld). Låneavtalen med nedbetalingsplanen er påkrevd bilag. Et lån som skal betales tilbake i sin helhet innen ett år, en kassekreditt og et byggelån er utenfor modellen |
| Penger ut til banken, bekreftet som betaling på lånet i banken (terminbeløp, ekstra avdrag eller innfrielse) | Avdrag, renter og gebyrer i ett beløp. Føres på en mellomregningskonto og fordeles ved årets slutt (raden under). Bare når selskapet har lån i banken |
| Renter og gebyrer banken har belastet lånet i året, fra årsoppgaven (ikke en banktransaksjon) | Rentekostnader. Resten av det som er betalt på lånet, er avdrag og reduserer gjeld til kredittinstitusjoner. Er det belastet mer enn det er betalt, øker lånet. Restgjelden 31.12 skal stemme med årsoppgaven, som er påkrevd bilag. Uten fordelingen kan året ikke avsluttes |
| Renter som er påløpt og ikke forfalt 31.12 på lånet i banken, fra årsoppgaven (ikke en banktransaksjon) | Rentekostnader i året de er påløpt (rskl. § 4-1, sktl. § 14-2), med påløpte renter (kortsiktig gjeld) som motpost. Det som sto påløpt 01.01, går ut samtidig |
| Renter Skatteetaten har lagt på skatten: rentetillegg på restskatt som ikke er betalt innen 31. mai, eller renter fordi skatten er økt ved en endring. Eieren bekrefter det mot skatteoppgjøret | Rentekostnader i regnskapet, på egen konto, uten fradrag i skattepliktig inntekt: permanent forskjell i skattemeldingen (skatteloven § 6-40 femte ledd bokstav b og c). Er betalingen større enn betalbar skatt i balansen, gjør skatten opp gjelden, og resten er rentene. Skatteoppgjøret er påkrevd bilag |
| Forsinkelsesrenter til Skatteetaten fordi skatten ble betalt etter forfall. Eieren bekrefter det mot kravet fra Skatteetaten | Rentekostnader, med fradrag som andre renter av gjeld (skatteloven § 6-40 første ledd: forsinkelsesrenter er ikke blant unntakene i femte ledd). Er de betalt sammen med skatten, oppgir eieren hvor mye de er: skatten gjør opp gjelden, forsinkelsesrentene er rentekostnad, og det som er igjen, er renter Skatteetaten har lagt på skatten. Kravet fra Skatteetaten er påkrevd bilag |
| Renter til eier | Flagges: hvilket lån, og om renten er fradragsberettiget. Renter på lånet i banken er en del av betalingen på lånet |
| Alle andre utbetalinger | Driftskostnad (typisk bankgebyrer) |
| Utbetaling eieren bekrefter ikke gir fradrag i skatten (tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bot, gave) | Driftskostnad i regnskapet, på egen konto, uten fradrag i skattepliktig inntekt: permanent forskjell i skattemeldingen. Fradrag gis for kostnader som er pådratt for å skaffe skattepliktig inntekt (sktl. § 6-1). Ekorn avgjør ikke om en betaling gir fradrag: er eieren i tvil, spør regnskapsfører. Renter på skatt har sin egen rad |
| Kjøp av eierpost | Finansielle anleggsmidler til kostpris (fra `selskap.yaml`): aksjer i datterselskap, investeringer i tilknyttet selskap eller andre aksjer |
| En eierpost som har krysset grensen for datterselskap (kontroll, normalt over 50 % av stemmene) eller tilknyttet selskap (20 %), ved kjøp eller salg | Flagg og stopp. Aksjene skal til en annen linje i balansen, og den flyttingen er utenfor modellen. Etter et delsalg av et datterselskap eller tilknyttet selskap: spør om selskapet fortsatt er det 31.12 |
| Kjøp av andeler i et fond, eller penger flyttet til en konto hos en megler (for eksempel Nordnet) | Flagg og stopp, til fila med bevegelsene hos megleren eller forvalteren er lagt ved (raden under). Pengene hos megleren er en konto til. For andre fond enn norske aksjefond gjelder fritaksmetoden bare aksjeandelen (skatteloven § 10-20), og de er utenfor modellen |
| Børsnoterte aksjer i selskaper i Norge og andre EØS-land, og andeler i norske aksjefond, på en konto hos en megler | Modellen har reglene (`docs/modellen.md`, «Børsnoterte aksjer»): pengene hos megleren er innskudd, aksjene står til den laveste av kostpris og markedsverdi (rskl. § 5-2, og § 5-8 andre ledd for små foretak), og nedskrivning og reversering endrer ikke skattepliktig inntekt. Føres med veiviseren fra fila med bevegelsene hos megleren (`<år>/megler.csv`, `docs/megler.md`), som holder orden på beholdningen. Fører Claude selv og møter en konto hos megler: flagg og stopp, og be eieren føre året med veiviseren. Oversikten fra megleren over årets transaksjoner og oppgaven over innskudd og beholdning 31.12 er påkrevde bilag. Andeler i norske aksjefond føres som aksjene når eieren bekrefter at aksjeandelen i fondet har vært over 80 % ved inngangen til hvert år selskapet har eid dem (skatteloven § 10-20): gevinst og tap følger fritaksmetoden, og en utdeling er utbytte. Aksjer i selskaper som hører hjemme i et annet EØS-land som ikke er lavskatteland, føres som de norske (skatteloven § 2-38 annet ledd a): eieren bekrefter landet for hvert verdipapir. Andre fond, verdipapirer utenfor EØS og i lavskatteland, depotbevis, valutakonto og kreditt hos megleren, og splitt, emisjon og annet som endrer antall aksjer uten kjøp eller salg, er utenfor modellen: flagg og stopp. I innsendingen står aksjene som markedsbaserte aksjer blant omløpsmidlene og innskuddet hos megleren sammen med bankinnskuddene, nedskrivning og reversering er permanente forskjeller i skattemeldingen, og markedsverdien 31.12 teller i formuen bak aksjene (skatteloven § 4-12) |
| Kildeskatt trukket i utlandet på utbytte fra en aksje hos megleren | Skattekostnad, ut av innskuddet hos megleren. Utbyttet står med hele beløpet, og 3 % regnes av det. Kildeskatten gir verken fradrag i inntekten eller i norsk skatt (skatteloven § 16-20 første ledd), og er aldri større enn årets utbytte. Tilbakebetaling av for mye trukket kildeskatt er utenfor modellen: flagg og spør |
| Salg av eierpost | Kostprisen ut av balansen, differansen mot salgssummen er gevinst eller tap ved realisasjon av aksjer. Utbetalingen når et selskap er oppløst, er også oppgjør for aksjene og ikke utbytte (skatteloven § 10-37) |
| Salg av eierpost der hele eller en del av salgssummen ikke er betalt per 31.12 | Salget føres i salgsåret, med gevinst eller tap mot hele salgssummen, og det kjøperen skylder som kortsiktige fordringer |
| Penger inn fra kjøperen, bekreftet som betaling av salgssum selskapet hadde til gode | Reduserer kortsiktige fordringer, ikke en ny gevinst |
| Aksjer i et annet selskap som har falt i verdi, når fallet ikke ventes å gå over (ikke en banktransaksjon) | Nedskrivning av finansielle eiendeler (finanskostnad), ned til virkelig verdi, mot linjen aksjene står på. Endrer ikke skattepliktig inntekt. Se «Nedskrivning av aksjer» under |
| Aksjer som er skrevet ned, og der grunnen til nedskrivningen er borte (ikke en banktransaksjon) | Reversering av nedskrivning av finansielle eiendeler (finansinntekt), høyst opp til kostprisen. Ikke skattepliktig inntekt |
| Salg av aksjer som er skrevet ned | Nedskrivningen på aksjene som selges, går ut ved salget, som reversering av nedskrivning: samme del av nedskrivningen som av kostprisen, og alt når resten selges. Gevinst eller tap regnes mot kostprisen, så summen er den samme som mot det aksjene sto til. Ingen av delene virker på skatten. Kan det ikke avgjøres om aksjene som selges, er de som er skrevet ned: flagg og stopp |
| Betaling av skatt til Skatteetaten | Reduserer betalbar skatt (gjeld), ikke en kostnad |
| Forskuddsskatt til Skatteetaten som er større enn betalbar skatt i balansen. Eieren bekrefter at det er forskuddsskatt | Betalbar skatt gjøres opp, og resten er skatt til gode (kortsiktig fordring), ikke en kostnad. Forskuddsskatten settes lik skatten ved forrige skattefastsetting, og betales 15. februar og 15. april året etter inntektsåret (skattebetalingsloven §§ 6-5 og 10-20) |
| Penger tilbake fra Skatteetaten når selskapet har skatt til gode. Eieren oppgir rentene slik skatteoppgjøret viser dem | Reduserer skatt til gode. Rentene er andre finansinntekter, på egen konto, og ikke skattepliktig inntekt: permanent forskjell i skattemeldingen (skatteloven § 5-60). Det som kommer tilbake uten rentene, skal være det selskapet har til gode. Er det noe annet, har Skatteetaten fastsatt en annen skatt enn regnskapet har: se raden om skatt fastsatt til et annet beløp. Skatteoppgjøret er påkrevd bilag |
| Skatt til gode som ikke kommer tilbake, fordi beløpet er under 100 kr eller skatten ble fastsatt høyere enn avsatt (skatteoppgjøret, ikke en banktransaksjon) | Går fra skatt til gode til skattekostnaden, uten å endre skattepliktig inntekt (skattebetalingsforskriften § 10-4-1 og regnskapsloven § 4-2 andre ledd). Bare når det var avsatt skatt. Blir skatten fastsatt høyere, skal den være mindre enn 100 kr fra det selskapet har betalt. Skatteoppgjøret er påkrevd bilag |
| Skatt til gode 31.12 ellers | Flagg og stopp. Skatt til gode som ikke er kommet tilbake i året, er utenfor modellen |
| Skatten for fjoråret fastsatt til et annet beløp enn det som var avsatt (skatteoppgjøret). Eieren oppgir skatten slik skatteoppgjøret viser den | Forskjellen er for lite eller for mye avsatt skatt, og føres mot skattekostnaden i året skatteoppgjøret kommer (regnskapsloven § 4-2 andre ledd), uten å endre skattepliktig inntekt. Fastsatt høyere: betalingen gjør opp betalbar skatt, og det som manglet, er skattekostnad. Har selskapet skatt til gode, går det som manglet, først fra skatt til gode til skattekostnaden: da kommer mindre tilbake, eller selskapet betaler det som er igjen. Fastsatt lavere: det som kommer tilbake, og det som står igjen i balansen og ikke skal betales, går ut mot skattekostnaden, som kan bli negativ. Bare når det var avsatt skatt, og den fastsatte skatten er over 0; ellers flagg og stopp. Skatteoppgjøret er påkrevd bilag |
| Betalbar skatt for fjoråret som ikke kreves inn (skatteoppgjøret viser under 100 kr, ikke en banktransaksjon) | Reduserer betalbar skatt mot årets skattekostnad, som kan bli negativ (skattebetalingsforskriften § 10-4-1). Bare når det som er igjen å betale etter forskuddsskatten, er under 100 kr; ellers flagg og spør. Ble skatten fastsatt lavere enn avsatt, går den forskjellen ut først. Skatteoppgjøret er påkrevd bilag |
| Regning for regnskapsåret som er ubetalt per 31.12 (ikke en banktransaksjon) | Driftskostnad i året, med leverandørgjeld som motpost. Betalingen året etter reduserer leverandørgjelden og er ikke en ny kostnad. Blir betalingen større enn det som sto ubetalt, og eieren bekrefter at det er samme regning, er resten en kostnad i betalingsåret |
| Utsatt skattefordel av underskudd til fremføring, som sto i balansen 01.01 (ikke en banktransaksjon) | Eieren velger ved årets slutt: la den følge underskuddet (22 % av underskuddet til fremføring neste år, rundet ned til hele kroner), la den stå uendret, eller føre den ut av balansen. Endringen er skattekostnad, som kan bli negativ, med utsatt skattefordel som motpost. Den rører verken skattepliktig inntekt eller betalbar skatt. Utsatt skattefordel er aldri større enn 22 % av underskuddet til fremføring neste år. Ekorn balansefører ikke en skattefordel selskapet ikke hadde fra før |
| Utsatt skatt (gjeld), og utsatt skattefordel av andre forskjeller enn underskudd til fremføring | Flagg og stopp. Utenfor modellen |

Ingen andre kontoer, ingen inntekter utover utbytte fra eierposter, renter fra banken, på lån selskapet har gitt og på skatt som er betalt tilbake, og gevinst ved salg av aksjer. Resultatet blir normalt et lite underskudd lik driftskostnadene og rentekostnadene minus bankrentene, med mindre det er mottatt utbytte.

## Datterselskap eller andre aksjer

Eierpostene står til kostpris, men på én av tre linjer i balansen. Skillet er **kontroll**: et selskap er datterselskap når holdingselskapet har bestemmende innflytelse over det, og det har det alltid med flertallet av stemmene eller rett til å velge eller avsette flertallet av styret (regnskapsloven § 1-3, aksjeloven § 1-3 andre ledd). Ekorn leser det av `eierandel_prosent` i `selskap.yaml`: over 50 % er datterselskap, 20 % eller mer er tilknyttet selskap (betydelig innflytelse, regnskapsloven § 1-4), og resten er andre aksjer. Avviker stemmene fra eierandelen, eller følger kontrollen av en avtale, setter du `datterselskap: true` eller `false` på eierposten. Ved nøyaktig 50 % flagger Ekorn og spør.

Krysser en eierpost en av grensene, ved kjøp eller salg, skal aksjene flyttes til en annen linje. Den flyttingen fører ikke Ekorn. Etter et delsalg av et datterselskap eller et tilknyttet selskap spør veiviseren om selskapet fortsatt er det 31.12, og «nei» stopper året. Året etter, når eierandelen er rettet i `selskap.yaml`, holder Ekorn linjene der mot linjene i regnskapet: står eierposten på en annen linje enn aksjene gjør, stopper året med tallene for hver linje.

Linjen er ikke bare kosmetikk. Årsregnskapet oppgir selskapet som morselskap i årsregnskapet når det har aksjer i datterselskap, så et heleid datterselskap ført som andre aksjer gir feil opplysning. Små foretak trenger likevel ikke konsernregnskap (regnskapsloven § 3-2), så datterselskapet står fortsatt bare til kostpris.

90 %-grensen hører til skatten, ikke balansen: den avgjør om utbytte er fullt skattefritt (se «Skatt» under).

Utbyttet følger en egen grense på 20 %. Fra en eierpost på 20 % eller mer (datterselskap eller tilknyttet selskap) føres det som utbytte fra datterselskap, og under 20 % som utbytte fra andre aksjer. Årsregnskapet viser de to på hver sin linje, og skatten er den samme: fritaksmetoden med 3 %-sjablon, unntatt utbytte fra et datterselskap selskapet eier mer enn 90 % av.

## Utbytte

Utbytte er den ene posten som ikke kommer fra bankeksporten, fordi den er en beslutning og ikke en betaling. Ekorn følger aksjelovens normalsti: styret foreslår utbyttet når regnskapet utarbeides, det står som **avsatt utbytte** (kortsiktig gjeld) per 31.12 og reduserer egenkapitalen i **det året det gjelder**. Generalforsamlingen vedtar avsetningen når den godkjenner årsregnskapet, og utbetalingen året etter gjør bare opp gjelden.

Det gjør protokollen til et ekte bilag: den vedtar noe som ennå ikke er utbetalt, og alt er datert når det faktisk skjer. Den gamle modellen, der utbyttet ble bokført når pengene forlot konto, tvang protokollen til å «vedta» en utdeling som hadde skjedd et år tidligere.

Datoen for generalforsamlingen i protokollen brukes igjen året etter. Da går det avsatte utbyttet i aksjonærregisteroppgaven med vedtaksdatoen, enten det er betalt eller ikke, og `ekorn config` henter den fra fjorårets `protokoll.md`. Skriv derfor den faktiske møtedatoen i protokollen.

Går det likevel penger til eier uten en avsetning å dekke dem med, gjetter ikke Ekorn. Den spør om det er en nedbetaling av lån fra aksjonær, et utbytte vedtatt i løpet av året på grunnlag av fjorårets godkjente regnskap (da kreves et bilag datert senest på betalingsdagen, og Ekorn lager det ikke i ettertid), et lån til aksjonær, en tilbakebetaling av innbetalt overkurs (se «Overkurs»), eller en annen tilbakebetaling av innbetalt kapital.

### Flere utbytter, og utbytte som ikke er betalt

Aksjonærregisteroppgaven skal ha et utbytte det året generalforsamlingen vedtok det, også når det ikke er betalt. `ekorn config` samler derfor alle vedtakene i året: styrets forslag for fjoråret, med datoen fra fjorårets `protokoll.md`, og det som ble vedtatt i løpet av året, med datoene fra veiviseren. Hvert vedtak står for seg i oppgaven med sin dato og sitt beløp, delt på aksjonærene etter antall aksjer (aksjeloven § 4-1).

Det første året i Ekorn finnes ingen `protokoll.md` fra året før. Skyldte selskapet utbytte 01.01, spør veiviseren når det ble vedtatt. Ble det vedtatt før året, hører det til en tidligere oppgave.

Styrets forslag for i fjor er det ordinære utbyttet, og det står alt avsatt. Derfor godtar ikke Ekorn et ordinært utbytte som nytt når det finnes et forslag, og heller ikke et nytt utbytte med samme dato som det avsatte. Gjelder én betaling både det avsatte og et nytt utbytte, deles den. En betaling føres mot det avsatte uten spørsmål bare når beløpet er hele resten, et helt vedtak eller nøyaktig én eiers del. Ellers spør veiviseren.

Et utbytte som ble vedtatt i året og ikke var betalt 31.12, står ikke i bankeksporten. Veiviseren spør om det til slutt. Det føres som avsatt utbytte, og betalingen året etter gjør opp gjelden.

### Utbytte selskapet har til gode

Et utbytte er inntekt det året generalforsamlingen i selskapet som deler ut, vedtok det (skatteloven § 14-2 og regnskapsloven § 4-1), også når pengene kommer året etter. Veiviseren spør derfor til slutt om et selskap dere eier aksjer i, vedtok et utbytte i året som ikke var kommet inn 31.12. Svarer du ja, føres utbyttet som inntekt i året og som «Kortsiktige fordringer» i balansen, med samme linje og samme skatt som et utbytte som er betalt. Protokollen fra den generalforsamlingen er påkrevd bilag.

Året etter spør Ekorn om en innbetaling fra selskapet er den betalingen eller et nytt utbytte. Betalingen reduserer fordringen og er ikke en ny inntekt. `regnskap.md` viser bevegelsen under «Fordringer».

Var det første året i Ekorn et år der selskapet alt hadde et utbytte til gode 01.01, står beløpet som `utbytte_til_gode` under `aapningsbalanse` i `selskap.yaml`.

Dette stopper Ekorn: en innbetaling som er større enn det selskapet har til gode, og et utbytte til gode fra et selskap dere eier over 90 % av i et år der aksjer i et datterselskap er solgt. Blir et utbytte til gode aldri betalt, er det et tap på fordringen, og det fører ikke Ekorn. Et utbytte til gode på aksjer som står hos megleren, fører Ekorn heller ikke.

### Salgssum selskapet har til gode

Aksjer er solgt det året de går over til kjøperen (skatteloven § 9-2), også når kjøperen betaler senere. Ekorn fører derfor salget i salgsåret: kostprisen går ut av balansen, gevinsten eller tapet regnes mot hele salgssummen, og det kjøperen skylder 31.12, står som «Kortsiktige fordringer». Gevinsten er skattefri etter fritaksmetoden, som ved et salg der alt er betalt.

- **En del er betalt i året:** på linjen i bankeksporten der oppgjøret kom, velger du salg av aksjer og oppgir det kjøperen skyldte etter betalingen.
- **Ingenting er betalt i året:** salget står ikke i bankeksporten. Veiviseren spør om det til slutt, og du oppgir selskapet, kostprisen og salgssummen. Salgsavtalen er påkrevd bilag.

Står det en salgssum til gode 31.12, spør Ekorn hvem kjøperen er og når pengene skal komme. Året etter spør Ekorn om en innbetaling er betalingen fra kjøperen. Den reduserer fordringen og er ikke en ny gevinst. `regnskap.md` viser bevegelsen under «Fordringer».

Var det første året i Ekorn et år der selskapet alt hadde en salgssum til gode 01.01, står beløpet som `salgssum_til_gode` under `aapningsbalanse` i `selskap.yaml`.

Dette stopper Ekorn:

- **Kjøperen er en aksjonær, noen i en aksjonærs nære familie, et selskap de har bestemmende innflytelse over, eller et selskap i samme konsern.** Kreditt til en aksjeeier eller aksjeeierens nærstående kan bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7). For en personlig aksjonær regnes kreditten som utbytte (skatteloven § 10-11 fjerde ledd).
- **Noe av salgssummen forfaller senere enn ett år etter 31.12, eller det er avtalt renter på den.** Da er det et lån til kjøperen.
- **Noe av salgssummen avhenger av noe som skjer senere, eller kan bli justert.**
- **Det er usikkert om kjøperen betaler.** En fordring skal ikke stå høyere enn det selskapet venter å få inn (regnskapsloven § 5-2), og nedskrivning av en fordring fører ikke Ekorn.
- En innbetaling som er større enn det selskapet har til gode, og aksjer solgt mot noe annet enn penger.

Viser banken at én eier har fått mer enn aksjene gir rett til, sier `ekorn config` fra, men stopper ikke: én eier kan ha fått pengene for flere.

## Overkurs

Overkurs er det aksjonærene har skutt inn utover aksjekapitalen. Den står i åpningsbalansen som `overkursfond`, øker bare med overkursen i en kapitalforhøyelse (se «Kapitalforhøyelse»), og faller bare når den betales tilbake til aksjonærene. Aksjonærregisteroppgaven skal ha det som er betalt inn i alt (post 6), også når noe av overkursen er brukt siden. Det tallet står i `selskap.yaml` som `innbetalt_overkurs`.

Aksjeloven regner overkurs som fri egenkapital, så selskapet kan dele den ut. Får aksjonærene tilbake det de har skutt inn, er det likevel ikke utbytte (skatteloven § 10-11 andre ledd), og det skal oppgis på en annen måte. Utbytte dekkes derfor bare av opptjent egenkapital, og et større beløp stopper med en forklaring. Et tap etter at et lovlig utbytte er delt ut, kan stå mot overkursen.

### Tilbakebetaling av innbetalt overkurs

Ekorn fører én slags tilbakebetaling: generalforsamlingen vedtar å betale tilbake innbetalt overkurs, og pengene går ut av kontoen samme år. Selskapsrettslig er det en utdeling som følger reglene om utbytte (aksjeloven §§ 3-6 og 8-1), og generalforsamlingen vedtar den (§ 8-2). For aksjonæren er det ikke utbytte: det de har betalt for aksjene, går ned like mye fra dagen pengene er betalt tilbake (skatteloven § 10-11 andre ledd og § 10-35).

Vedtaket skrives inn i `selskap.yaml` under `kapitalendringer`, med typen `overkurs_tilbakebetalt`, datoen generalforsamlingen vedtok det, og beløpet i alt. `selskap.example.yaml` viser hvordan. `innbetalt_overkurs` øverst i fila blir stående slik den var før: Ekorn trekker fra det som er betalt tilbake. I veiviseren svarer du «Tilbakebetaling av innbetalt overkurs» på hver utbetaling som gjelder den, og summen skal være det som ble vedtatt. Protokollen fra generalforsamlingen er påkrevd bilag. Den skal si at det er innbetalt overkurs som betales tilbake.

Det som kan betales tilbake, er overkursen i sist godkjente balanse. Hadde selskapet et udekket tap der, binder tapet like mye av overkursen. Det er også det høyeste beløpet som kan betales tilbake som innbetalt overkurs i alt: det aksjonærene har betalt inn (`innbetalt_overkurs` og overkursen i kapitalforhøyelsene) uten det som er betalt tilbake før. Det som går utover det, er utbytte. Et år der overkurs er betalt tilbake, kan ikke avsluttes med et udekket tap som er større enn overkursen som står igjen.

Aksjonærregisteroppgaven for året har innbetalt overkurs før og etter (post 6), det som er betalt tilbake i alt med dagen pengene gikk ut (post 13), og hver aksjonærs del (post 28). Delen regnes likt per aksje. Ekorn ser ikke hva som er betalt inn på hver enkelt aksje: har aksjonærene betalt ulik overkurs for aksjene sine, må regnskapsføreren se på fordelingen. Skattemeldingen forklarer nedgangen i egenkapitalen som utdeling av overkurs. `config.yaml` har seksjonen `overkurs_tilbakebetalt`.

Dette stopper Ekorn: en tilbakebetaling som er vedtatt ett år og betalt et annet, en tilbakebetaling i året selskapet ble stiftet eller i et år der aksjekapitalen er forhøyet, flere tilbakebetalinger i samme år, utbetalinger som går ut på ulike dager (da lages ikke filene til myndighetene, men regnskapet er ført), en avsetning ved årets slutt som skal dekkes av overkursen, og nedsetting av aksjekapitalen (aksjeloven kapittel 12).

### Nedskrivning av aksjer

Aksjer i andre selskaper står til kostpris. Har verdien falt, og fallet ikke ventes å gå over, skal de skrives ned til virkelig verdi, og nedskrivningen skal føres tilbake når grunnen til den er borte (regnskapsloven § 5-3 tredje ledd). Et fall som ventes å gå over, endrer ingenting, og aksjer skrives aldri opp over kostpris.

Veiviseren spør hvert år selskapet eier aksjer i andre selskaper, om de er verdt minst det de står til 31.12. Svarer du nei, oppgir du verdien for de selskapene det gjelder:

- **Lavere enn det aksjene står til:** forskjellen er en nedskrivning, på linjen «Nedskrivning av finansielle eiendeler» i resultatet.
- **Høyere enn det aksjer som er skrevet ned, står til:** forskjellen føres tilbake på linjen «Reversering av nedskrivning av finansielle eiendeler», høyst til kostprisen.

Ekorn avgjør ikke hva aksjene er verdt. Grunnlaget for verdien er påkrevd bilag: selskapets siste årsregnskap, en emisjonskurs eller en verdivurdering. Verken nedskrivningen eller tilbakeføringen endrer skattepliktig inntekt: verdiendringen er ikke realisert, og gevinst og tap på aksjene er utenfor skatten etter fritaksmetoden (skatteloven § 2-38).

`regnskap.md` viser hva aksjene i hvert selskap er skrevet ned med, under «Nedskrivning av aksjer», og notene sier både kostprisen og det aksjene står til. Balansen viser kostprisen minus nedskrivningen.

Selger du aksjer som er skrevet ned, går nedskrivningen på dem ut ved salget, på linjen «Reversering av nedskrivning av finansielle eiendeler», og gevinsten eller tapet regnes mot kostprisen. Aksjer som kostet 50 000 kr, er skrevet ned til 20 000 kr og selges for 25 000 kr, gir et tap på 25 000 kr og en tilbakeføring på 30 000 kr: til sammen 5 000 kr, det samme som salgssummen minus det aksjene sto til. Selger du en del av aksjene, går samme del av nedskrivningen ut. Kolonnen «Gått ut ved salg» viser beløpet.

Var aksjene skrevet ned før det første året du fører i Ekorn, sto de til mindre enn kostprisen i balansen du starter fra. Skriv både kostprisen og det de var skrevet ned med, under «Aksjer selskapet eier» (`nedskrevet` på eierposten i `selskap.yaml`). Da går åpningsbalansen opp med det aksjene sto til, og nedskrivningen kan føres tilbake senere eller gå ut ved et salg.

Dette stopper Ekorn:

- **Du vet ikke hva aksjene er verdt.** Verdien må avklares før året føres, for eksempel med regnskapsfører.
- **Aksjer selges fra en linje i balansen der aksjer er skrevet ned, og Ekorn kan ikke se hvilke aksjer som er solgt.** Det skjer når teksten i banken ikke navngir selskapet og flere eierposter på linjen passer. Da vet ikke Ekorn om nedskrivningen skal ut.
- **Aksjer som er skrevet ned, bytter linje i balansen** fordi eierandelen er endret.
- **Aksjene i selskapet som skal skrives ned, står som flere eierposter i `selskap.yaml`.** Ekorn følger nedskrivningen fra år til år på navnet på selskapet.

## Børsnoterte aksjer

Veiviseren fører kontoen hos megleren fra en fil med årets bevegelser der (`<år>/megler.csv`, se [megler.md](megler.md)), og holder orden på beholdningen fra år til år. Hvordan året sendes inn, står i [megler.md](megler.md#innsendingen). Reglene gjelder børsnoterte aksjer i selskaper som hører hjemme i Norge eller i et annet EØS-land som ikke er lavskatteland, og andeler i norske aksjefond med aksjeandel over 80 % hvert år selskapet har eid dem. Andre fond, utenlandske aksjer, obligasjoner og kreditt hos megleren er utenfor.

| Hendelse | Føres som |
|---|---|
| Penger flyttet mellom bankkontoen og kontoen hos megleren | Innskudd hos megler (omløpsmiddel). Verken inntekt eller kostnad. Kontoen hos megleren kan ikke stå i minus |
| Kjøp | Markedsbaserte aksjer (omløpsmiddel) til kostpris, med kurtasjen |
| Salg | Kostprisen til de solgte aksjene ut av balansen, først kjøpt er først solgt (skatteloven § 10-36). Differansen mot det som kom inn etter kurtasje er gevinst eller tap ved realisasjon av aksjer |
| Utbytte | Utbytte fra andre aksjer, med 3 %-sjablonen |
| Kildeskatt trukket i utlandet på utbyttet | Skattekostnad, ut av innskuddet hos megleren. Ikke fradrag i inntekten, og ikke i norsk skatt (skatteloven § 16-20 første ledd). Aldri mer enn årets utbytte |
| Renter på kontoen hos megleren | Andre finansinntekter, fullt skattepliktig |
| Gebyr megleren trekker fra kontoen | Andre driftskostnader |
| Markedsverdien 31.12 er lavere enn det aksjene står til | Nedskrivning av finansielle eiendeler (finanskostnad), ned til markedsverdien. Ikke en banktransaksjon: oppgaven fra megleren over beholdning og kurser 31.12 er bilaget |
| Markedsverdien 31.12 er høyere enn det nedskrevne aksjer står til | Reversering av nedskrivningen (finansinntekt), høyst opp til kostprisen |

Aksjene står altså til den laveste av kostpris og markedsverdi: «Omløpsmidler skal vurderes til laveste av anskaffelseskost og virkelig verdi» (regnskapsloven § 5-2), og små foretak kan bruke den regelen på markedsbaserte finansielle omløpsmidler i stedet for virkelig verdi (§ 5-8 andre ledd). De skrives aldri opp over kostpris.

Nedskrivning og reversering endrer resultatet, men ikke skattepliktig inntekt: verdiendringen er ikke realisert, og gevinst og tap på aksjene er uansett utenfor skatten (fritaksmetoden, skatteloven § 2-38). Selges aksjer som er skrevet ned, regnes gevinst eller tap mot kostprisen, som i skattemeldingen, og nedskrivningen på de solgte aksjene går ut som reversering. Summen er den samme som gevinst eller tap mot bokført verdi.

## Lån fra aksjonær

Penger inn fra eier føres som lån fra aksjonær når teksten sier lån og navngir eieren, ellers spør Ekorn. En nedbetaling av lånet reduserer gjelden igjen. Begge deler er bevegelser i en gjeldspost og rører verken resultat eller egenkapital. Nedbetalingen gjettes likevel ikke på når den kan forveksles med utbytte: har selskapet både utestående avsatt utbytte og lån fra aksjonær, er en utbetaling til eier tvetydig, og bare brukeren vet hva den var. Forskjellen betyr noe for eieren, fordi utbytte er skattepliktig og går i aksjonærregisteroppgaven, mens en nedbetaling av lån ikke er det. Derfor spør Ekorn i stedet for å la avsetningen dekke utbetalingen først.

Er en innbetaling fra eier egentlig en kapitalforhøyelse, krever den vedtak i generalforsamlingen og registrering i Foretaksregisteret (aksjeloven kapittel 10), og den endrer aksjekapitalen i stedet for gjelden. Ekorn fører en innbetaling som lån bare når teksten sier lån eller du bekrefter det. Ellers spør veiviseren om det var lån eller egenkapital.

## Kapitalforhøyelse

Ekorn fører én slags kapitalforhøyelse: nye aksjer med samme pålydende som de gamle, tegnet av aksjonærene selskapet alt har, betalt i penger inn på kontoen, og registrert i Foretaksregisteret i samme år. Aksjekapitalen er først forhøyet når forhøyelsen er registrert (aksjeloven § 10-10), og aksjene skal være betalt fullt ut før den meldes (§ 10-9).

Forhøyelsen skrives inn i `selskap.yaml` under `kapitalendringer`, med datoen generalforsamlingen vedtok den, datoen den ble registrert, økningen i aksjekapitalen, overkursen og de nye aksjene til hver aksjonær. `selskap.example.yaml` viser hvordan. Aksjekapitalen og aksjene øverst i fila blir stående slik de var før forhøyelsen, så tidligere år regnes likt som før. En forhøyelse fra før det første året du fører i Ekorn skal ikke stå i lista: åpningsbalansen har den alt med.

I veiviseren svarer du «Aksjeinnskudd ved kapitalforhøyelsen» på hver innbetaling som gjelder den. Hver innbetaling deles mellom aksjekapital og overkurs som forhøyelsen i alt, og summen skal være hele forhøyelsen. Pengene er innskutt egenkapital: de er ikke inntekt og ikke opptjent egenkapital. Protokollen fra generalforsamlingen og bekreftelsen fra Foretaksregisteret er påkrevde bilag.

Et utbytte i løpet av året bygger på sist godkjente årsregnskap, men det er den registrerte aksjekapitalen på beslutningstidspunktet som skal ha dekning (aksjeloven § 8-1 første ledd). Etter forhøyelsen regner Ekorn derfor økningen i aksjekapitalen fra det som var igjen å dele ut. Det er forsiktig: innskuddet selv regnes ikke som dekning. Mener regnskapsføreren at det kan deles ut mer, er det en vurdering Ekorn ikke gjør.

Protokollen for året viser aksjene og aksjekapitalen slik de er registrert på møtedatoen. Aksjonærregisteroppgaven for året har aksjene og kapitalen ved inngangen og utgangen av året (postene 1 til 6), de nye aksjene med datoen forhøyelsen ble registrert, pålydende og overkurs per aksje (post 9), og for hver aksjonær de nye aksjene og det de betalte for dem, overkursen medregnet (post 23). Et utbytte vedtatt i året fordeles etter aksjene den dagen det ble vedtatt: før forhøyelsen er registrert etter de gamle aksjene, etterpå etter de nye. Innbetalt overkurs (post 6) er `selskap.innbetalt_overkurs` i `selskap.yaml`, som skal stå slik den var før forhøyelsen, pluss overkursen i forhøyelsene. Skattemeldingen forklarer økningen i egenkapitalen som kontantinnskudd.

Er selskapet stiftet samme år som kapitalen forhøyes, lager Ekorn ikke filene til myndighetene: da skal både stiftelsen og forhøyelsen stå i oppgaven. Regnskapet er ført og kontrollert, og pakken til regnskapsfører (`ekorn regnskapsforer <år>`) har det de trenger.

Aksjonærenes formuesverdi av aksjene settes etter en kapitalforhøyelse ut fra verdien 1. januar året etter (skatteloven § 4-13). Det gjør Skatteetaten ut fra oppgaven og skattemeldingen: selskapet oppgir ikke noe eget for det.

Dette stopper Ekorn: en forhøyelse som ikke er registrert i året den er betalt, nye aksjonærer, høyere pålydende på aksjene, innskudd i annet enn penger, gjeld som gjøres om til aksjer, tilleggsinnbetaling uten nye aksjer, flere forhøyelser i samme år, og en forhøyelse i et år der overkurs er betalt tilbake.

## Lån fra selskap

Har selskapet lånt penger av et annet selskap, for eksempel til å kjøpe aksjene, står lånet som andre langsiktige lån, og långiveren står i `selskap.yaml` under `laangivere`. En banklinje som navngir långiveren, kan være et nytt lån, en nedbetaling eller renter, og Ekorn spør hva den var.

Ofte betales ikke rentene, men legges til lånet. Da står de ikke i bankeksporten. Ved årets slutt spør Ekorn hvor mye renter som er lagt til, og hva saldoen er 31.12 ifølge oppgaven fra långiveren. Rentene føres som rentekostnader med lånet som motpost, og saldoen skal stemme med det Ekorn kommer fram til. Oppgaven og låneavtalen er påkrevde bilag.

Rentene gir fradrag og øker underskuddet til fremføring. Er netto rentekostnader over 5 millioner kroner i året, kan fradraget avskjæres etter skatteloven § 6-41, og da stopper Ekorn.

Ofte er långiveren et selskap holdingselskapet selv eier. Er långiveren et datterselskap, altså en eierpost med samme navn og over 50 % eierandel, er den i samme konsern som selskapet. Da står rentene på egen linje i resultatet, «Rentekostnad til foretak i samme konsern» (regnskapsloven § 6-1), gjelden får koden for gjeld til selskap i samme konsern hos Skatteetaten, og noten om lånet sier at hele beløpet er gjeld til foretak i samme konsern (§ 7-36 femte ledd). Fradraget i skatten er det samme. Er långiveren i samme konsern uten at selskapet eier den, for eksempel et søsterselskap eller et morselskap, skriver du `samme_konsern: true` på långiveren i `selskap.yaml`. Er långiveren et tilknyttet selskap, føres rentene som andre rentekostnader, og noten sier at gjelden er gjeld til tilknyttet selskap.

Et selskap i konsern skal gi opplysninger om rentene i den norske delen av konsernet i skattemeldingen, også når rentene er små. Selskapet er i konsern etter denne regelen når det ved utgangen av året før var med i et konsernregnskap, eller kunne ha vært det (skatteloven § 6-41 femte ledd). Et holdingselskap med et datterselskap er nok, selv om ingen lager konsernregnskap. Ekorn ser det av et datterselskap selskapet eide ved inngangen til året, og av en aksjonær som er et selskap med over halvparten av aksjene. Har du bare skrevet `samme_konsern: true` på en långiver, eller ført opp selskaper under `konsern` i `selskap.yaml`, spør veiviseren om selskapet var i konsern alt ved utgangen av året før.

For et selskap i konsern gjelder grensen for rentefradraget konsernet samlet: 25 millioner kroner i netto rentekostnader for den norske delen (fjerde ledd). Er konsernet under grensen, kuttes ikke fradraget, og det er nok at ett av selskapene gir en oversikt over netto rentekostnader for hvert selskap. De andre viser til det selskapet i sine skattemeldinger. Veiviseren spør derfor ved årets slutt hvem som gir oversikten. Gir selskapet den selv, oppgir du netto rentekostnader for hvert av de andre norske selskapene i konsernet, og Ekorn regner ut selskapets eget tall. Svaret står under «Rentebegrensning» i `regnskap.md`, og skattemeldingen bygger på det. Er konsernet over 25 millioner kroner, stopper året: da må skattemeldingen ha hele beregningen av rentebegrensningen, og den lager ikke Ekorn.

Skattemeldingen skal også ha rentene til og fra hvert selskap i konsernet. Regnskapet har dem samlet, så Ekorn kan bare fordele dem når det er én långiver og én låntaker i konsernet. Er det flere, sier `ekorn config` fra, og en regnskapsfører må lage skattemeldingen. Har selskapet et morselskap, oppgir skattemeldingen det: aksjonæren med over halvparten av aksjene, eller selskapet du har skrevet under `konsernspiss`. Opplysningene er bygd etter Skatteetatens skjema og veiledning, og er ikke prøvd mot Skatteetatens tjeneste.

Ekorn fører lånene fra flere selskaper samlet. Er bare noen av långiverne i konsernet, føres alt som gjeld og renter til andre, og Ekorn sier fra om at fordelingen må avklares med regnskapsføreren. Det samme gjelder det året aksjene i et datterselskap som er långiver, selges: forholdet 31.12 avgjør, så rentene for hele året står som andre rentekostnader, med en merknad.

Ved årets slutt spør Ekorn når lånet skal betales tilbake. Et lån som løper lenger enn ett år, står som andre langsiktige lån, også når det betales ned med avdrag: loven sier at første års avdrag kan klassifiseres som kortsiktig (regnskapsloven § 5-13 tredje ledd), ikke at det skal det. Skal hele lånet betales tilbake innen ett år, eller kan långiveren kreve det tilbake når som helst, står det som «Lån fra selskap (kortsiktig)» under kortsiktig gjeld, og sendes inn som annen kortsiktig gjeld. Det siste gjelder ofte et løpende mellomværende med et selskap du selv eier. Rentene og motregningen føres på samme måte uansett.

Fjorårets tall står der fjorårets regnskap hadde lånet (regnskapsloven § 6-6). Det året lånet skifter plass, har balansen derfor to rader for lånet: årets tall under kortsiktig gjeld og fjorårets under langsiktig, eller omvendt. Det samme gjelder lånet fra aksjonær. Det første året i Ekorn finnes ikke fjorårets regnskap, og da viser Ekorn fjorårets tall på samme linje som årets. Sto lånet på en annen linje i årsregnskapet som ble sendt inn i fjor, må du avklare sammenligningstallene med regnskapsføreren.

Noen ganger gjøres lånet opp uten penger. Långiveren har vedtatt et utbytte til selskapet, eller kjøpt aksjer av selskapet, og i stedet for å betale trekker den beløpet fra lånet. Det heter motregning, og da står verken inntekten eller nedbetalingen i bankeksporten. Ekorn fører det i to steg ved årets slutt. Først svarer du i sjekklista at utbyttet eller salgssummen ikke var kommet inn på kontoen 31.12: da føres utbyttet som inntekt, eller salget med gevinst eller tap, og beløpet står som noe selskapet har til gode. Deretter spør Ekorn, i spørsmålet om lånet og sammen med rentene og saldoen, hvor mye av det som er gjort opp mot lånet. Det selskapet har til gode og lånet går ned like mye, og ingenting føres som ny inntekt. Beløpet kan ikke være større enn det som står til gode, og ikke større enn lånet med årets renter. Avtalen eller erklæringen om motregning er påkrevd bilag, og saldoen i oppgaven fra långiveren skal være etter motregningen. Motregning gjelder bare det långiveren selv skylder selskapet: Ekorn spør, men kan ikke se hvem som skylder pengene.

Et lån som er ettergitt, gjort om til aksjer, eller gjort opp mot noe annet enn utbytte eller salgssum selskapet har til gode, fører ikke Ekorn. Da stopper året.

## Lån i banken

Har selskapet et nedbetalingslån i en bank, står lånet som gjeld til kredittinstitusjoner. Utbetalingen av lånet er en banklinje, og Ekorn spør hva den var. Var lånet tatt opp før det første året i Ekorn, står restgjelden under `aapningsbalanse` i `selskap.yaml`, som `gjeld_til_kredittinstitusjoner`, og rentene som var påløpt og ikke forfalt 01.01, som `paaloepte_renter`.

Et terminbeløp er avdrag, renter og gebyrer i ett beløp, og bankeksporten viser ikke fordelingen. Ekorn fører derfor betalingene for seg i løpet av året, og fordeler dem én gang ved årets slutt. Da spør veiviseren etter tre tall fra årsoppgaven fra banken: rentene og gebyrene banken har belastet lånet i året, rentene som er påløpt og ikke forfalt 31.12, og restgjelden 31.12. Rentene og gebyrene er rentekostnader, og resten av det som er betalt, er avdrag. Har banken belastet mer enn det er betalt, for eksempel et etableringsgebyr som er trukket fra utbetalingen eller renter i en avdragsfri periode, øker lånet. Restgjelden skal stemme med det Ekorn kommer fram til. Årsoppgaven og låneavtalen med nedbetalingsplanen er påkrevde bilag. Har selskapet flere lån i banker, legges tallene sammen.

Renter som er påløpt og ikke forfalt 31.12, er renter for året som betales i neste termin. De er en kostnad i året de er påløpt (regnskapsloven § 4-1 og skatteloven § 14-2), og står som påløpte renter under kortsiktig gjeld. Rentene gir fradrag (skatteloven § 6-40). Er netto rentekostnader over 5 millioner kroner i året, kan fradraget avskjæres etter skatteloven § 6-41, og da stopper Ekorn.

Veiviseren spør også etter det noten om gjelden skal ha (regnskapsloven § 7-40): hvor mye av restgjelden som forfaller mer enn fem år etter 31.12, hvor mye som er sikret med pant i selskapets eiendeler, og hva de pantsatte eiendelene står til i balansen. `regnskap.md` viser bevegelsen og tallene under «Lån i banken», og de følger med til årsregnskapet.

Dette stopper Ekorn:

- **Hele lånet skal betales tilbake innen ett år,** eller det er en kassekreditt eller et byggelån. Det er kortsiktig gjeld, og Ekorn fører bare nedbetalingslån.
- **Lånet er innfridd, økt eller flyttet til en annen bank uten at pengene gikk over selskapets konto.** Da står ikke oppgjøret i bankeksporten.
- **Lånet er i en annen valuta, har en rentebytteavtale, eller noen har stilt garanti mot betaling.**
- **Kontoen står i minus 31.12.** Det er gjeld til banken uten nedbetalingsplan.

Hele lånet står som langsiktig gjeld, også den delen som forfaller det neste året. Loven sier at første års avdrag på langsiktig gjeld kan klassifiseres som kortsiktig (regnskapsloven § 5-13 tredje ledd), ikke at det skal det.

## Lån til selskap

Har selskapet lånt penger til et annet selskap, er det en fordring og ikke en kostnad. Låntakeren står i `selskap.yaml` under `laantakere`, og Ekorn spør hva en banklinje som navngir låntakeren var: et nytt lån, en nedbetaling, renter, eller avdrag og renter i samme betaling. Lånet står på en av tre linjer i balansen, etter forholdet til låntakeren: «Lån til foretak i samme konsern» når låntakeren er et datterselskap, «Lån til tilknyttet selskap» når det er et tilknyttet selskap, og «Andre langsiktige fordringer» ellers. Forholdet følger eierposten med samme navn i `selskap.yaml`.

Rentene er inntekt og skattepliktige fullt ut, enten de er betalt inn på kontoen eller lagt til lånet. Renter fra et datterselskap står på egen linje, «Renteinntekt fra foretak i samme konsern». Ved årets slutt spør Ekorn hvor mye renter som er lagt til lånet, og hva låntakeren skylder 31.12, og saldoen skal stemme med det Ekorn kommer fram til. Låneavtalen og renteberegningen er påkrevde bilag. `regnskap.md` viser bevegelsen under «Lån til selskap», og noten sier at hele beløpet forfaller senere enn ett år etter regnskapsårets slutt (regnskapsloven § 7-40).

Er det ikke renter på lånet i året, skriver Ekorn en merknad: har selskapene samme eiere, eller eier selskapet aksjer i låntakeren, kan Skatteetaten fastsette inntekten ved skjønn, som om lånet hadde hatt markedsrente (skatteloven § 13-1). Avklar renten med regnskapsfører.

Var det første året i Ekorn et år der selskapet alt hadde lånt ut penger 01.01, står beløpet under `aapningsbalanse` i `selskap.yaml`, som `laan_til_foretak_i_samme_konsern`, `laan_til_tilknyttet_selskap` eller `andre_langsiktige_fordringer`.

Dette stopper Ekorn:

- **En del av lånet skal betales tilbake innen ett år.** Den delen kan ikke stå som anleggsmiddel (regnskapsloven § 5-1). Ekorn fører derfor bare lån der ingenting forfaller det neste året.
- **Låntakeren er en aksjonær, eller et selskap en aksjonær eller aksjonærens nære familie har bestemmende innflytelse over,** og er ikke et datterselskap. Et søsterselskap er et slikt selskap (aksjeloven § 1-5). Kreditten kan da bare gis innenfor det selskapet kan dele ut som utbytte, og mot betryggende sikkerhet (aksjeloven § 8-7).
- **Det er usikkert om låntakeren kan betale.** Da kan lånet måtte skrives ned (regnskapsloven § 5-3).
- **Lånet er gjort opp uten at pengene gikk over kontoen:** motregning, ettergivelse eller omgjøring til aksjer.
- **Selskapet har 25 millioner kroner eller mer til gode 31.12, eller har lånt ut, fått tilbake og fått renter for 10 millioner kroner eller mer i året.** Er låntakeren et selskap dere eier eller kontrollerer minst 50 prosent av, skal selskapet da levere melding om kontrollerte transaksjoner (skatteforvaltningsloven § 8-11 og skatteforvaltningsforskriften § 8-11-1). Den lager ikke Ekorn. Ekorn måler grensene mot alle lånene selskapet har gitt.
- En nedbetaling som er større enn lånet, et lån til et selskap som ikke står under `laantakere`, og et lån til et selskap det er kjøpt eller solgt aksjer i samme år, slik at linjen i balansen ville byttet.

## Skatt

Renteinntekter fra banken er vanlig kapitalinntekt for selskapet. De omfattes ikke av fritaksmetoden og er fullt skattepliktige med 22 %. Rentekostnader er fradragsberettigede på samme måte som driftskostnadene. I et hvilende år er bankrentene som regel mindre enn gebyrene, så skattepliktig inntekt blir negativ og skattekostnaden 0. Mottar selskapet utbytte og eierandelen er 90 % eller lavere, er 3 % av utbyttet skattepliktig (sjablonregelen i fritaksmetoden, sktl. § 2-38 sjette ledd). Da har selskapet en reell, liten skattekostnad, og regnskapsloven § 6-1 krever den som egen linje før årsresultatet. Ekorn regner den slik: skattepliktig del av utbyttet pluss renteinntekter, minus driftskostnader og rentekostnader, minus eventuelt fremført underskudd, ganget med 22 %. Hvert tall rundes til hele kroner før det går inn i beregningen, slik skattemeldingen gjør, så skatten er den samme begge steder. Overstiger renteinntektene kostnadene, gir det en skattekostnad også uten utbytte.

Skatten fastsettes og betales året etter, så den står som **betalbar skatt** i balansen per 31.12. Betalingen året etter reduserer den gjelden og er ikke en ny kostnad. Ved eierandel over 90 % er utbyttet fullt skattefritt, og skattekostnaden blir 0. Grensen er *mer enn* 90 % (konsern etter sktl. § 10-4), så nøyaktig 90 % gir 3 %-sjablon. Grensen gjelder uavhengig av om eierposten er datterselskap i balansen.

Hvert utbytte følger eierandelen i selskapet det kom fra. Et år kan derfor ha både utbytte som er helt fritatt, fra et datterselskap selskapet eier mer enn 90 % av, og utbytte der 3 % er skattepliktig, fra en eierpost på 20 til 90 %. Begge står på linjen «Utbytte fra datterselskap og tilknyttet selskap» i resultatet. `ekorn config` skriver da hvor mye av linja som får sjablonen (`utbytte_med_sjablon_fra_datterselskap` under `skattemelding`), så skattemeldingen regner det samme som regnskapet.

En kostnad som ikke gir fradrag, står i regnskapet som en annen driftskostnad, på konto 7791, og er ikke med i fradraget i skattepliktig inntekt. Det gjelder tvangsmulkt, forsinkelsesgebyr, tilleggsskatt, bøter og gaver, når eieren svarer at betalingen var en slik kostnad. Ekorn avgjør det ikke selv: fradrag gis for kostnader som er pådratt for å skaffe skattepliktig inntekt (skatteloven § 6-1), og hva en betaling var, vet bare eieren og regnskapsfører. `ekorn config` skriver beløpet som `kostnader_uten_fradrag` under `skattemelding`, og skattemeldingen legger det til igjen som en permanent forskjell. Fradraget regnes av linja i resultatet i hele kroner minus tillegget i hele kroner, slik skattemeldingen gjør. En slik regning som er ubetalt 31.12, og renter på skatt, fører Ekorn ikke.

Renter Skatteetaten legger på skatten, gir heller ikke fradrag (skatteloven § 6-40 femte ledd). Det vanligste er rentetillegget på restskatt: et selskap som ikke har betalt skatten innen 31. mai året etter inntektsåret, får rentetillegg når skatteoppgjøret kommer, og betaler da mer til Skatteetaten enn skatten som står i balansen. Veiviseren spør om resten er renter etter skatteoppgjøret, og eieren skriver rentene slik skatteoppgjøret viser dem. Er de det betalingen er større enn skatten i balansen med, gjør skatten opp «betalbar skatt», og resten står som rentekostnad på konto 8155 og på raden «Renter på skatt uten fradrag» under «Skattemessig». `ekorn config` skriver beløpet som `rentekostnad_paa_skatt` under `skattemelding`, og skattemeldingen legger det til igjen som «rentekostnad på fastsatt skatt». Krevde Skatteetaten en annen skatt enn den i balansen, har spørsmålet et eget svar for skatt som ble fastsatt høyere enn avsatt (se under). Forsinkelsesrenter, som kommer når skatten betales etter forfall, er ikke rentetillegg: de er ikke blant unntakene i § 6-40 femte ledd, og gir fradrag som andre renter av gjeld. De har egne svar i veiviseren, alene eller sammen med skatten (da skriver eieren forsinkelsesrentene og rentetillegget hver for seg, og de skal til sammen være resten av betalingen), og føres som vanlige rentekostnader med kravet fra Skatteetaten som bilag.

Forskuddsskatten kan være større enn skatten. Et selskap betaler forskuddsskatt i to like terminer, 15. februar og 15. april året etter inntektsåret, og den settes lik skatten ved forrige skattefastsetting (skattebetalingsloven §§ 6-5 og 10-20). Et holdingselskap som fikk skatt ett år, for eksempel av et utbytte, og lite eller ingenting året etter, betaler derfor mer enn skatten i balansen. Veiviseren har et svar for det: skatten i balansen gjøres opp, og resten står som «skatt til gode» på konto 1579, uten å være en kostnad. Når pengene kommer tilbake etter skatteoppgjøret, skriver eieren rentene skatteoppgjøret viser. Det som kommer tilbake uten rentene, skal være det selskapet har til gode: er det noe annet, har Skatteetaten fastsatt en annen skatt enn regnskapet har, og da gjelder svaret for skatt som ble fastsatt lavere enn avsatt (se under). Rentene er inntekt i regnskapet, på konto 8055 og på linjen «andre finansinntekter», men regnes ikke som inntekt i skattemeldingen (skatteloven § 5-60). De står på raden «Renter på tilbakebetalt skatt, skattefrie» under «Skattemessig», `ekorn config` skriver beløpet som `renteinntekt_paa_skatt` under `skattemelding`, og skattemeldingen trekker det fra igjen som «renteinntekt på tilbakebetalt skatt». De er heller ikke med i netto rentekostnader i oversikten over rentene i konsernet. Står skatten fortsatt til gode 31.12, spør veiviseren hva skatteoppgjøret viste. Skatteetaten betaler ikke tilbake et beløp under 100 kr (skattebetalingsforskriften § 10-4-1), og en skatt som ble fastsatt høyere enn avsatt, kan bruke opp det selskapet hadde til gode. I begge tilfellene går beløpet til skattekostnaden. Er pengene ikke kommet tilbake av en annen grunn, stopper året: det fører ikke Ekorn. Det samme gjelder renter fordi skatten er satt ned ved en endring, og renter fordi utbetalingen kom for sent.

Skatten for fjoråret kan bli fastsatt til et annet beløp enn det regnskapet satte av. Skatten i årsregnskapet er et anslag, og skatteoppgjøret kommer året etter. Forskjellen er for lite eller for mye avsatt skatt, og føres mot skattekostnaden i året skatteoppgjøret kommer: «Ved endring av regnskapsestimat skal virkningen resultatføres i den perioden estimatet endres, med mindre resultatføringen kan utsettes i samsvar med god regnskapsskikk» (regnskapsloven § 4-2 andre ledd). Skyldes forskjellen en feil i fjorårets regnskap og ikke et anslag, kan et lite foretak føre den over resultatet på samme måte (regnskapsloven § 4-3 tredje ledd). I skattemeldingen står for lite avsatt skatt på kode 8323 og for mye avsatt på 8324, ved siden av årets betalbare skatt på 8300. Skattepliktig inntekt endres ikke, og underskuddet til fremføring heller ikke. I svarene skriver eieren skatten slik skatteoppgjøret viser den. Ble skatten fastsatt høyere, gjør betalingen opp «betalbar skatt», det som manglet er skattekostnad, og renter Skatteetaten har lagt på, føres som renter på skatt uten fradrag. Ble den også betalt etter forfall, skriver eieren forsinkelsesrentene for seg, og de gir fradrag. Hadde selskapet skatt til gode og skatten ble fastsatt høyere, kommer mindre tilbake: det som manglet, går fra skatt til gode til skattekostnaden, og resten gjør opp det selskapet hadde til gode. Er økningen større enn det selskapet hadde til gode, betaler selskapet resten, og svaret hører til den betalingen. Ble den fastsatt lavere og selskapet har betalt for mye, går det som kommer tilbake, og det som står igjen i balansen, ut mot skattekostnaden, og rentene er skattefrie som over. Ble den fastsatt lavere og selskapet har betalt det den ble fastsatt til, spør veiviseren ved årets slutt, og resten går ut av balansen uten en linje i banken. Grensen på 100 kr gjelder det som er igjen etter forskuddsskatten: en restskatt under 100 kr kreves ikke inn, og går ut som skatt som ikke kreves inn, også når hele skatten er mye høyere. I skattemeldingen står den på kode 8324 sammen med for mye avsatt skatt. Tallene skal stemme med betalingen på kronen: gjør de ikke det, sier Ekorn hva som mangler, og fører ingenting. Endringen står på raden «For lite (+) / for mye (−) avsatt skatt» under «Skattemessig», og skattekostnaden i resultatet er beregnet skatt med den lagt til. Ekorn fører det bare når det var avsatt skatt, og den fastsatte skatten er over 0. En skatt fastsatt til 0 der regnskapet hadde skatt, eller en skatt der regnskapet ikke hadde noen, kan bety at skattepliktig inntekt eller underskuddet til fremføring er et annet enn regnskapet har, og da må en regnskapsfører se på det. Det samme gjelder en betaling som er lavere enn skatten i balansen og har renter i seg, og en endring av skatten for et år lenger tilbake.

Selges en eierpost, er gevinsten skattefri og tapet ikke fradragsberettiget under fritaksmetoden, og 3 %-sjablonen gjelder ikke gevinst. Gevinst og tap står derfor i resultatet, men holdes utenfor skatteberegningen. Ekorn regner selskapene du eier som norske. Ved årets slutt spør veiviseren om selskapet eier, eller har eid i året, aksjer i et utenlandsk selskap, og stopper året når svaret er ja: da må en regnskapsfører føre det. `ekorn config` fører beløpene til egne felt for gevinst og tap ved realisasjon av aksjer, og skatteberegningen for skattemeldingen holder dem utenfor på samme måte. Eierposten blir stående i `selskap.yaml`, for åpningsbalansen bygger på den: er hele posten solgt, settes `solgt_aar` på den.

### Utsatt skattefordel

Et underskudd til fremføring gir lavere skatt når selskapet senere får skattepliktig inntekt. Noen regnskapsførere fører den framtidige besparelsen som en eiendel, utsatt skattefordel: 22 % av underskuddet. Hadde selskapet en slik eiendel i balansen før det første året i Ekorn, står den under `aapningsbalanse` i `selskap.yaml`, som `utsatt_skattefordel`. Den kan ikke være større enn 22 % av underskuddet til fremføring 01.01.

Ved årets slutt spør veiviseren hva som skal skje med den:

- **Den følger underskuddet.** Den settes til 22 % av underskuddet til fremføring neste år, rundet ned til hele kroner. Et år med underskudd øker den, og et år der underskuddet brukes, senker den.
- **Den står som den er.** Underskuddet som er kommet til i år, gir ingen ny skattefordel. Valget finnes bare når underskuddet er stort nok til å dekke den.
- **Den føres ut av balansen.** Hele beløpet blir skattekostnad i år, og spørsmålet kommer ikke igjen.

Endringen er skattekostnad i resultatet (regnskapsloven § 4-2), og utsatt skattefordel står som egen linje øverst blant eiendelene (regnskapsloven § 6-2). Ingenting betales, og skattepliktig inntekt og underskuddet til fremføring er de samme uansett valg. `regnskap.md` viser regnestykket under «Utsatt skattefordel», og en note sier hva underskuddet og skattefordelen er.

En utsatt skattefordel er en eiendel bare så lenge det er sannsynlig at selskapet får skattepliktig overskudd å bruke underskuddet mot. Utbytte og gevinst på aksjer er for det meste skattefrie etter fritaksmetoden, så et holdingselskap som ellers bare har kostnader, får sjelden det. Vurderingen er eierens, og regnskapsføreren bør se over den. Skattefordelen teller med i egenkapitalen, og dermed i det aksjeloven § 8-1 lar selskapet dele ut, men den er ikke penger.

Ekorn balansefører ikke en skattefordel selskapet ikke hadde fra før. Utsatt skatt (gjeld) og utsatt skattefordel av andre forskjeller mellom regnskapet og skatten enn underskudd til fremføring er utenfor modellen: da stopper året.

## Flagg, ikke gjett

Alt som ikke entydig passer modellen blir **flagget, ikke gjettet**. Ekorn stopper og spør ved blant annet:

- transaksjoner som ikke passer en rad over,
- uvanlig store poster,
- utbytte uten dekning i opptjent egenkapital (jf. aksjeloven § 8-1), som gjelder en avsetning like fullt som en utbetaling. Et utbytte vedtatt i løpet av året må ha dekning i sist godkjente årsregnskap, så årets resultat kan ikke dekke det,
- penger ut til eier uten en avsetning som dekker dem,
- penger ut til eier som kan være både utbytte og nedbetaling av lån fra aksjonær,
- penger inn fra eier som er egenkapital, men ikke aksjeinnskudd ved en kapitalforhøyelse som står i `selskap.yaml`.

Balansen skal alltid gå opp: sum eiendeler = sum egenkapital og gjeld. Gjør den ikke det, skal årsaken finnes før noe går videre.

## Mappestruktur

```
selskap.yaml              dine stamdata (utenfor git)
<år>/
  bankeksport.csv         rådata fra banken (utenfor git som standard)
  bilag/                  avtaler, kvitteringer, verdioversikter (oppbevaringsplikt 5 år)
  regnskap.md             selve regnskapet (versjoneres)
  protokoll.md            generalforsamlingsprotokoll (versjoneres)
  config.yaml             tallgrunnlaget til innsendingen (utenfor git)
```

Git-historikken til `regnskap.md` fungerer som et uforanderlig revisjonsspor. Selve bilagene må du likevel oppbevare i fem år. Git er arbeidsboka, ikke arkivet.

!!! note "Rekkefølge med én avhengighet"
    Utbytte må avgjøres før protokollen skrives, siden protokollen vedtar avsetningen. Ellers er årshjulet i [Bruk](bruk.md) rett frem.
