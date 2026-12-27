------------------------------- MODULE Ekorn -------------------------------
(***************************************************************************)
(* Den låste bokføringsmodellen til Ekorn som tilstandsmaskin.             *)
(*                                                                         *)
(* Tilstanden er balansen pluss årets løpende resultatposter. Hver         *)
(* hendelse (en rad i bankeksporten, eller årsavslutningen) er én aksjon.  *)
(* En hendelse som modellen ikke tillater i gjeldende tilstand er ikke     *)
(* aktivert: det er det CLAUDE.md kaller «flagg og spør».                  *)
(*                                                                         *)
(* Samme modul brukes på tre måter:                                        *)
(*   MC.tla    sjekker reglene selv, for alle hendelsesforløp innenfor     *)
(*             små grenser.                                                *)
(*   Spor.tla  sjekker ett faktisk regnskapsår: transaksjonsloggen i       *)
(*             <år>/regnskap.md må være et lovlig forløp, og sluttallene   *)
(*             må være de modellen gir (scripts/tla_sjekk.py).             *)
(*   Rust.tla  holder utgaven appen kjører (crates/core/src/modell.rs) lik *)
(*             denne: tilfeldige forløp i begge (scripts/rust_mot_tla.sh). *)
(*                                                                         *)
(* Hver hendelse gir også ett eller flere bilag i en dobbelt hovedbok       *)
(* (Bilag og saldo under). Hovedboken er det som eksporteres som SAF-T     *)
(* Financial, og den skal til enhver tid stemme med modellens balanse.     *)
(*                                                                         *)
(* Reglene er hentet fra CLAUDE.md og .claude/skills/bokforing/SKILL.md.   *)
(* Endres modellen der, skal den endres her i samme PR.                    *)
(***************************************************************************)
EXTENDS Integers, Sequences, TLC

CONSTANTS
    Krone,      \* regneenheter per krone: 1 i modellsjekk, 100 (øre) i sporsjekk
    Aapning,    \* åpningsbalansen 01.01, se Init
    Hendelser   \* hendelsene Next velger blant (brukes ikke av Spor.tla)

VARIABLES
    bal,        \* balansen. annenEK er inngående verdi til årsavslutningen
    res,        \* årets løpende poster, nullstilles ved årsavslutning
    fremfoert,  \* fremførbart underskudd 01.01
    friEKSist,  \* det som kan deles ut etter sist avsluttede balanse (asl. § 8-1):
                \* opptjent egenkapital. Overkursen er innskutt av aksjonærene, og
                \* tilbakebetaling av den er ikke utbytte (sktl. § 10-11 andre ledd)
    skattIB,    \* betalbar skatt 01.01: skatten for fjoråret, før noe er betalt
    fjor,       \* tallene fra sist avsluttede år, til kontroll mot regnskap.md
    aarNr,      \* antall avsluttede år
    saldo,      \* hovedboken: konto -> saldo, debet positiv, kredit negativ
    ub          \* hovedbokens utgående saldoer for sist avsluttede år

vars == <<bal, res, fremfoert, friEKSist, skattIB, fjor, aarNr, saldo, ub>>

\* Kontoplanen (NS 4102-nummer). Grupperingskodene for SAF-T ligger i
\* scripts/tla_sjekk.py. [1]: alltid 0 når året er avsluttet.
\*   1070 Utsatt skattefordel (av underskudd til fremføring)
\*   1300 Aksjer i datterselskap
\*   1320 Lån til foretak i samme konsern (datterselskap)
\*   1330 Investeringer i tilknyttet selskap
\*   1340 Lån til tilknyttet selskap
\*   1350 Andre aksjer
\*   1390 Andre langsiktige fordringer (lån til andre selskaper)
\*   1570 Andre kortsiktige fordringer (utbytte selskapet har til gode)
\*   1575 Salgssum til gode (for aksjer selskapet har solgt)
\*   1579 Skatt til gode (forskuddsskatt betalt utover skatten)          [1]
\*   1580 Betalt til banken på lånet, ikke fordelt på avdrag og renter   [1]
\*   1810 Markedsbaserte aksjer, til kostpris minus nedskrivning
\*   1920 Bankinnskudd
\*   1930 Innskudd på konto hos megler
\*   2000 Aksjekapital
\*   2020 Overkurs
\*   2050 Annen egenkapital
\*   2220 Gjeld til kredittinstitusjoner (lån i banken)
\*   2250 Lån fra aksjonær
\*   2290 Andre langsiktige lån (lån fra selskap)
\*   2400 Leverandørgjeld
\*   2500 Betalbar skatt
\*   2800 Avsatt utbytte
\*   2950 Påløpte renter (på lånet i banken, ikke forfalt)
\*   7790 Andre driftskostnader
\*   7791 Andre driftskostnader uten fradrag (tvangsmulkt, forsinkelsesgebyr,
\*        tilleggsskatt, bøter og gaver)
\*   8000 Utbytte, eierpost 20 % eller mer
\*   8030 Renteinntekt fra foretak i samme konsern
\*   8050 Renteinntekt
\*   8055 Renter på tilbakebetalt skatt, skattefrie (skatteloven § 5-60)
\*   8071 Utbytte, eierpost under 20 %
\*   8078 Gevinst ved salg av aksjer
\*   8079 Reversering av nedskrivning av finansielle eiendeler
\*   8115 Nedskrivning av finansielle eiendeler (aksjer hos megler og i andre
\*        selskaper)
\*   8130 Rentekostnad til foretak i samme konsern (renter på lån fra et selskap
\*        i samme konsern, regnskapsloven § 6-1 nr. 17)
\*   8150 Rentekostnad
\*   8155 Renter på skatt, uten fradrag (rentetillegg på restskatt)
\*   8178 Tap ved salg av aksjer
\*   8300 Skattekostnad
\*   8320 Endring i utsatt skattefordel (skattekostnad)
\*   8920 Avsatt utbytte (disponering)
\*   8960 Overført annen egenkapital
Kontoer == {1070, 1300, 1320, 1330, 1340, 1350, 1390, 1570, 1575, 1579,
            1580, 1810, 1920, 1930, 2000, 2020, 2050, 2220, 2250, 2290,
            2400, 2500, 2800, 2950, 7790, 7791, 8000, 8030, 8050, 8055,
            8071, 8078, 8079, 8115, 8130, 8150, 8155, 8178, 8300, 8320,
            8920, 8960}

\* Eierpostene i balansen, etter rskl. § 1-3 og § 1-4: datterselskap ved kontroll
\* (over 50 % av stemmene), tilknyttet selskap ved betydelig innflytelse (normalt
\* 20 % av stemmene eller mer), ellers andre aksjer. Navnet er feltet i bal.
Kategorier == {"datter", "tilknyttet", "andre"}

Resultatkontoer == {k \in Kontoer : k >= 3000}

\* Netto rentekostnader over terskelen er utenfor modellen: «Avskjæring av
\* rentefradrag etter tredje ledd foretas bare dersom netto rentekostnader
\* overstiger et terskelbeløp. ... For selskap mv. som ikke er i konsern er
\* terskelbeløpet 5 millioner kroner» (skatteloven § 6-41 fjerde ledd).
RenteTerskel == 5000000

NullRes == [drift |-> 0, utenFradrag |-> 0, utbFritatt |-> 0, utbDatterSjablon |-> 0, utbAndre |-> 0,
            fin |-> 0, renteSkattefri |-> 0, renteKonsern |-> 0, rente |-> 0, renteAvSkatt |-> 0, renteTilKonsern |-> 0,
            gevinst |-> 0, tap |-> 0,
            vedtatt |-> 0, vedtattUbetalt |-> 0, utbetalt |-> 0, ikkeKrevd |-> 0, skattFastsatt |-> 0,
            nedskrevet |-> 0, reversert |-> 0, kildeskatt |-> 0, utsatt |-> 0,
            forhoyet |-> 0, tilbakebetalt |-> 0]

NullFjor == [drift |-> 0, utenFradrag |-> 0, utbDatter |-> 0, utbAndre |-> 0, fin |-> 0, renteSkattefri |-> 0, renteKonsern |-> 0,
             rente |-> 0, renteAvSkatt |-> 0, renteTilKonsern |-> 0,
             gevinst |-> 0, tap |-> 0, nedskrevet |-> 0, reversert |-> 0,
             sklUtbytte |-> 0, sklInntekt |-> 0,
             anvendt |-> 0, skattekostnad |-> 0, skattIkkeKrevd |-> 0, skattFastsatt |-> 0, kildeskatt |-> 0,
             utsatt |-> 0,
             aarsresultat |-> 0,
             vedtatt |-> 0, vedtattUbetalt |-> 0, utbetalt |-> 0, tilbakebetalt |-> 0,
             avsetning |-> 0]

Min(a, b) == IF a < b THEN a ELSE b
Max(a, b) == IF a > b THEN a ELSE b

\* n/d rundet opp til nærmeste hele krone, for n >= 0.
RundOpp(n, d) == Krone * ((n + d * Krone - 1) \div (d * Krone))

\* n/d rundet ned til nærmeste hele krone, for n >= 0. Skatten rundes slik:
\* «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste
\* hele krone» (skattebetalingsforskriften § 10-4-4).
RundNed(n, d) == Krone * (n \div (d * Krone))

\* Beløpet i hele kroner, slik en post står i skattemeldingen, for n >= 0. En
\* halv krone rundes til nærmeste partall.
HeleKroner(n) ==
    LET kr == n \div Krone
        rest == n % Krone
    IN  Krone * (kr + (IF 2 * rest > Krone \/ (2 * rest = Krone /\ kr % 2 = 1)
                       THEN 1 ELSE 0))

-----------------------------------------------------------------------------
(* Avledede størrelser *)

\* Markedsbaserte aksjer står til kostpris minus nedskrivning: den laveste av
\* kostpris og markedsverdi. «Omløpsmidler skal vurderes til laveste av
\* anskaffelseskost og virkelig verdi» (regnskapsloven § 5-2), og små foretak kan
\* bruke den regelen på markedsbaserte finansielle omløpsmidler (§ 5-8 andre ledd).
Marked == bal.marked - bal.markedNed

\* Langsiktige lån til andre selskaper, på linjen for forholdet til låntakeren
\* (rskl. § 6-2): datterselskap, tilknyttet selskap eller et annet selskap.
Utlaan == bal.utlaanDatter + bal.utlaanTilknyttet + bal.utlaanAndre

\* Aksjer i andre selskaper er anleggsmidler og står til kostpris. De skrives ned til
\* virkelig verdi ved verdifall som forventes ikke å være forbigående, og
\* nedskrivningen føres tilbake når grunnlaget for den ikke lenger er til stede
\* (regnskapsloven § 5-3). bal.datter, bal.tilknyttet og bal.andre er kostprisen:
\* linjene i balansen viser kostprisen minus nedskrivningen.
Nedskrevet == bal.nedDatter + bal.nedTilknyttet + bal.nedAndre

\* bal.terminer er det som er betalt til banken på lånet og ikke fordelt på avdrag
\* og renter ennå. Det står som en eiendel til årsoppgaven fra banken fordeler det.
\* bal.skattefordel er utsatt skattefordel av underskudd til fremføring: skatten
\* selskapet sparer når underskuddet brukes mot senere inntekt (regnskapsloven § 6-2
\* har linjen under immaterielle eiendeler).
\* bal.skattTilGode er skatt selskapet har betalt for mye og har til gode hos
\* Skatteetaten: forskuddsskatt utover skatten i balansen.
Eiendeler ==
    bal.bank + bal.megler + bal.fordring + bal.salgssum + bal.datter + bal.tilknyttet + bal.andre - Nedskrevet + Utlaan
    + Marked + bal.terminer + bal.skattefordel + bal.skattTilGode

\* Løpende resultat før skatt og før ubetalte regninger per 31.12.
ResultatHittil ==
    res.utbFritatt + res.utbDatterSjablon + res.utbAndre + res.fin + res.renteSkattefri + res.renteKonsern
    + res.gevinst + res.reversert - res.tap - res.nedskrevet - res.drift - res.utenFradrag
    - res.rente - res.renteAvSkatt - res.renteTilKonsern

