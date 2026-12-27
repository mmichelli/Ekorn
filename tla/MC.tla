--------------------------------- MODULE MC ---------------------------------
(***************************************************************************)
(* Modellsjekk av Ekorn.tla innenfor små grenser. Kjør:                    *)
(*   java -cp tla2tools.jar tlc2.TLC -config MC.cfg MC.tla                 *)
(*                                                                         *)
(* Beløpene er små og valgt slik at avrundingen i skatteberegningen, taket *)
(* på nedbetaling og dekningskravet for utbytte alle blir truffet.         *)
(* Vranglås er forventet og sjekkes ikke: et år der utdelingen mangler     *)
(* dekning kan ikke avsluttes, og det er meningen.                         *)
(***************************************************************************)
EXTENDS Ekorn

CONSTANTS MaksAar, MaksSteg, MedSelskapslaan

VARIABLE steg   \* hendelser hittil i inneværende år, for å begrense søket

Belop == {1, 10}

MCAndreLaan == IF MedSelskapslaan THEN 1 ELSE 0

MCHendelser ==
         [type : {"innskudd_eier", "nedbetaling_laan", "utbetaling_avsetning",
                  "utbytte_vedtatt", "renteinntekt", "debetrente", "driftskostnad",
                  "skatt_betalt", "skatt_ikke_krevd", "leverandor_betalt"},
          belop : Belop]
    \* Lån fra selskap prøves i en egen, kortere sjekk (MCSelskapslaan.cfg): med alle
    \* hendelsene i ett søk blir det for stort for tiden CI har.
    \cup (IF MedSelskapslaan
          THEN [type : {"laan_fra_selskap", "nedbetaling_selskapslaan"}, belop : {1, 10}]
               \* Rentene, til en långiver i samme konsern og til en annen.
               \cup [type : {"renter_selskapslaan", "renter_lagt_til_laan"}, belop : {1, 10},
                     konsern : BOOLEAN]
          ELSE {})
    \cup [type : {"utbytte_mottatt"}, belop : {40}, andel : {1000, 2000, 9000, 9001}]
    \cup [type : {"kjop"}, belop : {10}, kategori : Kategorier]
    \cup [type : {"salg"}, belop : {1, 10}, kost : {10}, kategori : Kategorier]
    \cup [type : {"aarsslutt"}, ubetalt : {0, 1}, avsetning : {0, 10}]

\* Nystiftet selskap: aksjekapitalen står i banken. I sjekken av lån fra selskap har
\* selskapet også lånt 1 av et annet selskap, så nedbetalingen kan treffe taket.
MCAapning == [bank |-> 30 + MCAndreLaan, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
              nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0, utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0, aksjekapital |-> 30,
              overkurs |-> 0, annenEK |-> 0, laan |-> 0, andreLaan |-> MCAndreLaan, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0,
              avsatt |-> 0, fremfoert |-> 0]

\* Utbytte til eierne har en egen sjekk (MCUtbytte.cfg): alle måtene et utbytte kan
\* vedtas, avsettes og betales på, over to år. Et avsatt utbytte på 10 står ubetalt
\* ved inngangen, og opptjent egenkapital er 12, så både betaling og dekning når taket.
\* Overkursen på 10 skal ikke kunne deles ut, men kan dekke et tap etter utdelingen.
MCUtbytteHendelser ==
         [type : {"utbetaling_avsetning", "utbytte_vedtatt", "utbytte_vedtatt_ubetalt"}, belop : {2, 10}]
    \cup [type : {"driftskostnad"}, belop : {10}]
    \cup [type : {"utbytte_mottatt"}, belop : {40}, andel : {9001}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 1, 10}]

MCUtbytteAapning == [bank |-> 62, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                     nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0, utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0, aksjekapital |-> 30,
                     overkurs |-> 10, annenEK |-> 12, laan |-> 0, andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0,
                     avsatt |-> 10, fremfoert |-> 0]

