# Appen

Ekorn har en app som viser hvor hvert regnskapsår står, hva som er neste steg, og når fristene er. Veiviseren fører året, og resten av stegene (bilag, gjennomgang, protokoll, tallgrunnlag, filer, låsing og kryptert kopi) er knapper på årskortet. Appen er skrevet i Rust og bruker plattformens eget grensesnitt. Den er ikke en nettside i et vindu, og ingenting går ut av maskinen uten at du ber om det: søket i Brønnøysundregistrene, transaksjonene fra banken Folio, innsendingen, kopiene til lagringsstedene og lovteksten fra Lovdata.

![Appen på Linux](app.png)

## Oppbygging

| Del | Innhold |
|---|---|
| `crates/core` | All logikk: bokføringsmodellen, kontroll av regnskapet, status, frister, låsing og kryptert sikring, og reglene for utseendefila (`utseende.rs`). Ingen `unsafe`, ingen avhengighet til et grensesnitt |
| `crates/cli` | Programmet `ekorn` for terminalen |
| `crates/gtk` | Programmet `ekorn-app` for Linux, med GTK 4 og libadwaita |
| `crates/tjeneste` | Hjelpeprogrammet `ekorn-tjeneste`, som appene for Mac og Windows starter og snakker med over standard inn og ut (`docs/tjeneste.md`) |
| `apps/mac` | Mac-appen, i SwiftUI. Den har ingen logikk selv: den starter `ekorn-tjeneste` og tegner tilstanden den får |

Kjernen skriver de samme filene som Python-skriptene i de første utgavene gjorde (de er fjernet): en `laast.json` derfra kontrolleres fortsatt, og en kopi kryptert av appen kan leses med `age`.

**Lenker.** Ekorn følger ikke symbolske lenker i regnskapsmappa: en mappe fra noen andre kunne ellers fått Ekorn til å skrive over eller sende videre filer utenfor den. Er årsmappa, `selskap.yaml` eller noe annet i mappa en lenke, sier Ekorn hvilken, og gjør ikke noe med året før den er byttet ut med en vanlig fil eller mappe. Regnskapsmappa selv kan være en lenke.

Hver plattform har sitt eget grensesnitt oppå den samme kjernen: GTK på Linux, SwiftUI på Mac (`apps/mac`) og WinUI 3 på Windows. Det vinduene viser, bygges i `crates/core/src/vindu`, og Mac og Windows får det fra hjelpeprogrammet `ekorn-tjeneste` (`docs/tjeneste.md`).

**Mac.** `apps/mac/make-app.sh` bygger `target/Ekorn.app` med `ekorn-tjeneste`, `ekorn` og `ekorn-mcp` inni, og `target/Ekorn.dmg` å dra til Programmer (macOS 14 eller nyere, Xcode og Rust). Med `UNIVERSELL=1` virker den på både Apple silicon og Intel, slik den i utgivelsene gjør. CI (`.github/workflows/mac.yml`) bygger den på hver push, åpner hver skjerm med mappene fra `apps/mac/ci-seed.py` (`EKORN_VIS=<skjerm>` velger skjermen) og legger diskfila ved en utgivelse. Nøkkelen til kopiene legges også i Nøkkelring.

**Windows.** `apps/windows` er appen i WinUI 3, og `packaging/windows/installer.iss` (Inno Setup) lager `target/Ekorn-Setup.exe`. Installasjonen gjelder bare brukeren som er logget inn og trenger ikke administratorrettigheter. Vinduet `ekorn-app.exe`, `ekorn-tjeneste.exe`, `ekorn.exe` og `ekorn-mcp.exe` legges i samme mappe, og mappa legges i brukerens PATH, så `ekorn` virker i terminalen. Vinduet heter `ekorn-app.exe` fordi Windows ikke skiller `Ekorn.exe` fra `ekorn.exe`. CI (`.github/workflows/windows.yml`) bygger appen og installasjonsprogrammet på hver push, tar skjermbilder av hver skjerm og legger installasjonsprogrammet ved en utgivelse som `ekorn-<versjon>-windows-setup.exe`, med sjekksum.

## Bygg og kjør