\* Utbytte vedtatt i året reduserer egenkapitalen det året, også når det ikke er
\* betalt. Skatt som ikke kreves inn, øker den, og kildeskatt, en nedgang i
\* utsatt skattefordel og fjorårets skatt fastsatt høyere enn avsatt reduserer den.
Egenkapital ==
    bal.aksjekapital + bal.overkurs + bal.annenEK + ResultatHittil + res.ikkeKrevd
    - res.skattFastsatt - res.kildeskatt - res.utsatt - res.vedtatt

Gjeld == bal.laan + bal.andreLaan + bal.banklaan + bal.paalopt + bal.lev + bal.skatt + bal.avsatt

\* Skatteberegningen ved årsavslutning. u = ubetalte regninger per 31.12.
\* Andre driftskostnader i resultatet: med og uten fradrag, og regningene som er
\* ubetalt per 31.12.
Driftskost(u) == res.drift + res.utenFradrag + u

\* Driftskostnadene som gir fradrag, i hele kroner slik skattemeldingen regner:
\* linja i resultatet, og så tillegget for det som ikke gir fradrag. Fradrag gis
\* for kostnad som er pådratt for å erverve, vedlikeholde eller sikre skattepliktig
\* inntekt (skatteloven § 6-1 første ledd).
FradragDrift(u) == HeleKroner(Driftskost(u)) - HeleKroner(res.utenFradrag)

\* Rentekostnadene i resultatet: med og uten fradrag.
Rentekost == res.rente + res.renteAvSkatt

\* Rentekostnadene som gir fradrag, i hele kroner slik skattemeldingen regner:
\* linja i resultatet, og så tillegget for rentene på skatt. Det gis ikke fradrag
\* for rentetillegg på restskatt eller for renter når skatten er økt ved en
\* endring (skatteloven § 6-40 femte ledd bokstav b og c).
FradragRente == HeleKroner(Rentekost) - HeleKroner(res.renteAvSkatt)

\* Andre finansinntekter i resultatet: de skattepliktige, og rentene Skatteetaten
\* betaler på skatt som betales tilbake etter skatteoppgjøret.
Finansinntekt == res.fin + res.renteSkattefri

\* Finansinntektene som er skattepliktige, i hele kroner slik skattemeldingen
\* regner: linja i resultatet, og så fradraget for rentene på tilbakebetalt skatt.
\* «Som inntekt regnes ikke rente ved tilbakebetaling av skatt etter avregning»
\* (skatteloven § 5-60).
SklFinansinntekt == HeleKroner(Finansinntekt) - HeleKroner(res.renteSkattefri)

\* Skatten regnes av postene i hele kroner, hver post rundet for seg, som i
\* skattemeldingen. Da gir bøkene og skattemeldingen samme skatt.
\* Fritaksmetoden: 3 % av utbytte fra eierposter på 90 % eller lavere.
SklUtbytte ==
    RundOpp(3 * (HeleKroner(res.utbDatterSjablon) + HeleKroner(res.utbAndre)), 100)

\* Renteinntekter fullt ut. Gevinst og tap på aksjer holdes utenfor. Det gjør også
\* nedskrivning av finansielle eiendeler og reversering av den: verdiendringen er
\* ikke realisert, og gevinst og tap på aksjene er uansett utenfor (fritaksmetoden,
\* skatteloven § 2-38).
SklInntekt(u) ==
    SklUtbytte + SklFinansinntekt + HeleKroner(res.renteKonsern)
    - FradragDrift(u) - FradragRente - HeleKroner(res.renteTilKonsern)

\* Fremført underskudd slik skattemeldingen har det: uten øre.
FremfoertKroner == RundNed(fremfoert, 1)

Anvendt(u) == IF SklInntekt(u) > 0 THEN Min(SklInntekt(u), FremfoertKroner) ELSE 0

\* Årets skatt (betalbar skatt for året).
Skattekostnad(u) ==
    RundNed(22 * (IF SklInntekt(u) > 0 THEN SklInntekt(u) - Anvendt(u) ELSE 0), 100)

\* Skattekostnaden i resultatregnskapet: årets skatt, kildeskatt trukket i
\* utlandet og endringen i utsatt skattefordel, minus fjorårets skatt som ikke
\* kreves inn. Permanente forskjeller: skattepliktig inntekt endres ikke.
\* Fjorårets skatt fastsatt annerledes enn avsatt er også skattekostnad: positiv
\* når den ble fastsatt høyere.
SumSkattekostnad(u) ==
    Skattekostnad(u) + res.kildeskatt - res.ikkeKrevd + res.skattFastsatt + res.utsatt

Aarsresultat(u) == ResultatHittil - u - SumSkattekostnad(u)

UnderskuddNeste(u) ==
    IF SklInntekt(u) < 0 THEN FremfoertKroner - SklInntekt(u)
                         ELSE FremfoertKroner - Anvendt(u)

-----------------------------------------------------------------------------
(* Hovedboken *)

RECURSIVE SumOver(_, _)
SumOver(f, S) ==
    IF S = {} THEN 0
    ELSE LET k == CHOOSE x \in S : TRUE IN f[k] + SumOver(f, S \ {k})

\* Et bilag er en funksjon konto -> beløp, debet positiv og kredit negativ.
Poster(s, b) == [k \in Kontoer |-> s[k] + (IF k \in DOMAIN b THEN b[k] ELSE 0)]

RECURSIVE PosterAlle(_, _)
PosterAlle(s, bilag) ==
    IF bilag = <<>> THEN s ELSE PosterAlle(Poster(s, Head(bilag)), Tail(bilag))

Aksjekonto(h) == CASE h.kategori = "datter"     -> 1300
                     [] h.kategori = "tilknyttet" -> 1330
                     [] OTHER                     -> 1350

\* Et lån til et annet selskap står på linjen for forholdet til låntakeren, og
\* rentene fra et datterselskap er renteinntekt fra foretak i samme konsern.
Utlaanskonto(h) == CASE h.kategori = "datter"     -> 1320
                       [] h.kategori = "tilknyttet" -> 1340
                       [] OTHER                     -> 1390

Utlaansfelt(k) == CASE k = "datter"     -> "utlaanDatter"
                    [] k = "tilknyttet" -> "utlaanTilknyttet"
                    [] OTHER            -> "utlaanAndre"

\* Feltet som holder det eierpostene av kategorien er skrevet ned med.
Nedfelt(k) == CASE k = "datter"     -> "nedDatter"
                [] k = "tilknyttet" -> "nedTilknyttet"
                [] OTHER            -> "nedAndre"

Rentekonto(h) == IF h.kategori = "datter" THEN 8030 ELSE 8050

Rentefelt(k) == IF k = "datter" THEN "renteKonsern" ELSE "fin"

\* Renter på lån fra et annet selskap. Er långiveren i samme konsern som selskapet,
\* står rentene på egen linje i resultatet (regnskapsloven § 6-1 nr. 17). Fradraget
\* i skatten er det samme.
Laanerentekonto(h) == IF h.konsern THEN 8130 ELSE 8150
Laanerentefelt(h) == IF h.konsern THEN "renteTilKonsern" ELSE "rente"

