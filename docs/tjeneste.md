# Hjelpeprogrammet `ekorn-tjeneste`

Appene for Mac (SwiftUI) og Windows (WinUI 3) har ingen logikk selv. De starter `ekorn-tjeneste`, snakker med det over standard inn og ut, og tegner det de får. Alt som avgjøres (hva som er neste steg, hva som står på hvert kort, om noe kan sendes, hva hver tekst er på språket eieren har valgt) avgjøres i kjernen, `crates/core/src/vindu`, som GTK-appen på Linux også bruker. Da viser de tre appene det samme.

Dette dokumentet er hele kontrakten. Koden ligger i `crates/tjeneste`, og testen `crates/tjeneste/tests/okt.rs` er en hel økt fra en tom mappe til en sending i testmiljøet.

## Grunnreglene

- **Ingen nettverksport.** Programmet leser én forespørsel per linje på standard inn og skriver ett svar eller én hendelse per linje på standard ut. Hver linje er ett JSON-objekt i UTF-8. Ingenting annet skrives på standard ut. Feilmeldinger fra Rust selv (panikk) går til standard feil.
- **Hele tilstanden i hvert svar.** Hvert svar og hver hendelse har `state` med alt som trengs for å tegne skjermen som er åpen. Appen husker ingenting selv utover det som er på skjermen akkurat nå (tekst i et felt som ikke er sendt, hvilket valg som er krysset av).
- **Teksten er ferdig.** All tekst eieren ser, står i tilstanden på språket som gjelder, med eierens egen ordlyd fra `look.json`. Appen oversetter ingenting. Unntaket er feilmeldinger om selve protokollen (ukjent kommando, felt som mangler): de er på engelsk, til den som skriver appen, og skal aldri vises for eieren i en ferdig app.
- **Mappa.** Regnskapsmappa kommer fra miljøvariabelen `EKORN_MAPPE` når programmet starter, eller fra kommandoen `open`. Uten mappe er `state.mappe` `null`.
- **Et låst år endres aldri.** Finnes `<år>/laast.json`, avviser programmet hver kommando som ville endret året, med en feil som sier at året er låst.
- **Ingenting går ut av maskinen uten at en kommando ber om det.** Bare disse går på nett: `skjema_sok`, `skjema_hent`, `skjema_regnskap` (Brønnøysundregistrene), `send_proev` (Maskinporten), `send` (myndighetene), og `lager_proev`, `lager_sikre`, `lager_kontroller`, `lager_hent`, `lager_spoer` og `lager_ta_plass` (lagringsstedene). Alle er jobber (se under). `lager_mappe`, `lager_s3` og `lager_invitasjon` legger til et sted uten å gå på nett, og starter så jobben `lager_proev` for det, som knappen «Legg til og prøv» i GTK-appen.
- **Ingenting sendes til myndighetene uten bekreftelsen eieren skrev.** `send` krever feltet `bekreftelse` med det eieren selv skrev inn: `send` i testmiljøet, organisasjonsnummeret i produksjon. Appen skal aldri fylle det inn selv. Kjernen sjekker det en gang til.
- **Ingen hemmeligheter i tilstanden.** Fødselsnummer, den private nøkkelen til Maskinporten, nøkkelen til de krypterte kopiene og kodene til lagringsstedene står aldri i `state`. Nøkkelen til kopiene gis bare som svar på `lager_noekkel`, når eieren ber om den.
- **Slutt.** Når standard inn lukkes, avslutter programmet, men først når en jobb som går er ferdig, så en sending aldri stoppes halvveis. Appen bør vente på at prosessen avslutter.

## Starte programmet

```text
ekorn-tjeneste
```

Ingen argumenter. Miljøvariablene er de samme som for `ekorn` og `ekorn-app`:

| Variabel | Hva |
|---|---|
| `EKORN_MAPPE` | Regnskapsmappa |
| `EKORN_UTSEENDE` | Mappa med `look.json` og lista over mapper som er brukt (ellers `~/.local/share/ekorn`, med `USERPROFILE` i stedet for `HOME` på Windows) |
| `EKORN_SPRAK` | `nb` eller `en`. Går foran `look.json` |
| `EKORN_OPPSETT` | Mappa med nøkkelen og oppsettet for Maskinporten |
| `EKORN_NOKKEL` | Nøkkelfila til de krypterte kopiene |
| `EKORN_LAGER` | Mappa med oppsettet for lagringsstedene |

Windows-appen (`apps/windows`) leser i tillegg `EKORN_TJENESTE`, stien til hjelpeprogrammet, men bare i en utviklerbygg (`Debug`; ellers, og alltid i appen som deles ut, `ekorn-tjeneste.exe` ved siden av `ekorn-app.exe`, så en miljøvariabel ikke kan bytte ut kjernen som låser og sender; Mac-appen likt), og `EKORN_VIS`, en skjerm eller dialog den åpner straks, til skjermbilder (`veiviser`, `bilag`, `gjennomgang`, `send`, `logg`, `lagring`, `skjema`, `innstillinger`, `bytt_selskap`, `brev`, `protokoll`, `laas`, `tallgrunnlag`, `send-dialog`, `til-produksjon`, `kommandoer`, `kalender`, `velkommen`). `scripts/demo-mapper.sh <ekorn-tjeneste> <mappe>` lager mapper med eksempelselskapet i hver tilstand.

Bygget med `--features falsk-transport` svarer en falsk transport i stedet for Maskinporten og myndighetene, for skjermbilder. Ingenting sendes da. En slik utgave skal aldri gis til en eier: den skriver kvitteringer for sendinger som ikke har skjedd.

## Forespørsel og svar

```text
-> {"id":1,"cmd":"open","path":"C:\\Users\\kari\\Regnskap"}
<- {"id":1,"ok":true,"result":null,"state":{…}}
-> {"id":2,"cmd":"protokoll","aar":2025}
<- {"id":2,"ok":false,"error":"Ingen møtedato er skrevet inn. Protokollen er ikke laget.","state":{…}}
```