```bash
sudo apt install libgtk-4-dev libadwaita-1-dev   # Ubuntu 24.04 eller nyere
cargo build --release
cd <mappa med regnskapet>
/sti/til/ekorn/target/release/ekorn-app          # vindu
/sti/til/ekorn/target/release/ekorn              # terminal
```

`scripts/bygg-lokalt.sh` bygger nedlastingene på en Linux-maskin med Docker, uten GitHub: Linux-pakken med vinduet, og terminalprogrammet med assistenttjeneren for Mac (Apple silicon) og Windows. Filene legges i `target/lokal/`. De har ingen attest og er til prøving; det som legges ut, bygges av GitHub Actions fra taggen. Mac-appen må bygges på en Mac.

Appen leser mappa den startes i. Sett `EKORN_MAPPE` for å peke et annet sted.

## Vinduet

Alt skjer i ett vindu, med én smal kolonne å lese i. Til venstre står fristene. Nederst ligger en linje med det du kan gjøre akkurat her, og knappen for neste steg er alltid den uthevede.

| Skjerm | Innhold |
|---|---|
| Alle år | Ett kort per regnskapsår. Kortet er en liste over årets steg: hva som er gjort, hva som er neste (framhevet, med knappen sin) og hva som kommer etterpå. Fristene står i sidefeltet |
| Veiviseren | Bankfila, ett spørsmål om gangen, tallene til gjennomsyn, og «Skriv regnskapet» |
| Bilag | Hva året trenger av dokumentasjon, «Legg ved …» per bilag, og «Finn bilag i en mappe …», som leser PDF-er og elektroniske fakturaer (EHF) og foreslår hvor de hører til |
| Gjennomgang | Dokumentet til regnskapsfører, med funnene først. Kan kopieres eller lagres som fil |
| Logg | Hva som er gjort, kontrollert og skrevet, nyeste først |

Protokoll, tallgrunnlag, filer til myndighetene og låsing spør om det de trenger i en liten dialog. Ctrl+Shift+P åpner en liste over alt som kan gjøres, med hurtigtastene.

![Veiviseren spør om en utbetaling til eier](app-veiviser.png)

Utseendet, komponentene og tastene er de samme som i søsterappen Elg: farger, skriftskala, den flytende knappelinja, tipskortet og kommandolista er hentet derfra.

## Utseendet kan endres, også av en AI-assistent

Utseendet ligger i én fil, `~/.local/share/ekorn/look.json`, med bare det som avviker fra standarden: skriftstørrelse, linjeavstand, kolonnebredde, skrift, farger, lyst eller mørkt, rekkefølgen på knappene, hurtigtaster og ordlyden på knapper og overskrifter. Appen leser fila på nytt i løpet av et sekund når den endres. Er fila feil, brukes Ekorns eget utseende, og appen sier fra.

```bash
ekorn-app utseende                                  # vis gjeldende innstillinger
ekorn-app utseende --sett '{"theme":"dark","text":19}'
ekorn-app utseende --tilbakestill
```

En endring som ikke kan brukes, avvises i sin helhet med en forklaring. Innstillingene kan ikke endre bokføringen, skjule en advarsel eller et avvik, eller endre det som skrives til disk. [ui-innstillinger.md](ui-innstillinger.md) har hvert felt, lovlige verdier og eksempler, og er skrevet slik at en språkmodell kan redigere fila riktig. «Innstillinger» i appen (Ctrl+,) skriver den samme fila.

![Samme skjerm med mørkt utseende, egen farge og større skrift](app-eget-utseende.png)

For skjermbilder og testing: `EKORN_VEIVISER=<år>` og `EKORN_BILAG=<år>` åpner rett på den skjermen, `EKORN_SKJERM` åpner `logg`, `gjennomgang:<år>`, `send:<år>`, `innstillinger`, `selskap` (skjemaet, og med `EKORN_SOK=<tekst>` søkes det med en gang, med `EKORN_SKJEMA_REGNSKAP=1` hentes årsregnskapet og med `EKORN_SKJEMA_LAGRE=1` trykkes «Lagre»; de tre, og `tallgrunnlag`, bare i en utviklerbygg), `kommandoer`, `protokoll:<år>`, `tallgrunnlag:<år>`, `laas:<år>`, `tips:<år>` eller `finn-bilag:<år>` (med `EKORN_BILAGSMAPPE`), og `EKORN_UTSEENDE=<mappe>` leser `look.json` fra en annen mappe.

