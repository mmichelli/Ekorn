# Språk og mikrotekst

Ekorn snakker bokmål eller engelsk. Denne siden er reglene for teksten i appen, på begge språk, og ordlista som holder dem like.

## Hva som oversettes

| Oversettes (følger språket) | Alltid bokmål |
|---|---|
| Vinduet, terminalen, assistenttjenesten | `regnskap.md`, `spesifikasjoner.md`, `saf-t.xml` |
| Veiviserens spørsmål, valg, hjelpetekster og feilmeldinger | `protokoll.md`, `config.yaml`, filene i `innsending/` |
| Feilmeldinger, advarsler, status, frister | Gjennomgangen til regnskapsføreren |
| Det som skrives i loggen (det er eierens egen historikk) | Lovtekst fra Lovdata, og navn på skjemaer, lover og etater |

Det som går til myndighetene og regnskapsføreren er norsk av lov og av formål. Det oversettes aldri, uansett språk.

## Slik velges språket

`EKORN_SPRAK=nb|en`, ellers `language` i `look.json` (`system`, `nb` eller `en`; settes i Innstillinger, med `ekorn sprak en` eller av assistenten), ellers maskinens språk (`LC_ALL`, `LC_MESSAGES`, `LANG`). Engelsk brukes bare når maskinen er satt til engelsk. Alt annet gir bokmål.

## For utviklere

- Teksten i koden er bokmål, og er selv nøkkelen: `tr!("{aar} er låst.", aar)` eller `tr!("{n} linjer", n = antall)`. Bare navngitte plassholdere: regn ut formatering (beløp, datoer, `{:02}`) til en variabel først.
- En tekst i en fast tabell merkes med `n_!("…")` og vises med `sprak::tr(tekst)`.
- Engelsk står i `crates/core/sprak/en/<område>.txt`: oppføringer skilt med en tom linje, `nb: ` og `en: ` først på linja, fortsettelseslinjer med to mellomrom foran.
- En oppføring i katalogen kan ikke ha en tom linje inni seg: del en slik tekst i to `tr!`.
- `cargo test -p ekorn-core --test sprak` sier fra om en tekst uten engelsk, en oversettelse med andre plassholdere enn bokmålsteksten, og en oppføring som ikke lenger brukes.
- Testene kjører alltid på bokmål: `.cargo/config.toml` setter `EKORN_SPRAK=nb` når den ikke står fra før, så et språk valgt på maskinen ikke slår inn.
- Test på bokmål som før. En test som skal se engelsk, bruker `sprak::med(Sprak::En, || …)`.
- Står en kommando i parentes til slutt i en tekst, `(ekorn foer 2025)`, skal den stå på samme måte i engelsk: vinduet fjerner den.

## Mikrotekst

Det gjelder på begge språk.

1. **Si hva som skjedde, så hva brukeren gjør nå.** «Fant ikke selskap.yaml. Lag den med `ekorn start`.» Aldri bare «Feil» eller «Noe gikk galt».
2. **Si om noe er endret.** Ble ingenting skrevet, si det: «Ingenting er endret.» / «Nothing was changed.» Ble noe skrevet, si hvor.
3. **Knapper er verb.** «Før året», «Legg ved bilag», «Lås året» / «Do the books», «Attach documents», «Lock the year». Ikke «OK» eller «Ja» der handlingen kan navngis.
4. **Kort og konkret.** Én ting per setning. Ingen fyllord: «vennligst», «bare», «enkelt», «rett og slett» / «please», «simply», «just», «easily».
5. **Ikke skyld på brukeren.** «Datoen 31.02.2025 finnes ikke» heller enn «Du skrev en ugyldig dato».
6. **Du-form.** Appen er «Ekorn» når den sier hva den gjør og ikke gjør: «Ekorn gjetter ikke.» / «Ekorn doesn't guess.»
7. **Ingen tankestrek.** Bruk kolon eller punktum.
8. **Anførselstegn:** «…» på bokmål, "…" på engelsk.
9. **Tall og datoer** står i norsk form på begge språk (1 250 kr, 31.12.2025): de skal kunne sammenlignes med kontoutskriften og dokumentene.
10. **Lover og skjemaer** har norsk navn også på engelsk, med en kort forklaring første gang i en tekst der det trengs: «aksjeloven (the Limited Liability Companies Act) § 8-1», «RF-1086».
11. **Engelsk er britisk-nøytral og enkel**, skrevet for en som eier et norsk aksjeselskap men ikke er regnskapskyndig: «organisation», «licence» er greit; unngå idiomer.