\* Bilagene en hendelse gir. Årsavslutningen gir fire: ubetalte regninger,
\* skattekostnad, avsetning av utbytte, og overføring av resten av
\* årsresultatet til annen egenkapital. Etter dem summerer resultatkontoene
\* (klasse 3-8) seg til null.
Bilag(h) ==
    CASE h.type = "innskudd_eier" ->
            <<(1920 :> h.belop) @@ (2250 :> -h.belop)>>
      [] h.type = "kapitalforhoyelse" ->
            <<(1920 :> h.belop) @@ (2000 :> h.overkurs - h.belop) @@ (2020 :> -h.overkurs)>>
      [] h.type = "overkurs_tilbakebetalt" ->
            <<(2020 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "nedbetaling_laan" ->
            <<(2250 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "utbetaling_avsetning" ->
            <<(2800 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "utbytte_vedtatt" ->
            <<(2050 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "utbytte_vedtatt_ubetalt" ->
            <<(2050 :> h.belop) @@ (2800 :> -h.belop)>>
      [] h.type = "utbytte_mottatt" ->
            <<(1920 :> h.belop)
              @@ ((IF h.andel >= 2000 THEN 8000 ELSE 8071) :> -h.belop)>>
      [] h.type = "utbytte_til_gode" ->
            <<(1570 :> h.belop)
              @@ ((IF h.andel >= 2000 THEN 8000 ELSE 8071) :> -h.belop)>>
      [] h.type = "fordring_innbetalt" ->
            <<(1920 :> h.belop) @@ (1570 :> -h.belop)>>
      [] h.type = "renteinntekt" ->
            <<(1920 :> h.belop) @@ (8050 :> -h.belop)>>
      [] h.type = "debetrente" ->
            <<(8150 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "driftskostnad" ->
            <<(7790 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "kostnad_uten_fradrag" ->
            <<(7791 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "rente_av_skatt" ->
            <<(8155 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "kjop" ->
            <<(Aksjekonto(h) :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "salg" ->
            <<(1920 :> h.belop) @@ (Aksjekonto(h) :> -h.kost)
              @@ (IF h.belop >= h.kost THEN 8078 :> -(h.belop - h.kost)
                                       ELSE 8178 :> (h.kost - h.belop))>>
      [] h.type = "salg_paa_kreditt" ->
            <<(1575 :> h.belop) @@ (Aksjekonto(h) :> -h.kost)
              @@ (IF h.belop >= h.kost THEN 8078 :> -(h.belop - h.kost)
                                       ELSE 8178 :> (h.kost - h.belop))>>
      [] h.type = "salg_delvis_betalt" ->
            <<(1920 :> h.belop) @@ (1575 :> h.tilGode) @@ (Aksjekonto(h) :> -h.kost)
              @@ (IF h.belop + h.tilGode >= h.kost
                  THEN 8078 :> -(h.belop + h.tilGode - h.kost)
                  ELSE 8178 :> (h.kost - h.belop - h.tilGode))>>
      [] h.type = "salgssum_innbetalt" ->
            <<(1920 :> h.belop) @@ (1575 :> -h.belop)>>
      [] h.type = "skatt_betalt" ->
            <<(2500 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "skatt_for_mye" ->
            <<(1579 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "skatt_tilbake" ->
            <<(1920 :> h.belop) @@ (1579 :> -h.belop)>>
      [] h.type = "rente_skatt_tilbake" ->
            <<(1920 :> h.belop) @@ (8055 :> -h.belop)>>
      [] h.type = "skatt_fastsatt_hoyere" ->
            <<(8300 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "skatt_fastsatt_tilbake" ->
            <<(1920 :> h.belop) @@ (8300 :> -h.belop)>>
      [] h.type = "skatt_fastsatt_lavere" ->
            <<(2500 :> h.belop) @@ (8300 :> -h.belop)>>
      [] h.type = "skatt_fastsatt_mot_til_gode" ->
            <<(8300 :> h.belop) @@ (1579 :> -h.belop)>>
      [] h.type = "skatt_ikke_krevd" ->
            <<(2500 :> h.belop) @@ (8300 :> -h.belop)>>
      [] h.type = "leverandor_betalt" ->
            <<(2400 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "laan_fra_selskap" ->
            <<(1920 :> h.belop) @@ (2290 :> -h.belop)>>
      [] h.type = "nedbetaling_selskapslaan" ->
            <<(2290 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "renter_selskapslaan" ->
            <<(Laanerentekonto(h) :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "renter_lagt_til_laan" ->
            <<(Laanerentekonto(h) :> h.belop) @@ (2290 :> -h.belop)>>
      [] h.type = "fordring_motregnet" ->
            <<(2290 :> h.belop) @@ (1570 :> -h.belop)>>
      [] h.type = "salgssum_motregnet" ->
            <<(2290 :> h.belop) @@ (1575 :> -h.belop)>>
      [] h.type = "banklaan_opptatt" ->
            <<(1920 :> h.belop) @@ (2220 :> -h.belop)>>
      [] h.type = "banklaan_betalt" ->
            <<(1580 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "renter_banklaan" ->
            <<(8150 :> h.belop) @@ (2220 :> bal.terminer - h.belop) @@ (1580 :> -bal.terminer)>>
      [] h.type = "renter_paaloept" ->
            <<(8150 :> h.belop - bal.paalopt) @@ (2950 :> bal.paalopt - h.belop)>>
      [] h.type = "laan_gitt" ->
            <<(Utlaanskonto(h) :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "utlaan_nedbetalt" ->
            <<(1920 :> h.belop) @@ (Utlaanskonto(h) :> -h.belop)>>
      [] h.type = "renter_utlaan" ->
            <<(1920 :> h.belop) @@ (Rentekonto(h) :> -h.belop)>>
      [] h.type = "renter_lagt_til_utlaan" ->
            <<(Utlaanskonto(h) :> h.belop) @@ (Rentekonto(h) :> -h.belop)>>
      [] h.type = "til_megler" ->
            <<(1930 :> h.belop) @@ (1920 :> -h.belop)>>
      [] h.type = "fra_megler" ->
            <<(1920 :> h.belop) @@ (1930 :> -h.belop)>>
      [] h.type = "kjop_marked" ->
            <<(1810 :> h.belop) @@ (1930 :> -h.belop)>>
      \* Kontoen står til kostpris minus nedskrivning. Gevinst og tap regnes mot
      \* kostprisen, og nedskrivningen på de solgte aksjene går ut som reversering.
      [] h.type = "salg_marked" ->
            <<(1930 :> h.belop) @@ (1810 :> -(h.kost - h.nedskrevet))
              @@ (IF h.belop >= h.kost THEN 8078 :> -(h.belop - h.kost)
                                       ELSE 8178 :> (h.kost - h.belop))
              @@ (8079 :> -h.nedskrevet)>>
      [] h.type = "utbytte_marked" ->
            <<(1930 :> h.belop) @@ (8071 :> -h.belop)>>
      [] h.type = "kildeskatt_marked" ->
            <<(8300 :> h.belop) @@ (1930 :> -h.belop)>>
      [] h.type = "rente_megler" ->
            <<(1930 :> h.belop) @@ (8050 :> -h.belop)>>
      [] h.type = "kostnad_megler" ->
            <<(7790 :> h.belop) @@ (1930 :> -h.belop)>>
      [] h.type = "nedskrivning_marked" ->
            <<(8115 :> h.belop) @@ (1810 :> -h.belop)>>
      [] h.type = "reversering_marked" ->
            <<(1810 :> h.belop) @@ (8079 :> -h.belop)>>
      [] h.type = "nedskrivning_eierpost" ->
            <<(8115 :> h.belop) @@ (Aksjekonto(h) :> -h.belop)>>
      [] h.type = "reversering_eierpost" ->
            <<(Aksjekonto(h) :> h.belop) @@ (8079 :> -h.belop)>>
      [] h.type = "utsatt_skattefordel" ->
            <<(8320 :> bal.skattefordel - h.belop) @@ (1070 :> h.belop - bal.skattefordel)>>
      [] h.type = "aarsslutt" ->
            LET u    == h.ubetalt
                rest == Aarsresultat(u) - h.avsetning
            IN  <<(7790 :> u) @@ (2400 :> -u),
                  (8300 :> Skattekostnad(u)) @@ (2500 :> -Skattekostnad(u)),
                  (8920 :> h.avsetning) @@ (2800 :> -h.avsetning),
                  (8960 :> rest) @@ (2050 :> -rest)>>

-----------------------------------------------------------------------------
(* Init *)

Init ==
    /\ bal = [bank |-> Aapning.bank, datter |-> Aapning.datter,
              tilknyttet |-> Aapning.tilknyttet, andre |-> Aapning.andre,
              nedDatter |-> Aapning.nedDatter, nedTilknyttet |-> Aapning.nedTilknyttet,
              nedAndre |-> Aapning.nedAndre,
              marked |-> Aapning.marked, markedNed |-> Aapning.markedNed,
              megler |-> Aapning.megler, fordring |-> Aapning.fordring,
              salgssum |-> Aapning.salgssum,
              utlaanDatter |-> Aapning.utlaanDatter,
              utlaanTilknyttet |-> Aapning.utlaanTilknyttet,
              utlaanAndre |-> Aapning.utlaanAndre,
              skattefordel |-> Aapning.skattefordel,
              aksjekapital |-> Aapning.aksjekapital, overkurs |-> Aapning.overkurs,
              annenEK |-> Aapning.annenEK, laan |-> Aapning.laan,
              andreLaan |-> Aapning.andreLaan,
              banklaan |-> Aapning.banklaan, terminer |-> 0, paalopt |-> Aapning.paalopt,
              lev |-> Aapning.lev,
              skatt |-> Aapning.skatt, skattTilGode |-> 0, avsatt |-> Aapning.avsatt]
    /\ res = NullRes
    /\ fremfoert = Aapning.fremfoert
    /\ friEKSist = Aapning.annenEK
    /\ skattIB = Aapning.skatt
    /\ fjor = NullFjor
    /\ aarNr = 0
    /\ saldo = [k \in Kontoer |->
                 CASE k = 1920 -> Aapning.bank
                   [] k = 1300 -> Aapning.datter - Aapning.nedDatter
                   [] k = 1330 -> Aapning.tilknyttet - Aapning.nedTilknyttet
                   [] k = 1350 -> Aapning.andre - Aapning.nedAndre
                   [] k = 1570 -> Aapning.fordring
                   [] k = 1575 -> Aapning.salgssum
                   [] k = 1320 -> Aapning.utlaanDatter
                   [] k = 1340 -> Aapning.utlaanTilknyttet
                   [] k = 1390 -> Aapning.utlaanAndre
                   [] k = 1810 -> Aapning.marked - Aapning.markedNed
                   [] k = 1930 -> Aapning.megler
                   [] k = 1070 -> Aapning.skattefordel
                   [] k = 2000 -> -Aapning.aksjekapital
                   [] k = 2020 -> -Aapning.overkurs
                   [] k = 2050 -> -Aapning.annenEK
                   [] k = 2250 -> -Aapning.laan
                   [] k = 2290 -> -Aapning.andreLaan
                   [] k = 2220 -> -Aapning.banklaan
                   [] k = 2950 -> -Aapning.paalopt
                   [] k = 2400 -> -Aapning.lev
                   [] k = 2500 -> -Aapning.skatt
                   [] k = 2800 -> -Aapning.avsatt
                   [] OTHER    -> 0]
    /\ ub = [k \in Kontoer |-> 0]

-----------------------------------------------------------------------------
(* Hendelser i bankeksporten. h.belop er alltid positivt; retningen følger *)
(* av typen.                                                               *)

Uendret == UNCHANGED <<fremfoert, friEKSist, skattIB, fjor, aarNr>>

\* Penger inn fra eier: lån fra aksjonær.
InnskuddEier(h) ==
    /\ h.type = "innskudd_eier"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.laan = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Aksjeinnskudd ved en kapitalforhøyelse med nye aksjer (aksjeloven kapittel 10), betalt
\* inn på kontoen. h.overkurs er den delen av innbetalingen som er betalt utover aksjenes
\* pålydende, og resten er økningen i aksjekapitalen: den er alltid større enn null.
Kapitalforhoyelse(h) ==
    /\ h.type = "kapitalforhoyelse"
    /\ h.belop > 0
    /\ h.overkurs >= 0
    /\ h.overkurs < h.belop
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop,
                           !.aksjekapital = @ + h.belop - h.overkurs,
                           !.overkurs = @ + h.overkurs]
    \* Et utbytte vedtatt senere i året skal også gi dekning for den nye aksjekapitalen
    \* (asl. § 8-1 første ledd annet punktum): rommet etter sist godkjente balanse går ned
    \* med økningen, men aldri under det som alt er vedtatt i året.
    /\ friEKSist' = Min(friEKSist, Max(res.vedtatt, friEKSist - (h.belop - h.overkurs)))
    /\ res' = [res EXCEPT !.forhoyet = @ + h.belop - h.overkurs]
    /\ UNCHANGED <<fremfoert, skattIB, fjor, aarNr>>

\* Innbetalt overkurs betalt tilbake til aksjonærene fra kontoen. Selskapsrettslig er det en
\* utdeling etter reglene om utbytte (asl. §§ 3-6 og 8-1), skatterettslig er det ikke utbytte
\* (sktl. § 10-11 andre ledd). Dekningen regnes etter sist godkjente balanse: et udekket tap
\* binder like mye av overkursen. Overkursen fra en forhøyelse i året står ikke i den
\* balansen, og forhøyelsen binder mer aksjekapital, så etter en forhøyelse betales
\* ingenting tilbake før året er avsluttet.
OverkursTilbakebetalt(h) ==
    /\ h.type = "overkurs_tilbakebetalt"
    /\ h.belop > 0
    /\ res.forhoyet = 0
    /\ h.belop <= bal.overkurs + Min(0, friEKSist)
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.overkurs = @ - h.belop]
    /\ res' = [res EXCEPT !.tilbakebetalt = @ + h.belop]
    /\ UNCHANGED <<fremfoert, friEKSist, skattIB, fjor, aarNr>>

\* Nedbetaling av lån fra aksjonær, høyst utestående lån.
NedbetalingLaan(h) ==
    /\ h.type = "nedbetaling_laan"
    /\ h.belop > 0
    /\ h.belop <= bal.laan
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.laan = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Utbetaling av tidligere avsatt utbytte: gjør opp gjelden, rører ikke EK.
UtbetalingAvsetning(h) ==
    /\ h.type = "utbetaling_avsetning"
    /\ h.belop > 0
    /\ h.belop <= bal.avsatt
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.avsatt = @ - h.belop]
    /\ res' = [res EXCEPT !.utbetalt = @ + h.belop]
    /\ Uendret

\* Utbytte vedtatt og utbetalt i året (asl. § 8-2 andre ledd). Må ha dekning
\* i sist godkjente balanse, minus det som alt er vedtatt på samme grunnlag.
UtbytteVedtatt(h) ==
    /\ h.type = "utbytte_vedtatt"
    /\ h.belop > 0
    /\ res.vedtatt + h.belop <= friEKSist
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.vedtatt = @ + h.belop, !.utbetalt = @ + h.belop]
    /\ Uendret

\* Utbytte vedtatt i året som ikke er betalt per 31.12. Ingen banktransaksjon:
\* protokollen er bilaget. Samme krav til dekning som når det er betalt. Det
\* betales året etter som avsatt utbytte.
UtbytteVedtattUbetalt(h) ==
    /\ h.type = "utbytte_vedtatt_ubetalt"
    /\ h.belop > 0
    /\ res.vedtatt + h.belop <= friEKSist
    /\ bal' = [bal EXCEPT !.avsatt = @ + h.belop]
    /\ res' = [res EXCEPT !.vedtatt = @ + h.belop, !.vedtattUbetalt = @ + h.belop]
    /\ Uendret

\* Mottatt utbytte. h.andel er eierandelen i hundredels prosent (2500 = 25 %).
\*   over 90 %     datterselskapslinjen, fullt fritatt
\*   20 % - 90 %   datterselskapslinjen, 3 %-sjablon
\*   under 20 %    andre aksjer, 3 %-sjablon
\* Hvert utbytte følger eierandelen i selskapet det kom fra (sktl. § 2-38 sjette ledd):
\* et år kan ha utbytte fra poster både over og på/under 90 %.
UtbytteSomInntekt(h) ==
    /\ h.belop > 0
    /\ h.andel > 0 /\ h.andel <= 10000
    /\ \/ /\ h.andel > 9000
          /\ res' = [res EXCEPT !.utbFritatt = @ + h.belop]
       \/ /\ h.andel >= 2000 /\ h.andel <= 9000
          /\ res' = [res EXCEPT !.utbDatterSjablon = @ + h.belop]
       \/ /\ h.andel < 2000
          /\ res' = [res EXCEPT !.utbAndre = @ + h.belop]

UtbytteMottatt(h) ==
    /\ h.type = "utbytte_mottatt"
    /\ UtbytteSomInntekt(h)
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop]
    /\ Uendret

\* Utbytte en eierpost har vedtatt i året og ikke betalt per 31.12. Selskapet har
\* fått «en ubetinget rett til ytelsen» når generalforsamlingen i eierposten har
\* vedtatt utbyttet (skatteloven § 14-2 første ledd), og inntekten er opptjent
\* (regnskapsloven § 4-1). Det er inntekt i vedtaksåret, etter de samme reglene som
\* mottatt utbytte, og en fordring til pengene kommer. Ikke en banktransaksjon:
\* protokollen fra generalforsamlingen i eierposten er bilaget.
UtbytteTilGode(h) ==
    /\ h.type = "utbytte_til_gode"
    /\ UtbytteSomInntekt(h)
    /\ bal' = [bal EXCEPT !.fordring = @ + h.belop]
    /\ Uendret

\* Utbyttet selskapet hadde til gode, kommer inn på kontoen. Det er ikke en ny
\* inntekt, og aldri mer enn fordringen.
FordringInnbetalt(h) ==
    /\ h.type = "fordring_innbetalt"
    /\ h.belop > 0
    /\ h.belop <= bal.fordring
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.fordring = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

Renteinntekt(h) ==
    /\ h.type = "renteinntekt"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop]
    /\ res' = [res EXCEPT !.fin = @ + h.belop]
    /\ Uendret

Debetrente(h) ==
    /\ h.type = "debetrente"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.rente = @ + h.belop]
    /\ Uendret

Driftskostnad(h) ==
    /\ h.type = "driftskostnad"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.drift = @ + h.belop]
    /\ Uendret

\* En driftskostnad som ikke gir fradrag i skattepliktig inntekt: tvangsmulkt,
\* forsinkelsesgebyr, tilleggsskatt, bot eller gave. Kostnad i regnskapet.
KostnadUtenFradrag(h) ==
    /\ h.type = "kostnad_uten_fradrag"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.utenFradrag = @ + h.belop]
    /\ Uendret

\* Renter Skatteetaten har lagt på skatten: rentetillegg på restskatt, eller renter
\* når skatten er økt ved en endring. Rentekostnad i regnskapet, uten fradrag i
\* skattepliktig inntekt (skatteloven § 6-40 femte ledd bokstav b og c).
RenteAvSkatt(h) ==
    /\ h.type = "rente_av_skatt"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.renteAvSkatt = @ + h.belop]
    /\ Uendret

\* Kjøp av eierpost til kostpris. h.kategori: datterselskap, tilknyttet selskap
\* eller andre aksjer (Kategorier).
Kjop(h) ==
    /\ h.type = "kjop"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, ![h.kategori] = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Salg av eierpost. h.belop er salgssummen, h.kost kostprisen som går ut.
\* Er aksjer på linjen skrevet ned, kan det som står igjen etter salget, ikke være
\* skrevet ned med mer enn kostprisen: kostprisen som går ut, er høyst det linjen
\* står til i balansen. Nedskrivningen på aksjene som selges, går derfor ut først,
\* som en egen hendelse (ReverseringEierpost), og gevinsten eller tapet måles mot
\* kostprisen (SalgMaalesMotKostpris).
Salg(h) ==
    /\ h.type = "salg"
    /\ h.belop > 0
    /\ h.kost > 0
    /\ h.kategori \in Kategorier
    /\ h.kost <= bal[h.kategori] - bal[Nedfelt(h.kategori)]
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, ![h.kategori] = @ - h.kost]
    /\ res' = IF h.belop >= h.kost
              THEN [res EXCEPT !.gevinst = @ + (h.belop - h.kost)]
              ELSE [res EXCEPT !.tap = @ + (h.kost - h.belop)]
    /\ Uendret

\* Salg av eierpost der ingenting av salgssummen er betalt per 31.12. Aksjene er
\* realisert når eiendomsretten går over til kjøperen (skatteloven § 9-2), og
\* gevinsten eller tapet hører til det året (regnskapsloven § 4-1). Kostprisen går
\* ut, og salgssummen står som fordring til pengene kommer. Ikke en
\* banktransaksjon: salgsavtalen er bilaget.
SalgPaaKreditt(h) ==
    /\ h.type = "salg_paa_kreditt"
    /\ h.belop > 0
    /\ h.kost > 0
    /\ h.kategori \in Kategorier
    /\ h.kost <= bal[h.kategori] - bal[Nedfelt(h.kategori)]
    /\ bal' = [bal EXCEPT !.salgssum = @ + h.belop, ![h.kategori] = @ - h.kost]
    /\ res' = IF h.belop >= h.kost
              THEN [res EXCEPT !.gevinst = @ + (h.belop - h.kost)]
              ELSE [res EXCEPT !.tap = @ + (h.kost - h.belop)]
    /\ Uendret

\* Salg av eierpost der en del av salgssummen er betalt. h.belop er det som kom inn
\* på kontoen, h.tilGode det kjøperen skyldte etterpå. Hele gevinsten eller tapet
\* føres nå, målt mot hele salgssummen.
SalgDelvisBetalt(h) ==
    /\ h.type = "salg_delvis_betalt"
    /\ h.belop > 0
    /\ h.tilGode > 0
    /\ h.kost > 0
    /\ h.kategori \in Kategorier
    /\ h.kost <= bal[h.kategori] - bal[Nedfelt(h.kategori)]
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.salgssum = @ + h.tilGode,
                          ![h.kategori] = @ - h.kost]
    /\ res' = IF h.belop + h.tilGode >= h.kost
              THEN [res EXCEPT !.gevinst = @ + (h.belop + h.tilGode - h.kost)]
              ELSE [res EXCEPT !.tap = @ + (h.kost - h.belop - h.tilGode)]
    /\ Uendret

\* Salgssummen selskapet hadde til gode, kommer inn på kontoen. Det er ikke en ny
\* gevinst, og aldri mer enn fordringen.
SalgssumInnbetalt(h) ==
    /\ h.type = "salgssum_innbetalt"
    /\ h.belop > 0
    /\ h.belop <= bal.salgssum
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.salgssum = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Betaling av skatt: reduserer betalbar skatt, er ikke en kostnad.
SkattBetalt(h) ==
    /\ h.type = "skatt_betalt"
    /\ h.belop > 0
    /\ h.belop <= bal.skatt
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.skatt = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Skatt betalt utover skatten i balansen. «For upersonlige skattytere fastsettes
\* forskuddsskatten lik den fastsatte skatt ved siste skattefastsetting»
\* (skattebetalingsloven § 6-5 første ledd), og den forfaller 15. februar og
\* 15. april året etter inntektsåret (§ 10-20 tredje ledd). Var årets skatt lavere,
\* har selskapet betalt for mye, og har beløpet til gode til skatteoppgjøret. Bare
\* når skatten i balansen er gjort opp: selskapet skylder ikke skatt og har skatt
\* til gode på samme tid. Ikke en kostnad.
SkattForMye(h) ==
    /\ h.type = "skatt_for_mye"
    /\ h.belop > 0
    /\ bal.skatt = 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.skattTilGode = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Skatteetaten betaler tilbake det selskapet har til gode.
SkattTilbake(h) ==
    /\ h.type = "skatt_tilbake"
    /\ h.belop > 0
    /\ h.belop <= bal.skattTilGode
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.skattTilGode = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Renter Skatteetaten betaler på skatten som betales tilbake (rentegodtgjørelse,
\* skattebetalingsloven § 11-5 tredje ledd). Finansinntekt i regnskapet, og ikke
\* skattepliktig inntekt (skatteloven § 5-60).
RenteSkattTilbake(h) ==
    /\ h.type = "rente_skatt_tilbake"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop]
    /\ res' = [res EXCEPT !.renteSkattefri = @ + h.belop]
    /\ Uendret

\* Skatten for fjoråret er fastsatt til et annet beløp enn det som var avsatt.
\* Forskjellen er for lite eller for mye avsatt skatt, og føres mot skattekostnaden
\* i året skatteoppgjøret kommer: skattepliktig inntekt endres ikke. Bare når det
\* var avsatt skatt, og bare når den fastsatte skatten fortsatt er over 0: en skatt
\* fastsatt til 0 der regnskapet hadde skatt, eller en skatt der regnskapet ikke
\* hadde noen, kan bety et underskudd til fremføring modellen ikke kjenner.
\* skattIB + res.skattFastsatt er skatten slik den er fastsatt, etter det som er
\* ført. Endringen går bare én vei i året, og ikke etter at en rest er gått ut fordi
\* den ikke kreves inn: da er skatten gjort opp.
FastsattFjor == skattIB + res.skattFastsatt

\* Fastsatt høyere, og forskjellen er betalt. Det som var avsatt, gjøres opp
\* først, og selskapet har ikke skatt til gode samtidig.
SkattFastsattHoyere(h) ==
    /\ h.type = "skatt_fastsatt_hoyere"
    /\ h.belop > 0
    /\ res.ikkeKrevd = 0
    /\ skattIB > 0
    /\ bal.skatt = 0
    /\ bal.skattTilGode = 0
    /\ res.skattFastsatt >= 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT !.skattFastsatt = @ + h.belop]
    /\ Uendret

\* Fastsatt lavere, og Skatteetaten betaler tilbake det som var betalt for mye.
\* Det selskapet hadde til gode fra før, er gjort opp først.
SkattFastsattTilbake(h) ==
    /\ h.type = "skatt_fastsatt_tilbake"
    /\ h.belop > 0
    /\ res.ikkeKrevd = 0
    /\ bal.skattTilGode = 0
    /\ res.skattFastsatt <= 0
    /\ FastsattFjor - h.belop > 0
    \* Penger kommer tilbake bare når mer enn den fastsatte skatten er betalt.
    /\ bal.skatt <= FastsattFjor - h.belop
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop]
    /\ res' = [res EXCEPT !.skattFastsatt = @ - h.belop]
    /\ Uendret

\* Fastsatt lavere, og det som står igjen i balansen, skal ikke betales. Ingen
\* banktransaksjon: skatteoppgjøret er bilaget.
SkattFastsattLavere(h) ==
    /\ h.type = "skatt_fastsatt_lavere"
    /\ h.belop > 0
    /\ res.ikkeKrevd = 0
    /\ h.belop <= bal.skatt
    /\ res.skattFastsatt <= 0
    /\ FastsattFjor - h.belop > 0
    /\ bal' = [bal EXCEPT !.skatt = @ - h.belop]
    /\ res' = [res EXCEPT !.skattFastsatt = @ - h.belop]
    /\ Uendret

\* Fastsatt høyere mens selskapet har skatt til gode: det som manglet, kommer ikke
\* tilbake, og går fra skatt til gode til skattekostnaden. Høyst det selskapet har
\* til gode. Ingen banktransaksjon: skatteoppgjøret er bilaget.
SkattFastsattMotTilGode(h) ==
    /\ h.type = "skatt_fastsatt_mot_til_gode"
    /\ h.belop > 0
    /\ res.ikkeKrevd = 0
    /\ h.belop <= bal.skattTilGode
    /\ skattIB > 0
    /\ res.skattFastsatt >= 0
    /\ bal' = [bal EXCEPT !.skattTilGode = @ - h.belop]
    /\ res' = [res EXCEPT !.skattFastsatt = @ + h.belop]
    /\ Uendret

\* Betalbar skatt fra fjoråret som Skatteetaten ikke krever inn. Ingen
\* banktransaksjon: skatteoppgjøret er bilaget. «Skatte- og avgiftskrav samt
\* tilgodebeløp ... som alene utgjør under 100 kroner, betales eller
\* tilbakebetales ikke» (skattebetalingsforskriften § 10-4-1). Gjelden er borte, og
\* går ut mot skattekostnaden. Kravet er det som er igjen å betale etter
\* forskuddsskatten: hele resten går ut, og bare når den er under 100 kr. Ellers
\* flagg og spør.
SkattIkkeKrevd(h) ==
    /\ h.type = "skatt_ikke_krevd"
    /\ h.belop > 0
    /\ h.belop = bal.skatt
    /\ h.belop < 100 * Krone
    /\ h.belop <= FastsattFjor
    /\ bal' = [bal EXCEPT !.skatt = @ - h.belop]
    /\ res' = [res EXCEPT !.ikkeKrevd = @ + h.belop]
    /\ Uendret

\* Utsatt skattefordel av underskudd til fremføring. h.belop er det fordelen skal
\* stå med 31.12. Endringen er skattekostnad (regnskapsloven § 6-1 har én linje for
\* skattekostnaden): en nedgang er en kostnad, en økning en inntekt. Ingen
\* banktransaksjon, og skattepliktig inntekt endres ikke. Om beløpet har dekning i
\* underskuddet, avgjøres når året avsluttes og underskuddet er kjent.
UtsattSkattefordel(h) ==
    /\ h.type = "utsatt_skattefordel"
    /\ h.belop >= 0
    /\ h.belop # bal.skattefordel
    /\ bal' = [bal EXCEPT !.skattefordel = h.belop]
    /\ res' = [res EXCEPT !.utsatt = @ + bal.skattefordel - h.belop]
    /\ Uendret

\* Betaling av en regning som sto som leverandørgjeld 01.01.
LeverandorBetalt(h) ==
    /\ h.type = "leverandor_betalt"
    /\ h.belop > 0
    /\ h.belop <= bal.lev
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.lev = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Lån fra et annet selskap (andre langsiktige lån). Penger inn som lån, og
\* nedbetaling høyst utestående lån: rører verken resultat eller egenkapital.
LaanFraSelskap(h) ==
    /\ h.type = "laan_fra_selskap"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.andreLaan = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

NedbetalingSelskapslaan(h) ==
    /\ h.type = "nedbetaling_selskapslaan"
    /\ h.belop > 0
    /\ h.belop <= bal.andreLaan
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.andreLaan = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Renter på lånet, betalt fra kontoen: rentekostnad, til foretak i samme konsern
\* når långiveren er det.
RenterSelskapslaan(h) ==
    /\ h.type = "renter_selskapslaan"
    /\ h.belop > 0
    /\ h.konsern \in BOOLEAN
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop]
    /\ res' = [res EXCEPT ![Laanerentefelt(h)] = @ + h.belop]
    /\ Uendret

\* Renter långiveren har lagt til lånet. Ingen banktransaksjon: oppgaven fra
\* långiveren er bilaget. Rentekostnad, og lånet øker like mye.
RenterLagtTilLaan(h) ==
    /\ h.type = "renter_lagt_til_laan"
    /\ h.belop > 0
    /\ h.konsern \in BOOLEAN
    /\ bal' = [bal EXCEPT !.andreLaan = @ + h.belop]
    /\ res' = [res EXCEPT ![Laanerentefelt(h)] = @ + h.belop]
    /\ Uendret

\* Motregning mot lånet fra selskap. Långiveren skylder selskapet et utbytte den har
\* vedtatt, eller salgssum for aksjer den har kjøpt, og kravet gjøres opp mot lånet i
\* stedet for å bli betalt. Ingen banktransaksjon: avtalen om motregningen er
\* bilaget. Fordringen og lånet går ned like mye, aldri mer enn noen av dem, og
\* inntekten er ført da fordringen oppsto.
FordringMotregnet(h) ==
    /\ h.type = "fordring_motregnet"
    /\ h.belop > 0
    /\ h.belop <= bal.fordring
    /\ h.belop <= bal.andreLaan
    /\ bal' = [bal EXCEPT !.fordring = @ - h.belop, !.andreLaan = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

SalgssumMotregnet(h) ==
    /\ h.type = "salgssum_motregnet"
    /\ h.belop > 0
    /\ h.belop <= bal.salgssum
    /\ h.belop <= bal.andreLaan
    /\ bal' = [bal EXCEPT !.salgssum = @ - h.belop, !.andreLaan = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Lån i banken (gjeld til kredittinstitusjoner). Et nytt lån er penger inn og
\* gjeld: det rører verken resultat eller egenkapital.
BanklaanOpptatt(h) ==
    /\ h.type = "banklaan_opptatt"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, !.banklaan = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* En betaling til banken på lånet (et terminbeløp) er avdrag, renter og gebyrer i
\* ett beløp. Fordelingen står i årsoppgaven fra banken, så betalingen står for seg
\* til den er ført. Uten lån er det ingenting å betale på.
BanklaanBetalt(h) ==
    /\ h.type = "banklaan_betalt"
    /\ h.belop > 0
    /\ bal.banklaan > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.terminer = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Årsoppgaven fra banken: h.belop er rentene og gebyrene banken har belastet lånet
\* i året. De er rentekostnad (skatteloven § 6-40). Det som er betalt utover dem, er
\* avdrag, og er det betalt mindre, vokser lånet. Ingen banktransaksjon. Lånet blir
\* aldri negativt.
RenterBanklaan(h) ==
    /\ h.type = "renter_banklaan"
    /\ h.belop >= 0
    /\ (h.belop > 0 \/ bal.terminer > 0)
    /\ bal.banklaan + h.belop >= bal.terminer
    /\ bal' = [bal EXCEPT !.banklaan = @ + h.belop - bal.terminer, !.terminer = 0]
    /\ res' = [res EXCEPT !.rente = @ + h.belop]
    /\ Uendret

\* Renter som er påløpt og ikke forfalt 31.12: h.belop er det påløpte nå. Rentene
\* hører til året de gjelder (regnskapsloven § 4-1, skatteloven § 14-2), så det som
\* var påløpt ved inngangen til året, går ut, og det som er påløpt nå, kommer inn.
\* Uten lån er ingenting påløpt, og årets rentekostnad blir aldri negativ.
RenterPaaloept(h) ==
    /\ h.type = "renter_paaloept"
    /\ h.belop >= 0
    /\ h.belop # bal.paalopt
    /\ (h.belop = 0 \/ bal.banklaan > 0)
    /\ res.rente + h.belop >= bal.paalopt
    /\ bal' = [bal EXCEPT !.paalopt = h.belop]
    /\ res' = [res EXCEPT !.rente = @ + h.belop - bal.paalopt]
    /\ Uendret

\* Lån selskapet gir til et annet selskap. h.kategori er forholdet til
\* låntakeren (Kategorier). Lånet er ikke en kostnad: pengene blir en fordring.
LaanGitt(h) ==
    /\ h.type = "laan_gitt"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, ![Utlaansfelt(h.kategori)] = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Låntakeren betaler ned: ikke en inntekt, og aldri mer enn det som er lånt ut
\* på den linjen.
UtlaanNedbetalt(h) ==
    /\ h.type = "utlaan_nedbetalt"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ h.belop <= bal[Utlaansfelt(h.kategori)]
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop, ![Utlaansfelt(h.kategori)] = @ - h.belop]
    /\ UNCHANGED res /\ Uendret