- `id`: et tall appen velger. Svaret har samme `id`. Svarene kommer i samme rekkefølge som forespørslene.
- `cmd`: kommandoen. Resten av feltene står under hver kommando. Felt som ikke brukes, kan sendes eller utelates.
- `ok: true`: kommandoen er gjort. `result` er det kommandoen ga tilbake (ofte en tekst eller `null`).
- `ok: false`: ingenting er gjort, eller kommandoen ble stoppet med en grunn. `error` er grunnen, med vanlige ord. `state` følger med også her.
- En linje som ikke er JSON, eller har galt format, gir `{"id":0,"ok":false,"error":"Bad request: …"}` uten `state`.
- En tom linje overses.

Et `result` på formen `{"dialog": {…}}` betyr at steget trenger et svar fra eieren først. Ingenting er gjort. Vis dialogen (se «Dialogene»), og send kommandoen i `dialog.cmd` med svaret.

## Hendelser

Hendelser kommer uten at appen har spurt, og har ingen `id`.

| Hendelse | Når | Felt |
|---|---|---|
| `linje` | Mens noe sendes: én linje for hvert kall så snart svaret er kommet | `jobb`, `tekst`, `state` |
| `ferdig` | En jobb er ferdig | `jobb`, `ok`, `result` eller `error`, `state` |

```text
<- {"event":"linje","jobb":"send","tekst":"Maskinporten: token hentet (200)","state":{…}}
<- {"event":"ferdig","jobb":"send","ok":true,"result":"…","state":{…}}
```

### Jobbene

Det som tar tid, går i en egen tråd: `finn_bilag`, `regnskapsforer_pakke`, `skjema_sok`, `skjema_hent`, `skjema_regnskap`, `send_proev`, `send`, `lager_proev`, `lager_sikre`, `lager_arbeidskopi`, `lager_kontroller`, `lager_hent`, `lager_spoer` og `lager_ta_plass`. Kommandoen svarer med en gang (`ok: true`, jobben er startet), og `state.jobb` er navnet på jobben til hendelsen `ferdig` kommer. Det går én jobb om gangen: en ny jobb, `open` eller `send_miljo` mens en jobb går, gir `ok: false`. Andre kommandoer kan sendes mens en jobb går. Vis gjerne en spinner så lenge `state.jobb` ikke er `null`.

## Tilstanden

`state` har alltid:

| Felt | Hva |
|---|---|
| `sprak` | `nb` eller `en`: språket teksten er på |
| `utseende` | Hele `look.json` slik den gjelder (`text`, `line`, `scale`, `column`, `font`, `accent`, `keys`, `tips`, `theme`, `colours`, `density`, `width`, `height`, `sidebar`, `done_open`, `buttons`, `bar`, `hide`, `shortcuts`, `language`, `words`). Se `docs/ui-innstillinger.md` |
| `tekster` | Hver tekst-id i `look.json` (`felles.avbryt`, `felles.kopier`, `oppsett.tittel`, …) med teksten på språket som gjelder, og eierens egen ordlyd. Til knapper og overskrifter rundt det tilstanden ellers har ferdig. `{navn}` i teksten fyller appen inn selv |
| `taster` | `[{handling, navn, tast}]`: hver handling som kan ha en tast, navnet, og tasten slik den vises (`Ctrl+N`), eller `null`. På Mac viser appen Cmd for Ctrl |
| `jobb` | Jobben som går, eller `null` |
| `proeve` | `true` bare i hjelpeprogrammet til skjermbildene (`falsk-transport`). Appen gjør bare da det krokene i `docs/app.md` ber om (`EKORN_SKJEMA_LAGRE` og de andre for skjemaet) |
| `farger` | `null` når eieren har valgt maskinens farger (`colours: "computer"`). Ellers `{lys, mork}`, hver `{grunn, side, hevet, blekk, aksent, paa_aksent}` som `#rrggbb`: Ekorns egne, med eierens `accent`. `grunn` er vinduet, `side` der det leses, `hevet` kort og dialoger, `blekk` teksten, og `paa_aksent` teksten oppå aksenten. `utseende.theme` sier om det er lyst, mørkt eller som maskinen |
| `mappe` | `null` uten mappe, ellers `{path, vist, selskap}`: hele stien, stien kort (`~/Regnskap`) og selskapets navn |

Uten mappe har `state` også `siste_mapper`: `[{path, navn, vist}]`, mappene som er brukt før (nyeste først, `vist` er stien kort), og `velkommen`: `{tittel, undertittel, tekst, siste_tittel, velg, velg_dialog}`, det appen viser før en mappe er åpnet. `velg` åpner en mappevelger med tittelen `velg_dialog` og sender `open`. Startes appen uten `EKORN_MAPPE`, åpner den gjerne den første i `siste_mapper`, som GTK-appen gjør. Med mappe har den også:

| Felt | Hva |
|---|---|
| `skjerm` | `{navn, aar}`: skjermen som er åpen. `navn` er `oversikt`, `veiviser`, `bilag`, `gjennomgang`, `logg`, `send` eller `lagring`. `aar` er 0 for `oversikt`, `logg` og `lagring` |
| `sidefelt` | Fristene og de låste årene (under) |
| `oversikt` | Oversikten med årskortene (under). Står alltid, også når en annen skjerm er åpen |
| `kommandoer` | `[{id, aar, navn, tast}]`: alt som kan gjøres, til en kommandopalett. Uten `aar` er `id` en handling fra `taster` (`neste`, `logg`, `kalender`, …); med `aar` er det en knapp på årskortet (send `knapp`). Appen tar bort det som ikke kan gjøres der eieren står, som `svar` uten et spørsmål |
| `side` | Skjermen som er åpen (under). `null` på oversikten |

`melding` overalt under er `null` eller `{tekst, feil}`: det siste som skjedde, og om det er en feil. Vis det som en melding, ikke som et varsel som går bort: det står til neste svar.

### `sidefelt`

```text
{ forfalte: null | {tittel, frister: [frist], hva_naa},
  frister_tittel, frister: [frist],
  kalender, kalender_hjelp,                 // knappen «Legg til i kalenderen» → cmd kalender
  laaste_tittel, kontroller_laaste,         // knappen → cmd kontroller_laaste
  laasmelding: melding,
  mappe: null | "Mappe: ~/…",              // null når eieren har skjult den
  bytt_selskap, bytt_selskap_hjelp }        // → dialog bytt_selskap
frist = {dager, enhet, hjelp, navn, under, snart}
```

