# Utseendet til appen (`look.json`)

Hvordan Ekorn-appen ser ut står i én liten fil, `look.json`. Du kan endre den selv, eller be en AI-assistent gjøre det: «gjør teksten større», «mørkt tema», «kall knappen Bilag for Kvitteringer», «skjul tastene på knappene». Appen følger fila mens den kjører, i løpet av et sekund eller to. Det er samme fil, samme felt og samme regler som i søsterappen Elg, med noen felt som er Ekorns egne.

Denne siden er skrevet slik at en språkmodell kan endre fila riktig: hvert felt, hva det kan være, og eksempler.

## Hva fila kan og ikke kan

- Fila når **bare det appen tegner**: størrelser, farger, rekkefølge, hva som vises, og ordlyden på knapper, overskrifter og hjelpetekster.
- Den kan **aldri endre bokføringen** eller noe som skrives til regnskapet. Spørsmålene i veiviseren, tallene, kontrollene og loggen kommer fra kjernen og påvirkes ikke.
- Den kan **aldri skjule en advarsel, et flagg eller et avvik**, og ikke bytte ut ordlyden i dem. Slike tekster har ingen id (se tabellen nederst), og stegene et år må gjennom står ikke blant det som kan skjules.
- Fødselsnummer vises aldri, uansett hva som står i fila.

## Hvor fila ligger

`~/.local/share/ekorn/look.json` (eller `$XDG_DATA_HOME/ekorn/look.json`). Miljøvariabelen `EKORN_UTSEENDE` peker på en annen mappe, til tester og skjermbilder. Fila finnes ikke før noe er endret, og den inneholder bare det som er annerledes enn Ekorns eget utseende. En tom fil, `{}`, er Ekorns eget.

## Reglene

1. Fila er ett JSON-objekt. Ingen kommentarer.
2. **Alt eller ingenting.** Er én verdi gal, brukes ingenting fra fila: appen sier hva som er galt, med vanlige ord, og har på seg sitt eget utseende til fila er rettet. Utseendet blir aldri stående halvt endret.
3. Hvert tall har et område der appen fortsatt kan leses. Utenfor området avvises endringen.
4. Vil du tilbake til Ekorns eget for ett felt, ta feltet ut av fila (eller sett `font` og `accent` til `""`).

Den tryggeste måten å endre på er fra terminalen, fordi endringen kontrolleres før den skrives:

```
ekorn-app utseende                         vis utseendet som gjelder, og hva hvert felt kan være
ekorn-app utseende --sett '{"text": 19}'   endre; det som ikke nevnes står som det var
ekorn-app utseende --tilbakestill          Ekorns eget utseende igjen
```

`--sett` gjør hele endringen eller ingenting, og skriver da hva som var galt. I `shortcuts` og `words` endres bare det som nevnes, og en tom tekst setter Ekorns egen tilbake. Skriver du fila direkte, står hele innholdet der: da må du ta med det som allerede står i den.

Innstillingene i appen (Ctrl+,) endrer den samme fila.

## Feltene

De åtte første er de samme som i Elg, med de samme områdene.

