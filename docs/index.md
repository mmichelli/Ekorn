# Ekorn

**Regnskap for et passivt holdingselskap, på din egen maskin.**

Et holdingselskap som bare eier aksjer og har en bankkonto, må likevel føre regnskap og levere årsregnskap, skattemelding og aksjonærregisteroppgave hvert år. Ekorn er en lokal app som tar deg fra bankens CSV-fil til ferdige filer, ett spørsmål om gangen.

[Kom i gang →](kom-i-gang.md){ .md-button .md-button--primary }
[Slik går et år →](bruk.md){ .md-button }

![Veiviseren spør om en utbetaling til eier](veiviser.png)

## Tre ting Ekorn lover

<div class="grid cards" markdown>

-   **Den spør bare om det bare du vet**

    Bankgebyrer, renter og utbytte fra selskapene du eier fører Ekorn selv. Du svarer på resten: hva en overføring til deg var, saldoen 31.12, ubetalte regninger og utbytte. Hvert valg forklarer hva det gjør med regnskapet.

-   **Den gjetter ikke**

    Passer noe ikke i den [låste modellen](modellen.md), stopper Ekorn og sier hvorfor. Et svar som ikke kan stemme, lagres ikke. Stemmer ikke saldoen med banken, føres ikke året før feilen er funnet.

-   **Den holder alt hos deg**

    Regnskapet ligger i en mappe på maskinen din. Appen kontakter ingen av seg selv, bare når du ber om det: når du søker opp selskapet i Brønnøysundregistrene, henter årets transaksjoner fra banken Folio, sender inn til myndighetene, lager kopier på lagringsstedene dine, eller henter lovtekst fra Lovdata. Har du bedt om at arbeidskopien holdes oppdatert, sender appen den til lagringsstedene mens du arbeider. Ingen konto, ingen sporing. Fødselsnummer skrives aldri i regnskapet, protokollen eller loggen.

</div>

## Fra bankfil til låst år

1. **Bank.** Last ned årets transaksjoner som CSV fra nettbanken.
2. **Veiviser.** Svar på spørsmålene. Ekorn fører, regner skatt og kontrollerer hvert tall.
3. **Bilag.** Ekorn sier hvilke dokumenter året trenger, og hvorfor.
4. **Gjennomgang.** Én fil til regnskapsføreren med alt de trenger for å se over.
5. **Protokoll, filer og innsending.** Protokollen for generalforsamlingen, årsregnskapet, skattemeldingen og aksjonærregisteroppgaven, sendt fra appen når du har bekreftet.
6. **Lås og lagre.** Året låses med sjekksummer, og krypterte kopier legges på minst tre lagringssteder du velger.

![Bilagene året trenger](bilag.png)

## Hvem passer det for?

**Passive holdingselskaper**: selskaper som eier aksjer i andre selskaper og ellers bare har bankkostnader og bankrenter, og eventuelt mottar og deler ut utbytte. Selskapet kan også ha børsnoterte aksjer og andeler i norske aksjefond hos en megler, et nedbetalingslån i banken og lån til eller fra et annet selskap. Har det ansatte, salg, mva, kassekreditt eller lån til eier, er det utenfor det Ekorn gjør, og appen sier fra.

!!! warning "Ekorn er ikke en regnskapsfører"
    Ekorn er et hjelpeverktøy. Det appen lager må kontrolleres før innsending, og en regnskapsfører bør se over det første året. Les [Ansvar](ansvar.md).

## Hvor langt er det kommet?

Veiviseren, bilagene, protokollen, innsendingsfilene, låsing, innsending og lagring er ferdige, i terminalen og i appen for Linux, Mac og Windows. Innsendingen krever et engangsoppsett hos [Maskinporten](maskinporten.md), og bør prøves mot testmiljøet først. Kopiene: [Lagring](lagring.md). Nedlastingene ligger under [Releases på GitHub](https://github.com/mmichelli/Ekorn/releases). Se [Appen](app.md) for detaljene.

## Trenger jeg en AI?

Nei. Vil du ha noen å spørre underveis, kan en AI-assistent som Claude Code lede deg gjennom året eller se over et ferdig år. Den bruker de samme kommandoene som deg, og svarer aldri på dine vegne. Se [Bruk](bruk.md#med-en-ai-assistent).

Ekorn er gratis og åpen kildekode, og bygger på [olefredrik/Bodil](https://github.com/olefredrik/Bodil).