Frister som har gått ut (`forfalte`), står sammenfoldet bak `tittel`, og dagene vises som en feil. `snart: true` er tre uker eller mindre: vis tallet som en advarsel. `enhet` («dag»/«dager») står under tallet.

### `oversikt`

```text
{ tittel, undertittel,                          // undertittel er tom når selskapet er fylt inn
  laast_endret: null | {tittel, funn: [tekst]},   // et låst år er endret: vis som en feil
  tilbud: [{id, tekst, knapp, framhevet, aar}],    // id: lag_selskap | fyll_inn | begynn
  startmelding: melding,
  aar_tittel,
  aar: [kort],                                     // nyeste først
  linje: [{handling, navn, hjelp, tast}],          // knappene nederst, fra look.json «bar»
  bunntekst }
```

Tilbudene: `lag_selskap` og `fyll_inn` åpner dialogen `skjema`; `begynn` er `vis` `veiviser` for `aar`. Den ene framhevede knappen på siden har tasten for `neste`.

**Årskortet:**

```text
kort = { aar, foert, laast, sikret,
         merke: {tekst, klasse},             // klasse: success | dim
         tast: bool,                         // dette året har tasten for «neste»
         rader: [rad],
         melding: melding,                   // svaret på det som nettopp ble gjort med året
         sikring: null | sikring,
         regnskapsforer: null | regnskapsforer }
rad = { id, tittel, tegn, merke, tegn_hjelp, neste, under, under_dempet, merknader,
        knapper: [{id, navn, hjelp, framhevet}] }
```

`rad.id` er `foer`, `bilag`, `regnskapsforer`, `generalforsamling`, `klar`, `send`, `laas`, eller for et låst år `laast` og `kopi`. `tegn` er `naa` (neste steg, `merke` ●), `gjort` (✓) eller `venter` (○). `neste` er hva neste steg er (bare på raden som er neste). `under` står under tittelen, dempet når `under_dempet`. `merknader` er knappen «Vis merknadene» når regnskapsføreren har åpne merknader: framhevet, og den åpner dialogen `merknader`. En knapp sender `knapp` med `knapp.id` og `aar`. Den framhevede knappen med `tast: true` på kortet har tasten for `neste`.

`sikring` (et låst år uten kryptert kopi):

```text
{nokkel: false, lag_nokkel}                        // knappen → cmd ny_nokkel
{nokkel: true, velg_mappe, dialog, sikre, mappe, legges}
```

Med nøkkel: «Velg mappe» viser en mappevelger med tittelen `dialog` og sender `sikremappe`; «Sikre» (`sikre`, framhevet, bare når `mappe` ikke er `null`) sender `sikre`. `legges` sier hvor kopien havner.

`regnskapsforer` (et ført år):

```text
{ linjer: [{tekst, advarsel}],
  pakke: {knapp, hjelp, dialog},                        // mappevelger → cmd regnskapsforer_pakke
  svar: null | {knapp, hjelp, filter, dialog} }         // filvelger (regnskapsforer.yaml) → cmd regnskapsforer_svar
```

### `side` for `veiviser`

```text
{ tittel, undertittel, framdrift: null | {gjort, alt}, kvittering: melding,
  innhold, ferdige: null | {tittel, aapen, steg: [steg]} }
steg = {id, tittel, utfall, grunn, flagg, assistent, ta_tilbake: null | angre}   // assistent: svaret er et forslag fra en assistent, vis det for seg
angre = {svar, knapp, hjelp}          // → cmd veiviser_angre med svar
```

`ferdige` er «Det som er gjort så langt», foldet ut når `aapen`. `innhold.slag` er én av:

| `slag` | Felt | Hva appen gjør |
|---|---|---|
| `laast` | `tittel`, `tekst` | Viser det. Året er låst |
| `bank` | `tittel`, `tekst`, `lokalt`, `knapp`, `dialog`, `filter` | Knappen åpner en filvelger (tittel `dialog`, filteret `filter`: CSV) og sender `veiviser_bank` |
| `megler` | `tittel`, `tekst`, `lokalt`, `knapp`, `dialog`, `filter`, `ta_tilbake` | Fila fra megleren mangler, og året føres ikke uten den. Som `bank`, men knappen sender `veiviser_megler`. `ta_tilbake` er en `angre` når det er et svar som ber om fila, ellers `null` |
| `kan_ikke_starte` | `tittel`, `feil` | Viser feilen |
| `utenfor` | `tittel`, `grunn`, `ta_tilbake` | Året er utenfor det Ekorn fører. `ta_tilbake` er en `angre` |
| `spoersmaal` | under | Spørsmålet |
| `ferdig` | under | Tallene før og etter at regnskapet skrives |

`spoersmaal`:

```text
{ id, tittel, tekst, hjelp: [tekst], lov, feil,
  valg: [{id, tekst, forklaring, utenfor, sperret, felt: [felt]}],
  svar, svar_hjelp, lagres, angre: null | angre }
felt = {id, ledetekst, slag, valgfritt, alternativer: [{id, tekst}]}
```

Ett valg om gangen (radioknapper). `utenfor` er en advarsel som alltid står ved valget: velges det, stopper veiviseren. Et valg med `sperret` kan ikke velges, og `sperret` sier hvorfor. Feltene vises når valget er valgt. `felt.slag` er `belop`, `tekst`, `dato` eller `valg` (en nedtrekksliste over `alternativer`; svaret er `id`). `feil` er kjernens feil på et svar som er gitt fra før. Knappen `svar` (tasten `svar`) sender `veiviser_svar`. `lagres` står under skjemaet.

`ferdig`:

```text
{ skrevet, tittel, tekst, noekkeltall: [{navn, belop}],
  merk: null | {tittel, linjer}, merknader: null | {tittel, linjer},
  skriv: null | {knapp, hjelp, erstatt, advarsel, bekreft},   // → cmd veiviser_skriv med erstatt (bekreft: en assistent har svart, dialogen `bekreft` kommer først)
  gjenstaar: null | {tittel, linjer},
  til_bilag: null | {knapp, hjelp},                     // framhevet → vis bilag
  angre }
```