| Felt | Hva det er | Kan være | Ekorns eget |
|---|---|---|---|
| `text` | Størrelsen på teksten du leser, i punkter | 13 til 26 | 17 |
| `line` | Linjeavstanden, som et multiplum av tekststørrelsen | 1,2 til 2 | 1,5 |
| `scale` | Hvor mye større hver overskrift er enn den under | 1,1 til 1,5 | 1,2 |
| `column` | Bredden teksten er satt i, i punkter | 420 til 1100 | 640 |
| `font` | Skriften, ved navnet den har på maskinen. Bare bokstaver, tall, mellomrom og bindestrek | et navn, eller `""` | systemets |
| `accent` | Fargen på knapper, lenker og merker | `"#rrggbb"`, eller `""` | Ekorns blå |
| `keys` | Om knappene viser tastene sine ved siden av navnet | `true` eller `false` | `true` |
| `tips` | Om Ekorn gir tips (små tilbud i hjørnet; aldri advarsler) | `true` eller `false` | `true` |
| `theme` | Lyst eller mørkt | `system` (følger maskinen), `light`, `dark` | `system` |
| `colours` | Ekorns egne farger, eller maskinens (på Omarchy: temaet som gjelder) | `ekorn`, `computer` | `ekorn` |
| `density` | Hvor mye luft det er mellom delene | `compact`, `normal`, `airy` | `normal` |
| `width` | Vinduets bredde når det åpnes, i punkter | 720 til 4000 | 1100 |
| `height` | Vinduets høyde når det åpnes, i punkter | 520 til 3000 | 760 |
| `sidebar` | Om fristene står framme i sidefeltet når vinduet åpnes | `true` eller `false` | `true` |
| `done_open` | Om lista «Det som er gjort så langt» står utbrettet i veiviseren | `true` eller `false` | `false` |
| `buttons` | Brukes ikke lenger: årskortet viser stegene i årets egen rekkefølge. Verdien godtas, så en eldre `look.json` fortsatt virker | en liste med `veiviser`, `bilag`, `gjennomgang`, `protokoll`, `tallgrunnlag`, `filer`, `send`, `kontroller`, `laas` | den rekkefølgen |
| `bar` | Knappene i linja nederst i oversikten, i rekkefølge. `innstillinger` er alltid med, og knappen for neste steg står alltid sist | en liste med `logg`, `innstillinger`, `oppdater`, `kommandoer` | `logg`, `innstillinger`, `oppdater` |
| `hide` | Det som skjules | en liste med `gjennomgang` (knappen), `kontroller` (knappen), `mappe` (stien i sidefeltet) | ingenting |
| `shortcuts` | Egne taster: handling og tast | se under | se under |
| `language` | Språket appen snakker. Det som går til myndighetene og regnskapsføreren er alltid på bokmål | `system` (følger maskinen), `nb` (bokmål), `en` (engelsk) | `system` |
| `words` | Egen ordlyd: tekst-id og tekst | se under | se under |

Årskortet er en liste over årets steg. Steget som er neste, er framhevet og har knappen sin, uansett `hide`; stegene etter det får knappene sine når de kan gjøres. `width`, `height` og `sidebar` brukes når vinduet åpnes; resten følger fila mens appen kjører.

## Bevegelse

Appene viser med små bevegelser hva som skjedde: neste spørsmål glir inn, framdriften glir, og et ferdig steg får haken sin. De er korte, og alt kan trykkes med en gang. Vil du ha det stille, slå på redusert bevegelse på maskinen: i GNOME og på Mac under Tilgjengelighet i innstillingene, og i Windows ved å slå av animasjonseffekter samme sted. Appen følger det, og har ikke et eget felt for det.

## Eksempler

Større tekst i en smalere kolonne, mørkt:

```json
{ "text": 19, "column": 560, "theme": "dark" }
```

Bilag først på årskortet, uten knappen for kontroll, med egne ord og en egen tast:

```json
{
  "buttons": ["bilag", "veiviser"],
  "hide": ["kontroller"],
  "words": { "kort.bilag": "Kvitteringer", "veiviser.tittel": "Regnskapet for {aar}" },
  "shortcuts": { "logg": "ctrl+h", "oppdater": "-" }
}
```

## Taster (`shortcuts`)

Et objekt med handling og tast. En tast skrives som `ctrl+l`, `ctrl+shift+p`, `alt+b`, `f5` eller `escape`: null eller flere av `ctrl`, `alt` og `shift`, og så én tast (en bokstav, et tegn, eller `enter`, `space`, `tab`, `escape`, `backspace`, `delete`, `up`, `down`, `left`, `right`, `home`, `end`, `pageup`, `pagedown`, `f1` til `f12`). `"-"` gir handlingen ingen tast. En tast som skriver i tekstfeltene (en bokstav alene, `enter`, `space`) kan ikke brukes uten `ctrl` eller `alt`, og to handlinger kan ikke ha samme tast.

