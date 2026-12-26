# Ekorn

[![Utgivelse](https://img.shields.io/badge/release-v2.0.0-blue)](https://github.com/mmichelli/Ekorn/releases/latest)
[![Lisens: MIT](https://img.shields.io/badge/lisens-MIT-blue)](LICENSE)
[![Skrevet i Rust](https://img.shields.io/badge/skrevet%20i-Rust-b7410e)](crates/)
[![Nettsted](https://img.shields.io/badge/nettsted-ekorn.michelli.no-1b2a4a)](https://ekorn.michelli.no/)

**Regnskap for et passivt holdingselskap, på din egen maskin.**

*In English:* Ekorn does the books for a passive Norwegian holding company, on your own machine, and speaks English too. Run `ekorn sprak en` before `ekorn start`, and read [Get started](https://ekorn.michelli.no/en/get-started/) and [How it works](https://ekorn.michelli.no/en/how-it-works/).

Et holdingselskap som bare eier aksjer og har en bankkonto, må likevel føre regnskap og levere årsregnskap, skattemelding og aksjonærregisteroppgave hvert år. Ekorn er en gratis, lokal app som tar deg fra bankens CSV-fil til ferdige filer, ett spørsmål om gangen, og sender dem til myndighetene når du har sett hva som sendes og bekreftet. Regnskapet ligger i en mappe på maskinen din, og du trenger verken regnskapssystem, konto eller abonnement.

![Veiviseren](docs/veiviser.png)

> **Ekorn er et hjelpeverktøy, ikke en regnskapsfører.** Det appen lager må kontrolleres før innsending. La en regnskapsfører se over det første året. Se [Grenser og ansvar](https://ekorn.michelli.no/grenser/).

Nettstedet forklarer mer enn denne fila: **[ekorn.michelli.no](https://ekorn.michelli.no/)**. Der ligger også [regnskapsguiden](https://ekorn.michelli.no/regnskap-for-holdingselskap/), 16 kapitler om hvordan regnskapet for et holdingselskap føres, med henvisning til paragrafene.

## Hvem det er for

**Passer:** et aksjeselskap som eier aksjer i andre selskaper og ellers bare har en bankkonto: bankgebyrer, bankrenter, noen få regninger, kanskje mottatt utbytte, rentefritt lån fra eier og utbytte til eier. Selskapet kan også ha børsnoterte aksjer og andeler i norske aksjefond på en konto hos megler, et nedbetalingslån i banken, lån til eller fra et annet selskap, en kapitalforhøyelse i året og aksjer som er skrevet ned.

**Passer ikke:** selskaper med ansatte, salg eller merverdiavgift, kassekreditt, mer enn én bankkonto ved siden av kontoen hos megler, lån fra selskapet til eier, lån fra eier med rente, aksjeposter utenfor børs i utenlandske selskaper, kapitalnedsettelse, fusjon eller fisjon, eller andre eiendeler enn dem som er nevnt over (eiendom, obligasjoner, andre fond enn norske aksjefond). Ekorn stopper og sier fra når den møter noe den ikke kan føre. Den gjetter ikke. [Sjekk om selskapet passer](https://ekorn.michelli.no/passer-det/).

## Et år i sju steg

| Steg | Hva du gjør | Hva Ekorn gjør |
|---|---|---|
| 1. Bank | Laster ned årets transaksjoner som CSV fra nettbanken | Leser fila, også norske formater med semikolon og egne inn/ut-kolonner |
| 2. Veiviser | Svarer på det bare du vet: hva en overføring til deg var, saldoen 31.12, ubetalte regninger, utbytte | Fører alt annet selv etter en [låst modell](docs/modellen.md), forklarer hvert valg, og stopper på det den ikke kan føre |
| 3. Bilag | Legger ved fakturaer, protokoller og årsoppgaven | Sier hvilke dokumenter året trenger og hvorfor, og oppdager om et bilag endres |
| 4. Gjennomgang | Sender én fil til regnskapsføreren | Samler svar, regler, transaksjoner, skatteberegning og kontroller. Uten fødselsnummer |
| 5. Protokoll | Oppgir når generalforsamlingen ble holdt | Skriver protokollen fra det kontrollerte regnskapet |
| 6. Filer og innsending | Oppgir formuesverdien av aksjene, bekrefter innsendingen, og signerer årsregnskapet i Altinn med BankID | Lager årsregnskapet, skattemeldingen med næringsspesifikasjon og aksjonærregisteroppgaven, og sender dem (`ekorn send`, eller «Send inn» i vinduet) |
| 7. Lås og lagre | Bekrefter at alt er sendt inn, og velger minst tre lagringssteder | Låser året med sjekksummer, og legger krypterte kopier på lagringsstedene, med årskontroll |

Hvert tall kontrolleres mot bokføringsmodellen før noe skrives. Alt som gjøres, står i en logg du kan lese.

## Kom i gang

Ferdige nedlastinger ligger under [Releases](https://github.com/mmichelli/ekorn/releases/latest) på GitHub:

| Maskin | Fil | Slik installerer du |
|---|---|---|
| Mac (macOS 14 eller nyere, Apple silicon og Intel) | `ekorn-<versjon>-mac.dmg` | Dra Ekorn til Programmer. Appen er ikke notarisert hos Apple, så første gang trykker du «Åpne likevel» under Systeminnstillinger → Personvern og sikkerhet |
| Windows 10 eller 11 | `ekorn-<versjon>-windows-setup.exe` | Kjør installasjonsprogrammet. Det trenger ikke administratorrettigheter, og legger `ekorn` i PATH. Advarer SmartScreen, velger du «Mer informasjon» og så «Kjør likevel» |
| Linux (Ubuntu 24.04 eller nyere) | `ekorn-<versjon>-linux-x86_64.tar.gz` | Pakk ut og kjør `./install.sh`, som legger vinduet i programmenyen |

Terminalprogrammet alene finnes også for Mac (Apple silicon) og Windows.

Hver fil bygges på GitHub fra taggen og får en signert attest. Kontroller fila før du åpner den, med `gh attestation verify <fil> --repo mmichelli/Ekorn --source-ref refs/tags/v<versjon>`. Kommandoen krever GitHubs kommandolinjeprogram `gh`, innlogget med en gratis GitHub-konto. Sjekksummen (`.sha256`) ved siden av sier bare at nedlastingen kom hel fram: den som kunne bytte ut fila, kunne bytte ut sjekksummen også.

Vil du bygge selv, trenger du [Rust](https://rustup.rs):

```bash
sudo apt install libgtk-4-dev libadwaita-1-dev     # Ubuntu 24.04 eller nyere, bare for vinduet
git clone https://github.com/mmichelli/ekorn && cd ekorn
cargo build --release

mkdir ~/holding && cd ~/holding                    # mappa der regnskapet ditt skal ligge
/sti/til/ekorn/target/release/ekorn start          # lager selskap.yaml: fyll inn selskapet ditt
/sti/til/ekorn/target/release/ekorn-app            # vindu
/sti/til/ekorn/target/release/ekorn                # eller terminal: viser hvor du står
```

Så: `ekorn foer 2025 --bank <fila fra banken>`, og følg det appen sier. `ekorn` uten noe mer viser hvor hvert år står og hva som er neste steg. `ekorn hjelp` viser alle kommandoene, og virker noe feil, sier `ekorn doktor` hva som må rettes. Mer i [Kom i gang](docs/kom-i-gang.md) og [Bruk](docs/bruk.md). Appen snakker også engelsk: `ekorn sprak en`, eller Innstillinger i vinduet ([Språk](docs/sprak.md)).

## Sende inn

Ekorn sender aksjonærregisteroppgaven, årsregnskapet og skattemeldingen selv: `ekorn send <år> aksjonaerregister|aarsregnskap|skattemelding`, eller «Send inn» i vinduet. Prøv mot myndighetenes testmiljø først. Den ekte innsendingen er åpen bak en port: du ser nøyaktig hva som sendes, og skriver selskapets organisasjonsnummer for å bekrefte. Årsregnskapet signerer du etterpå i Altinn med BankID, og skattemeldingen sender du der med «Send inn». Kommer ikke svaret på siste steg fram, sier Ekorn at det er usikkert og ber deg se i Altinn-innboksen.

Første gang trenger selskapet et oppsett hos Maskinporten: en nøkkel (lager Ekorn), en klient i Digdirs selvbetjening, og for skattemeldingen en systembruker i Altinn. Nøkkelen tar minutter. Resten venter på godkjenninger, og hvor lang tid de tar, avhenger av dem: begynn i god tid før fristen. Se [docs/maskinporten.md](docs/maskinporten.md) ([in English](docs/maskinporten.en.md)). Blir ikke oppsettet klart i tide, kan du levere årsregnskapet selv i Altinn. Skattemeldingen og aksjonærregisteroppgaven kan bare sendes fra et regnskapsprogram, så de to må en regnskapsfører levere for deg det året.

## Lagring

Når et år er låst, legger Ekorn krypterte kopier ([age](https://age-encryption.org)) av det på minst tre lagringssteder du velger: mapper (USB-disk, NAS, en mappe Jottacloud eller Syncthing speiler), S3-lagring i Norge, eller en venns lagringssted med en invitasjonskode. `ekorn lager`, eller «Lagring» i vinduet. Årskontrollen henter og sjekker hver kopi, gjenopprettingsarket lar deg hente et år uten Ekorn, og regnskapsføreren kan få lesetilgang. Steder utenfor EØS, Storbritannia og Sveits avvises (bokføringsforskriften § 7-5). Se [docs/lagring.md](docs/lagring.md).

## Ærlig om hvor det står

| | |
|---|---|
| Veiviser, bilag, gjennomgang, protokoll, tallgrunnlag, filer til myndighetene, låsing | Ferdig, i terminalen (`ekorn`) og i vinduet (`ekorn-app`) |
| Innsending fra appen | Ferdig: aksjonærregisteroppgaven, årsregnskapet og skattemeldingen. Prøvd mot opptak av svar: prøv testmiljøet først. Produksjon bak en port. Krever Maskinporten |
| Lagring | Ferdig: krypterte kopier på minst tre lagringssteder, årskontroll, gjenopprettingsark, lesetilgang for regnskapsfører |
| Linux-app (GTK 4 / libadwaita) | Ferdig |
| Mac-app (SwiftUI, macOS 14 eller nyere, Apple silicon og Intel) | Ferdig. Ikke notarisert hos Apple: første gang trykker du «Åpne likevel» under Personvern og sikkerhet |
| Windows-app (WinUI 3, Windows 10 og 11) | Ferdig, med installasjonsprogram uten administratorrettigheter |
| Ferdige nedlastinger | Under Releases på GitHub fra v1.6.1, for Linux, Mac og Windows, hver med signert attest |
| Aksjenoten i årsregnskapet | Lages og sendes med årsregnskapet når selskapet eier «andre aksjer» |
| Klage på skjønnsfastsatt skattemelding | Sendes ikke fra Ekorn. Lever klagen i Altinn |
| Driftsselskaper | Utenfor det Ekorn gjør, og blir ikke bygget |

## Personvern

- Regnskapet ligger i en mappe på maskinen din, og føres uten nett. Appen kontakter ingen av seg selv, bare når du ber om det: når du søker opp selskapet i Brønnøysundregistrene, henter årets transaksjoner fra banken Folio, sender inn til myndighetene, lager kopier på lagringsstedene dine, eller henter lovtekst fra Lovdata. Har du bedt om at arbeidskopien holdes oppdatert, sender appen den til lagringsstedene mens du arbeider. Ingen konto, ingen sporing.
- Fødselsnummer står bare i `selskap.yaml`, `<år>/config.yaml` og aksjonærregisterfilene. De er unntatt fra git, og fødselsnummer skrives aldri i regnskapet, protokollen, loggen eller gjennomgangen.
- Bilag og bankeksport er også unntatt fra git, men blir med i låsen og i den krypterte kopien.
- Kopiene krypteres med [age](https://age-encryption.org) og en nøkkel som bare du har, før de forlater maskinen. Mister du både maskinen og nøkkelen, kan ingen lese kopiene: skriv ut gjenopprettingsarket.
- Nøkkelen for Maskinporten ligger i `~/.config/ekorn/`, aldri i regnskapsmappa.

## Trenger jeg en AI-assistent?

Nei. Appen stiller spørsmålene selv, og regner selv.

Vil du ha noen å spørre underveis, kan en AI-assistent som kan lese mappa lede deg gjennom året (`veiviser`-skillen) eller se over et ferdig år som en kritisk leser (`gjennomgang`-skillen). Assistenten bruker de samme kommandoene som deg, svarer aldri på dine vegne, og endrer ikke tallene.

## Hvordan vet jeg at det er riktig?

- Bokføringsmodellen er liten og låst: [modellen](docs/modellen.md) lister hver hendelse Ekorn fører. Alt annet stopper den på.
- Modellen finnes også som formell spesifikasjon, og koden kontrolleres mot den. Det er utviklernes verktøy: du trenger det ikke for å bruke appen.
- Filene til myndighetene valideres mot Skatteetatens og Brønnøysundregistrenes skjemaer.
- Automatiske tester, og gjentatte brukertester der hvert funn er blitt en test.

Det erstatter ikke at et menneske som kan regnskap ser over.

## Takk og opphav

Ekorn er et selvstendig prosjekt som bygger på ideer og MIT-lisensiert kode fra to andre:

- **[olefredrik/Bodil](https://github.com/olefredrik/Bodil)**: den opprinnelige regnskapsmalen for passive holdingselskaper. Den låste bokføringsmodellen og arbeidsflyten kommer derfra. MIT-lisens.
- **[olefredrik/Wenche](https://github.com/olefredrik/Wenche)**: deler av innsendingskoden er portet derfra til Rust. MIT-lisens.

Opphavsretten til den opprinnelige koden står i [LICENSE](LICENSE). Alle som er brukt og takket: [Takk til](https://ekorn.michelli.no/takk/).

## Lisens

[MIT](LICENSE). Utgitt «som det er», uten garanti.

## For utviklere

Se [DEVELOPERS.md](DEVELOPERS.md): hvordan koden er lagt opp, hvordan den testes, og hvordan nettstedet bygges.
