------------------------------ MODULE Innsending ------------------------------
(***************************************************************************)
(* Innsendingen fra Ekorn til myndighetene, som en tilstandsmaskin.         *)
(*                                                                         *)
(* Tre dokumenter sendes hver for seg, i hvert sitt flyt av kall:           *)
(*   aksjonaerregister: hovedskjema, underskjema, bekreft                  *)
(*                      (først bekreftelsen gjør oppgaven levert)          *)
(*   aarsregnskap:      opprett instans, last opp, neste                   *)
(*                      (da ligger den til signering, eieren signerer      *)
(*                      selv i Altinn med BankID)                          *)
(*   skattemelding:     valider, opprett instans, last opp, neste          *)
(*                      (da venter den på eieren, som trykker «Send inn»   *)
(*                      selv i Altinn med BankID)                          *)
(*                                                                         *)
(* Hvert kall kan gå bra, bli avvist, eller gi et uklart svar. Avvist er et *)
(* klart nei (HTTP 4xx). Uklart er et svar som ble borte, en feil hos       *)
(* mottakeren (HTTP 5xx) eller et svar Ekorn ikke kan lese: da kan          *)
(* myndigheten ha gjort det, uten at Ekorn får vite det.                    *)
(*                                                                         *)
(* Modellen skiller mellom det som er sant hos myndigheten (server) og det  *)
(* Ekorn har skrevet ned (kvittering, usikker). Invariantene sier at Ekorn  *)
(* aldri sier mer enn det vet, og aldri mindre enn det må:                 *)
(*   - en kvittering finnes bare for det som faktisk kom fram             *)
(*   - det som kom fram uten kvittering, er alltid merket usikkert         *)
(*   - det eieren må fullføre selv i Altinn, vises aldri som levert        *)
(*   - en tidligere kvittering forsvinner ikke fordi et nytt forsøk feiler *)
(*   - et låst år får ingen nye filer                                      *)
(*   - produksjon krever at året er uten avvik, at påkrevde bilag er der,  *)
(*     og at eieren har skrevet org.nr.                                    *)
(*   - eieren får aldri to årsregnskap til signering for samme år          *)
(*                                                                         *)
(* En skattemelding kan lastes opp på nytt, for å rette den. Da kan den     *)
(* gamle fortsatt vente i Altinn. Ekorn kan ikke slette den, men sier fra   *)
(* før den nye sendes.                                                      *)
(*                                                                         *)
(* Dette er en kontroll av utformingen. Brukere av Ekorn trenger den ikke.  *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    MaksVersjon,   \* hvor mange ganger eieren kan endre grunnlaget
    MaksForsoek    \* hvor mange forsøk per dokument, for å begrense søket

Dok == {"aksjonaerregister", "aarsregnskap", "skattemelding"}

Steg(d) ==
    CASE d = "aksjonaerregister" -> <<"hoved", "under", "bekreft">>
      [] d = "aarsregnskap"      -> <<"opprett", "last_opp", "neste">>
      [] d = "skattemelding"     -> <<"valider", "opprett", "last_opp", "neste">>

\* Det eieren må fullføre selv i Altinn.
VedEieren(d) == d \in {"aarsregnskap", "skattemelding"}

Utfall == {"ok", "avvist", "uklart"}

VARIABLES
    miljo,       \* "test" eller "prod"
    versjon,     \* grunnlaget i årsmappa (regnskap, svar, filer) endres -> ny versjon
    avvik,       \* status har avvik
    bilagOk,     \* påkrevde bilag er lagt ved
    laast,       \* <år>/laast.json finnes
    sender,      \* dokumentet som sendes nå, eller "ingen" (én sending om gangen per år)
    steg,        \* [Dok -> 0..Len(Steg(d))]: neste kall i flyten, 0 = ikke i gang
    sendtVersjon,\* [Dok -> versjon]: versjonen forsøket som er i gang sender
    kvittering,  \* [Dok -> 0..MaksVersjon]: versjonen kvitteringen gjelder, 0 = ingen
    usikker,     \* [Dok -> BOOLEAN]: et uklart svar etter at noe kan ha kommet fram
    forsoek,     \* [Dok -> Nat]
    \* Hos myndigheten:
    framme,      \* [Dok -> 0..MaksVersjon]: versjonen som sist kom fram, 0 = ingen
    venter,      \* [Dok -> Nat]: antall som ligger i Altinn og venter på eieren
    levert,      \* [Dok -> BOOLEAN]: bekreftet av Ekorn, eller fullført av eieren
    \* Spor for invariantene:
    skrevetEtterLaas,
    sendtUtenPort

vars == <<miljo, versjon, avvik, bilagOk, laast, sender, steg, sendtVersjon,
          kvittering, usikker, forsoek, framme, venter, levert,
          skrevetEtterLaas, sendtUtenPort>>

hosMyndigheten == <<framme, venter, levert>>

Init ==
    /\ miljo \in {"test", "prod"}
    /\ versjon = 1
    /\ avvik \in BOOLEAN
    /\ bilagOk \in BOOLEAN
    /\ laast = FALSE
    /\ sender = "ingen"
    /\ steg = [d \in Dok |-> 0]
    /\ sendtVersjon = [d \in Dok |-> 0]
    /\ kvittering = [d \in Dok |-> 0]
    /\ usikker = [d \in Dok |-> FALSE]
    /\ forsoek = [d \in Dok |-> 0]
    /\ framme = [d \in Dok |-> 0]
    /\ venter = [d \in Dok |-> 0]
    /\ levert = [d \in Dok |-> FALSE]
    /\ skrevetEtterLaas = FALSE
    /\ sendtUtenPort = FALSE

(* Porten foran en sending. I produksjon skal året være uten avvik, ha     *)
(* påkrevde bilag, og eieren skal ha skrevet org.nr. (orgnr). I test       *)
(* holder det å skrive «send».                                             *)
Port(orgnr) == miljo = "test" \/ (~avvik /\ bilagOk /\ orgnr)

(* Er det usikkert om noe kom fram, sendes det ikke på nytt før eieren har  *)
(* sett etter i Altinn. Ellers kan et nytt forsøk som ikke kommer fram, få  *)
(* Ekorn til å glemme det første, som gjorde det (funnet av TLC). Et        *)
(* årsregnskap med kvittering sendes aldri på nytt: da kan det ligge to til *)
(* signering.                                                              *)
KanStarte(d) ==
    /\ sender = "ingen"
    /\ ~laast
    /\ forsoek[d] < MaksForsoek
    /\ ~usikker[d]
    /\ ~(d = "aarsregnskap" /\ kvittering[d] # 0)

Start(d, orgnr) ==
    /\ KanStarte(d)
    /\ Port(orgnr)
    /\ sender' = d
    /\ steg' = [steg EXCEPT ![d] = 1]
    /\ sendtVersjon' = [sendtVersjon EXCEPT ![d] = versjon]
    /\ forsoek' = [forsoek EXCEPT ![d] = @ + 1]
    /\ sendtUtenPort' = (sendtUtenPort \/ ~(miljo = "test" \/ (~avvik /\ bilagOk /\ orgnr)))
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, laast, kvittering, usikker,
                   hosMyndigheten, skrevetEtterLaas>>

\* Det myndigheten gjør når siste kall kommer fram.
KomFram(d) ==
    /\ framme' = [framme EXCEPT ![d] = sendtVersjon[d]]
    /\ IF VedEieren(d)
       THEN /\ venter' = [venter EXCEPT ![d] = @ + 1]
            /\ UNCHANGED levert
       ELSE /\ levert' = [levert EXCEPT ![d] = TRUE]
            /\ UNCHANGED venter

\* Forsøket er over. Kvitteringen skrives i <år>/innsending/.
Avslutt(d) ==
    /\ sender' = "ingen"
    /\ steg' = [steg EXCEPT ![d] = 0]

Skriv == skrevetEtterLaas' = (skrevetEtterLaas \/ laast)

(* Et kall som ikke er det siste. Går det galt, er ingenting levert: et     *)
(* hovedskjema uten bekreftelse, eller en instans uten «neste», regnes      *)
(* ikke som levert. Kvitteringen fra et tidligere forsøk står.             *)
Kall(d, u) ==
    /\ sender = d
    /\ steg[d] \in 1..(Len(Steg(d)) - 1)
    /\ IF u = "ok"
       THEN /\ steg' = [steg EXCEPT ![d] = @ + 1]
            /\ UNCHANGED <<sender, skrevetEtterLaas>>
       ELSE /\ Avslutt(d) /\ Skriv
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, laast, sendtVersjon, kvittering,
                   usikker, forsoek, hosMyndigheten, sendtUtenPort>>

(* Det siste kallet: bekreft eller neste.                                  *)
SisteKall(d, u) ==
    /\ sender = d
    /\ steg[d] = Len(Steg(d))
    /\ Avslutt(d)
    /\ Skriv
    /\ CASE u = "ok" ->
              /\ KomFram(d)
              /\ kvittering' = [kvittering EXCEPT ![d] = sendtVersjon[d]]
              /\ usikker' = [usikker EXCEPT ![d] = FALSE]
         [] u = "avvist" ->
              /\ UNCHANGED <<kvittering, usikker, hosMyndigheten>>
         [] u = "uklart" ->
              \* Kanskje kom det fram. Ekorn vet ikke, og sier det.
              /\ \/ KomFram(d)
                 \/ UNCHANGED hosMyndigheten
              /\ usikker' = [usikker EXCEPT ![d] = TRUE]
              /\ UNCHANGED kvittering
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, laast, sendtVersjon, forsoek,
                   sendtUtenPort>>

(* Eieren har sett etter i Altinn-innboksen og sier hva som står der. Står  *)
(* det siste forsøket der, skriver Ekorn kvitteringen. Det er et svar, ikke *)
(* et gjett. En eldre innsending i innboksen teller ikke: Ekorn ber eieren  *)
(* se på tidspunktet.                                                       *)
SettEtter(d) ==
    /\ sender = "ingen"
    /\ usikker[d]
    /\ ~laast
    /\ usikker' = [usikker EXCEPT ![d] = FALSE]
    /\ LET fant == framme[d] = sendtVersjon[d]
       IN kvittering' = IF fant THEN [kvittering EXCEPT ![d] = sendtVersjon[d]] ELSE kvittering
    /\ Skriv
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, laast, sender, steg, sendtVersjon,
                   forsoek, hosMyndigheten, sendtUtenPort>>

(* Eieren signerer årsregnskapet, eller trykker «Send inn» på               *)
(* skattemeldingen, i Altinn med BankID. Ekorn ser det ikke.                *)
EierenFullfoerer(d) ==
    /\ venter[d] > 0
    /\ venter' = [venter EXCEPT ![d] = @ - 1]
    /\ levert' = [levert EXCEPT ![d] = TRUE]
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, laast, sender, steg, sendtVersjon,
                   kvittering, usikker, forsoek, framme, skrevetEtterLaas, sendtUtenPort>>

(* Eieren endrer grunnlaget (kjører veiviseren på nytt, legger ved bilag).  *)
(* Også mens noe sendes: sendingen har allerede lest filene den sender.     *)
Endre ==
    /\ ~laast
    /\ versjon < MaksVersjon
    /\ versjon' = versjon + 1
    /\ avvik' \in BOOLEAN
    /\ bilagOk' \in BOOLEAN
    /\ UNCHANGED <<miljo, laast, sender, steg, sendtVersjon, kvittering, usikker,
                   forsoek, hosMyndigheten, skrevetEtterLaas, sendtUtenPort>>

(* Eieren låser året. Ikke mens noe sendes: kvitteringen skrives i årsmappa. *)
(* Er det usikkert om noe kom fram, må det avklares først: etterpå kan      *)
(* Ekorn verken skrive kvitteringen eller sende på nytt.                    *)
Laas ==
    /\ ~laast
    /\ sender = "ingen"
    /\ \A d \in Dok : ~usikker[d]
    /\ laast' = TRUE
    /\ UNCHANGED <<miljo, versjon, avvik, bilagOk, sender, steg, sendtVersjon,
                   kvittering, usikker, forsoek, hosMyndigheten,
                   skrevetEtterLaas, sendtUtenPort>>

Next ==
    \/ \E d \in Dok, o \in BOOLEAN : Start(d, o)
    \/ \E d \in Dok, u \in Utfall : Kall(d, u) \/ SisteKall(d, u)
    \/ \E d \in Dok : SettEtter(d) \/ EierenFullfoerer(d)
    \/ Endre
    \/ Laas

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Det Ekorn viser for et dokument. Dette er det status, vinduet og         *)
(* terminalen bygger på.                                                    *)
Vist(d) ==
    IF sender = d THEN "sender"
    ELSE IF usikker[d] THEN "usikker"
    ELSE IF kvittering[d] = 0 THEN "ikke_sendt"
    ELSE IF kvittering[d] # versjon THEN "sendt_men_endret"
    ELSE "sendt"

\* For det eieren må fullføre selv, betyr «sendt» lastet opp: Ekorn sier i samme linje at
\* det ikke er levert før eieren har gjort sitt.
VisesSomLevert(d) == Vist(d) = "sendt" /\ ~VedEieren(d)

TypeOK ==
    /\ miljo \in {"test", "prod"}
    /\ sender \in Dok \cup {"ingen"}
    /\ \A d \in Dok : steg[d] \in 0..Len(Steg(d))
    /\ \A d \in Dok : kvittering[d] \in 0..MaksVersjon
    /\ \A d \in Dok : (steg[d] # 0) <=> (sender = d)
    /\ \A d \in Dok : venter[d] \in 0..MaksForsoek /\ framme[d] \in 0..MaksVersjon

\* En kvittering finnes bare for det som faktisk kom fram.
KvitteringErSann ==
    \A d \in Dok : kvittering[d] # 0 => (levert[d] \/ venter[d] > 0)

\* Kom noe fram uten at Ekorn har kvittering, sier Ekorn at det er usikkert.
IngenStilleLevering ==
    \A d \in Dok :
        ((levert[d] \/ venter[d] > 0) /\ kvittering[d] = 0 /\ sender # d) => usikker[d]

\* Det Ekorn viser som levert, er levert.
LevertErSant == \A d \in Dok : VisesSomLevert(d) => levert[d]

\* «Sendt» betyr at det som sist kom fram til myndigheten, er det som står i mappa nå.
SendtErGjeldende ==
    \A d \in Dok : Vist(d) = "sendt" => framme[d] = versjon

\* Et låst år får ingen nye filer.
LaastErLaast == ~skrevetEtterLaas

\* Et låst år har ingenting som er usikkert.
LaastErAvklart == laast => \A d \in Dok : ~usikker[d]

\* Produksjon bare gjennom porten.
IngenSendingUtenPort == ~sendtUtenPort

\* Eieren får aldri to årsregnskap til signering, heller ikke etter å ha signert ett.
EnTilSignering ==
    venter["aarsregnskap"] + (IF levert["aarsregnskap"] THEN 1 ELSE 0) <= 1

\* Bare én sending om gangen.
EnOmGangen == Cardinality({d \in Dok : steg[d] # 0}) <= 1

-----------------------------------------------------------------------------
(* Motprøver: hver av disse skal TLC finne et brudd på, ellers sier         *)
(* modellsjekken ikke noe. De brukes av scripts/innsending_tla.sh.          *)
KanLevere == \A d \in Dok : ~levert[d]
KanFullfoeres == \A d \in Dok : ~(VedEieren(d) /\ levert[d])
KanVenteTo == venter["skattemelding"] <= 1
KanBliUsikker == \A d \in Dok : ~usikker[d]
KanBliEndretEtterSending == \A d \in Dok : Vist(d) # "sendt_men_endret"
=============================================================================
