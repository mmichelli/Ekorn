# Regnskap 2025, Eksempel Holding AS

Ført med Ekorns veiviser fra `2025/bankeksport.csv`. Svarene står i `2025/svar.yaml`.

## Resultatregnskap
| Post | 2025 | 2024 |
|---|--:|--:|
| Salgsinntekter | 0 | 0 |
| Andre driftsinntekter | 0 | 0 |
| Lønnskostnader | 0 | 0 |
| Avskrivninger | 0 | 0 |
| Andre driftskostnader | 300 | 0 |
| Utbytte fra datterselskap og tilknyttet selskap | 200 000 | 0 |
| Utbytte fra andre aksjer | 0 | 0 |
| Gevinst ved realisasjon av aksjer | 0 | 0 |
| Andre finansinntekter (renteinntekter) | 0 | 0 |
| Rentekostnader | 25 000 | 0 |
| Tap ved realisasjon av aksjer | 0 | 0 |
| Andre finanskostnader | 0 | 0 |
| Skattekostnad | 0 | 0 |
| **Årsresultat** | 174 700 | 0 |

## Balanse per 31.12
### Eiendeler
| Post | 2025 | 2024 |
|---|--:|--:|
| Aksjer i datterselskap | 0 | 0 |
| Investeringer i tilknyttet selskap | 1 000 000 | 1 000 000 |
| Andre aksjer | 500 000 | 500 000 |
| Langsiktige fordringer | 0 | 0 |
| Kortsiktige fordringer | 0 | 0 |
| Bankinnskudd | 19 700 | 20 000 |
| **Sum eiendeler** | 1 519 700 | 1 520 000 |

### Egenkapital og gjeld
| Post | 2025 | 2024 |
|---|--:|--:|
| Aksjekapital | 30 000 | 30 000 |
| Overkursfond | 0 | 0 |
| Annen egenkapital | 664 700 | 490 000 |
| Lån fra aksjonær | 0 | 0 |
| Andre langsiktige lån | 825 000 | 1 000 000 |
| Leverandørgjeld | 0 | 0 |
| Betalbar skatt | 0 | 0 |
| Skyldige offentlige avgifter | 0 | 0 |
| Avsatt utbytte | 0 | 0 |
| Annen kortsiktig gjeld | 0 | 0 |
| **Sum egenkapital og gjeld** | 1 519 700 | 1 520 000 |

## Skattemessig
| Post | 2025 |
|---|--:|
| Fremførbart underskudd 01.01 (fjorårets «Underskudd til fremføring neste år», eller fjorårets skattemelding) | 0 |
| Mottatt utbytte (datterselskap og andre aksjer) | 200 000 |
| Skattepliktig del av utbyttet (3 %-sjablon, 0 ved eierandel over 90 %) | 6 000 |
| Renteinntekter (fullt skattepliktig) | 0 |
| Driftskostnader og rentekostnader (fradrag) | 25 300 |
| Gevinst (+) / tap (−) ved realisasjon av aksjer, holdt utenfor (fritaksmetoden) | 0 |
| Skattepliktig inntekt før fradrag | -19 300 |
| Anvendt fremført underskudd | 0 |
| Skattepliktig inntekt | -19 300 |
| Beregnet skatt (22 %) | 0 |
| **Underskudd til fremføring neste år** | 19 300 |

## Utbytte
| Post | 2025 |
|---|--:|
| Utestående avsatt utbytte 01.01 | 0 |
| Utbetalt i året mot den avsetningen | 0 |
| Utbytte vedtatt og utbetalt i året (uten forutgående avsetning) | 0 |
| Avsatt for året (styrets forslag, vedtas i protokollen) | 0 |
| **Utestående avsatt utbytte 31.12** | 0 |

## Ubetalte regninger per 31.12
| Leverandør | Fakturadato | Beløp |
|---|---|--:|
| Ingen | | |

| Post | 2025 |
|---|--:|
| Leverandørgjeld 01.01 | 0 |
| Betalt i året | 0 |
| Ubetalte regninger per 31.12 | 0 |
| **Leverandørgjeld 31.12** | 0 |

