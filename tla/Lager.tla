-------------------------------- MODULE Lager --------------------------------
(***************************************************************************)
(* Ekorn-lageret (docs/lager-plan.md): krypterte kopier av hvert år hos     *)
(* flere lagre drevet av ulike folk.                                        *)
(*                                                                         *)
(* Lagrene kan forsvinne, komme tilbake, eller oppføre seg galt: slette     *)
(* eller endre en kopi. Et nytt lager kan komme til og ta over. Ekorn       *)
(* sikrer et år til minst to lagre, kontrollerer alle kopier i              *)
(* årskontrollen, og kopierer på nytt der noe mangler.                     *)
(*                                                                         *)
(* Antakelsen loven ikke kan gi oss, og som modellen gjør eksplisitt:       *)
(* mellom to årskontroller svikter høyst MaksSvikt lagre. Svikter flere,    *)
(* kan et år gå tapt, og det skal Ekorn ikke skjule.                        *)
(*                                                                         *)
(* Lagrene i modellen svikter hver for seg. Ekorns eget lagringssted tar    *)
(* sin egen sikkerhetskopi et annet sted, og svarer derfor til to lagre     *)
(* her: tjeneren og kopien av den. Slik teller appen det også (`vekt` i     *)
(* crates/core/src/lager.rs). Modellen ser ikke på lagre som kan svikte     *)
(* sammen, og ikke på at eieren selv tar et lager ut av lista.              *)
(*                                                                         *)
(* Dette er en kontroll av utformingen. Brukere av Ekorn trenger den ikke.  *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets

CONSTANTS
    Lagre,       \* alle lagre som finnes eller kan komme til
    Aar,         \* regnskapsårene, som tall
    MaksTid,     \* siste år modellen ser på
    MaksSvikt,   \* lagre som kan svikte mellom to årskontroller
    Oppbevaring  \* år etter regnskapsårets slutt (bokfl. § 13: 5)

VARIABLES
    tid,         \* år nå
    lever,       \* lagre som svarer
    i_lista,     \* lagre Ekorn kjenner (lista over lagre)
    kopi,        \* [Lagre -> [Aar -> {"ingen", "hel", "endret"}]]
    sikret,      \* år eieren har sikret
    sjekket,     \* [Aar -> SUBSET Lagre]: lagre der Ekorn sist så en hel kopi
    svikt,       \* lagre som har sviktet siden sist årskontroll
    tapt,        \* år Ekorn har sagt fra om at ikke kan hentes
    slettetFoer  \* spor: et ærlig lager slettet før fristen

vars == <<tid, lever, i_lista, kopi, sikret, sjekket, svikt, tapt, slettetFoer>>

Utloept(a) == tid > a + Oppbevaring

Init ==
    /\ tid \in Aar
    /\ \E start \in SUBSET Lagre : Cardinality(start) = 3 /\ lever = start /\ i_lista = start
    /\ kopi = [l \in Lagre |-> [a \in Aar |-> "ingen"]]
    /\ sikret = {}
    /\ sjekket = [a \in Aar |-> {}]
    /\ svikt = {}
    /\ tapt = {}
    /\ slettetFoer = FALSE

\* Eieren sikrer et ferdig år. Kopien sendes til to lagre som lever.
Sikre(a) ==
    /\ a <= tid
    /\ a \notin sikret
    /\ \E til \in SUBSET (lever \cap i_lista) :
        /\ Cardinality(til) = 2
        /\ kopi' = [l \in Lagre |-> IF l \in til THEN [kopi[l] EXCEPT ![a] = "hel"] ELSE kopi[l]]
        /\ sjekket' = [sjekket EXCEPT ![a] = til]
    /\ sikret' = sikret \cup {a}
    /\ UNCHANGED <<tid, lever, i_lista, svikt, tapt, slettetFoer>>

\* Et lager forsvinner, og tar kopiene med seg.
(* Funnet av TLC: med to lagre i lista kan Ekorn ikke lage en ny andre kopi  *)
(* når det ene forsvinner, og svikter det andre før et nytt lager kommer til, *)
(* er året tapt. Derfor sier Ekorn fra når færre enn tre lagre er satt opp,  *)
(* og årskontrollen sier hvilke som ikke svarer. Modellen antar at eieren   *)
(* legger til et nytt før det neste svikter.                                *)
Forsvinn(l) ==
    /\ l \in lever
    /\ Cardinality(lever \cap i_lista) >= 3
    /\ Cardinality(svikt) < MaksSvikt
    /\ lever' = lever \ {l}
    /\ svikt' = svikt \cup {l}
    /\ kopi' = [kopi EXCEPT ![l] = [a \in Aar |-> "ingen"]]
    /\ UNCHANGED <<tid, i_lista, sikret, sjekket, tapt, slettetFoer>>

\* Et lager endrer eller sletter én kopi, uten å si fra.
Lyv(l, a, til) ==
    /\ l \in lever
    /\ kopi[l][a] = "hel"
    /\ til \in {"ingen", "endret"}
    /\ Cardinality(svikt) < MaksSvikt \/ l \in svikt
    /\ svikt' = svikt \cup {l}
    /\ kopi' = [kopi EXCEPT ![l][a] = til]
    /\ UNCHANGED <<tid, lever, i_lista, sikret, sjekket, tapt, slettetFoer>>

\* Et nytt lager settes opp og legges i lista. Ingen tillatelse trengs.
NyttLager(l) ==
    /\ l \notin i_lista
    /\ lever' = lever \cup {l}
    /\ i_lista' = i_lista \cup {l}
    /\ UNCHANGED <<tid, kopi, sikret, sjekket, svikt, tapt, slettetFoer>>

(* Et ærlig lager sletter et år først når oppbevaringstiden er ute.        *)
Rydd(l, a) ==
    /\ l \in lever
    /\ kopi[l][a] # "ingen"
    /\ Utloept(a)
    /\ kopi' = [kopi EXCEPT ![l][a] = "ingen"]
    /\ slettetFoer' = (slettetFoer \/ ~Utloept(a))
    /\ UNCHANGED <<tid, lever, i_lista, sikret, sjekket, svikt, tapt>>

(* Årskontrollen: Ekorn henter hver kopi fra hvert lager i lista og sjekker *)
(* den mot den signerte årslista. Der det mangler en hel kopi, kopieres det *)
(* fra en hel kopi til et lager som lever, til det er to igjen.             *)
Maks(x, y) == IF x > y THEN x ELSE y
Min2(x) == IF x < 2 THEN x ELSE 2

Hele(a) == {l \in lever \cap i_lista : kopi[l][a] = "hel"}

Aarskontroll ==
    /\ \E ny \in [Aar -> SUBSET Lagre] :
        /\ \A a \in Aar :
            IF a \in sikret /\ ~Utloept(a) /\ Hele(a) # {}
            THEN /\ Hele(a) \subseteq ny[a]
                 /\ ny[a] \subseteq lever \cap i_lista
                 /\ Cardinality(ny[a]) = Maks(Cardinality(Hele(a)), Min2(Cardinality(lever \cap i_lista)))
            ELSE ny[a] = {}
        /\ kopi' = [l \in Lagre |-> [a \in Aar |->
                       IF l \in ny[a] THEN "hel"
                       ELSE IF kopi[l][a] = "endret" THEN "ingen"   \* den endrede kastes
                       ELSE kopi[l][a]]]
        /\ sjekket' = ny
    /\ tapt' = tapt \cup {a \in sikret : ~Utloept(a) /\ Hele(a) = {}}
    /\ svikt' = {}
    /\ UNCHANGED <<tid, lever, i_lista, sikret, slettetFoer>>