\* Renter på lånet, betalt inn på kontoen: renteinntekt, fullt skattepliktig.
RenterUtlaan(h) ==
    /\ h.type = "renter_utlaan"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ bal' = [bal EXCEPT !.bank = @ + h.belop]
    /\ res' = [res EXCEPT ![Rentefelt(h.kategori)] = @ + h.belop]
    /\ Uendret

\* Renter som er lagt til lånet i stedet for å bli betalt. Ingen banktransaksjon:
\* låneavtalen og renteberegningen er bilaget. Renteinntekt, og lånet øker like mye.
RenterLagtTilUtlaan(h) ==
    /\ h.type = "renter_lagt_til_utlaan"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ bal' = [bal EXCEPT ![Utlaansfelt(h.kategori)] = @ + h.belop]
    /\ res' = [res EXCEPT ![Rentefelt(h.kategori)] = @ + h.belop]
    /\ Uendret

-----------------------------------------------------------------------------
(* Børsnoterte aksjer på en konto hos en megler. Kontoen hos megleren er    *)
(* selskapets penger, på linje med bankkontoen. Aksjene er omløpsmidler og  *)
(* står til den laveste av kostpris og markedsverdi.                        *)

\* Andeler i norske aksjefond med aksjeandel over 80 % følger de samme
\* handlingene som aksjene: «Utdeling fra verdipapirfond med mer enn 80 prosent
\* aksjeandel skattlegges som aksjeutbytte» (skatteloven § 10-20 andre ledd a),
\* og gevinst og tap følger fritaksmetoden (§ 10-20 sjette ledd, § 2-38).
\* Andre fond er utenfor modellen.