## Terminalen

`ekorn hjelp` viser alle kommandoene. De viktigste, i den rekkefølgen et år går:

```
ekorn                           status for alle år, neste steg og frister
ekorn foer <år> [--bank <fil>]  veiviseren: fra bankfil til regnskap.md
ekorn bilag <år> [<nr> <fil>]   hva året trenger av bilag, og legg ved
ekorn gjennomgang <år>          alt en regnskapsfører trenger for å se over
ekorn protokoll <år>            protokollen for generalforsamlingen
ekorn config <år>               tallgrunnlaget for innsendingen
ekorn innsending <år>           filene til myndighetene (ingenting sendes)
ekorn send <år> <dokument>      send aksjonaerregister, aarsregnskap eller skattemelding
ekorn laas <år>                 lås et innsendt år
ekorn lager                     lagringsstedene: legg til, lag kopiene, årskontroll
ekorn sikre <år> --til <mappe>  kryptert kopi av et låst år i én mappe
ekorn les-kopi <fil>            sjekk en kopi mot den signerte lista, og lås den opp
ekorn sjekk <år>                kontroller regnskapet, skriv spesifikasjoner og SAF-T
ekorn kontroller                regn ut alle låser på nytt
ekorn logg [<år>]               hva som er gjort, kontrollert og skrevet
ekorn doktor                    gå gjennom oppsettet og se hva som må rettes
```

Virker noe feil, kjør `ekorn doktor` (`ekorn doctor` på engelsk). Den går gjennom programmene, mappa, om `selskap.yaml`, `config.yaml` og bilagene holdes utenfor git, om de låste årene og bilagene er uendret, om et åpent år fortsatt følger av grunnlaget, oppsettet for innsending (Maskinporten), lagringsstedene og nøkkelen, og språket. Hver linje får ✓, ! (advarsel) eller ✗ (problem), med det som retter den. Den endrer ingenting, går ikke på nettet og viser aldri fødselsnummer eller nøkler, bare om de finnes. Den gir 1 når noe er et problem, ellers 0.

Appen har de samme stegene som knapper på årskortet. [Slik går et år](bruk.md) forklarer hvert steg.

**For skript og AI-assistenter.** `ekorn foer <år> --neste` skriver veiviserens tilstand som JSON: neste spørsmål med valg, forklaringer og felt, det som er ført så langt, og bilagene året trenger. `ekorn foer <år> --svar <id> <valg> [felt=verdi …]` svarer. Et svar som ikke kan brukes lagres ikke, og kommer tilbake i `avvist`. Er standard inn ikke en terminal, lagres svaret som et forslag (`kilde: assistent`), og `--skriv` skriver ikke regnskapet før eieren har bekreftet forslagene ved tastaturet eller i appen ([assistent.md](assistent.md)). `protokoll --dato` og `config --formuesverdi` gjør de andre stegene uten spørsmål. Å låse (`ekorn laas`) og å sende (`ekorn send`) gjør bare eieren: begge spør ved tastaturet og avviser svar som ikke kommer fra en terminal. I en utviklerbygging (`cargo test`) kan testene slå det av med `EKORN_PROEVE_TASTATUR=1` (og `laas --ja`); en utgave bygget med `--release` ser ikke på det.

**Loggen.** Hver kommando som kontrollerer eller skriver noe, hvert svar i veiviseren og hver knapp i appen fører én linje i `logg/ekorn.jsonl`: tidspunkt, Ekorn-versjon, kommando, år, utfall (ok, avvik eller kunne ikke kjøres), meldingene som ble vist, og filene som ble skrevet med størrelse og SHA-256. Linjer legges bare til. Loggen inneholder aldri fødselsnummer, og kan ligge i git sammen med regnskapet.