Med `skriv.erstatt: true` ligger det et regnskap der som ikke er ført med veiviseren: knappen er en advarsel (rød), og `advarsel` står under den.

### `side` for `bilag`

```text
{ tittel, undertittel, om, kvittering: melding,
  status: null | {tekst, alt_er_der},       // vis som success når alt_er_der, ellers warning
  ingen, feil,
  bilag: [{nr, gjelder, lagt_ved, paakrevd, merke, mangler, dokument, hvorfor, filer, feil, knapp}],
  velg,                                     // tittelen på filvelgeren
  til_veiviseren: {knapp, hjelp},           // → vis veiviser
  finn: {knapp, hjelp, dialog} }            // mappevelger → cmd finn_bilag
```

Hvert bilag er et kort med ✓ når `lagt_ved`, ellers ○, og `merke` som en advarsel når `mangler`. Knappen `knapp` åpner en filvelger og sender `legg_ved` med `nr`.

### `side` for `gjennomgang` og `logg`

```text
gjennomgang: { tittel, undertittel, kvittering: melding, feil, funn, markdown, linjer, tekst,
               lagre: {knapp, hjelp, dialog, filnavn} }      // lagre-dialog → cmd gjennomgang_lagre
logg:        { tittel, undertittel, markdown, linjer, tekst }
```

`funn` står øverst som en feil, og kan ikke skjules. `linjer` er dokumentet ferdig delt opp: en liste med linjer, hver linje en liste med biter `{tekst, stiler}`. Stilene er `h1`, `h2`, `h3`, `bold`, `italic`, `code`, `quote`, `list`, `table` og `gap` (en tom linje). `markdown` er det samme som Markdown. `tekst` er hele dokumentet til «Kopier» (`tekster["felles.kopier"]`), uten fødselsnummer.

### `side` for `send`

```text
{ tittel, undertittel,
  oversikt: [{hva, status, til}],                      // hele bildet på ett sted, øverst
  miljo: null | {id, tekst, advarsel},                 // id: test | produksjon. advarsel: vis som warning
  annet_sted: null | tekst,                            // sendes fra et annet vindu nå: vis som en feil
  logg: null | {tittel, sender, linjer: [{tekst, feil}], tekst, kopier: {knapp, hjelp}},
  signer: null | signer,
  hva_tittel,
  rader: [rad],
  oppsett_foerst: bool,                                 // maskinporten står over radene, ellers under
  maskinporten }
signer = {url, tittel, tekst, knapp, aapnet_ikke}      // knappen åpner url i nettleseren
```

`logg.sender` står (med en spinner) mens noe sendes. Hver rad:

```text
{ hva, tittel, til, status, paa_ordentlig,
  merke: {tekst, klasse},                    // klasse: dim | accent | warning | success
  kvittering: null | tekst,
  filer_tittel, filer: [filnavn],
  merknad: null | {tekst, klasse},           // klasse: warning | dim
  usikker: null | {tekst, innboks, aapne_innboks, ligger_der, ligger_ikke_der, aktiv},
  knapp: null | {tekst, aktiv, framhevet},   // → dialog send med dokument = hva
  rettes_i_altinn: null | tekst,
  signer: null | signer }
```

`hva` er `aksjonaerregister`, `aarsregnskap` eller `skattemelding`. `status` er `sender`, `usikker`, `ikke_sendt`, `sendt_men_endret` eller `sendt`. Navnet får ✓ foran når `paa_ordentlig`, ellers ○. Ved `usikker` ser eieren etter i Altinn (`innboks` åpnes i nettleseren) og svarer med én av to knapper: `send_avklar` med `ligger_der` `true` eller `false`.

`maskinporten`:

```text
{ tittel, status: {tekst, klasse}, klar,
  felt: {klient_id, kid, lagre, aktiv, framhevet?},     // to tekstfelt og «Lagre» → cmd send_lagre_klient
  proev: {knapp, hjelp, aktiv},                         // → cmd send_proev
  svar: melding,
  // når klar:
  oppsatt, miljovalg: {ledetekst, valg: [{miljo, navn}], valgt, aktiv}, endre_klient, filer,
  // når ikke klar:
  hva, steg: {noekkel, noekkel_finnes, lag_noekkel: null | {knapp, aktiv}, klient, last_opp, id, grunn, proev, les_mer} }
```

Når Maskinporten er klar, ligger feltene for klient-ID og kid bak en utvidbar «endre_klient». Miljøvalget er en nedtrekksliste: et valg sender `send_miljo`. Ikke klar: tre steg (`noekkel` med knappen `lag_noekkel` → `send_lag_noekkel`, eller `noekkel_finnes` med ✓; `klient` og `last_opp`; `id` med feltene), så `proev` og `les_mer`.

### `side` for `lagring`

«Lagring» er en egen skjerm her; appen kan godt vise den som et eget vindu eller ark over oversikten.

```text
{ tittel, sammendrag, minst, melding,
  steg: null | {nr, overskrift, tittel, setning, id, knapp: null | {knapp, verdi}},
  noekkel: {finnes, savnet: [offentlig del], ta_vare, ta_vare_tekst, ark, kopier, kopiert, i_ringen,
            fra_ringen_tittel, fra_ringen_tekst, hent_fra_ringen, ikke_i_ringen},
  steder_tittel, steder: [{navn, under, farge, farge_hjelp}], proev, fjern_hjelp, kontroller,
  aar_tittel, aar: [{aar, tekst, kan_hentes}], hent,
  merk_tittel, advarsler: [tekst],
  legg_til_tittel, maater: [{id, tittel, under, adresse}], maater_hjelp,
  skjema: {tilbake, kode, kode_knapp, mappe, mappe_land, mappe_knapp, mappe_dialog,
           s3_tittel, s3_tekst, s3_felt: [{id, ledetekst, hemmelig}], s3_land, s3_knapp,
           land: [{land, navn}]},
  sted: null | {adresse, linje, forklaring: [tekst], aapent, knapp, fullt},
  mottakere: null | {tittel, tekst, nokler: [tekst], knapp},
  drift }
```