\* Penger flyttet mellom bankkontoen og kontoen hos megleren: verken inntekt
\* eller kostnad. Kontoen hos megleren går ikke i minus: kreditt hos megler er
\* utenfor modellen.
TilMegler(h) ==
    /\ h.type = "til_megler"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.bank = @ - h.belop, !.megler = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

FraMegler(h) ==
    /\ h.type = "fra_megler"
    /\ h.belop > 0
    /\ h.belop <= bal.megler
    /\ bal' = [bal EXCEPT !.megler = @ - h.belop, !.bank = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Kjøp til kostpris, med kurtasjen.
KjopMarked(h) ==
    /\ h.type = "kjop_marked"
    /\ h.belop > 0
    /\ h.belop <= bal.megler
    /\ bal' = [bal EXCEPT !.megler = @ - h.belop, !.marked = @ + h.belop]
    /\ UNCHANGED res /\ Uendret

\* Salg. h.belop er det som kom inn etter kurtasje, h.kost kostprisen til de
\* solgte aksjene (først inn, først ut, skatteloven § 10-36) og h.nedskrevet
\* det de var skrevet ned med. Gevinst og tap regnes mot kostprisen, og det
\* som står igjen, kan ikke være skrevet ned med mer enn kostprisen sin.
SalgMarked(h) ==
    /\ h.type = "salg_marked"
    /\ h.belop > 0
    /\ h.kost > 0 /\ h.kost <= bal.marked
    /\ h.nedskrevet >= 0 /\ h.nedskrevet <= h.kost /\ h.nedskrevet <= bal.markedNed
    /\ bal.markedNed - h.nedskrevet <= bal.marked - h.kost
    /\ bal' = [bal EXCEPT !.megler = @ + h.belop, !.marked = @ - h.kost,
                          !.markedNed = @ - h.nedskrevet]
    /\ res' = IF h.belop >= h.kost
              THEN [res EXCEPT !.gevinst = @ + (h.belop - h.kost),
                               !.reversert = @ + h.nedskrevet]
              ELSE [res EXCEPT !.tap = @ + (h.kost - h.belop),
                               !.reversert = @ + h.nedskrevet]
    /\ Uendret

\* Utbytte fra børsnoterte aksjer: andre aksjer, 3 %-sjablon.
UtbytteMarked(h) ==
    /\ h.type = "utbytte_marked"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.megler = @ + h.belop]
    /\ res' = [res EXCEPT !.utbAndre = @ + h.belop]
    /\ Uendret

\* Kildeskatt trukket i utlandet på utbytte fra en aksje hos megleren. Utbyttet er
\* ført med hele beløpet, og tre prosent regnes av det. Skatten er skattekostnad:
\* «Det gis ikke fradrag for skatt betalt i fremmed stat av inntekt som er
\* skattepliktig etter § 2-38 sjette ledd» (skatteloven § 16-20 første ledd).
\* Aldri mer enn årets utbytte.
KildeskattMarked(h) ==
    /\ h.type = "kildeskatt_marked"
    /\ h.belop > 0
    /\ h.belop <= bal.megler
    /\ res.kildeskatt + h.belop <= res.utbAndre
    /\ bal' = [bal EXCEPT !.megler = @ - h.belop]
    /\ res' = [res EXCEPT !.kildeskatt = @ + h.belop]
    /\ Uendret

RenteMegler(h) ==
    /\ h.type = "rente_megler"
    /\ h.belop > 0
    /\ bal' = [bal EXCEPT !.megler = @ + h.belop]
    /\ res' = [res EXCEPT !.fin = @ + h.belop]
    /\ Uendret

