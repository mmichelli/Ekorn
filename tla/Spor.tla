-------------------------------- MODULE Spor --------------------------------
(***************************************************************************)
(* Sporsjekk: kjører ett faktisk regnskapsår gjennom Ekorn.tla.            *)
(*                                                                         *)
(* scripts/tla_sjekk.py leser <år>/regnskap.md og skriver en modul som     *)
(* utvider denne og definerer Spor (hendelsene i transaksjonsloggen, i     *)
(* rekkefølge, avsluttet med årsavslutningen) og åpningsbalansen.          *)
(*                                                                         *)
(*   - Stopper TLC med vranglås før sporet er slutt, er hendelsen i steg i *)
(*     ikke tillatt av modellen i den tilstanden.                          *)
(*   - Brytes en invariant, stemmer ikke hovedboken eller balansen.        *)
(*   - Går sporet gjennom, skrives tallene modellen kom fram til og hele   *)
(*     hovedboken ut, og skriptet sammenligner dem med regnskap.md og      *)
(*     skriver hovedboken som SAF-T Financial.                             *)
(***************************************************************************)
EXTENDS Ekorn

CONSTANTS Spor

VARIABLES
    i,          \* neste hendelse i sporet
    journal,    \* bilagene hittil: <<hendelsesnummer, {<<konto, beløp>>}>>
    ib          \* hovedbokens inngående saldoer

SporVars == <<vars, i, journal, ib>>

SomSett(f) == {<<k, f[k]>> : k \in DOMAIN f}

SporInit ==
    /\ Init
    /\ i = 1
    /\ journal = <<>>
    /\ ib = saldo

SporNext ==
    \/ /\ i <= Len(Spor)
       /\ Utfoer(Spor[i])
       /\ journal' = journal \o [n \in 1..Len(Bilag(Spor[i])) |->
                                    <<i, SomSett(Bilag(Spor[i])[n])>>]
       /\ i' = i + 1
       /\ UNCHANGED ib
    \/ /\ i > Len(Spor)
       /\ UNCHANGED SporVars

SporSpec == SporInit /\ [][SporNext]_SporVars

\* Tallene modellen kom fram til for det avsluttede året.
Beregnet ==
    {<<"utsatt_skattefordel", bal.skattefordel>>,
     <<"bankinnskudd", bal.bank>>,
     <<"aksjer_i_datterselskap", bal.datter - bal.nedDatter>>,
     <<"investeringer_i_tilknyttet_selskap", bal.tilknyttet - bal.nedTilknyttet>>,
     <<"andre_aksjer", bal.andre - bal.nedAndre>>,
     <<"markedsbaserte_aksjer", Marked>>,
     <<"innskudd_hos_megler", bal.megler>>,
     <<"kortsiktige_fordringer", bal.fordring + bal.salgssum>>,
     <<"laan_til_foretak_i_samme_konsern", bal.utlaanDatter>>,
     <<"laan_til_tilknyttet_selskap", bal.utlaanTilknyttet>>,
     <<"andre_langsiktige_fordringer", bal.utlaanAndre>>,
     <<"sum_eiendeler", Eiendeler>>,
     <<"aksjekapital", bal.aksjekapital>>,
     <<"overkursfond", bal.overkurs>>,
     <<"annen_egenkapital", bal.annenEK>>,
     <<"laan_fra_aksjonaer", bal.laan>>,
     <<"andre_langsiktige_laan", bal.andreLaan>>,
     <<"gjeld_til_kredittinstitusjoner", bal.banklaan>>,
     <<"paaloepte_renter", bal.paalopt>>,
     <<"leverandoergjeld", bal.lev>>,
     <<"betalbar_skatt", bal.skatt>>,
     <<"avsatt_utbytte", bal.avsatt>>,
     <<"sum_egenkapital_og_gjeld", Egenkapital + Gjeld>>,
     <<"andre_driftskostnader", fjor.drift>>,
     <<"kostnader_uten_fradrag", fjor.utenFradrag>>,
     <<"utbytte_fra_datterselskap", fjor.utbDatter>>,
     <<"utbytte_fra_andre_aksjer", fjor.utbAndre>>,
     <<"gevinst_ved_realisasjon_av_aksjer", fjor.gevinst>>,
     <<"andre_finansinntekter", fjor.fin>>,
     <<"renteinntekt_fra_foretak_i_samme_konsern", fjor.renteKonsern>>,
     <<"rentekostnader", fjor.rente>>,
     <<"renter_paa_skatt", fjor.renteAvSkatt>>,
     <<"renter_paa_tilbakebetalt_skatt", fjor.renteSkattefri>>,
     <<"rentekostnad_til_foretak_i_samme_konsern", fjor.renteTilKonsern>>,
     <<"tap_ved_realisasjon_av_aksjer", fjor.tap>>,
     <<"nedskrivning_av_finansielle_eiendeler", fjor.nedskrevet>>,
     <<"reversering_av_nedskrivning", fjor.reversert>>,
     <<"skattekostnad", fjor.skattekostnad>>,
     <<"skatt_ikke_krevd", fjor.skattIkkeKrevd>>,
     <<"skatt_fastsatt_endring", fjor.skattFastsatt>>,
     <<"kildeskatt", fjor.kildeskatt>>,
     <<"endring_utsatt_skatt", fjor.utsatt>>,
     <<"aarsresultat", fjor.aarsresultat>>,
     <<"skattepliktig_utbytte", fjor.sklUtbytte>>,
     <<"skattepliktig_inntekt_foer_fradrag", fjor.sklInntekt>>,
     <<"anvendt_fremfoert_underskudd", fjor.anvendt>>,
     <<"underskudd_til_fremfoering_neste_aar", fremfoert>>,
     <<"utbytte_utbetalt", fjor.utbetalt>>,
     <<"utbytte_vedtatt_i_aaret", fjor.vedtatt>>,
     <<"utbytte_vedtatt_ubetalt", fjor.vedtattUbetalt>>,
     <<"avsatt_for_aaret", fjor.avsetning>>}

\* Alltid sann. Skriver resultatet når sporet er kjørt til ende.
SporResultat ==
    i > Len(Spor) =>
        PrintT(<<"EKORN-RESULTAT", Beregnet, journal, SomSett(ib), SomSett(ub)>>)

=============================================================================
