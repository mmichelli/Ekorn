# Slik går et år

Du fører ett regnskapsår av gangen, etter at året er slutt. Kjør `ekorn` (uten noe mer) når som helst: den viser hvor hvert år står og hva som er neste steg. I appen står det samme på årskortet, og knappen for neste steg er framhevet.

![Årskortet i appen](app.png)

## 1. Hent bankfila

Last ned alle transaksjonene på selskapets konto fra 01.01 til 31.12 som CSV fra nettbanken. Ekorn fører selskaper med én bankkonto: har selskapet flere, må en regnskapsfører føre året.

```bash
ekorn foer 2025 --bank ~/Nedlastinger/kontoutskrift.csv
```

Ekorn kopierer fila inn i `2025/bankeksport.csv` og lar originalen stå. Den leser komma og semikolon, norske datoer og beløp, og både én beløpskolonne og egne kolonner for inn og ut. Kjenner den ikke igjen kolonnene, sier den hvilke den fant.

Har selskapet børsnoterte aksjer på en konto hos en megler, trenger Ekorn også en fil med bevegelsene der: `--megler <fil>`. Oppsettet står i [megler.md](megler.md).

## 2. Svar på spørsmålene

Veiviseren går gjennom året linje for linje. Det den kan avgjøre selv (bankgebyrer, renter, utbytte fra et selskap du eier) fører den, og viser hvilken regel som avgjorde det. Resten spør den om:

- Fremførbart underskudd og fjorårets tall, det første året.
- Linjer bare du kan forklare, som en overføring til eller fra deg selv.
- Saldoen i banken 31.12. Stemmer den ikke med det bankfila gir, stopper året til feilen er funnet.
- Regninger for året som sto ubetalt 31.12, og regninger fra i fjor som ingen betaling har gjort opp.
- Om styret foreslår utbytte for året.

Svarene som passer teksten og beløpet på linja, står først. Terminalen viser bare dem når det er mange: `v` viser alle.

Hvert valg forklarer hva det gjør med regnskapet. Et valg som ikke er lov (for eksempel utbytte uten fri egenkapital, aksjeloven § 8-1) er sperret, med grunnen. Et valg som er utenfor det Ekorn kan føre, er merket: velger du det, stopper veiviseren, og en regnskapsfører må føre året.

Svarene lagres etter hvert i `<år>/svar.yaml`, så du kan avbryte og fortsette senere. `a` angrer forrige svar. Til slutt ser du nøkkeltallene, og bekrefter før `<år>/regnskap.md` skrives og kontrolleres mot [bokføringsmodellen](modellen.md).

![Når alle spørsmål er besvart](veiviser-ferdig.png)

## 3. Legg ved bilagene

```bash
ekorn bilag 2025                      # hva året trenger, og hva som er lagt ved
ekorn bilag 2025 3 ~/Dokumenter/protokoll-juni.pdf
```

Det som er bokført skal kunne dokumenteres (bokføringsloven § 10). Ekorn utleder kravene av det som er ført:

| Ført | Bilag | |
|---|---|---|
| En kostnad som ikke er bankgebyr, eller en ubetalt regning | Faktura eller kvittering | påkrevd |
| Utbytte vedtatt og utbetalt i året | Protokollen fra generalforsamlingen som vedtok det | påkrevd |
| Kjøp eller salg av aksjer | Avtale eller sluttseddel | påkrevd |
| Betaling av skatt | Skatteoppgjøret | påkrevd |
| Bankinnskuddet 31.12 | Årsoppgaven fra banken | påkrevd |
| Lån fra deg til selskapet | Låneavtale. Finnes det ingen skriftlig, skriver du den nå og daterer den dagen du signerer | påkrevd |
| Åpningsbalansen og fjorårets tall, når du har skrevet dem inn selv | Fjorårets årsregnskap, slik det ble sendt inn | påkrevd |
| Fremførbart underskudd du har skrevet inn selv | Fjorårets skattemelding, slik den ble levert | påkrevd |
| Utbytte mottatt | Utbyttemelding fra selskapet | anbefalt |

Bankgebyrer og bankrenter er dokumentert av bankens egne utskrifter. Du trenger ingen kontokoder: dem setter Ekorn.

Har du mange filer, velg «Finn bilag i en mappe …» på siden Bilag (eller `ekorn bilag 2025 --finn <mappe>`). Ekorn leser PDF-ene og de elektroniske fakturaene (EHF) i mappa og foreslår hvilket bilag hver hører til: samme beløp, og en dato som passer. Ingenting legges ved før du velger.