| Handling | Hva den gjør | Ekorns egen tast |
|---|---|---|
| `kommandoer` | Vis alle kommandoer | `ctrl+shift+p` |
| `neste` | Gå til neste steg | `ctrl+n` |
| `oversikt` | Tilbake til alle år | `escape` |
| `logg` | Vis loggen | `ctrl+l` |
| `innstillinger` | Innstillinger | `ctrl+,` |
| `oppdater` | Oppdater | `f5` |
| `frister` | Vis eller skjul fristene | `ctrl+b` |
| `svar` | Svar på spørsmålet i veiviseren | `ctrl+enter` |
| `angre` | Angre forrige svar i veiviseren | `ctrl+z` |
| `kalender` | Legg fristene i kalenderen | ingen |
| `lagring` | Lagring og kopier | ingen |
| `bytt_selskap` | Åpne et annet selskap | `ctrl+o` |
| `brev` | Brev om gebyr eller tvangsmulkt | ingen |

## Ordlyd (`words`)

Et objekt med tekst-id og ny tekst. Reglene:

- Bare id-ene i tabellen under kan brukes. En ukjent id avviser hele endringen.
- Teksten er én linje, høyst 400 tegn, og ikke tom.
- Står det plassholdere i Ekorns egen tekst, som `{aar}`, må den nye teksten ha nøyaktig de samme.
- Behold meningen. Teksten skal fortsatt si hva knappen gjør: appen er for en som ikke er regnskapsfører, og skal være klar og udramatisk.

Tekstene der noe sendes, låses, sikres, får en nøkkel eller bekreftes har id, men kan **ikke** byttes, av noen: id-ene som begynner med `send.`, `laas.`, `kort.send`, `kort.laas`, `kort.sikre`, `kort.lag_nokkel`, `kort.velg_mappe`, `kort.filer`, `kort.tallgrunnlag`, `kort.protokoll`, `protokoll.`, `tallgrunnlag.`, `veiviser.gjenstaar.laas` og `veiviser.gjenstaar.filer`. En endring som prøver, avvises. Står de i fila fra før, brukes de ikke, og appen sier fra: en assistent som har lest tekst den ikke burde stole på, skal ikke kunne kalle «Send» for «Avbryt».

Tekster som **ikke** har id, og derfor ikke kan byttes: spørsmålene, valgene og forklaringene i veiviseren, alle advarsler («Kan ikke velges», «Merk særlig», advarselen før et år låses, «Et låst år er endret»), avvik og funn, hvor mange bilag som mangler, setningen om at Ekorn er et hjelpeverktøy og ikke en regnskapsfører, og alt som føres i loggen.