KostnadMegler(h) ==
    /\ h.type = "kostnad_megler"
    /\ h.belop > 0
    /\ h.belop <= bal.megler
    /\ bal' = [bal EXCEPT !.megler = @ - h.belop]
    /\ res' = [res EXCEPT !.drift = @ + h.belop]
    /\ Uendret

\* Nedskrivning til markedsverdi 31.12. Ingen banktransaksjon: oppgaven fra
\* megleren over beholdning og kurser er bilaget. Aldri under null.
NedskrivningMarked(h) ==
    /\ h.type = "nedskrivning_marked"
    /\ h.belop > 0
    /\ bal.markedNed + h.belop <= bal.marked
    /\ bal' = [bal EXCEPT !.markedNed = @ + h.belop]
    /\ res' = [res EXCEPT !.nedskrevet = @ + h.belop]
    /\ Uendret

\* Reversering når kursen er oppe igjen: høyst det som er skrevet ned, så
\* aksjene aldri står over kostpris.
ReverseringMarked(h) ==
    /\ h.type = "reversering_marked"
    /\ h.belop > 0
    /\ h.belop <= bal.markedNed
    /\ bal' = [bal EXCEPT !.markedNed = @ - h.belop]
    /\ res' = [res EXCEPT !.reversert = @ + h.belop]
    /\ Uendret

\* Aksjer i et annet selskap skrevet ned til virkelig verdi, når verdifallet ikke
\* ventes å være forbigående (regnskapsloven § 5-3 tredje ledd). h.kategori er linjen
\* aksjene står på. Ingen banktransaksjon: grunnlaget for vurderingen er bilaget.
\* Aldri under null.
NedskrivningEierpost(h) ==
    /\ h.type = "nedskrivning_eierpost"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ bal[Nedfelt(h.kategori)] + h.belop <= bal[h.kategori]
    /\ bal' = [bal EXCEPT ![Nedfelt(h.kategori)] = @ + h.belop]
    /\ res' = [res EXCEPT !.nedskrevet = @ + h.belop]
    /\ Uendret

\* Nedskrivningen føres tilbake når grunnlaget for den ikke lenger er til stede:
\* høyst det som er skrevet ned, så aksjene aldri står over kostpris.
ReverseringEierpost(h) ==
    /\ h.type = "reversering_eierpost"
    /\ h.belop > 0
    /\ h.kategori \in Kategorier
    /\ h.belop <= bal[Nedfelt(h.kategori)]
    /\ bal' = [bal EXCEPT ![Nedfelt(h.kategori)] = @ - h.belop]
    /\ res' = [res EXCEPT !.reversert = @ + h.belop]
    /\ Uendret

-----------------------------------------------------------------------------
(* Årsavslutning: ubetalte regninger per 31.12, skatt, avsetning av utbytte. *)

Aarsslutt(h) ==
    /\ h.type = "aarsslutt"
    /\ h.ubetalt >= 0
    /\ h.avsetning >= 0
    /\ res.rente + res.renteTilKonsern - res.fin - res.renteKonsern <= RenteTerskel * Krone
    \* En konto i minus er gjeld til banken (kassekreditt, overtrekk), utenfor modellen.
    /\ bal.bank >= 0
    \* Skatt til gode skal være gjort opp i året: modellen fører den ikke over årsskiftet.
    /\ bal.skattTilGode = 0
    \* Det som er betalt på lånet i banken, er fordelt på avdrag og renter, og uten
    \* lån står ingen påløpte renter igjen.
    /\ bal.terminer = 0
    /\ (bal.banklaan = 0 => bal.paalopt = 0)
    \* Utsatt skattefordel er aldri større enn 22 % av underskuddet til fremføring
    \* etter året: modellen har ingen andre forskjeller den kan komme av.
    /\ bal.skattefordel * 100 <= 22 * UnderskuddNeste(h.ubetalt)
    /\ LET u       == h.ubetalt
           skatt   == Skattekostnad(u)
           nyEK    == bal.annenEK + Aarsresultat(u) - h.avsetning - res.vedtatt
       IN  \* Utdeling krever fri egenkapital >= 0 etterpå (asl. § 8-1). En avsetning
           \* dekkes ikke av overkursen. Et utbytte vedtatt i året hadde dekning da
           \* det ble vedtatt: et tap etterpå kan stå mot overkursen. Det samme gjelder
           \* overkurs som er betalt tilbake i året.
           /\ h.avsetning > 0 => nyEK >= 0
           /\ (res.vedtatt > 0 \/ res.tilbakebetalt > 0) => bal.overkurs + nyEK >= 0
           /\ bal' = [bal EXCEPT !.annenEK = nyEK,
                                 !.lev = @ + u,
                                 !.skatt = @ + skatt,
                                 !.avsatt = @ + h.avsetning]
           /\ fremfoert' = UnderskuddNeste(u)
           /\ friEKSist' = nyEK
           /\ skattIB' = bal.skatt + skatt
           /\ fjor' = [drift |-> Driftskost(u),
                       utenFradrag |-> res.utenFradrag,
                       utbDatter |-> res.utbFritatt + res.utbDatterSjablon,
                       utbAndre |-> res.utbAndre,
                       fin |-> Finansinntekt, renteSkattefri |-> res.renteSkattefri,
                       renteKonsern |-> res.renteKonsern,
                       rente |-> Rentekost, renteAvSkatt |-> res.renteAvSkatt,
                       renteTilKonsern |-> res.renteTilKonsern,
                       gevinst |-> res.gevinst, tap |-> res.tap,
                       nedskrevet |-> res.nedskrevet, reversert |-> res.reversert,
                       sklUtbytte |-> SklUtbytte, sklInntekt |-> SklInntekt(u),
                       anvendt |-> Anvendt(u),
                       skattekostnad |-> SumSkattekostnad(u),
                       skattIkkeKrevd |-> res.ikkeKrevd,
                       skattFastsatt |-> res.skattFastsatt,
                       kildeskatt |-> res.kildeskatt,
                       utsatt |-> res.utsatt,
                       aarsresultat |-> Aarsresultat(u),
                       vedtatt |-> res.vedtatt,
                       vedtattUbetalt |-> res.vedtattUbetalt,
                       utbetalt |-> res.utbetalt,
                       tilbakebetalt |-> res.tilbakebetalt,
                       avsetning |-> h.avsetning]
    /\ res' = NullRes
    /\ aarNr' = aarNr + 1

-----------------------------------------------------------------------------

Modell(h) ==
    \/ InnskuddEier(h)
    \/ Kapitalforhoyelse(h)
    \/ OverkursTilbakebetalt(h)
    \/ NedbetalingLaan(h)
    \/ UtbetalingAvsetning(h)
    \/ UtbytteVedtatt(h)
    \/ UtbytteVedtattUbetalt(h)
    \/ UtbytteMottatt(h)
    \/ UtbytteTilGode(h)
    \/ FordringInnbetalt(h)
    \/ Renteinntekt(h)
    \/ Debetrente(h)
    \/ Driftskostnad(h)
    \/ KostnadUtenFradrag(h)
    \/ RenteAvSkatt(h)
    \/ SkattForMye(h)
    \/ SkattTilbake(h)
    \/ RenteSkattTilbake(h)
    \/ SkattFastsattHoyere(h)
    \/ SkattFastsattTilbake(h)
    \/ SkattFastsattLavere(h)
    \/ SkattFastsattMotTilGode(h)
    \/ Kjop(h)
    \/ Salg(h)
    \/ SalgPaaKreditt(h)
    \/ SalgDelvisBetalt(h)
    \/ SalgssumInnbetalt(h)
    \/ SkattBetalt(h)
    \/ SkattIkkeKrevd(h)
    \/ UtsattSkattefordel(h)
    \/ LeverandorBetalt(h)
    \/ LaanFraSelskap(h)
    \/ NedbetalingSelskapslaan(h)
    \/ RenterSelskapslaan(h)
    \/ RenterLagtTilLaan(h)
    \/ FordringMotregnet(h)
    \/ SalgssumMotregnet(h)
    \/ BanklaanOpptatt(h)
    \/ BanklaanBetalt(h)
    \/ RenterBanklaan(h)
    \/ RenterPaaloept(h)
    \/ LaanGitt(h)
    \/ UtlaanNedbetalt(h)
    \/ RenterUtlaan(h)
    \/ RenterLagtTilUtlaan(h)
    \/ TilMegler(h)
    \/ FraMegler(h)
    \/ KjopMarked(h)
    \/ SalgMarked(h)
    \/ UtbytteMarked(h)
    \/ KildeskattMarked(h)
    \/ RenteMegler(h)
    \/ KostnadMegler(h)
    \/ NedskrivningMarked(h)
    \/ ReverseringMarked(h)
    \/ NedskrivningEierpost(h)
    \/ ReverseringEierpost(h)
    \/ Aarsslutt(h)

\* Modellen og hovedboken føres i samme steg. Ved årsavslutning tas
\* utgående saldoer vare på, og resultatkontoene starter neste år på null.
Utfoer(h) ==
    /\ Modell(h)
    /\ LET s == PosterAlle(saldo, Bilag(h))
       IN  IF h.type = "aarsslutt"
           THEN /\ ub' = s
                /\ saldo' = [k \in Kontoer |->
                                IF k \in Resultatkontoer THEN 0 ELSE s[k]]
           ELSE /\ saldo' = s
                /\ UNCHANGED ub

Next == \E h \in Hendelser : Utfoer(h)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Egenskaper. Alle står i hvert oppsett i MC*.cfg, og sjekkes også i sporet *)
(* av et virkelig år: crates/core/tests/tla_lister.rs passer på det.        *)

\* Balansen går alltid opp, også midt i året.
BalansenGaarOpp == Eiendeler = Egenkapital + Gjeld

\* Prøvebalansen: debet = kredit i hovedboken. Holder bare hvis hvert
\* eneste bilag går i null, og åpningsbalansen gjorde det.
Proevebalanse == SumOver(saldo, Kontoer) = 0

\* Hovedboken stemmer med modellens balanse og resultat, konto for konto.
HovedbokStemmer ==
    /\ saldo[1920] = bal.bank
    /\ saldo[1300] = bal.datter - bal.nedDatter
    /\ saldo[1330] = bal.tilknyttet - bal.nedTilknyttet
    /\ saldo[1350] = bal.andre - bal.nedAndre
    /\ saldo[1570] = bal.fordring
    /\ saldo[1575] = bal.salgssum
    /\ saldo[1579] = bal.skattTilGode
    /\ saldo[1320] = bal.utlaanDatter
    /\ saldo[1340] = bal.utlaanTilknyttet
    /\ saldo[1390] = bal.utlaanAndre
    /\ saldo[1810] = Marked
    /\ saldo[1930] = bal.megler
    /\ saldo[1070] = bal.skattefordel
    /\ -saldo[2000] = bal.aksjekapital
    /\ -saldo[2020] = bal.overkurs
    /\ -saldo[2050] = bal.annenEK - res.vedtatt
    /\ -saldo[2250] = bal.laan
    /\ -saldo[2290] = bal.andreLaan
    /\ -saldo[2220] = bal.banklaan
    /\ -saldo[2950] = bal.paalopt
    /\ saldo[1580] = bal.terminer
    /\ -saldo[2400] = bal.lev
    /\ -saldo[2500] = bal.skatt
    /\ -saldo[2800] = bal.avsatt
    /\ saldo[7790] = res.drift
    /\ saldo[7791] = res.utenFradrag
    /\ -saldo[8000] = res.utbFritatt + res.utbDatterSjablon
    /\ -saldo[8071] = res.utbAndre
    /\ -saldo[8050] = res.fin
    /\ -saldo[8055] = res.renteSkattefri
    /\ -saldo[8030] = res.renteKonsern
    /\ saldo[8150] = res.rente
    /\ saldo[8155] = res.renteAvSkatt
    /\ saldo[8130] = res.renteTilKonsern
    /\ -saldo[8078] = res.gevinst
    /\ saldo[8178] = res.tap
    /\ -saldo[8079] = res.reversert
    /\ saldo[8115] = res.nedskrevet
    /\ saldo[8300] = res.kildeskatt - res.ikkeKrevd + res.skattFastsatt
    /\ saldo[8320] = res.utsatt
    /\ saldo[8920] = 0 /\ saldo[8960] = 0