## Lån fra selskap
Långiver: Fjordheim Teknologi AS (org.nr. 987654321).

| Post | 2025 |
|---|--:|
| Lån fra selskap 01.01 | 1 000 000 |
| Innbetalt (+) / nedbetalt (−) i året | 0 |
| Renter lagt til lånet | 25 000 |
| Motregnet mot utbytte til gode | -200 000 |
| **Lån fra selskap 31.12** | 825 000 |

## Fordringer
Utbytte som selskaper selskapet eier aksjer i, har vedtatt, og som ikke er betalt til selskapet. Utbyttet er inntekt det året det ble vedtatt.

| Post | 2025 |
|---|--:|
| Utbytte til gode 01.01 | 0 |
| Vedtatt og ikke betalt 31.12: Fjordheim Teknologi AS (eierandel 25 %) | 200 000 |
| Gjort opp mot lånet fra selskap (motregning) | 200 000 |
| Betalt inn i året | 0 |
| **Utbytte til gode 31.12** | 0 |

## Transaksjonslogg
| Dato | Beskrivelse | Beløp | Klassifisert som |
|---|---|--:|---|
| 2025-03-31 | Gebyr nettbank | -300 | Andre driftskostnader |

## Noter
Teksten under er et utkast til noter til årsregnskapet. Les den gjennom: den bygger på regnskapet og selskap.yaml, og Ekorn vet ikke alt om selskapet.

**Note 1 Regnskapsprinsipper**
Årsregnskapet er satt opp etter regnskapsloven og god regnskapsskikk for små foretak, under forutsetning om fortsatt drift. Aksjer i datterselskap, investeringer i tilknyttet selskap og andre aksjer er vurdert til kostpris. Utbytte fra aksjene er inntektsført det året selskapet som deler ut, vedtok det. Utbytte som er vedtatt og ikke betalt 31.12, står som kortsiktig fordring til pålydende. Gjeld er ført til pålydende. Skattekostnaden er betalbar skatt for året. Utsatt skatt og utsatt skattefordel er ikke regnskapsført.

**Note 2 Ansatte og godtgjørelser**
Selskapet har ikke hatt ansatte i 2025, og har ikke betalt lønn eller annen godtgjørelse til daglig leder eller styret.

**Note 3 Lån og sikkerhetsstillelse**
Selskapet skylder Fjordheim Teknologi AS 825 000 kr per 31.12.2025. Lånet skal ikke betales tilbake innen ett år, og står som langsiktig gjeld. Fjordheim Teknologi AS er et tilknyttet selskap, så hele beløpet er gjeld til tilknyttet selskap. Renter for 2025 på 25 000 kr er lagt til lånet. 200 000 kr av lånet er gjort opp ved motregning mot utbytte selskapet hadde til gode hos långiveren. Selskapet har ikke gitt lån til eller stilt sikkerhet for daglig leder, styremedlemmer eller aksjonærer.

**Note 4 Aksjer i andre selskap**
Selskapet eier per 31.12.2025:
- Fjordheim Teknologi AS: eierandel 25 %, kostpris 1 000 000 kr, tilknyttet selskap (regnskapsloven § 1-4).
- Bakke Invest AS: eierandel 10 %, kostpris 500 000 kr, andre aksjer.

**Note 5 Egenkapital**
Aksjekapitalen er 30 000 kr. Egenkapitalen var 520 000 kr ved inngangen til året. Årsresultatet er 174 700 kr, og utbytte vedtatt i året og avsatt for året er 0 kr. Egenkapitalen er 694 700 kr per 31.12.2025.

## Merknader
- Balansekontroll: sum eiendeler = sum EK og gjeld (✓)
- Saldoen 31.12 er kontrollert mot banken.
- Utbytte til gode fra Fjordheim Teknologi AS, 200 000 kr: ført som inntekt og «Kortsiktige fordringer» etter svar i veiviseren.