| Id | Ekorns egen tekst |
|---|---|
| `oversikt.undertittel` | Regnskapet for et passivt holdingselskap, år for år. |
| `oversikt.aar` | Regnskapsår |
| `oversikt.ingen_aar` | Ingen regnskapsår ennå. Veiviseren begynner med fila fra banken for {aar}, og stiller spørsmålene derfra. |
| `oversikt.start` | Start her: fyll inn selskapet, eieren og åpningsbalansen. Hvert felt har en forklaring. |
| `oversikt.lag_selskap` | Fyll inn selskapet |
| `oversikt.neste_steg` | Neste steg |
| `oversikt.status` | Status |
| `oversikt.ferdig` | Ferdig. Året er låst og sikret. |
| `oversikt.aapent` | Åpent |
| `oversikt.laast` | Låst |
| `oversikt.laast_sikret` | Låst og sikret |
| `oversikt.gjort` | Gjort |
| `oversikt.ikke_gjort` | Ikke gjort |
| `oversikt.neste_her` | Neste steg |
| `oversikt.logg` | Logg |
| `oversikt.logg.hjelp` | Vis hva som er gjort, kontrollert og skrevet |
| `oversikt.innstillinger` | Innstillinger |
| `oversikt.innstillinger.hjelp` | Språk, farger, tekststørrelse og hva som vises |
| `oversikt.oppdater` | Oppdater |
| `oversikt.oppdater.hjelp` | Les mappa på nytt, hvis noe er endret utenfor Ekorn |
| `oversikt.kommandoer` | Kommandoer |
| `oversikt.kommandoer.hjelp` | Søk i alt som kan gjøres nå |
| `oversikt.neste` | Neste steg for {aar} |
| `oversikt.neste.hjelp` | Åpne neste steg på årskortet |
| `oversikt.frister.hjelp` | Vis eller skjul fristene |
| `kort.veiviser` | Åpne veiviseren |
| `kort.veiviser.ny` | Før året |
| `kort.veiviser.hjelp` | Før året fra bankens transaksjoner, ett spørsmål om gangen |
| `kort.bilag` | Legg ved bilag |
| `kort.bilag.hjelp` | Se hva året trenger av dokumentasjon, og legg det ved |
| `kort.gjennomgang` | Vis gjennomgangen |
| `kort.gjennomgang.hjelp` | Alt regnskapsføreren trenger for å se over året, samlet på ett sted |
| `kort.protokoll` | Lag protokoll |
| `kort.protokoll.hjelp` | Lag protokollen for generalforsamlingen |
| `kort.tallgrunnlag` | Lag tallgrunnlag |
| `kort.tallgrunnlag.hjelp` | Samle tallene til innsendingen |
| `kort.filer` | Lag filene til myndighetene |
| `kort.filer.hjelp` | Lag filene som sendes inn. Ingenting sendes. |
| `kort.kontroller` | Kontroller regnskapet |
| `kort.kontroller.hjelp` | Kjør kontrollen på nytt, og skriv spesifikasjoner og SAF-T |
| `kort.laas` | Lås året |
| `kort.laas.hjelp` | Lås når året er sendt inn og bekreftet. Et låst år kan ikke endres. |
| `kort.lag_nokkel` | Lag nøkkelen til kopiene |
| `kort.velg_mappe` | Velg mappe for kopien … |
| `kort.sikre` | Lag kryptert kopi |
| `kort.sikre.velg` | Mappe for sikkerhetskopier |
| `kort.sikre.legges` | Kopien legges i {sti} |
| `kort.send` | Send inn |
| `kort.send.hjelp` | Send filene til myndighetene fra appen, med Maskinporten |
| `send.tittel` | Send inn {aar} |
| `send.undertittel` | Ingenting sendes før du velger det. Da sender Ekorn dokumentene slik de er laget, og du ser hvert steg mens det skjer. |
| `send.maskinporten` | Maskinporten |
| `send.maskinporten.klar` | Satt opp |
| `send.maskinporten.mangler` | Ikke satt opp |
| `send.maskinporten.hva` | Myndighetene slipper bare inn et program som selskapet har gitt en nøkkel. Ordningen heter Maskinporten og drives av Digdir. Dette gjøres én gang. |
| `send.steg.noekkel` | 1. Lag nøkkelen. Den hemmelige delen blir liggende på denne maskinen, i {mappe}, og vises aldri. |
| `send.maskinporten.noekkel_finnes` | Nøkkelen er laget. Den offentlige delen: {fil} |
| `send.lag_noekkel` | Lag nøkkelen |
| `send.steg.klient` | 2. Lag en klient i Digdirs selvbetjening for Maskinporten (sjolvbetjening.samarbeid.digdir.no), med tilgang til aksjonærregisteroppgaven og Altinn. |
| `send.maskinporten.last_opp` | Last opp den offentlige nøkkelen på klienten: {fil} |
| `send.steg.id` | 3. Skriv inn klient-ID-en og nøkkel-ID-en (kid) du fikk der, og lagre. |
| `send.klient_id` | Klient-ID |
| `send.kid` | Nøkkel-ID (kid) |
| `send.lagre` | Lagre |
| `send.steg.proev` | 4. Prøv innloggingen. Ingenting sendes til myndighetene. |
| `send.maskinporten.les_mer` | Veiledningen står i docs/maskinporten.md. |
| `send.maskinporten.oppsatt` | Klient {klient}. |
| `send.maskinporten.filer` | Nøkkelen og oppsettet ligger i {mappe}. |
| `send.proev` | Prøv innloggingen |
| `send.proev.hjelp` | Logg inn i Maskinporten uten å sende noe til myndighetene |
| `send.hva` | Det som sendes |
| `send.aksjonaerregister` | Aksjonærregisteroppgaven (RF-1086) |
| `send.aksjonaerregister.til` | Til Skatteetaten. |
| `send.aarsregnskap` | Årsregnskapet |
| `send.aarsregnskap.til` | Til Regnskapsregisteret, gjennom Altinn. Du signerer selv i Altinn etterpå. |
| `send.skattemelding` | Skattemeldingen |
| `send.skattemelding.til` | Til Skatteetaten, med næringsspesifikasjonen. |
| `send.kommer` | Kommer senere |
| `send.kommer.tekst` | Ekorn kan ikke sende skattemeldingen ennå. Den leveres fra et regnskaps- eller årsoppgjørsprogram. |
| `send.ikke_sendt` | Ikke sendt |
| `send.ikke_klar` | Kan ikke sendes nå |
| `send.proevd` | Prøvd mot testmiljøet |
| `send.sendt` | Sendt |
| `send.endret` | Endret etter sending |
| `send.sendt_da` | Sendt til {miljo} {tid}. |
| `send.lastet_opp` | Lastet opp til {miljo} {tid}, og venter på signering i Altinn. |
| `send.referanse` | Referanse: {referanse}. |
| `send.filer` | Dette sendes: |
| `send.miljo.test` | Mottaker: testmiljøet. En prøve, ikke levert på ordentlig. |
| `send.miljo.prod` | Mottaker: produksjon. Dette er den ekte innsendingen. |
| `send.sett_opp_foerst` | Sett opp Maskinporten over før du sender. |
| `send.knapp` | Send |
| `send.knapp.igjen` | Send på nytt |
| `send.sender` | Sender … |
| `send.logg` | Det som skjer |
| `send.kopier.hjelp` | Kopier linjene, uten fødselsnummer |
| `send.signer` | Signer i Altinn |
| `send.signer.tekst` | Årsregnskapet er ikke levert før du har signert det i Altinn med BankID. |
| `send.signer.aapnet_ikke` | Altinn kunne ikke åpnes. Gå til Altinn-innboksen i nettleseren. |
| `send.bekreft.tittel` | Send inn: {hva} |
| `send.bekreft.test` | Dette sendes til testmiljøet til {mottaker}, ikke på ordentlig. Skriv «send» for å sende. |
| `send.bekreft.felt` | Skriv «send» |
| `send.bekreft.felt.prod` | Skriv organisasjonsnummeret |
| `send.sendes_naa` | Sendes nå |
| `send.usikker` | Usikker |
| `send.usikker.tekst` | Ekorn fikk ikke et klart svar, så innsendingen kan ha kommet fram likevel. Se etter den i Altinn-innboksen, og velg under hva du fant. Bare det siste forsøket teller, ikke en eldre innsending. |
| `send.aapne_innboks` | Åpne Altinn-innboksen |
| `send.ligger_der` | Den ligger der |
| `send.ligger_ikke_der` | Den ligger ikke der |
| `send.sett_i_altinn` | Du har sett at den ligger i Altinn. |
| `send.rettes_i_altinn` | Årsregnskapet sendes ikke på nytt herfra. Må noe rettes, gjør du det i Altinn. |
| `send.annet_sted` | Sendes fra et annet vindu eller terminalen. Vent til den sendingen er ferdig. |
| `side.frister` | Frister |
| `side.frist` | {dato} · for {aar} |
| `side.dager_igjen` | {dager} dager igjen |
| `side.laaste` | Låste år |
| `side.kontroller_laaste` | Kontroller at låste år er uendret |
| `side.mappe` | Mappe: {sti} |
| `felles.alle_aar` | Alle år |
| `felles.alle_aar.hjelp` | Tilbake til oversikten |
| `felles.avbryt` | Avbryt |
| `felles.kopier` | Kopier |
| `felles.kopiert` | Kopiert til utklippstavla |
| `veiviser.tittel` | Før {aar} |
| `veiviser.undertittel` | Veiviseren |
| `veiviser.framdrift` | {gjort} av {alt} steg |
| `veiviser.laast.tittel` | {aar} er låst |
| `veiviser.laast.tekst` | Året er sendt inn og låst, og endres ikke. Er noe feil: det som er levert, rettes hos dem som fikk det, og regnskapet i det åpne året. Ekorn kan ikke føre en slik rettelse ennå: spør en regnskapsfører. |
| `veiviser.kan_ikke_starte` | Veiviseren kan ikke starte |
| `veiviser.bank.tittel` | Hent transaksjonene fra banken |
| `veiviser.bank.tekst` | Logg inn i nettbanken og last ned alle transaksjonene på selskapets konto fra 01.01.{aar} til 31.12.{aar} som CSV-fil. Velg så fila her. Ekorn kopierer den inn i mappa for {aar}, og fila fra banken blir stående urørt. |
| `veiviser.bank.lokalt` | Ekorn leser fila på denne maskinen. Ingenting sendes noe sted. |
| `veiviser.bank.velg` | Velg fila fra banken … |
| `veiviser.bank.dialog` | Fila fra banken |
| `veiviser.bank.filter` | CSV-filer |
| `veiviser.megler.tittel` | Hent bevegelsene fra megleren |
| `veiviser.megler.inngang` | Selskapet hadde {belop} hos megler 01.01.{aar}, i innskudd og børsnoterte aksjer. Skjedde det ingenting der i {aar}, skal fila bare ha overskriften. |
| `veiviser.megler.tekst` | Ekorn fører kontoen hos megleren fra en fil med bevegelsene der i {aar}: innskudd, uttak, kjøp, salg, utbytte, renter og gebyr, én linje for hver. Lag fila fra oversikten over transaksjoner hos megleren, og velg den her. Oppsettet står i docs/megler.md. Ekorn fører bare aksjer i norske børsnoterte selskaper: er det noe annet på kontoen, må en regnskapsfører føre året. |
| `veiviser.megler.velg` | Velg fila fra megleren … |
| `veiviser.megler.dialog` | Fila fra megleren |
| `veiviser.lov` | Lov: {lov} |
| `veiviser.svar` | Svar |
| `veiviser.svar.hjelp` | Lagre svaret og gå videre. Velg et alternativ først. |
| `veiviser.angre` | Angre forrige svar |
| `veiviser.angre.hjelp` | Ta tilbake det siste svaret. Spørsmålet stilles på nytt. |
| `veiviser.ta_tilbake` | Ta tilbake svaret |
| `veiviser.lagres` | Svarene lagres etter hvert. Du kan gå ut av veiviseren og fortsette senere. |
| `veiviser.felt.belop` | {ledetekst} (kroner) |
| `veiviser.felt.belop_valgfritt` | {ledetekst} (kroner, kan stå tomt) |
| `veiviser.felt.dato` | {ledetekst} (DD.MM.ÅÅÅÅ) |
| `veiviser.felt.valgfritt` | {ledetekst} (kan stå tomt) |
| `veiviser.besvart.tittel` | Alle spørsmål er besvart |
| `veiviser.besvart.tekst` | Se over tallene. Stemmer de, skriver Ekorn regnskapet for {aar} og kontrollerer det. |
| `veiviser.skrevet.tittel` | Regnskapet er skrevet |
| `veiviser.skrevet.tekst` | Regnskapet for {aar} er skrevet fra svarene dine og kontrollert. |
| `veiviser.skriv` | Skriv regnskapet |
| `veiviser.skriv.hjelp` | Skriv regnskapet og kontroller det |
| `veiviser.merknader` | Merknader |
| `veiviser.gjenstaar` | Dette gjenstår |
| `veiviser.gjenstaar.bilag` | Legg ved bilagene: {paakrevd} påkrevde og {anbefalt} anbefalte (knappen «Legg ved bilag»). |
| `veiviser.gjenstaar.gjennomgang` | La gjerne regnskapsføreren se over året (knappen «Vis gjennomgangen» på årskortet). |
| `veiviser.gjenstaar.protokoll` | Lag protokollen for generalforsamlingen. |
| `veiviser.gjenstaar.filer` | Lag tallgrunnlaget og filene til myndighetene. |
| `veiviser.gjenstaar.laas` | Lås {aar} når alt er sendt inn og bekreftet. |
| `veiviser.ferdige` | Det som er gjort så langt ({n} steg) |
| `veiviser.regel` | Avgjort av regelen. {grunn} |
| `bilag.tittel` | Bilag for {aar} |
| `bilag.undertittel` | Dokumentasjonen bak regnskapet |
| `bilag.lov` | Det som er bokført, skal kunne dokumenteres, og bilagene tas vare på i fem år (bokføringsloven § 10 og § 13). Bankgebyrer og bankrenter trenger ikke eget bilag. |
| `bilag.kopieres` | Ekorn tar en kopi av fila. Originalen røres ikke, og kopien blir med når året låses og sikres. |
| `bilag.ingen` | Ingen bilag ennå. Før året med veiviseren først, så viser Ekorn hva året trenger. |
| `bilag.alle` | Alle påkrevde bilag er lagt ved. |
| `bilag.paakrevd` | Påkrevd |
| `bilag.anbefalt` | Anbefalt |
| `bilag.lagt_ved` | Lagt ved: {fil} |
| `bilag.legg_ved` | Legg ved … |
| `bilag.legg_ved_til` | Legg ved en fil til … |
| `bilag.velg` | Velg bilaget |
| `bilag.veiviser` | Til veiviseren |
| `gjennomgang.tittel` | Gjennomgang {aar} |
| `gjennomgang.undertittel` | Alt en regnskapsfører trenger for å se over året, uten fødselsnummer. Lagre den som fil, og send den selv. |
| `gjennomgang.lagre` | Lagre som fil … |
| `gjennomgang.lagre.hjelp` | Lagre gjennomgangen som en fil du kan sende til regnskapsføreren |
| `gjennomgang.lagre.dialog` | Lagre gjennomgangen |
| `gjennomgang.kopier.hjelp` | Kopier gjennomgangen som Markdown |
| `logg.tittel` | Logg |
| `logg.undertittel` | Det som er gjort, kontrollert og skrevet, nyeste først. |
| `logg.kopier.hjelp` | Kopier loggen som tekst |
| `protokoll.tittel` | Protokoll for {aar} |
| `protokoll.tekst` | Protokollen godkjenner årsregnskapet for {aar} og vedtar hva som skjer med resultatet. Ekorn lager den fra det kontrollerte regnskapet. Skriv inn datoen generalforsamlingen ble holdt. Er den ikke holdt ennå, hold den først: når ingen aksjeeiere motsetter seg det, trengs det ikke noe fysisk møte (aksjeloven § 5-7). |
| `protokoll.felt` | Møtedato (DD.MM.ÅÅÅÅ) |
| `protokoll.knapp` | Lag protokollen |
| `tallgrunnlag.tittel` | Tallgrunnlag for {aar} |
| `tallgrunnlag.tekst` | Ett tall står ikke i regnskapet: formuesverdien av aksjene selskapet eier per 31.12.{aar}, i {poster}. Verdien per aksje står i aksjeoppgaven (RF-1088) fra Skatteetaten. Skriv verdien av alle aksjene til sammen: verdien per aksje ganger antallet. Kostprisen er ikke formuesverdien. Vet du den ikke ennå, skriv «vet ikke»: aksjonærregisteroppgaven trenger den ikke. |
| `tallgrunnlag.felt` | Formuesverdi i kroner |
| `tallgrunnlag.knapp` | Lag tallgrunnlaget |
| `laas.tittel` | Låse {aar}? |
| `laas.knapp` | Lås {aar} |
| `kommandoer.tittel` | Kommandoer |
| `kommandoer.sok` | Hva vil du gjøre? |
| `tips.skrevet` | Regnskapet er skrevet. Bilagene er neste: det som er ført skal kunne dokumenteres. |
| `tips.skrevet.knapp` | Åpne bilagene |
| `oppsett.tittel` | Innstillinger |
| `oppsett.spraak` | Språk |
| `oppsett.spraak.hjelp` | Det som går til myndighetene og regnskapsføreren er alltid på bokmål. |
| `oppsett.spraak.system` | Som maskinen |
| `oppsett.utseende` | Utseende |
| `oppsett.farger` | Farger |
| `oppsett.farger.hjelp` | Ekorns egne, som på nettsiden, eller maskinens. |
| `oppsett.farger.ekorn` | Ekorn |
| `oppsett.farger.maskinen` | Denne maskinen |
| `oppsett.tema` | Lyst eller mørkt |
| `oppsett.tema.system` | Følger maskinen |
| `oppsett.tema.lys` | Lyst |
| `oppsett.tema.mork` | Mørkt |
| `oppsett.aksent` | Aksentfarge, f.eks. #2F63B0 (tom for Ekorns egen) |
| `oppsett.tekst` | Tekst |
| `oppsett.tekst.hjelp` | Appen er mest tekst, så disse valgene avgjør det meste av utseendet. |
| `oppsett.storrelse` | Tekststørrelse |
| `oppsett.storrelse.hjelp` | I punkter. Ekorns egen er 17. |
| `oppsett.linje` | Linjeavstand |
| `oppsett.linje.hjelp` | I forhold til tekststørrelsen. Ekorns egen er 1,5. |
| `oppsett.skala` | Overskrifter |
| `oppsett.skala.hjelp` | Hvor mye større hver overskrift er enn den under. Ekorns egen er 1,2. |
| `oppsett.kolonne` | Bredde på teksten |
| `oppsett.kolonne.hjelp` | I punkter. Ekorns egen er 640. |
| `oppsett.skrift` | Skrift, ved navnet den har på maskinen (tom for systemets egen) |
| `oppsett.tetthet` | Tetthet |
| `oppsett.tetthet.hjelp` | Hvor mye luft det er mellom delene. |
| `oppsett.tetthet.kompakt` | Kompakt |
| `oppsett.tetthet.normal` | Normal |
| `oppsett.tetthet.luftig` | Luftig |
| `oppsett.vises` | Hva som vises |
| `oppsett.vises.hjelp` | Stegene året må gjennom kan ikke skjules, og advarsler og avvik vises alltid. |
| `oppsett.vis.taster` | Tastene ved siden av knappene |
| `oppsett.vis.tips` | Tips |
| `oppsett.vis.tips.hjelp` | Korte forslag i hjørnet. De forsvinner av seg selv. |
| `oppsett.vis.frister` | Fristene i sidefeltet |
| `oppsett.vis.frister.hjelp` | Av: sidefeltet åpnes med knappen øverst til venstre. |
| `oppsett.vis.gjennomgang` | Knappen «Vis gjennomgangen» |
| `oppsett.vis.gjennomgang.hjelp` | Den samlede oversikten til regnskapsføreren. |
| `oppsett.vis.kontroller` | Knappen «Kontroller regnskapet» |
| `oppsett.vis.kontroller.hjelp` | Regnskapet kontrolleres uansett hver gang det skrives. |
| `oppsett.vis.mappe` | Mappa regnskapet ligger i |
| `oppsett.vis.ferdige` | Det som er gjort så langt står utbrettet i veiviseren |
| `oppsett.fil` | For en AI-assistent, eller for hånd |
| `oppsett.fil.hjelp` | Alt over, og mer til (rekkefølgen på knappene, taster, ordlyden på knapper og hjelpetekster), står i én fil. Appen følger den mens den kjører. Fila kan bare endre det appen tegner: aldri regnskapet, og aldri skjule en advarsel eller et avvik. |
| `oppsett.fil.rad` | Utseendefila |
| `oppsett.fil.aapne` | Åpne … |
| `oppsett.fil.forklaring` | Hvert felt er forklart i docs/ui-innstillinger.md |
| `oppsett.fil.terminal` | Fra terminalen: ekorn-app utseende viser feltene, og --sett endrer dem. |