## Engelsk stemme

Engelsk skrives som britisk engelsk, av en kul Oxford-utdannet tekstforfatter i London:
vennlig og avslappet, men korrekt og stram.

- Britisk stavemåte: organisation, colour, licence, cheque, centre. «Per cent» når det skrives ut.
- Oxford-komma: «the minutes, the accounts, and the tax return».
- Hele setninger, ikke stikkord. Korte setninger er bra, halve er det ikke.
- Ingen amerikanismer («check» for å kontrollere er greit, men ikke «gotten», «fall» for høst, «zip code»).
- Vennlig uten å være kjekk: ingen utropstegn, ingen vitser om skatt, ingen «Oops».
- Reglene for mikrotekst over gjelder fortsatt: knapper er verb, si hva som skjedde og hva du gjør nå.

## Ordliste

Ett ord for én ting, overalt.

| Bokmål | English |
|---|---|
| holdingselskap, passivt holdingselskap | holding company, passive holding company |
| aksjeselskap (AS) | limited company (AS) |
| regnskapsår, året | financial year, the year |
| føre (året), føring | do the books (for the year), bookkeeping |
| veiviseren | the guide |
| bankeksport, bankfil | bank export, bank file |
| banklinje, transaksjon | bank line, transaction |
| bilag | supporting document, kort: document (a receipt, an invoice, minutes, a loan agreement or a bank statement that backs an entry) |
| legge ved bilag | attach a document |
| regnskapsfører | accountant |
| gjennomgang | review |
| årsregnskap | annual accounts |
| skattemelding | tax return |
| aksjonærregisteroppgaven (RF-1086) | the shareholder register return (RF-1086) |
| generalforsamling, protokoll | general meeting, minutes |
| utbytte, avsatt utbytte | dividend, dividend payable |
| lån fra aksjonær | shareholder loan |
| lån fra selskap, långiver | loan from company, lender |
| lån i banken, gjeld til kredittinstitusjoner | bank loan, debt to credit institutions |
| terminbeløp, avdrag, restgjeld | regular payment, instalment, remaining balance |
| påløpte renter, pant | accrued interest, pledge |
| utsatt skattefordel, utsatt skatt | deferred tax asset, deferred tax |
| egenkapital, aksjekapital, overkurs | equity, share capital, share premium |
| eierpost, aksjer | shareholding, shares |
| datterselskap | subsidiary |
| fritaksmetoden | the participation exemption |
| fremførbart underskudd | tax loss carried forward |
| betalbar skatt, skattekostnad | tax payable, tax expense |
| leverandørgjeld | accounts payable |
| åpningsbalanse, åpningssaldo | opening balance |
| saldo | balance |
| frist | deadline |
| låse året, låst | lock the year, locked |
| sikre (kryptert kopi) | back up (encrypted copy) |
| nøkkel | key |
| sende inn, innsending | submit, submission |
| testmiljøet | the test environment |
| Skatteetaten | the Norwegian Tax Administration (Skatteetaten) |
| Brønnøysundregistrene, Regnskapsregisteret | the Brønnøysund Register Centre, the Register of Company Accounts |
| org.nr. | organisation number |
| fødselsnummer | national identity number (fødselsnummer) |
| utenfor modellen | outside what Ekorn can do |
| flagge og spørre | flag and ask |
| avvik | discrepancy, discrepancies |
| logg | log |
| innstillinger | settings |