\* Et år går. Årskontrollen skal ha gått først.
NyttAar ==
    /\ tid < MaksTid
    /\ svikt = {}
    /\ tid' = tid + 1
    /\ UNCHANGED <<lever, i_lista, kopi, sikret, sjekket, svikt, tapt, slettetFoer>>

Next ==
    \/ \E a \in Aar : Sikre(a)
    \/ \E l \in Lagre : Forsvinn(l) \/ NyttLager(l)
    \/ \E l \in Lagre, a \in Aar, til \in {"ingen", "endret"} : Lyv(l, a, til)
    \/ \E l \in Lagre, a \in Aar : Rydd(l, a)
    \/ Aarskontroll
    \/ NyttAar

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Det Ekorn viser for et år.                                               *)
Vist(a) ==
    IF a \notin sikret THEN "ikke_sikret"
    ELSE IF a \in tapt THEN "tapt"
    ELSE IF Utloept(a) THEN "utloept"
    ELSE IF Cardinality(sjekket[a]) >= 2 THEN "sikret"
    ELSE "for_faa_kopier"

\* Så lenge oppbevaringstiden løper, finnes et sikret år helt på minst ett lager.
Varig == \A a \in sikret : ~Utloept(a) => Hele(a) # {}

\* Ingen år går tapt så lenge høyst MaksSvikt lagre svikter mellom kontrollene.
IngenTapt == tapt = {}

\* «Sikret» betyr at Ekorn har sett to hele kopier, og de er der fortsatt
\* med mindre et lager har sviktet siden: da vet Ekorn det ved neste kontroll.
SikretErSant ==
    \A a \in Aar : Vist(a) = "sikret" =>
        \A l \in sjekket[a] : kopi[l][a] = "hel" \/ l \in svikt

\* Etter årskontrollen er ingen endret kopi igjen i et lager Ekorn kjenner.
IngenEndretEtterKontroll ==
    svikt = {} => \A l \in i_lista, a \in Aar : kopi[l][a] # "endret"

IngenSlettingFoerFristen == ~slettetFoer

\* Motprøver.
KanForsvinne == Cardinality(lever) >= 3
KanSikres == sikret = {}
KanUtloepe == \A a \in sikret : ~Utloept(a)
=============================================================================