\* Et avsluttet år er disponert fullt ut: resultatkontoene går i null, og
\* skattekostnad og avsetning står på kontoene sine.
AvsluttetAarErDisponert ==
    aarNr > 0 =>
        /\ SumOver(ub, Resultatkontoer) = 0
        /\ SumOver(ub, Kontoer) = 0
        /\ ub[8300] + ub[8320] = fjor.skattekostnad
        /\ ub[8320] = fjor.utsatt
        /\ ub[8920] = fjor.avsetning
        /\ ub[7790] + ub[7791] = fjor.drift
        /\ ub[7791] = fjor.utenFradrag
        /\ ub[8150] + ub[8155] = fjor.rente
        /\ ub[8155] = fjor.renteAvSkatt
        /\ -(ub[8050] + ub[8055]) = fjor.fin
        /\ -ub[8055] = fjor.renteSkattefri
        /\ ub[1579] = 0

\* I et avsluttet år er utsatt skattefordel aldri større enn 22 % av underskuddet
\* som står til fremføring: skatten selskapet kan spare på det.
SkattefordelDekketAvUnderskudd ==
    aarNr > 0 => ub[1070] * 100 <= 22 * fremfoert

\* Et avsluttet år har ingen betalinger på lånet i banken som ikke er fordelt på
\* avdrag og renter, og ingen påløpte renter uten lån.
BanklaanFordeltVedAarsslutt ==
    aarNr > 0 => (ub[1580] = 0 /\ (ub[2220] # 0 \/ ub[2950] = 0))

\* Ingen gjeldspost, eierpost eller fremført underskudd blir negativ.
IngenNegativePoster ==
    /\ bal.laan >= 0 /\ bal.andreLaan >= 0 /\ bal.lev >= 0 /\ bal.skatt >= 0 /\ bal.avsatt >= 0
    /\ bal.banklaan >= 0 /\ bal.terminer >= 0 /\ bal.paalopt >= 0
    /\ bal.skattefordel >= 0
    /\ bal.skattTilGode >= 0
    /\ bal.datter >= 0 /\ bal.tilknyttet >= 0 /\ bal.andre >= 0
    /\ bal.megler >= 0
    /\ bal.fordring >= 0
    /\ bal.salgssum >= 0
    /\ bal.utlaanDatter >= 0 /\ bal.utlaanTilknyttet >= 0 /\ bal.utlaanAndre >= 0
    /\ fremfoert >= 0

\* Selskapet skylder ikke skatt og har skatt til gode på samme tid.
SkattTilGodeBareUtenGjeld == bal.skatt = 0 \/ bal.skattTilGode = 0

\* Markedsbaserte aksjer står aldri over kostpris og aldri under null.
MarkedTilLavesteVerdi == bal.markedNed >= 0 /\ bal.markedNed <= bal.marked

\* Aksjer i andre selskaper står aldri over kostpris og aldri under null, linje for linje.
EierposterHoeystTilKostpris ==
    /\ bal.nedDatter >= 0 /\ bal.nedDatter <= bal.datter
    /\ bal.nedTilknyttet >= 0 /\ bal.nedTilknyttet <= bal.tilknyttet
    /\ bal.nedAndre >= 0 /\ bal.nedAndre <= bal.andre

\* Utbytte vedtatt i året overstiger aldri det som kunne deles ut etter sist
\* godkjente balanse.
VedtattHarDekning == res.vedtatt > 0 => res.vedtatt <= friEKSist

\* Etter et år med avsetning er opptjent EK >= 0. Etter et år med utbytte vedtatt
\* i året er fri EK, med overkursen, >= 0.
UtdelingHarDekning ==
    /\ fjor.avsetning > 0 => friEKSist >= 0
    /\ (fjor.vedtatt > 0 \/ fjor.tilbakebetalt > 0) => bal.overkurs + friEKSist >= 0

\* Norsk skatt betales ikke så lenge det står fremførbart underskudd igjen.
\* Kildeskatten er trukket i utlandet uansett, og endringen i utsatt skattefordel
\* er ikke skatt som betales.
IngenSkattMedUnderskudd ==
    fjor.skattekostnad - fjor.kildeskatt - fjor.utsatt - fjor.skattFastsatt > 0 => fremfoert = 0

\* Norsk skatt forutsetter positiv skattepliktig inntekt.
SkattKreverInntekt ==
    fjor.skattekostnad - fjor.kildeskatt - fjor.utsatt - fjor.skattFastsatt > 0
        => fjor.sklInntekt > fjor.anvendt

\* Kildeskatten er trukket av årets utbytte, og er aldri større enn det.
KildeskattUnderUtbytte == res.kildeskatt >= 0 /\ res.kildeskatt <= res.utbAndre

\* Skatt som ikke kreves inn: aldri mer enn skatten slik den er fastsatt, og alltid
\* under 100 kr.
IkkeKrevdUnder100 ==
    res.ikkeKrevd > 0 => (res.ikkeKrevd <= FastsattFjor /\ res.ikkeKrevd < 100 * Krone)

\* Fjorårets skatt føres bare som fastsatt annerledes når det var avsatt skatt, og
\* den fastsatte skatten er over 0.
FastsattSkattErOverNull ==
    res.skattFastsatt # 0 => (skattIB > 0 /\ FastsattFjor > 0)

\* Skatten som gjenstår å betale, er aldri mer enn skatten slik den er fastsatt.
SkattHoeystFastsatt == bal.skatt <= FastsattFjor

\* Et avsluttet år har aldri gjeld til banken på kontoen.
BankenIkkeIMinusVedAarsslutt == aarNr > 0 => ub[1920] >= 0

\* Utsatt skattefordel går ikke gjennom banken, og endringen i den er
\* skattekostnad, krone for krone: ingen annen post i resultatet røres, så
\* skattepliktig inntekt og betalbar skatt er de samme som uten.
UtsattSkattErSkattekostnad ==
    [][bal'.skattefordel # bal.skattefordel =>
         /\ bal'.bank = bal.bank
         /\ bal'.skatt = bal.skatt
         /\ res' = [res EXCEPT !.utsatt = @ - (bal'.skattefordel - bal.skattefordel)]]_vars

\* En kostnad uten fradrag går ut av banken og inn i resultatet med hele beløpet,
\* og rører verken betalbar skatt eller underskuddet til fremføring. Skattepliktig
\* inntekt regnes av linja i hele kroner minus tillegget i hele kroner, så den kan
\* flytte seg med avrundingen av de to, og ikke mer.
UtenFradragGirIkkeFradrag ==
    [][res'.utenFradrag > res.utenFradrag =>
         LET d == res'.utenFradrag - res.utenFradrag
         IN  /\ bal'.bank = bal.bank - d
             /\ bal'.skatt = bal.skatt
             /\ fremfoert' = fremfoert
             /\ ResultatHittil' = ResultatHittil - d
             /\ SklInntekt(0)' - SklInntekt(0) \in (-Krone)..Krone]_vars

\* Renter på skatt går ut av banken og inn i resultatet med hele beløpet, og rører
\* verken betalbar skatt eller underskuddet til fremføring: de gjør ikke opp
\* skattegjelden, og de gir ikke fradrag. Skattepliktig inntekt regnes av linja i
\* hele kroner minus tillegget i hele kroner, så den kan flytte seg med avrundingen
\* av de to, og ikke mer.
RenteAvSkattGirIkkeFradrag ==
    [][res'.renteAvSkatt > res.renteAvSkatt =>
         LET d == res'.renteAvSkatt - res.renteAvSkatt
         IN  /\ bal'.bank = bal.bank - d
             /\ bal'.skatt = bal.skatt
             /\ fremfoert' = fremfoert
             /\ ResultatHittil' = ResultatHittil - d
             /\ SklInntekt(0)' - SklInntekt(0) \in (-Krone)..Krone]_vars

\* Skatt til gode er penger flyttet mellom banken og Skatteetaten: det som betales
\* for mye og det som kommer tilbake, rører verken resultatet, egenkapitalen,
\* betalbar skatt eller underskuddet til fremføring. Unntaket er fjorårets skatt
\* fastsatt høyere enn avsatt, som går fra skatt til gode til skattekostnaden: den
\* følger FastsattSkattErSkattekostnad.
SkattTilGodeErIkkeResultat ==
    [][(bal'.skattTilGode # bal.skattTilGode /\ res'.skattFastsatt = res.skattFastsatt) =>
         /\ bal'.bank + bal'.skattTilGode = bal.bank + bal.skattTilGode
         /\ bal'.skatt = bal.skatt
         /\ fremfoert' = fremfoert
         /\ res' = res
         /\ Egenkapital' = Egenkapital]_vars

\* Renter på tilbakebetalt skatt kommer inn i banken og i resultatet med hele
\* beløpet, og er ikke skattepliktig inntekt (skatteloven § 5-60): de rører verken
\* betalbar skatt eller underskuddet til fremføring. Skattepliktig inntekt regnes av
\* linja i hele kroner minus fradraget i hele kroner, så den kan flytte seg med
\* avrundingen av de to, og ikke mer.
RenteSkattefriErIkkeInntekt ==
    [][res'.renteSkattefri > res.renteSkattefri =>
         LET d == res'.renteSkattefri - res.renteSkattefri
         IN  /\ bal'.bank = bal.bank + d
             /\ bal'.skatt = bal.skatt
             /\ bal'.skattTilGode = bal.skattTilGode
             /\ fremfoert' = fremfoert
             /\ ResultatHittil' = ResultatHittil + d
             /\ SklInntekt(0)' - SklInntekt(0) \in (-Krone)..Krone]_vars

\* Fjorårets skatt fastsatt annerledes enn avsatt er skattekostnad, krone for
\* krone: ingen annen post i resultatet røres, så skattepliktig inntekt og
\* underskuddet til fremføring er de samme som uten. Egenkapitalen endres med det
\* samme, og pengene går gjennom banken, mot betalbar skatt eller mot skatt til gode.
\* Skatt til gode røres bare når skatten er fastsatt høyere, og da går hele beløpet
\* dit: banken og betalbar skatt står urørt.
\* Årsavslutningen nullstiller året, og er ikke en slik endring.
FastsattSkattErSkattekostnad ==
    [][(res'.skattFastsatt # res.skattFastsatt /\ aarNr' = aarNr) =>
         LET d == res'.skattFastsatt - res.skattFastsatt
         IN  /\ res' = [res EXCEPT !.skattFastsatt = @ + d]
             /\ fremfoert' = fremfoert
             /\ bal'.bank + bal'.skattTilGode - bal'.skatt
                    = bal.bank + bal.skattTilGode - bal.skatt - d
             /\ \/ bal'.skattTilGode = bal.skattTilGode
                \/ /\ d > 0
                   /\ bal'.skattTilGode = bal.skattTilGode - d
                   /\ bal'.bank = bal.bank
                   /\ bal'.skatt = bal.skatt
             /\ Egenkapital' = Egenkapital - d]_vars

\* Oppgjør av avsatt utbytte rører ikke egenkapitalen (ingen dobbeltføring).
OppgjoerRoererIkkeEK ==
    [][bal'.avsatt < bal.avsatt => Egenkapital' = Egenkapital]_vars

\* Et vedtatt og ubetalt utbytte går fra egenkapital til gjeld, krone for krone,
\* uten bevegelse i banken og uten å røre resultatet.
VedtattUbetaltErGjeld ==
    [][res'.vedtattUbetalt > res.vedtattUbetalt =>
         LET belop == res'.vedtattUbetalt - res.vedtattUbetalt
         IN  /\ bal' = [bal EXCEPT !.avsatt = @ + belop]
             /\ Egenkapital' = Egenkapital - belop
             /\ res'.utbetalt = res.utbetalt]_vars

\* Bevegelser i lån fra aksjonær rører verken resultat eller egenkapital.
LaanRoererIkkeEK ==
    [][bal'.laan # bal.laan => (Egenkapital' = Egenkapital /\ res' = res)]_vars

\* Lån fra selskap: innbetaling, nedbetaling og motregning rører verken resultat
\* eller egenkapital. Det eneste som endrer lånet ellers, er renter lagt til det, og
\* de er en rentekostnad like stor som økningen, uten bevegelse i banken: på linjen
\* for renter til foretak i samme konsern, eller på linjen for andre rentekostnader.
SelskapslaanBareRenterIResultat ==
    [][bal'.andreLaan # bal.andreLaan =>
         \/ Egenkapital' = Egenkapital /\ res' = res
         \/ /\ bal'.bank = bal.bank
            /\ \/ res' = [res EXCEPT !.rente = @ + (bal'.andreLaan - bal.andreLaan)]
               \/ res' = [res EXCEPT !.renteTilKonsern = @ + (bal'.andreLaan - bal.andreLaan)]]_vars

\* Lånet fra selskap går bare ned på to måter. Enten er det betalt fra kontoen, og
\* da er det som står til gode, urørt. Eller det er gjort opp mot utbytte eller
\* salgssum selskapet hadde til gode (motregning): da er banken urørt, og det som
\* står til gode, går ned med det samme. Ingen av delene er inntekt eller kostnad.
SelskapslaanNedBetaltEllerMotregnet ==
    [][bal'.andreLaan < bal.andreLaan =>
         LET ned == bal.andreLaan - bal'.andreLaan
         IN  /\ res' = res
             /\ Egenkapital' = Egenkapital
             /\ \/ /\ bal'.bank = bal.bank - ned
                   /\ bal'.fordring = bal.fordring
                   /\ bal'.salgssum = bal.salgssum
                \/ /\ bal'.bank = bal.bank
                   /\ bal'.fordring <= bal.fordring
                   /\ bal'.salgssum <= bal.salgssum
                   /\ bal'.fordring + bal'.salgssum = bal.fordring + bal.salgssum - ned]_vars

\* Lån i banken: et nytt lån og en betaling på lånet rører verken resultat eller
\* egenkapital, for pengene flyttes mellom banken, lånet og det som er betalt og
\* ikke fordelt. Fordelingen går ikke gjennom banken, tømmer det som er betalt, og
\* fører som rentekostnad nøyaktig det som ikke gikk til å redusere lånet.
BanklaanBareRenterIResultat ==
    [][(bal'.banklaan # bal.banklaan \/ bal'.terminer # bal.terminer) =>
         \/ /\ Egenkapital' = Egenkapital /\ res' = res
            /\ bal'.bank + bal'.terminer - bal'.banklaan = bal.bank + bal.terminer - bal.banklaan
         \/ /\ bal'.bank = bal.bank
            /\ bal'.terminer = 0
            /\ res' = [res EXCEPT !.rente = @ + (bal'.banklaan - bal.banklaan) + bal.terminer]]_vars

\* Påløpte renter går ikke gjennom banken, og endringen i dem er årets rentekostnad,
\* krone for krone.
PaaloepteRenterErRentekostnad ==
    [][bal'.paalopt # bal.paalopt =>
         /\ bal'.bank = bal.bank
         /\ res' = [res EXCEPT !.rente = @ + (bal'.paalopt - bal.paalopt)]]_vars