\* Børsnoterte aksjer har en egen sjekk (MCMarked.cfg). Selskapet har 10 hos megleren og
\* aksjer med kostpris 14 som er skrevet ned med 4. Da når kjøp og gebyr taket på
\* kontoen, nedskrivningen når null, reverseringen når kostprisen, og et salg kan
\* etterlate en rest som er skrevet ned med mer enn den kostet: det skal nektes.
MCMarkedHendelser ==
         [type : {"kjop_marked", "nedskrivning_marked"}, belop : {4, 10}]
    \cup [type : {"til_megler"}, belop : {10}]
    \cup [type : {"fra_megler", "kostnad_megler", "reversering_marked"}, belop : {4}]
    \cup [type : {"utbytte_marked", "rente_megler"}, belop : {40}]
    \cup [type : {"kildeskatt_marked"}, belop : {4}]
    \cup [type : {"salg_marked"}, belop : {1, 10}, kost : {4, 10}, nedskrevet : {0, 4}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCMarkedAapning == [bank |-> 20, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                    nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 14, markedNed |-> 4, megler |-> 10, fordring |-> 0, salgssum |-> 0, utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                    aksjekapital |-> 30,
                    overkurs |-> 0, annenEK |-> 10, laan |-> 0, andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0,
                    skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Utbytte selskapet har til gode har en egen sjekk (MCFordring.cfg). Selskapet har en
\* fordring på 10 fra før. Da kan den betales i to deler, betalingen når taket, og et
\* nytt utbytte til gode kan komme i samme år som det gamle betales. Utbytte til gode
\* og mottatt utbytte prøves med eierandeler på hver side av 20 % og 90 %.
MCFordringHendelser ==
         [type : {"utbytte_til_gode"}, belop : {40}, andel : {1000, 2000, 9001}]
    \cup [type : {"utbytte_mottatt"}, belop : {40}, andel : {1000, 9001}]
    \cup [type : {"fordring_innbetalt"}, belop : {4, 10, 40}]
    \cup [type : {"driftskostnad"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCFordringAapning == [bank |-> 20, datter |-> 0, tilknyttet |-> 0, andre |-> 10,
                      nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 10, salgssum |-> 0, utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                      aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                      andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Lån til andre selskaper har en egen sjekk (MCUtlaan.cfg). Selskapet har lånt 10 til
\* et datterselskap fra før. Da kan lånet betales ned i to deler, nedbetalingen når taket
\* og treffer en linje uten lån, et nytt lån kan gis samme år, og renter kommer både
\* betalt og lagt til lånet, fra datterselskap og fra andre.
MCUtlaanHendelser ==
         [type : {"laan_gitt"}, belop : {10}, kategori : {"datter", "andre"}]
    \cup [type : {"utlaan_nedbetalt"}, belop : {4, 10}, kategori : {"datter", "andre"}]
    \cup [type : {"renter_utlaan"}, belop : {40}, kategori : {"datter", "andre"}]
    \cup [type : {"renter_lagt_til_utlaan"}, belop : {4}, kategori : {"datter", "tilknyttet"}]
    \cup [type : {"driftskostnad"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCUtlaanAapning == [bank |-> 20, datter |-> 10, tilknyttet |-> 0, andre |-> 0,
                    nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                    utlaanDatter |-> 10, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                    aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                    andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Salgssum selskapet har til gode har en egen sjekk (MCSalgssum.cfg). Selskapet eier
\* andre aksjer til kostpris 10, og har en salgssum på 10 til gode fra før. Da kan den
\* betales i to deler, betalingen når taket, og et nytt salg kan komme samme år: uten
\* betaling eller med en del betalt, med gevinst og med tap, av hele posten eller en del.
MCSalgssumHendelser ==
         [type : {"salg_paa_kreditt"}, belop : {4, 40}, kost : {4, 10}, kategori : {"andre", "datter"}]
    \cup [type : {"salg_delvis_betalt"}, belop : {1, 10}, tilGode : {4}, kost : {10}, kategori : {"andre"}]
    \cup [type : {"salg"}, belop : {10}, kost : {10}, kategori : {"andre"}]
    \cup [type : {"salgssum_innbetalt"}, belop : {4, 10, 40}]
    \cup [type : {"driftskostnad"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCSalgssumAapning == [bank |-> 20, datter |-> 0, tilknyttet |-> 0, andre |-> 10,
                      nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0, marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 10,
                      utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                      aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                      andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Aksjer i andre selskaper som skrives ned og føres tilbake. To linjer har aksjer,
\* den ene er skrevet ned fra før, og et salg prøver å ta ut mer kostpris enn det
\* linjen står til. Renter gir skattepliktig inntekt, så egenskapen om at
\* nedskrivningen ikke rører skatten, har noe å måle mot.
MCNedskrivningHendelser ==
         [type : {"nedskrivning_eierpost"}, belop : {4, 10, 40}, kategori : {"andre", "datter", "tilknyttet"}]
    \cup [type : {"reversering_eierpost"}, belop : {4, 10}, kategori : {"andre", "datter"}]
    \cup [type : {"salg"}, belop : {4, 10}, kost : {4, 10}, kategori : {"andre", "datter"}]
    \cup [type : {"salg_paa_kreditt"}, belop : {10}, kost : {10}, kategori : {"andre"}]
    \cup [type : {"renteinntekt"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCNedskrivningAapning == [bank |-> 20, datter |-> 10, tilknyttet |-> 0, andre |-> 14,
                          nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 4,
                          marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                          utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                          aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                          andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Kapitalforhøyelse (MCKapital.cfg): aksjeinnskudd med og uten overkurs, og med en overkurs
\* som er for stor. Selskapet har overkurs, annen egenkapital og et lån fra aksjonær fra før,
\* så utbytte, tap og nedbetaling prøves mot den nye kapitalen.
MCKapitalHendelser ==
         [type : {"kapitalforhoyelse"}, belop : {10}, overkurs : {0, 4, 9, 10}]
    \cup [type : {"innskudd_eier", "nedbetaling_laan", "utbytte_vedtatt", "driftskostnad", "renteinntekt"}, belop : {10}]
    \cup [type : {"utbytte_vedtatt", "driftskostnad"}, belop : {40}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCKapitalAapning == [bank |-> 60, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                     nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                     marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                     utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                     aksjekapital |-> 30, overkurs |-> 10, annenEK |-> 10, laan |-> 10,
                     andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Tilbakebetaling av innbetalt overkurs (MCOverkurs.cfg): hele overkursen og en del av den,
\* før og etter en kapitalforhøyelse, ved siden av et utbytte, og etter et tap som gir et
\* udekket tap og binder en del av overkursen året etter.
MCOverkursHendelser ==
         [type : {"overkurs_tilbakebetalt"}, belop : {4, 10}]
    \cup [type : {"kapitalforhoyelse"}, belop : {10}, overkurs : {0, 4}]
    \cup [type : {"utbytte_vedtatt", "driftskostnad", "renteinntekt"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCOverkursAapning == [bank |-> 54, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                      nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                      marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                      utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                      aksjekapital |-> 30, overkurs |-> 14, annenEK |-> 10, laan |-> 0,
                      andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0, avsatt |-> 0, fremfoert |-> 0]

\* Lån i banken (MCBanklaan.cfg). Selskapet skylder banken 10 fra før, med 1 i påløpte
\* renter. Betalingene står for seg til årsoppgaven fordeler dem: rentene kan være mindre
\* enn, like store som og større enn det som er betalt, lånet kan innfris helt, et nytt
\* lån kan tas opp, og et år kan ikke avsluttes med betalinger som ikke er fordelt eller
\* med påløpte renter uten lån. Renteinntekten gir skattepliktig inntekt å måle mot.
MCBanklaanHendelser ==
         [type : {"banklaan_opptatt"}, belop : {10}]
    \cup [type : {"banklaan_betalt"}, belop : {4, 10}]
    \cup [type : {"renter_banklaan"}, belop : {0, 4, 10}]
    \cup [type : {"renter_paaloept"}, belop : {0, 4}]
    \cup [type : {"renteinntekt"}, belop : {10}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCBanklaanAapning == [bank |-> 51, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                      nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                      marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                      utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0, skattefordel |-> 0,
                      aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                      andreLaan |-> 0, banklaan |-> 10, paalopt |-> 1, lev |-> 0, skatt |-> 0,
                      avsatt |-> 0, fremfoert |-> 0]

\* Utsatt skattefordel (MCSkattefordel.cfg). Selskapet har 100 i underskudd til
\* fremføring og 22 i utsatt skattefordel. En kostnad øker underskuddet, og en
\* renteinntekt bruker av det eller alt og mer til, så betalbar skatt oppstår.
\* Skattefordelen kan settes ned, opp, til null og for høyt: et år kan ikke
\* avsluttes med mer enn 22 % av underskuddet etter året.
MCSkattefordelHendelser ==
         [type : {"utsatt_skattefordel"}, belop : {0, 11, 22, 33}]
    \cup [type : {"driftskostnad"}, belop : {50}]
    \cup [type : {"renteinntekt"}, belop : {50, 150}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCSkattefordelAapning == [bank |-> 90, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                          nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                          marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                          utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0,
                          skattefordel |-> 22,
                          aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 82, laan |-> 0,
                          andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0,
                          avsatt |-> 0, fremfoert |-> 100]

\* Motregning mot lånet fra selskap (MCMotregning.cfg). Selskapet skylder et annet selskap
\* 20 og har 10 til gode i utbytte fra før. Da kan utbyttet gjøres opp mot lånet i to
\* deler, motregningen når taket både i fordringen og i lånet, et nytt utbytte og et salg
\* på kreditt kan komme og gjøres opp samme år, og det samme kravet kan i stedet bli
\* betalt inn eller lånet betalt ned fra kontoen.
MCMotregningHendelser ==
         [type : {"utbytte_til_gode"}, belop : {40}, andel : {2000}]
    \cup [type : {"salg_paa_kreditt"}, belop : {4, 20}, kost : {10}, kategori : {"andre"}]
    \cup [type : {"fordring_motregnet", "salgssum_motregnet"}, belop : {4, 10, 40}]
    \cup [type : {"fordring_innbetalt", "salgssum_innbetalt"}, belop : {4}]
    \cup [type : {"nedbetaling_selskapslaan"}, belop : {10}]
    \* Långiveren er et datterselskap, som den oftest er når utbyttet gjøres opp mot lånet.
    \* Begge slag långivere prøves i MCSelskapslaan.cfg.
    \cup [type : {"renter_lagt_til_laan"}, belop : {10}, konsern : {TRUE}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0, 10}]

MCMotregningAapning == [bank |-> 30, datter |-> 0, tilknyttet |-> 0, andre |-> 20,
                        nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                        marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 10, salgssum |-> 0,
                        utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0,
                        skattefordel |-> 0,
                        aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 10, laan |-> 0,
                        andreLaan |-> 20, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0,
                        avsatt |-> 0, fremfoert |-> 0]

\* Kostnader uten fradrag (MCUtenFradrag.cfg). Kronen er 4, så 1 er en kvart krone og 2
\* en halv: linja i resultatet og tillegget rundes hver for seg, og avrundingen treffes
\* begge veier. En renteinntekt gir skatt, så kostnaden med fradrag senker den og
\* kostnaden uten fradrag ikke.
MCUtenFradragHendelser ==
         [type : {"kostnad_uten_fradrag"}, belop : {1, 2, 10}]
    \cup [type : {"driftskostnad"}, belop : {1, 2, 10}]
    \cup [type : {"renteinntekt"}, belop : {40}]
    \cup [type : {"aarsslutt"}, ubetalt : {0, 2}, avsetning : {0}]

MCUtenFradragAapning == [bank |-> 60, datter |-> 0, tilknyttet |-> 0, andre |-> 0,
                         nedDatter |-> 0, nedTilknyttet |-> 0, nedAndre |-> 0,
                         marked |-> 0, markedNed |-> 0, megler |-> 0, fordring |-> 0, salgssum |-> 0,
                         utlaanDatter |-> 0, utlaanTilknyttet |-> 0, utlaanAndre |-> 0,
                         skattefordel |-> 0,
                         aksjekapital |-> 30, overkurs |-> 0, annenEK |-> 30, laan |-> 0,
                         andreLaan |-> 0, banklaan |-> 0, paalopt |-> 0, lev |-> 0, skatt |-> 0,
                         avsatt |-> 0, fremfoert |-> 0]

\* Renter på skatt (MCRenteAvSkatt.cfg). Selskapet skylder 20 i skatt ved inngangen, og
\* betaler den med og uten renter. Kronen er 4, så 1 er en kvart krone og 2 en halv:
\* rentekostnadene i resultatet og tillegget rundes hver for seg, og avrundingen treffes
\* begge veier. En renteinntekt gir skatt, så renter banken belaster senker den og renter
\* på skatt ikke.
MCRenteAvSkattHendelser ==
         [type : {"rente_av_skatt"}, belop : {1, 2}]
    \cup [type : {"debetrente"}, belop : {1, 2}]
    \cup [type : {"skatt_betalt"}, belop : {20}]
    \cup [type : {"renteinntekt"}, belop : {40}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0}]

MCRenteAvSkattAapning == [MCUtenFradragAapning EXCEPT !.bank = 80, !.skatt = 20]

\* Skatt til gode (MCSkattTilGode.cfg). Selskapet skylder 20 i skatt ved inngangen, og
\* betaler forskuddsskatt i to terminer som til sammen er mer enn skatten. Det som er betalt
\* for mye, kommer tilbake i en eller to betalinger, med renter. Kronen er 4, så 1 er en
\* kvart krone og 2 en halv: finansinntektene i resultatet og fradraget for de skattefrie
\* rentene rundes hver for seg, og avrundingen treffes begge veier. Året kan ikke avsluttes
\* med skatt til gode.
MCSkattTilGodeHendelser ==
         [type : {"skatt_betalt"}, belop : {20}]
    \cup [type : {"skatt_for_mye"}, belop : {8, 12}]
    \cup [type : {"skatt_tilbake"}, belop : {8, 12}]
    \cup [type : {"rente_skatt_tilbake"}, belop : {1, 2}]
    \cup [type : {"renteinntekt"}, belop : {1, 40}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0}]

MCSkattTilGodeAapning == [MCUtenFradragAapning EXCEPT !.bank = 80, !.skatt = 20]

\* Fjorårets skatt fastsatt annerledes enn avsatt. Selskapet skylder 20 (5 kr) ved
\* inngangen til året. Skatten kan betales, betales for mye og komme tilbake, og
\* den kan være fastsatt høyere (betalt), lavere med penger tilbake, og lavere med
\* en rest som går ut av balansen, og høyere mens selskapet har skatt til gode.
\* Vaktene prøves begge veier: 20 ut av balansen
\* ville gi en fastsatt skatt på 0, og endringen går bare én vei i året. Renter på
\* 2000 (500 kr) gir 440 (110 kr) i skatt året etter. Det første året er skatten under
\* 100 kr, så en rest kan også gå ut fordi den ikke kreves inn. Det andre året kan den
\* det først når 48 (12 kr) er betalt, eller skatten er fastsatt så mye lavere: da er
\* det igjen 392 (98 kr).
MCSkattFastsattHendelser ==
         [type : {"skatt_betalt"}, belop : {12, 20, 48}]
    \cup [type : {"skatt_ikke_krevd"}, belop : {8, 20, 392, 440}]
    \cup [type : {"skatt_for_mye"}, belop : {8}]
    \cup [type : {"skatt_tilbake"}, belop : {4, 8}]
    \cup [type : {"skatt_fastsatt_hoyere"}, belop : {4}]
    \cup [type : {"skatt_fastsatt_tilbake"}, belop : {4, 8}]
    \cup [type : {"skatt_fastsatt_lavere"}, belop : {8, 20, 48}]
    \cup [type : {"skatt_fastsatt_mot_til_gode"}, belop : {4}]
    \cup [type : {"renteinntekt"}, belop : {2000}]
    \cup [type : {"aarsslutt"}, ubetalt : {0}, avsetning : {0}]

MCSkattFastsattAapning == MCSkattTilGodeAapning

MCInit == Init /\ steg = 0

\* Grensene står først: TLC leser leddene i rekkefølge, og regner da ikke ut
\* hendelser som grensene uansett utelukker.
MCNext ==
    \E h \in Hendelser :
        /\ aarNr < MaksAar
        /\ IF h.type = "aarsslutt"
           THEN steg' = 0
           ELSE steg < MaksSteg /\ steg' = steg + 1
        /\ Utfoer(h)

MCSpec == MCInit /\ [][MCNext]_<<vars, steg>>

=============================================================================