**Hvem som kan lese kopiene.** `ekorn lager mottakere` viser nøklene kopiene krypteres til, og `ekorn lager mottakere godkjenn` signerer lista etter at du har sett den. En nøkkel du ikke har godkjent, får ingen kopier ([lagring.md](lagring.md#hvem-som-kan-lese-kopiene)). I vinduet står lista under Lagring, med knappen «Godkjenn lista»: der skriver du «godkjenn» når du har sett nøklene.

**Filer bare du kan lese.** `config.yaml`, `selskap.yaml`, aksjonærregisterfilene, pakken til regnskapsføreren og nøklene skrives med rettighetene 0600 (mapper 0700). Ekorn bruker ikke en nøkkel andre kan lese, og sier hvilken `chmod` som retter det. På Windows settes ingen egen tilgangsliste: filene arver mappas. `ekorn doktor` sier fra når `.gitignore` i mappa mangler linjer fra malen Ekorn lager nå.

**Innsendingsfilene.** `ekorn innsending <år>` skriver årsregnskapet til Brønnøysund (RR-0002) og aksjonærregisteroppgaven til Skatteetaten (RF-1086, ett underskjema per aksjonær) til `<år>/innsending/`, eller til `--til <mappe>`. Skattemeldingen kontrolleres alltid, og beregnet skatt vises ved siden av ført skattekostnad. Filene til skattemeldingen (RF-1028, næringsspesifikasjonen RF-1167 og konvolutten) skrives når `--partsnummer` er oppgitt: det er Skatteetatens nummer for selskapet, og står i den forhåndsutfylte skattemeldingen. Hvert dokument kontrolleres for seg, og et dokument med feil skrives ikke. Aksjonærregisterfilene inneholder fødselsnummer og er unntatt fra git.

## Hva appen ikke gjør ennå

- Innsendingen (`ekorn send`, «Send inn») er prøvd mot opptak av svar, ikke mot de ekte tjenestene. Prøv testmiljøet først. Klage på skjønnsfastsatt skattemelding og oppsett av systembrukeren i Altinn er ikke med: se [maskinporten.md](maskinporten.md).
- Aksjenoten, som årsregnskapet skal ha når selskapet eier «andre aksjer», lages som en kort standardnote og sendes som vedlegg.
- Den validerer ikke SAF-T-fila mot Skatteetatens XSD selv. Det gjør `scripts/tla_sjekk.py`, og CI validerer filene Rust skriver med `xmllint`.
- Nedlastingene har en signert attest fra arbeidsflyten som bygget dem (`gh attestation verify <fil> --repo mmichelli/Ekorn --source-ref refs/tags/v<versjon>`). Sjekksummen ved siden av viser bare at nedlastingen er hel, ikke hvor fila kom fra.
- Mac-appen er ikke notarisert hos Apple, og Windows-installasjonsprogrammet er ikke signert. Første gang må du derfor trykke «Åpne likevel» under Personvern og sikkerhet på Mac, og på Windows velge «Mer informasjon» og «Kjør likevel» hvis SmartScreen advarer.
- Knappene i vinduet er ikke dekket av automatiske tester. Logikken bak dem er det: vinduet tegner bare det kjernen gir.

## Tester

`cargo test --workspace` trenger verken Java eller Python. Testene dekker modellen regel for regel (vakter, avrunding, fremført underskudd, årsavslutning), lesingen av `regnskap.md`, hele kontrollen med feil lagt inn, SAF-T og spesifikasjoner mot fasit skrevet av Python-utgaven, årsregnskap, aksjonærregisteroppgave og skattemelding mot fasit skrevet av Wenche (46 tilfeller for aksjonærregisteret og 60 for skattemeldingen, med feilmeldingene), skatteberegningen regel for regel, filene til Skatteetaten mot skjemaene i `skjema/rf-1086/` og `skjema/skattemelding/` (med `xmllint` når det finnes, alltid i CI), veiviseren spørsmål for spørsmål (også 1500 tilfeldige år der balansen alltid skal gå opp), bilagene, protokollen og tallgrunnlaget, og et år fra tom mappe til sikret kopi.

At Rust-modellen er den samme som `tla/Ekorn.tla`, kontrolleres for seg med `scripts/rust_mot_tla.sh` (`tla.md`). Det er en kontroll av koden, og ingenting en bruker trenger.