Når `mottakere` ikke er `null`, er lista over hvem som kan lese kopiene ikke godkjent, og ingen kopier lages. Vis `tekst` og hver nøkkel i `nokler` (en nøkkel eieren ikke har godkjent før, er merket), og knappen `knapp`, som sender `lager_godkjenn`: svaret er dialogen der eieren skriver «godkjenn».

`sammendrag` står øverst og størst. Så lenge lagringen settes opp, er `steg` ikke `null`: `overskrift` («Steg 1 av 3»), og for `id` lik `velg_sted` måtene (`maater`), for `proev` knappen `lager_proev` med `navn` = `knapp.verdi`, for `forste_kopi` knappen `lager_sikre` med `aar` = `knapp.verdi`. Når `steg` er `null`, står måtene under `legg_til_tittel`.

Måtene: `standard` sender `lager_spoer` med `adresse`; `kode` viser et passordfelt (`skjema.kode`) og sender `lager_invitasjon` med `tekst`; `mappe` viser landvalget og en mappevelger og sender `lager_mappe`; `s3` viser feltene i `s3_felt` (`hemmelig` vises ikke mens det skrives) og landvalget, og sender `lager_s3`. Når `sted` ikke er `null`, har et åpent lagringssted svart på hvem det er: vis `linje` og `forklaring`, og knappen `knapp` (`lager_ta_plass` med `adresse`) når `aapent`, ellers `fullt` som en feil. `skjema.tilbake` sender `lager_glem`.

Hvert sted har en prikk med `farge` (`success`, `warning` eller `error`), knappen `proev` (`lager_proev`) og en søppelbøtte (`lager_fjern`, hjelpen `fjern_hjelp`). `kontroller` sender `lager_kontroller`. Hvert år med `kan_hentes` har knappen `hent` (`lager_hent`). `drift` («Driv et lagringssted for venner») er ikke med i denne utgaven av hjelpeprogrammet.

**Nøkkelen.** Når `noekkel.finnes`, står `ta_vare` med to knapper: `ark` (`lager_ark`: skriver gjenopprettingsarket og gir fila, som appen åpner) og `kopier` (`lager_noekkel`, se under). Appen legger også en kopi i maskinens nøkkelring (Nøkkelring på Mac, Legitimasjonsbehandling på Windows) med `lager_noekkel`, og viser `i_ringen` når den ligger der. Når fila er borte og `savnet` har en offentlig del som nøkkelringen har en kopi av, viser appen `fra_ringen_tittel`, `fra_ringen_tekst` og knappen `hent_fra_ringen`, og sender `lager_legg_tilbake` med det som lå i nøkkelringen.

## Dialogene

`dialog` gir det eieren skal se før et steg. Den endrer ingenting.

Det som ikke kan angres, eller som gir noen andre noe, gjøres bare med det eieren selv skrev i en dialog: låsen, produksjon, nøklene, nye steder for kopiene, og et regnskap der en assistent har svart på noe av veiviseren (`ekorn-mcp`, se `docs/app.md`). Uten et `bekreftelse` som stemmer svarer kommandoen med dialogen igjen, og ingenting er gjort. En linje på standard inn alene er altså ikke nok, og appen skal aldri fylle inn feltet selv. Det gjelder ikke `lager_noekkel`, som appen bruker til å holde nøkkelringen i takt og som ikke endrer noe. Eieren svarer på det dialogen viser. For låsen, sendingen og assistentens svar har dialogen derfor `args.avtrykk`, et avtrykk av det den viser: filene i året, det som sendes, eller svarene. Appen sender `args` tilbake som de er. Er noe endret mens dialogen sto åpen, eller mangler avtrykket, svarer kommandoen `ok: false` med grunnen, og ingenting er gjort: åpne dialogen på nytt.

Hver har `hva`, og de fleste `cmd`: kommandoen som sendes når eieren svarer ja, og `svarfelt`: feltet i den kommandoen svaret fra tekstfeltet går i.

| `hva` | Felt | Når eieren svarer |
|---|---|---|
| `protokoll` (`aar`) | `tittel`, `tekst`, `felt`, `knapp`, `avbryt` | `protokoll` med `dato` |
| `tallgrunnlag` (`aar`) | `tittel`, `tekst`, `felt`, `knapp`, `avbryt` | `tallgrunnlag` med `verdi` |
| `laas` (`aar`) | som `bekreft` | `laas` med `args` (`aar`, `avtrykk`) og `bekreftelse` (årstallet eieren skrev) |
| `bekreft` | `tittel`, `tekst`, `felt`, `skrives`, `knapp`, `avbryt`, `ekte`, `cmd`, `args`, `svarfelt` | `cmd` med `args` og det eieren skrev i `svarfelt` (`bekreftelse`). Knappen er av til feltet har det `skrives` sier (mellomrom og store bokstaver teller ikke). Gjelder svar fra en assistent (`veiviser_skriv`), nøklene (`ny_nokkel`, `send_lag_noekkel`) og nye steder for kopiene (`lager_mappe`, `lager_s3`, `lager_invitasjon` med en kode, `lager_ta_plass`) |
| `merknader` (`aar`) | `tittel`, `lukk`, `merknader: [{nr, overskrift, tekst, ta_tilbake: null \| {svar, knapp, hjelp}}]` | `merknad_ta_tilbake` med `svar` |
| `brev` | `tittel`, `tekst`, `valg: [{hva, knapp}]`, `avbryt` | `brev` med `hva` |
| `bytt_selskap` | `tittel`, `tekst`, `mapper: [{path, navn}]`, `velg`, `velg_dialog`, `avbryt` | `open` med `path` (en av mappene, eller fra en mappevelger med tittelen `velg_dialog`) |
| `send` (`aar`, `dokument`) | som `bekreft`, og `miljo` | `send` med `args` (`aar`, `hva`, `avtrykk`) og `bekreftelse` |
| `til_produksjon` | som `bekreft` | `send_miljo` med `miljo: "produksjon"` og `bekreftelse` |
| `skjema` | under | `skjema_lagre` |
| `innstillinger` | under | `innstillinger` |
| `kalender` | `tittel`, `lukk`, `aapne` | (tekstene til svaret fra `kalender`) |