\* Lån til andre selskaper: utbetalingen er ikke en kostnad og nedbetalingen ikke
\* en inntekt, for pengene flyttes mellom banken og fordringen. Det eneste som
\* endrer lånet ellers, er renter lagt til det, og de er en inntekt like stor som
\* økningen, uten bevegelse i banken.
UtlaanBareRenterIResultat ==
    [][Utlaan' # Utlaan =>
         \/ /\ Egenkapital' = Egenkapital /\ res' = res
            /\ bal'.bank + Utlaan' = bal.bank + Utlaan
         \/ /\ bal'.bank = bal.bank
            /\ Utlaan' > Utlaan
            /\ Egenkapital' - Egenkapital = Utlaan' - Utlaan]_vars

\* Betaling av skatt og leverandørgjeld er ikke en ny kostnad. (Skatt som ikke
\* kreves inn, går ikke gjennom banken, og reduserer skattekostnaden.)
BetalingErIkkeKostnad ==
    [][(bal'.bank < bal.bank /\ (bal'.skatt < bal.skatt \/ bal'.lev < bal.lev))
           => res' = res]_vars

\* Når en fordring gjøres opp, er det verken inntekt eller kostnad. Enten øker
\* pengene i banken med det fordringen går ned, eller så går lånet fra selskap ned
\* med det samme (motregning) og banken er urørt.
InnbetaltFordringErIkkeInntekt ==
    [][bal'.fordring < bal.fordring =>
         /\ res' = res
         /\ Egenkapital' = Egenkapital
         /\ \/ /\ bal'.andreLaan = bal.andreLaan
               /\ bal'.bank + bal'.fordring = bal.bank + bal.fordring
            \/ /\ bal'.bank = bal.bank
               /\ bal'.andreLaan - bal'.fordring = bal.andreLaan - bal.fordring]_vars

\* En fordring oppstår bare som inntekt: egenkapitalen øker med det samme, og
\* banken er urørt.
FordringErInntekt ==
    [][bal'.fordring > bal.fordring =>
         /\ bal'.bank = bal.bank
         /\ Egenkapital' - Egenkapital = bal'.fordring - bal.fordring]_vars

\* Når en salgssum gjøres opp, er det verken gevinst, inntekt eller kostnad. Enten
\* øker pengene i banken med det fordringen går ned, eller så går lånet fra selskap
\* ned med det samme (motregning) og banken er urørt.
InnbetaltSalgssumErIkkeInntekt ==
    [][bal'.salgssum < bal.salgssum =>
         /\ res' = res
         /\ Egenkapital' = Egenkapital
         /\ \/ /\ bal'.andreLaan = bal.andreLaan
               /\ bal'.bank + bal'.salgssum = bal.bank + bal.salgssum
            \/ /\ bal'.bank = bal.bank
               /\ bal'.andreLaan - bal'.salgssum = bal.andreLaan - bal.salgssum]_vars

\* En salgssum til gode oppstår bare ved et salg: kostpris går ut av en eierpost,
\* banken går ikke ned, og egenkapitalen endres med gevinsten eller tapet, det vil
\* si det som kom inn og det som står til gode, minus kostprisen.
SalgssumKommerAvSalg ==
    [][bal'.salgssum > bal.salgssum =>
         LET ut == (bal.datter + bal.tilknyttet + bal.andre)
                   - (bal'.datter + bal'.tilknyttet + bal'.andre)
         IN  /\ ut > 0
             /\ bal'.bank >= bal.bank
             /\ Egenkapital' - Egenkapital
                  = (bal'.bank - bal.bank) + (bal'.salgssum - bal.salgssum) - ut]_vars

\* Penger flyttet mellom banken og megleren er verken inntekt eller kostnad, og
\* summen av de to kontoene er den samme.
OverfoeringErIkkeResultat ==
    [][(bal'.bank # bal.bank /\ bal'.megler # bal.megler) =>
         /\ res' = res
         /\ Egenkapital' = Egenkapital
         /\ bal'.bank + bal'.megler = bal.bank + bal.megler]_vars

\* Kjøp av markedsbaserte aksjer er ikke en kostnad: pengene hos megleren blir aksjer.
KjopMarkedErIkkeKostnad ==
    [][bal'.marked > bal.marked =>
         /\ res' = res
         /\ bal'.megler = bal.megler - (bal'.marked - bal.marked)]_vars

\* Nedskrivning og reversering endrer resultatet krone for krone, men aldri
\* skattepliktig inntekt, og de er ikke en bevegelse på noen konto.
VerdiendringErIkkeSkatt ==
    [][bal'.markedNed # bal.markedNed =>
         /\ SklInntekt(0)' = SklInntekt(0)
         /\ bal'.bank = bal.bank
         /\ (bal'.marked = bal.marked =>
               /\ bal'.megler = bal.megler
               /\ Egenkapital' = Egenkapital - (bal'.markedNed - bal.markedNed))]_vars

\* Nedskrivning av aksjer i andre selskaper, og tilbakeføring av den, endrer
\* egenkapitalen krone for krone, men aldri skattepliktig inntekt. Den er ikke en
\* bevegelse i banken eller hos megleren, og kostprisen står urørt.
NedskrivningErIkkeSkatt ==
    [][Nedskrevet' # Nedskrevet =>
         /\ SklInntekt(0)' = SklInntekt(0)
         /\ bal'.bank = bal.bank /\ bal'.megler = bal.megler
         /\ bal'.datter = bal.datter /\ bal'.tilknyttet = bal.tilknyttet /\ bal'.andre = bal.andre
         /\ Egenkapital' = Egenkapital - (Nedskrevet' - Nedskrevet)]_vars

\* Går kostpris ut av en eierpost, er det et salg: nedskrivningen står urørt, og
\* egenkapitalen endres med det som kom inn og det som står til gode, minus
\* kostprisen. Gevinsten eller tapet måles altså mot kostprisen også når aksjene er
\* skrevet ned, og nedskrivningen går aldri ut gjennom salget.
SalgMaalesMotKostpris ==
    [][LET ut == (bal.datter + bal.tilknyttet + bal.andre)
                 - (bal'.datter + bal'.tilknyttet + bal'.andre)
       IN  ut > 0 =>
             /\ Nedskrevet' = Nedskrevet
             /\ Egenkapital' - Egenkapital
                  = (bal'.bank - bal.bank) + (bal'.salgssum - bal.salgssum) - ut]_vars

\* Aksjekapitalen faller aldri (kapitalnedsetting er utenfor modellen). Aksjekapital og
\* overkurs øker bare med aksjeinnskudd som er betalt inn på kontoen: økningen er lik det
\* som kom inn, og en økning har alltid aksjekapital i seg. Innskuddet er verken inntekt,
\* annen egenkapital eller dekning for utbytte: det som kan vedtas av utbytte resten av
\* året, går ned med økningen i aksjekapitalen (asl. § 8-1 første ledd).
InnskuttKapitalBareInnbetalt ==
    [][LET okt == (bal'.aksjekapital - bal.aksjekapital) + (bal'.overkurs - bal.overkurs)
       IN  /\ bal'.aksjekapital >= bal.aksjekapital
           /\ okt > 0 =>
                 /\ bal'.aksjekapital > bal.aksjekapital
                 /\ bal'.overkurs >= bal.overkurs
                 /\ bal'.bank - bal.bank = okt
                 /\ res' = [res EXCEPT !.forhoyet = @ + bal'.aksjekapital - bal.aksjekapital]
                 /\ bal'.annenEK = bal.annenEK
                 /\ friEKSist' <= friEKSist
                 /\ friEKSist >= 0 =>
                       friEKSist' - res.vedtatt =
                           Max(0, friEKSist - res.vedtatt - (bal'.aksjekapital - bal.aksjekapital))
                 /\ Gjeld' = Gjeld]_vars

\* Overkursen faller bare når den betales tilbake til aksjonærene fra kontoen: like mye går
\* ut av banken, og verken resultat, annen egenkapital, aksjekapital eller gjeld endres.
\* Tilbakebetalingen har dekning i sist godkjente balanse (asl. § 8-1): et udekket tap
\* binder like mye av overkursen, og etter en kapitalforhøyelse i året betales ingenting
\* tilbake. Det som kan vedtas av utbytte, er det samme som før.
OverkursBareTilbakebetalt ==
    [][bal'.overkurs < bal.overkurs =>
         LET belop == bal.overkurs - bal'.overkurs
         IN  /\ bal.bank - bal'.bank = belop
             /\ bal'.aksjekapital = bal.aksjekapital
             /\ bal'.annenEK = bal.annenEK
             /\ Gjeld' = Gjeld
             /\ res.forhoyet = 0
             /\ belop <= bal.overkurs + Min(0, friEKSist)
             /\ res' = [res EXCEPT !.tilbakebetalt = @ + belop]
             /\ friEKSist' = friEKSist]_vars

=============================================================================