**Fra 2027** skal en faktura fra en annen bokføringspliktig mottas som elektronisk faktura, som EHF (bokføringsloven § 10 annet ledd), og oppbevares i sitt opprinnelige format (§ 13 annet ledd). Ekorn legger XML-fila ved som den er, og sier fra hvis den er stilet til et annet organisasjonsnummer. For 2027 til 2029 kan partene avtale et annet elektronisk format (bokføringsforskriften § 5-2-9). Får du bare en PDF, avklar med regnskapsfører.

Fila kopieres til `<år>/bilag/` og føres med sjekksum i `<år>/bilag.yaml`. Endres eller forsvinner et bilag etterpå, sier kontrollen fra. Bilagene skal oppbevares i fem år.

## 4. La noen se over

```bash
ekorn gjennomgang 2025 --til gjennomgang-2025.md
```

Gjennomgangen er én fil med alt en regnskapsfører trenger for å se over året: det som bygger på dine svar, det reglene avgjorde, transaksjonene, åpningsbalansen, tallene, skatteberegningen steg for steg, bilagene og kontrollene. Den inneholder ikke fødselsnummer. **La en regnskapsfører se over det første året.**

## 5. Protokoll

```bash
ekorn protokoll 2025
```

Ekorn spør om datoen generalforsamlingen ble holdt (frist 30. juni), og skriver `<år>/protokoll.md` fra det kontrollerte regnskapet. Les den, rett det som ikke stemmer med møtet, og signer. Ekorn daterer aldri et vedtak tilbake: er utbytte allerede utbetalt i året, omtales det som et faktum.

## 6. Filer til myndighetene

```bash
ekorn config 2025         # spør om formuesverdien av alle aksjene (verdien per aksje står i RF-1088). «vet ikke» går også
ekorn innsending 2025     # årsregnskap, skattemelding og aksjonærregisteroppgave som filer
```

`ekorn innsending` sender ingenting. Så sender du, ett dokument om gangen, eller med «Send inn» i vinduet:

```bash
ekorn send 2025 aksjonaerregister
ekorn send 2025 skattemelding
ekorn send 2025 aarsregnskap
```

Ekorn viser hva som sendes, og spør først. I produksjon skriver du selskapets organisasjonsnummer for å bekrefte. Årsregnskapet signerer du etterpå i Altinn med BankID, og skattemeldingen sender du der med «Send inn». Oppsettet første gang: [Maskinporten](maskinporten.md).

!!! info "Frister"
    Aksjonærregisteroppgaven 31. januar · skattemeldingen 31. mai · generalforsamling 30. juni · årsregnskapet 31. juli. `ekorn` viser hvor mange dager det er igjen, og sier fra når en frist er passert.

## 7. Lås og sikre

Når innsendingen er bekreftet:

```bash
ekorn laas 2025                          # ber deg skrive årstallet for å bekrefte
ekorn ny-nokkel                          # én gang: lag krypteringsnøkkelen
ekorn lager                              # velg minst tre lagringssteder, og lag kopiene
```

Et låst år endres aldri. Låsen har sjekksummen av hver fil, og `ekorn kontroller` oppdager enhver endring. En feil i et låst år rettes i det åpne året. Den rettelsen kan veiviseren ikke føre ennå, så ta den med en regnskapsfører, se [Arbeidsflyt og låsing](arbeidsflyt.md). Mister du både maskinen og nøkkelen, kan ingen lese kopiene: skriv ut gjenopprettingsarket (`ekorn lager gjenopprettingsark`). Se [Lagring](lagring.md).

## Når noe ikke stemmer

- `ekorn sjekk <år>` kontrollerer regnskapet på nytt. Endrer du bankfila eller et svar etter at regnskapet er skrevet, ser Ekorn at regnskapet ikke lenger følger av grunnlaget, og ber deg kjøre veiviseren igjen.
- `ekorn logg` viser alt som er gjort, med tidspunkt, svar og filer.
- Stopper veiviseren fordi noe er utenfor modellen, er svarene lagret. `ekorn gjennomgang <år>` lager da det en regnskapsfører trenger for å føre året.

## Med en AI-assistent

Appen trenger ingen AI. Men åpner du mappa i [Claude Code](https://claude.com/claude-code) med Ekorn-repoets skills, kan assistenten:

- **Lede deg gjennom året** (`veiviser`-skillen): den stiller veiviserens spørsmål med vanlige ord, forklarer begrepene, og sender svarene dine videre. Den svarer aldri på dine vegne og gjetter aldri et tall.
- **Se over et ferdig år** (`gjennomgang`-skillen): den leser gjennomgangen som en kritisk leser og sier hva en regnskapsfører ville stilt spørsmål ved. Den endrer ingenting.

Assistenten bruker de samme kommandoene som deg (`ekorn foer <år> --neste` og `--svar` gir og tar spørsmålene som JSON), så tallene er Ekorns uansett.