**`send`.** Knappen `knapp` er av til tekstfeltet har nøyaktig det `skrives` sier: `send` i testmiljøet, organisasjonsnummeret i produksjon (mellomrom tillatt). Når `ekte` er `true` (produksjon), er knappen en advarsel (rød), ikke den vanlige. Appen sender det eieren skrev, ikke `skrives`. `dialog send` gir `ok: false` med grunnen når dokumentet ikke kan sendes nå.

**`skjema`.** Selskapet i et skjema. Gir `ok: false` når `selskap.yaml` allerede har selskapets egne opplysninger. Skjemaet åpnes også når fila er lagret fra skjemaet med en åpningsbalanse som ikke går opp ennå: da er `lagret` det som står i fila, og skal fylles inn i feltene.

```text
{ tittel, finn_tittel, finn_beskrivelse, sokefelt, sok, velg,
  grupper: [{id, tittel, beskrivelse, felt: [{id, ledetekst, slag}]}],   // slag: tekst | tall | epost | hemmelig
  aksjonaerfelt: [{id, ledetekst, slag}], aksjonaer_titler: [tekst], ny_aksjonaer, fjern, fnr_lagret_ledetekst,
  hent_regnskap, hent_regnskap_hjelp,
  poster_tittel, poster_beskrivelse, postfelt: [{id, ledetekst, slag}], post_titler: [tekst], ny_post,
  lagre, avbryt, bare_malen, balanse: {tekst, gaar_opp},
  lagret: null | {felt: {id: tekst}, aksjonaerer: [{id: tekst}], fnr_lagret: [bool], poster: [{id: tekst}]} }
```

Gruppene er `selskap`, `aksjonaerer` og `balanse`. Gruppen `aksjonaerer` har ingen felt selv: aksjonærene er en liste under den, som appen legger til med `ny_aksjonaer` og fjerner med `fjern`, hver med `aksjonaerfelt` og tittelen `aksjonaer_titler[i]`. Et nytt skjema har én aksjonær. `hemmelig` er fødselsnummeret: vis det ikke mens det skrives, og ha det aldri i noen logg. `lagret` har aldri fødselsnumrene: der `fnr_lagret[i]` er `true`, står det et i fila, og feltet får ledeteksten `fnr_lagret_ledetekst`. Står feltet tomt når skjemaet lagres, beholdes det som står i fila. Eierpostene (aksjer selskapet eier) er en liste appen legger til med `ny_post` og fjerner med `fjern`, hver med `postfelt` og tittelen `post_titler[i]`. En eierpost der alle feltene er tomme, er ikke med. Mens det skrives, sender appen `skjema_sjekk` og viser `balanse` og feilene. `hent_regnskap` er en knapp under åpningsbalansen, med `hent_regnskap_hjelp` under: den sender `skjema_regnskap`. `bare_malen` sender `lag_selskap`.

En åpningsbalanse som ikke går opp, stopper ikke lagringen. Vis `balanse.tekst` rett under feltene, som en advarsel når `gaar_opp` er `false`. Selskapet lagres, oversikten har tilbudet `fyll_inn` («Fyll inn åpningsbalansen») til den går opp, og ingen år føres før det.

**`innstillinger`.**

```text
{ tittel, hide, lukk, grupper: [{tittel, beskrivelse?, felt: [felt], fil?}] }
felt = {felt, slag, navn, hjelp, verdi, …}
  slag valg:   valg: [{verdi, navn}]
  slag tall:   minst, mest, steg
  slag tekst
  slag bryter: (med skjul: id når felt er "hide")
fil = {navn, path, aapne, forklaring, terminal, cmd: "look_fil"}
```

`lukk` er teksten på knappen som lukker innstillingene.

En endring sendes med en gang den gjøres: `innstillinger` med `endring: {<felt>: <verdi>}`. For en bryter med `skjul`: send `endring: {"hide": [...]}` med lista i `hide`, med `skjul` tatt bort når bryteren slås på og lagt til når den slås av. `aapne` sender `look_fil` og åpner fila.

## Kommandoene

`aar` er et årstall. `path` er en hel sti, slik plattformen skriver den. På Windows står stiene i tilstanden uten `\\?\`-prefikset (`C:\Regnskap`, ikke `\\?\C:\Regnskap`).

### Mappa, skjermene og årskortet

| `cmd` | Felt | Hva |
|---|---|---|
| `state` | | Bare tilstanden |
| `open` | `path` | Åpner regnskapsmappa og husker den. Alt fra forrige mappe glemmes |
| `vis` | `skjerm`, `aar` | Bytter skjerm. `aar` trengs ikke for `oversikt`, `logg` og `lagring`. Meldingen øverst fra forrige skjerm blir ikke med |
| `neste` | | Neste steg: som tasten `neste`. Bytter skjerm, gjør steget, eller gir en dialog |
| `knapp` | `knapp`, `aar` | En knapp på årskortet: `veiviser`, `bilag`, `gjennomgang`, `send` (bytter skjerm), `filer`, `kontroller` (gjør steget), `protokoll`, `tallgrunnlag`, `laas`, `merknader` (gir dialogen, eller gjør steget når det ikke er noe å spørre om) |
| `dialog` | `hva`, og `aar`/`dokument` | Se «Dialogene» |
| `lag_selskap` | | Lager `selskap.yaml` fra malen |
| `protokoll` | `aar`, `dato` | Protokollen for generalforsamlingen. `dato` som eieren skrev den (DD.MM.ÅÅÅÅ) |
| `tallgrunnlag` | `aar`, `verdi`? | Tallgrunnlaget. Uten `verdi` når året har aksjer: gir dialogen. `verdi` er formuesverdien i kroner |
| `filer` | `aar` | Filene til myndighetene. Ingenting sendes |
| `kontroller` | `aar` | Kjører regnskapet gjennom bokføringsmodellen |
| `laas` | `aar`, `bekreftelse`, `avtrykk` | Låser året når `bekreftelse` er årstallet, og filene i året er de samme som da dialogen ble vist. Uten det: dialogen `laas`. En lås kan ikke angres |
| `kontroller_laaste` | | Kontrollerer de låste årene. Svaret står i `sidefelt.laasmelding` |
| `ny_nokkel` | `aar`, `bekreftelse` | Lager nøkkelen til de krypterte kopiene. Uten bekreftelsen: dialogen `bekreft` |
| `sikremappe` | `path` | Mappa den krypterte kopien skal i |
| `sikre` | `aar` | Lager den krypterte kopien av et låst år i `sikremappe` |
| `regnskapsforer_pakke` | `aar`, `path` | Pakken til regnskapsføreren, i `path/regnskapsforer-<år>` |
| `regnskapsforer_svar` | `aar`, `path` | Legger inn `regnskapsforer.yaml` fra regnskapsføreren |
| `merknad_ta_tilbake` | `aar`, `svar` | Tar tilbake svaret en merknad gjelder |
| `kalender` | | Skriver `frister.ics` i mappa. `result`: `{fil, tittel, tekst, lukk, aapne, aapnet_ikke}`. Appen viser `tekst` og åpner `fil` med kalenderen når eieren vil |
| `brev` | `hva` | `gebyr` eller `tvangsmulkt`. `result`: `{tittel, tekst, lukk}` |
| `innstillinger` | `endring` | Endrer `look.json` og har den på seg med en gang (også språket). Alt eller ingenting |
| `look_fil` | | Lager `look.json` hvis den ikke finnes. `result`: `{fil}` |

Svarene fra stegene på årskortet står i `kort.melding` for året, og føres i loggen (`ekorn.log`).

### Veiviseren, bilag og gjennomgang

| `cmd` | Felt | Hva |
|---|---|---|
| `veiviser_bank` | `aar`, `path` | Henter fila fra banken inn i året |
| `veiviser_megler` | `aar`, `path` | Henter fila fra megleren inn i året (`docs/megler.md`) |
| `veiviser_svar` | `aar`, `svar`, `valg`, `felt` | Svarer på spørsmålet `svar` (id-en) med `valg` og `felt: {id: tekst}`. Gir `ok: false` med grunnen når et felt er feil eller svaret ikke kan brukes: da er ingenting lagret, og skjemaet skal stå som det var med grunnen ved feltene |
| `veiviser_angre` | `aar`, `svar`? | Tar tilbake svaret `svar`, eller det siste |
| `veiviser_skriv` | `aar`, `erstatt`, `bekreftelse`, `avtrykk` | Skriver regnskapet og kontrollerer det. Har en assistent svart på noe, kommer dialogen `bekreft` først, og svarene bekreftes og regnskapet skrives når eieren har skrevet ordet, og svarene er de dialogen viste |
| `legg_ved` | `aar`, `nr`, `path` | Legger en fil ved bilaget `nr` |
| `finn_bilag` | `aar`, `path` | Jobb. Leser PDF-ene og EHF-ene i mappa og foreslår hvilket bilag hver hører til. `result`: `{aar, tittel, innledning, filer: [{path, navn, merknad, forslag: [{nr, knapp, framhevet}]}]}`. Ingenting legges ved: et forslag sender `legg_ved` |
| `gjennomgang_lagre` | `aar`, `path` | Skriver gjennomgangen til fila eieren valgte |

Svarene står i `side.kvittering`.

### Selskapsskjemaet

`felt` er `{id: tekst}` for feltene i `grupper`, `aksjonaerer` er `[{id: tekst}]` for aksjonærene og `poster` er `[{id: tekst}]` for eierpostene, slik de står i skjemaet.

| `cmd` | Felt | Hva |
|---|---|---|
| `skjema_sjekk` | `felt`, `aksjonaerer`, `poster` | `result`: `{feil: [{id, tekst, gruppe}], melding, balanse: {tekst, gaar_opp}}`. Merk feltet med `id` og vis `tekst` rett under det: `aksjonaer.<nr>.<felt>` gjelder aksjonær nr (fra 0), `eierpost.<felt>` gjelder eierpostene (vis teksten under listen), og `aksjonaerer` at det ikke er noen. `gruppe` er `selskap`, `aksjonaerer`, `aksjonaer.<nr>`, `balanse` eller `eierposter`. `melding` er én linje til over skjemaet, når noe stopper lagringen |
| `skjema_lagre` | `felt`, `aksjonaerer`, `poster` | Skriver `selskap.yaml`. Gir `ok: false` med `melding` når noe er feil: send `skjema_sjekk` for feltene. En åpningsbalanse som ikke går opp, er ikke en feil |
| `skjema_sok` | `tekst` | Jobb, går på nett. Søker i Enhetsregisteret. Bare `tekst` sendes, og et fødselsnummer avvises før noe sendes. Svaret med en gang: `{status}` (vis mens det søkes). `result` i `ferdig`: `{status, treff: [{org_nummer, navn, under}]}` |
| `skjema_regnskap` | `org_nummer`, `felt`, `aksjonaerer`, `poster` | Jobb, går på nett. Henter balansen i det siste innsendte årsregnskapet fra Regnskapsregisteret. Bare organisasjonsnummeret sendes. Svaret med en gang: `{status}`. `result` i `ferdig`: `{felt: {id: ny verdi}, linje, sjekk: [tekst], balanse}`: fyll inn feltene, vis `linje` (hvilket år tallene er fra) og `sjekk` (det årsregnskapet ikke kan fordele på feltene, som gjelden) under knappen. Ingenting i `sjekk` er fylt inn |
| `skjema_hent` | `org_nummer`, `navn`, `felt`, `aksjonaerer`, `poster` | Jobb, går på nett. Henter selskapet eieren valgte. Svaret med en gang: `{status}`. `result` i `ferdig`: `{felt: {id: ny verdi}, linje, merk, balanse}`: fyll inn feltene, og vis `linje` under søket (som en advarsel når `merk`) |

### «Send inn»

| `cmd` | Felt | Hva |
|---|---|---|
| `send_lag_noekkel` | `bekreftelse` | Lager nøkkelparet til Maskinporten. En nøkkel overskrives aldri. Uten bekreftelsen: dialogen `bekreft` |
| `send_lagre_klient` | `klient_id`, `kid` | Lagrer klient-ID og nøkkel-ID fra Digdir |
| `send_miljo` | `miljo`, `bekreftelse` | `test` eller `produksjon`. Til produksjon uten `bekreftelse` lik `produksjon` gir dialogen `til_produksjon`, og ingenting endres |
| `send_proev` | | Jobb, går på nett. Logger inn i Maskinporten uten å sende noe til myndighetene |
| `send` | `aar`, `hva`, `bekreftelse`, `avtrykk` | Jobb, går på nett. Sender ett dokument. Se under |
| `send_avklar` | `aar`, `hva`, `ligger_der` | Eieren har sett etter i Altinn etter en usikker sending |

Svarene på oppsettet står i `maskinporten.svar`.

**`send`** sendes bare når eieren har trykket på knappen i dialogen `send`. Før noe sendes, sjekkes: at året ikke er låst, at Maskinporten er satt opp, at dokumentet kan sendes nå (kjernens kontroll), at `bekreftelse` er det som kreves, og at det som sendes er det dialogen viste (`avtrykk`). Filene i `<år>/innsending/` bygges på nytt fra `config.yaml` og sammenlignes: er en av dem endret, sendes ingenting. Mangler noe, gir kommandoen `ok: false` og ingenting er sendt. Ellers starter jobben: `state.side.logg` fylles linje for linje (hendelsen `linje`), og `ferdig` har utfallet. Svaret står også på årskortet og i loggen.

### «Lagring»

| `cmd` | Felt | Hva |
|---|---|---|
| `lager_proev` | `navn` | Jobb. Prøver et sted med en liten prøvefil. Lager nøkkelen først hvis den ikke finnes |
| `lager_arbeidskopi` | `tekst`: `paa` eller `av` | Jobb. Lager kopien av det som ikke er låst, og holder den oppdatert mens tjenesten går, eller slutter med det |
| `lager_sikre` | `aar` | Jobb. Lager den krypterte kopien av et låst år på hvert sted |
| `lager_kontroller` | `tekst`, `bekreftelse` | Jobb. Kontrollerer kopiene. Fant den en liste i et lagringssted som eieren må se først (på en ny maskin), er `result` i hendelsen `ferdig` `{dialog}` med hva `bekreft`, og ingenting er gjort. `tekst` er lista eieren så, og står i `args` |
| `lager_hent` | `aar` | Jobb. Henter året tilbake fra en kopi, til en egen mappe. Regnskapsmappa endres ikke. `result`: `{tittel, tekst, lukk}` |
| `lager_mappe` | `path`, `land` | Legger til en mappe som lagringssted, og starter jobben `lager_proev` for den |
| `lager_s3` | `felt: {navn, adresse, bucket, region, nokkel_id, hemmelig}`, `land` | Legger til S3-lagring, og starter jobben `lager_proev` for den. Den hemmelige nøkkelen lagres bare på maskinen |
| `lager_invitasjon` | `tekst` | En kode fra en invitasjon (stedet legges til, og jobben `lager_proev` starter), eller adressen til et åpent lagringssted (da starter jobben `lager_spoer`) |
| `lager_spoer` | `adresse` | Jobb. Spør et åpent lagringssted hvem det er. Ingenting om selskapet sendes. Svaret står i `side.sted` |
| `lager_ta_plass` | `adresse` | Jobb. Ber om plassen og blir med, og prøver stedet |
| `lager_glem` | | Glemmer svaret fra et åpent lagringssted («Velg en annen måte») |
| `lager_fjern` | `navn` | Tar et sted ut av lista. Kopiene der slettes ikke |
| `lager_godkjenn` | `bekreftelse`, `avtrykk` | Signerer `mottakere.txt` når eieren har skrevet «godkjenn» i dialogen, og lista er den samme som da dialogen ble vist (`avtrykk`). Uten bekreftelsen kommer dialogen tilbake med nøklene, og ingenting er gjort |
| `lager_ark` | | Skriver gjenopprettingsarket. `result`: `{fil, tekst}`. Appen åpner fila. Den inneholder nøkkelen |
| `lager_noekkel` | | `result`: `{innhold, offentlig, navn, kopiert}`: hele nøkkelfila, den offentlige delen og navnet på mappa. Bare til utklippstavla, en passordbehandler eller maskinens nøkkelring. Vises og logges aldri. Legger appen den på utklippstavla, viser den `kopiert`, og tømmer tavla etter ett minutt og når «Lagring» lukkes, hvis det fortsatt er nøkkelen som ligger der |
| `lager_legg_tilbake` | `tekst` | Legger nøkkelfila tilbake fra en nøkkelring. Bare en nøkkel som hører til mappa, og aldri over en fil som finnes |

Svarene står i `side.melding`. `land` er en av kodene i `skjema.land` (`NO` først).

## Det appen gjør selv

Plattformens egne ting, som hjelpeprogrammet ikke kan gjøre for den:

- Fil- og mappevelgerne (titlene står i tilstanden), og å åpne en fil eller en adresse (kalenderfila, gjenopprettingsarket, `look.json`, Altinn).
- Utklippstavla (`tekst` i gjennomgangen, loggen og loggen fra sendingen er uten fødselsnummer; `felles.kopiert` når det er gjort).
- Maskinens nøkkelring for nøkkelen til kopiene.
- Tastene (fra `taster`; Cmd for Ctrl på Mac), fargene (`farger`, og `utseende.theme` for lyst eller mørkt) og tekststørrelsen (`text`, `line`, `scale`, `column`, `density`).
- At et annet selskap åpnes i samme vindu (`open`), ikke i et nytt program.

## Det hjelpeprogrammet ikke har ennå

- «Driv et lagringssted for venner» (`crates/gtk/src/drift.rs`): administrasjonen av en egen lagringstjener med admin-token. Det er for de få som driver en tjener, og kommer i en senere utgave.
- Tipsene i hjørnet etter et steg (GTK-appens `gi_tips`): det samme står allerede på skjermen, som knappen til bilagene etter at regnskapet er skrevet.
