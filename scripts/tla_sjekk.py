#!/usr/bin/env python3
"""TLA-sjekk: kontrollerer et ført regnskapsår mot den formelle modellen i
`tla/Ekorn.tla`, og skriver hovedboken som SAF-T Financial.

    python3 scripts/tla_sjekk.py 2025

Skriptet regner ikke selv. Det gjør tre ting:

  1. Leser `<år>/regnskap.md` (åpningsbalanse, transaksjonslogg, ubetalte
     regninger, avsetning av utbytte og de rapporterte tallene) og gjør
     transaksjonsloggen om til et spor av hendelser.
  2. Lar TLC kjøre sporet gjennom `tla/Spor.tla`. Modellen avgjør om hver
     hendelse er tillatt, fører hovedboken og regner ut skatt, årsresultat og
     balanse. Tallene modellen kommer fram til sammenlignes med regnskap.md.
  3. Skriver hovedboken modellen førte som `<år>/saf-t.xml` (SAF-T Financial,
     Skatteetatens standardformat) og validerer fila mot Skatteetatens XSD.

Exit 0 = alt stemmer. Exit 1 = avvik eller en hendelse modellen ikke tillater.
Exit 2 = sjekken kunne ikke kjøres (mangler Java, tla2tools.jar eller input).

Krever Java og tla2tools.jar (se docs/tla.md). Kun stdlib, bortsett fra:
PyYAML for å lese selskap.yaml, og lxml eller xmllint for XSD-valideringen.
"""

from __future__ import annotations

import argparse
import datetime as dt
import os
import re
import shutil
import subprocess
import sys
import tempfile
from decimal import Decimal, InvalidOperation
from pathlib import Path
from xml.sax.saxutils import escape

ROT = Path(__file__).resolve().parent.parent
TLA_MAPPE = ROT / "tla"
XSD_MAPPE = ROT / "skjema" / "saf-t"
ORE = 100  # modellen regner i øre

# Kontoplanen. Numrene er de samme som i tla/Ekorn.tla. Gruppering er
# (GroupingCategory, GroupingCode) fra Skatteetatens kodeliste for
# næringsspesifikasjonen, som SAF-T 1.30 og nyere krever på hver konto.
KONTOER: dict[int, tuple[str, str, str]] = {
    1070: ("Utsatt skattefordel", "balanseverdiForAnleggsmiddel", "1070"),
    1300: ("Aksjer i datterselskap", "balanseverdiForAnleggsmiddel", "1313"),
    1320: ("Lån til foretak i samme konsern", "balanseverdiForAnleggsmiddel", "1320"),
    1330: ("Investeringer i tilknyttet selskap", "balanseverdiForAnleggsmiddel", "1332"),
    1340: ("Lån til tilknyttet selskap", "balanseverdiForAnleggsmiddel", "1340"),
    1350: ("Andre aksjer", "balanseverdiForAnleggsmiddel", "1350"),
    1390: ("Andre langsiktige fordringer", "balanseverdiForAnleggsmiddel", "1390"),
    1570: ("Andre kortsiktige fordringer", "balanseverdiForOmloepsmiddel", "1570"),
    1575: ("Salgssum til gode", "balanseverdiForOmloepsmiddel", "1570"),
    1579: ("Skatt til gode", "balanseverdiForOmloepsmiddel", "1570"),
    1580: ("Betalt på lån i banken, ikke fordelt på avdrag og renter",
           "balanseverdiForOmloepsmiddel", "1570"),
    1810: ("Markedsbaserte aksjer", "balanseverdiForOmloepsmiddel", "1810"),
    1920: ("Bankinnskudd", "balanseverdiForOmloepsmiddel", "1920"),
    1930: ("Innskudd hos megler", "balanseverdiForOmloepsmiddel", "1920"),
    2000: ("Aksjekapital", "egenkapital", "2000"),
    2020: ("Overkurs", "egenkapital", "2020"),
    2050: ("Annen egenkapital", "egenkapital", "2050"),
    2220: ("Gjeld til kredittinstitusjoner", "langsiktigGjeld", "2220"),
    2250: ("Lån fra aksjonær", "langsiktigGjeld", "2250"),
    2290: ("Andre langsiktige lån", "langsiktigGjeld", "2290"),
    2400: ("Leverandørgjeld", "kortsiktigGjeld", "2400"),
    2500: ("Betalbar skatt", "kortsiktigGjeld", "2500"),
    2800: ("Avsatt utbytte", "kortsiktigGjeld", "2800"),
    2950: ("Påløpte renter", "kortsiktigGjeld", "2950"),
    7790: ("Andre driftskostnader", "annenDriftskostnad", "7700"),
    7791: ("Andre driftskostnader uten fradrag", "annenDriftskostnad", "7700"),
    8000: ("Utbytte fra datterselskap og tilknyttet selskap", "finansinntekt", "8090"),
    8030: ("Renteinntekt fra foretak i samme konsern", "finansinntekt", "8030"),
    8050: ("Renteinntekter", "finansinntekt", "8050"),
    8055: ("Renter på tilbakebetalt skatt, skattefrie", "finansinntekt", "8050"),
    8071: ("Utbytte fra andre aksjer", "finansinntekt", "8090"),
    8078: ("Gevinst ved realisasjon av aksjer", "finansinntekt", "8074"),
    8079: ("Reversering av nedskrivning av finansielle eiendeler", "finansinntekt", "8079"),
    8115: ("Nedskrivning av finansielle eiendeler", "finanskostnad", "8115"),
    8130: ("Rentekostnad til foretak i samme konsern", "finanskostnad", "8130"),
    8150: ("Rentekostnader", "finanskostnad", "8150"),
    8155: ("Rentekostnader på skatt uten fradrag", "finanskostnad", "8150"),
    8178: ("Tap ved realisasjon av aksjer", "finanskostnad", "8174"),
    8300: ("Skattekostnad", "skattekostnad", "8300"),
    8320: ("Endring i utsatt skattefordel", "skattekostnad", "8321"),
    8920: ("Avsatt utbytte (disponering)", "resultatDisponeringForSAF-T", "8800"),
    8960: ("Overført annen egenkapital", "resultatDisponeringForSAF-T", "8800"),
}

AARSSLUTT_TEKST = [
    "Ubetalte regninger per 31.12",
    "Skattekostnad for året",
    "Avsetning av utbytte for året",
    "Overføring av årsresultat til annen egenkapital",
]

# Hendelsene som er en linje i bankeksporten. Resten føres i årsoppgjøret.
BANKHENDELSER = {"innskudd_eier", "nedbetaling_laan", "utbetaling_avsetning", "utbytte_vedtatt",
                 "utbytte_mottatt", "renteinntekt", "debetrente", "driftskostnad",
                 "kostnad_uten_fradrag", "rente_av_skatt", "skatt_for_mye", "skatt_tilbake",
                 "rente_skatt_tilbake", "skatt_fastsatt_hoyere", "skatt_fastsatt_tilbake", "kjop",
                 "salg", "skatt_betalt", "leverandor_betalt", "laan_fra_selskap",
                 "nedbetaling_selskapslaan", "renter_selskapslaan", "til_megler", "fra_megler",
                 "kjop_marked", "salg_marked", "utbytte_marked", "kildeskatt_marked",
                 "rente_megler", "kostnad_megler", "fordring_innbetalt", "laan_gitt",
                 "utlaan_nedbetalt", "renter_utlaan", "salg_delvis_betalt",
                 "salgssum_innbetalt", "kapitalforhoyelse", "overkurs_tilbakebetalt",
                 "banklaan_opptatt", "banklaan_betalt"}
# Lån selskapet har gitt et annet selskap: forholdet til låntakeren slik det står i
# betegnelsene og under «Lån til selskap», kategorien i modellen, linjen i balansen og
# feltet i åpningsbalansen.
UTLAANSSLAG = (
    ("datterselskap", "datter", "lån til foretak i samme konsern", "utlaanDatter"),
    ("tilknyttet selskap", "tilknyttet", "lån til tilknyttet selskap", "utlaanTilknyttet"),
    ("annet selskap", "andre", "andre langsiktige fordringer", "utlaanAndre"),
)
# Hendelsene som er en linje i fila fra megleren, og ikke i bankeksporten.
MEGLERHENDELSER = {"kjop_marked", "salg_marked", "utbytte_marked", "kildeskatt_marked",
                   "rente_megler", "kostnad_megler"}

KOSTPRIS_UT = ("Kostprisen som går ut er større enn det som står på balanselinjen. Er aksjene "
               "som selges skrevet ned, skal nedskrivningen på dem ut ved salget («Gått ut ved "
               "salg» under «Nedskrivning av aksjer»).")
# Hvorfor modellen kan nekte en hendelse (vaktene i tla/Ekorn.tla).
HVORFOR = {
    "kapitalforhoyelse": "En kapitalforhøyelse øker alltid aksjekapitalen: hele innbetalingen "
                         "kan ikke være overkurs.",
    "overkurs_tilbakebetalt": "Tilbakebetalingen har ikke dekning i overkursen i sist godkjente "
                              "balanse (aksjeloven § 8-1): et udekket tap binder like mye av "
                              "overkursen, og overkursen fra en kapitalforhøyelse i året kan "
                              "ikke betales tilbake før året er avsluttet.",
    "nedbetaling_laan": "Nedbetalingen er større enn utestående lån fra aksjonær.",
    "utbetaling_avsetning": "Utbetalingen er større enn utestående avsatt utbytte.",
    "utbytte_vedtatt": "Utbyttet har ikke dekning i opptjent egenkapital i sist godkjente "
                       "balanse (aksjeloven § 8-1), medregnet det som alt er vedtatt i år.",
    "utbytte_vedtatt_ubetalt": "Utbyttet har ikke dekning i opptjent egenkapital i sist godkjente "
                               "balanse (aksjeloven § 8-1), medregnet det som alt er vedtatt i år.",
    "utbytte_mottatt": "Eierandelen er ugyldig: den skal være over 0 og høyst 100 %.",
    "utbytte_til_gode": "Eierandelen er ugyldig: den skal være over 0 og høyst 100 %.",
    "fordring_innbetalt": "Innbetalingen er større enn utbyttet selskapet har til gode.",
    "fordring_motregnet": "Motregningen er større enn utbyttet selskapet har til gode, eller "
                          "større enn lånet fra selskap.",
    "salgssum_motregnet": "Motregningen er større enn salgssummen selskapet har til gode, "
                          "eller større enn lånet fra selskap.",
    "utlaan_nedbetalt": "Nedbetalingen er større enn det selskapet har lånt ut på den linjen "
                        "i balansen.",
    "salg": KOSTPRIS_UT,
    "salg_paa_kreditt": KOSTPRIS_UT,
    "salg_delvis_betalt": KOSTPRIS_UT,
    "nedskrivning_eierpost": "Nedskrivningen er større enn det aksjene står til på "
                             "balanselinjen.",
    "reversering_eierpost": "Det som føres tilbake, er større enn det aksjene på balanselinjen "
                            "er skrevet ned med. Aksjene skrives ikke opp over kostpris "
                            "(regnskapsloven § 5-3).",
    "salgssum_innbetalt": "Innbetalingen er større enn salgssummen selskapet har til gode.",
    "skatt_betalt": "Betalingen er større enn betalbar skatt i balansen.",
    "skatt_for_mye": "Selskapet har betalbar skatt i balansen, og den gjøres opp først.",
    "skatt_tilbake": "Tilbakebetalingen er større enn skatten selskapet har til gode.",
    "skatt_fastsatt_hoyere": "Skatt for fjoråret føres bare som fastsatt høyere når det var "
                             "avsatt skatt ved inngangen til året, den er gjort opp, og "
                             "selskapet ikke har skatt til gode.",
    "skatt_fastsatt_tilbake": "Penger tilbake på fjorårets skatt føres bare når selskapet har "
                              "betalt mer enn den fastsatte skatten, den fastsatte skatten er over "
                              "0, og selskapet ikke har skatt til gode. Kontroller at betalingene "
                              "av skatten er ført, og står før tilbakebetalingen.",
    "skatt_fastsatt_mot_til_gode": "Skatt for fjoråret føres bare som fastsatt høyere uten en "
                                   "betaling når det var avsatt skatt ved inngangen til året, og "
                                   "det som manglet, ikke er mer enn skatten selskapet har til gode.",
    "skatt_fastsatt_lavere": "Skatt for fjoråret føres bare som fastsatt lavere når den "
                             "fastsatte skatten fortsatt er over 0, det som går ut ikke er mer "
                             "enn betalbar skatt i balansen, og selskapet ikke har skatt til gode.",
    "skatt_ikke_krevd": "Skatt for fjoråret går bare ut fordi den ikke kreves inn når det som er "
                        "igjen å betale, er under 100 kr (skattebetalingsforskriften § 10-4-1), "
                        "og da går hele resten ut. Avklar med regnskapsfører.",
    "leverandor_betalt": "Betalingen er større enn leverandørgjelden i balansen.",
    "nedbetaling_selskapslaan": "Nedbetalingen er større enn utestående lån fra selskap.",
    "banklaan_betalt": "Selskapet har ikke noe lån i banken å betale på.",
    "renter_banklaan": "Det som er betalt på lånet i banken utover rentene og gebyrene, er "
                       "avdrag, og avdragene blir større enn lånet. Kontroller tallene mot "
                       "årsoppgaven fra banken.",
    "utsatt_skattefordel": "Utsatt skattefordel 31.12 kan ikke være negativ. Utsatt skatt "
                           "(gjeld) er utenfor det Ekorn kan føre.",
    "renter_paaloept": "De påløpte rentene kan ikke føres slik: uten lån i banken er ingenting "
                       "påløpt, og rentekostnaden for året blir ikke negativ. Kontroller tallet "
                       "mot årsoppgaven fra banken.",
    "fra_megler": "Uttaket er større enn det som står på kontoen hos megleren.",
    "kjop_marked": "Kjøpet er større enn det som står på kontoen hos megleren.",
    "kostnad_megler": "Gebyret er større enn det som står på kontoen hos megleren.",
    "kildeskatt_marked": "Kildeskatten er større enn årets utbytte fra aksjene hos megleren, "
                         "eller større enn det som står på kontoen der. Utbyttet skal stå med "
                         "hele beløpet, før kildeskatten.",
    "salg_marked": "Kostprisen eller nedskrivningen som går ut er større enn det som står "
                   "i balansen, eller resten ville stått over kostpris.",
    "nedskrivning_marked": "Aksjene kan ikke skrives ned til under null.",
    "reversering_marked": "Det kan ikke føres tilbake mer enn det som er skrevet ned.",
    "aarsslutt": "Året kan ikke avsluttes: utdelingen (avsetning eller utbytte vedtatt "
                 "i året) har ikke dekning (aksjeloven § 8-1; utbytte av overkurs fører "
                 "ikke Ekorn), eller netto "
                 "rentekostnader er over 5 millioner kroner, der rentefradraget kan "
                 "avskjæres (skatteloven § 6-41), eller det som er betalt på lånet i banken, "
                 "er ikke fordelt på avdrag og renter («Lån i banken»), eller utsatt "
                 "skattefordel er større enn 22 % av underskuddet til fremføring neste år "
                 "(«Utsatt skattefordel»). Avklar med regnskapsfører.",
}


class Feil(Exception):
    """Sjekken kunne ikke kjøres, eller input kan ikke tolkes."""


# --- Lesing av regnskap.md ---------------------------------------------------

def norm(s: str) -> str:
    return re.sub(r"\s+", " ", s.replace("*", "").strip().lower())


def til_ore(celle: str) -> int | None:
    """Tolker et beløp i en tabellcelle til øre. None hvis cella ikke er et tall."""
    s = celle.replace("*", "").replace("kr", "").replace("−", "-").replace("–", "-")
    s = re.sub(r"[\s\u00a0\u202f]", "", s)
    if s in ("", "-", "...", "…", "—"):
        return None
    if "," in s:
        s = s.replace(".", "").replace(",", ".")
    elif re.fullmatch(r"-?\d{1,3}(\.\d{3})+", s):
        s = s.replace(".", "")
    try:
        d = Decimal(s) * ORE
    except InvalidOperation:
        return None
    if d != d.to_integral_value():
        raise Feil(f"Beløpet {celle!r} har mer enn to desimaler.")
    return int(d)


def les_tabeller(tekst: str) -> dict[str, list[list[str]]]:
    """Returnerer {seksjon: [rad, ...]} der seksjon er nærmeste overskrift."""
    tabeller: dict[str, list[list[str]]] = {}
    seksjon = ""
    for linje in tekst.splitlines():
        m = re.match(r"^#{1,4}\s+(.*)", linje)
        if m:
            seksjon = norm(m.group(1))
            continue
        linje = linje.strip()
        if not linje.startswith("|"):
            continue
        celler = [c.strip() for c in linje.strip("|").split("|")]
        if all(re.fullmatch(r":?-+:?", c) for c in celler if c) and any(celler):
            continue
        tabeller.setdefault(seksjon, []).append(celler)
    return tabeller


def finn_seksjon(tabeller: dict, start: str) -> list[list[str]]:
    for navn, rader in tabeller.items():
        if navn.startswith(start):
            return rader
    return []


def rad(rader: list[list[str]], *prefiks: str) -> list[str] | None:
    """Første rad der etiketten starter med et av prefiksene."""
    for p in prefiks:
        for r in rader:
            if r and norm(r[0]).startswith(p):
                return r
    return None


def tall(rader: list[list[str]], kol: int, *prefiks: str) -> int | None:
    r = rad(rader, *prefiks)
    if r is None or len(r) <= kol:
        return None
    return til_ore(r[kol])


# Radene i balansen for et lån som står under kortsiktig gjeld (som regnskap.rs).
KORTSIKTIGE_LAAN = {"laan_fra_aksjonaer": "lån fra aksjonær (kortsiktig)",
                    "andre_langsiktige_laan": "lån fra selskap (kortsiktig)"}


def balansetall(rader: list[list[str]], kol: int, felt: str, prefiks: str) -> int | None:
    """Tallet for et felt i balansen. Et lån står på én rad under langsiktig gjeld eller en
    annen under kortsiktig, og på begge det året det skifter plass: da er feltet summen."""
    kort = KORTSIKTIGE_LAAN.get(felt)
    if kort is None:
        return tall(rader, kol, prefiks)
    lang = next((til_ore(r[kol]) for r in rader
                 if r and len(r) > kol and norm(r[0]).startswith(prefiks)
                 and not norm(r[0]).startswith(kort)), None)
    paa_kort = tall(rader, kol, kort)
    if lang is None and paa_kort is None:
        return None
    return (lang or 0) + (paa_kort or 0)


def er_kortsiktig(rader: list[list[str]], felt: str) -> bool:
    """Om lånet står under kortsiktig gjeld i år."""
    return bool(tall(rader, 1, KORTSIKTIGE_LAAN[felt]))


RESULTATLINJER = {
    "andre_driftskostnader": "andre driftskostnader",
    "utbytte_fra_datterselskap": "utbytte fra datterselskap",
    "utbytte_fra_andre_aksjer": "utbytte fra andre aksjer",
    "gevinst_ved_realisasjon_av_aksjer": "gevinst ved realisasjon",
    "andre_finansinntekter": "andre finansinntekter",
    "renteinntekt_fra_foretak_i_samme_konsern": "renteinntekt fra foretak i samme konsern",
    "rentekostnader": "rentekostnader",
    "rentekostnad_til_foretak_i_samme_konsern": "rentekostnad til foretak i samme konsern",
    "tap_ved_realisasjon_av_aksjer": "tap ved realisasjon",
    "reversering_av_nedskrivning": "reversering av nedskrivning",
    "nedskrivning_av_finansielle_eiendeler": "nedskrivning av finansielle eiendeler",
    "skattekostnad": "skattekostnad",
    "aarsresultat": "årsresultat",
}
BALANSELINJER = {
    "utsatt_skattefordel": "utsatt skattefordel",
    "aksjer_i_datterselskap": "aksjer i datterselskap",
    "investeringer_i_tilknyttet_selskap": "investeringer i tilknyttet selskap",
    "andre_aksjer": "andre aksjer",
    "laan_til_foretak_i_samme_konsern": "lån til foretak i samme konsern",
    "laan_til_tilknyttet_selskap": "lån til tilknyttet selskap",
    "andre_langsiktige_fordringer": "andre langsiktige fordringer",
    "markedsbaserte_aksjer": "markedsbaserte aksjer",
    "bankinnskudd": "bankinnskudd",
    "innskudd_hos_megler": "innskudd hos megler",
    "kortsiktige_fordringer": "kortsiktige fordringer",
    "sum_eiendeler": "sum eiendeler",
    "aksjekapital": "aksjekapital",
    "overkursfond": "overkursfond",
    "annen_egenkapital": "annen egenkapital",
    "laan_fra_aksjonaer": "lån fra aksjonær",
    "andre_langsiktige_laan": "andre langsiktige lån",
    "gjeld_til_kredittinstitusjoner": "gjeld til kredittinstitusjoner",
    "leverandoergjeld": "leverandørgjeld",
    "betalbar_skatt": "betalbar skatt",
    "avsatt_utbytte": "avsatt utbytte",
    "paaloepte_renter": "påløpte renter",
    "sum_egenkapital_og_gjeld": "sum egenkapital og gjeld",
}
# Linjer som finnes i oppstillingen, men ligger utenfor den låste modellen.
UTENFOR_MODELLEN = [
    ("resultat", "salgsinntekter"), ("resultat", "andre driftsinntekter"),
    ("resultat", "lønnskostnader"), ("resultat", "avskrivninger"),
    ("resultat", "andre finanskostnader"),
    ("balanse", "langsiktige fordringer"),
    ("balanse", "skyldige offentlige avgifter"),
    ("balanse", "annen kortsiktig gjeld"),
]


def les_regnskap(sti: Path) -> dict:
    tekst = sti.read_text(encoding="utf-8")
    m = re.search(r"^#\s+Regnskap\s+(\d{4})\s*,?\s*(.*)$", tekst, re.MULTILINE)
    if not m:
        raise Feil(f"{sti}: fant ikke overskriften «# Regnskap <år>, <selskapsnavn>».")
    tab = les_tabeller(tekst)
    resultat = finn_seksjon(tab, "resultatregnskap")
    balanse = finn_seksjon(tab, "eiendeler") + finn_seksjon(tab, "egenkapital og gjeld")
    if not resultat or not balanse:
        raise Feil(f"{sti}: mangler tabellene for resultatregnskap eller balanse.")
    return {
        "aar": int(m.group(1)),
        "navn": m.group(2).strip(),
        "resultat": resultat,
        "balanse": balanse,
        "skatt": finn_seksjon(tab, "skattemessig"),
        "utbytte": finn_seksjon(tab, "utbytte"),
        "ubetalte": finn_seksjon(tab, "ubetalte regninger"),
        "selskapslaan": finn_seksjon(tab, "lån fra selskap"),
        "banklaan": finn_seksjon(tab, "lån i banken"),
        "skattefordel": finn_seksjon(tab, "utsatt skattefordel"),
        "fordringer": finn_seksjon(tab, "fordringer"),
        "utlaan": finn_seksjon(tab, "lån til selskap"),
        "boers": finn_seksjon(tab, "børsnoterte aksjer"),
        "nedskrivninger": finn_seksjon(tab, "nedskrivning av aksjer"),
        "logg": finn_seksjon(tab, "transaksjonslogg"),
        "laan_kortsiktig": er_kortsiktig(balanse, "laan_fra_aksjonaer"),
        "selskapslaan_kortsiktig": er_kortsiktig(balanse, "andre_langsiktige_laan"),
        # Overskriften sier om långiveren er i samme konsern som selskapet.
        "selskapslaan_konsern": any(norm(n).startswith("lån fra selskap i samme konsern") for n in tab),
    }


def les_selskap(sti: Path) -> dict | None:
    if not sti.exists():
        return None
    try:
        import yaml
    except ImportError:
        raise Feil(f"PyYAML trengs for å lese {sti} (pip install pyyaml).") from None
    return yaml.safe_load(sti.read_text(encoding="utf-8")) or {}


def kapitalendringer(selskap: dict | None) -> list[dict]:
    """Kapitalforhøyelsene i selskap.yaml: datoen de ble registrert, og økningen i
    aksjekapital og overkurs i øre. Appen kontrollerer resten av det som står der."""
    ut = []
    for k in (selskap or {}).get("kapitalendringer") or []:
        if str(k.get("type") or "") == "overkurs_tilbakebetalt":
            continue
        ut.append({"registrert": str(k.get("registrert") or ""),
                   "aksjekapital": int(Decimal(str(k.get("aksjekapital") or 0)) * ORE),
                   "overkurs": int(Decimal(str(k.get("overkurs") or 0)) * ORE)})
    return ut


def tilbakebetalinger(selskap: dict | None) -> list[dict]:
    """Innbetalt overkurs som er betalt tilbake etter selskap.yaml: datoen generalforsamlingen
    vedtok det, og beløpet i øre."""
    return [{"vedtatt": str(k.get("vedtatt") or ""),
             "belop": int(Decimal(str(k.get("belop") or 0)) * ORE)}
            for k in (selskap or {}).get("kapitalendringer") or []
            if str(k.get("type") or "") == "overkurs_tilbakebetalt"]


def dato_no(iso: str) -> str:
    return ".".join(reversed(iso.split("-"))) if re.fullmatch(r"\d{4}-\d{2}-\d{2}", iso) else iso


def kapitalforhoyelse_mot_selskap(r: dict, spor: list[dict], selskap: dict | None) -> list[str]:
    """Det som er ført som kapitalforhøyelse i året, skal være kapitalforhøyelsen selskap.yaml
    har registrert i året: samme aksjekapital og overkurs, betalt før registreringen."""
    if selskap is None:
        return []
    aar = r["aar"]
    foert = [h for h in spor if h["type"] == "kapitalforhoyelse"]
    aksjekapital = sum(h["belop"] - h["overkurs"] for h in foert)
    overkurs = sum(h["overkurs"] for h in foert)
    i_aaret = [k for k in kapitalendringer(selskap) if k["registrert"].startswith(str(aar))]
    if len(i_aaret) > 1:
        raise Feil(f"selskap.yaml har flere kapitalforhøyelser registrert i {aar}. Ekorn fører én "
                   f"kapitalforhøyelse i året. En regnskapsfører må føre {aar}.")
    if not i_aaret:
        if not foert:
            return []
        return [f"Transaksjonsloggen fører en kapitalforhøyelse i {aar} (aksjekapital "
                f"{kr(aksjekapital)}, overkurs {kr(overkurs)}), men selskap.yaml har ingen "
                f"kapitalforhøyelse som er registrert i {aar} (kapitalendringer)."]
    k = i_aaret[0]
    registrert = dato_no(k["registrert"])
    if not foert:
        return [f"selskap.yaml har en kapitalforhøyelse som ble registrert {registrert}, men ingen "
                f"innbetaling i transaksjonsloggen er ført som kapitalforhøyelse i {aar}."]
    avvik = []
    if (k["aksjekapital"], k["overkurs"]) != (aksjekapital, overkurs):
        avvik.append(f"Transaksjonsloggen fører {kr(aksjekapital)} som aksjekapital og "
                     f"{kr(overkurs)} som overkurs ved kapitalforhøyelsen, men selskap.yaml har "
                     f"{kr(k['aksjekapital'])} i aksjekapital og {kr(k['overkurs'])} i overkurs "
                     f"for kapitalforhøyelsen som ble registrert {registrert}.")
    sent = next((h for h in foert if h["dato"] > k["registrert"]), None)
    if sent:
        avvik.append(f"Innbetalingen {dato_no(sent['dato'])} er ført som aksjeinnskudd ved "
                     f"kapitalforhøyelsen, men forhøyelsen ble registrert {registrert}. "
                     "Aksjeinnskuddet skal være betalt før forhøyelsen meldes til "
                     "Foretaksregisteret (aksjeloven § 10-9).")
    return avvik


def tilbakebetaling_mot_selskap(r: dict, spor: list[dict], selskap: dict | None) -> list[str]:
    """Det som er ført som tilbakebetaling av overkurs i året, skal være det
    generalforsamlingen vedtok etter selskap.yaml: samme beløp, betalt etter vedtaket."""
    if selskap is None:
        return []
    aar = r["aar"]
    foert = [h for h in spor if h["type"] == "overkurs_tilbakebetalt"]
    betalt = sum(h["belop"] for h in foert)
    i_aaret = [t for t in tilbakebetalinger(selskap) if t["vedtatt"].startswith(str(aar))]
    if len(i_aaret) > 1:
        raise Feil(f"selskap.yaml har flere tilbakebetalinger av overkurs vedtatt i {aar}. Ekorn "
                   f"fører én i året. En regnskapsfører må føre {aar}.")
    if not i_aaret:
        if not foert:
            return []
        return [f"Transaksjonsloggen fører {kr(betalt)} som tilbakebetaling av innbetalt overkurs "
                f"i {aar}, men selskap.yaml har ingen tilbakebetaling av overkurs som er vedtatt "
                f"i {aar} (kapitalendringer)."]
    t = i_aaret[0]
    vedtatt = dato_no(t["vedtatt"])
    if not foert:
        return [f"selskap.yaml har en tilbakebetaling av overkurs som ble vedtatt {vedtatt}, men "
                "ingen utbetaling i transaksjonsloggen er ført som tilbakebetaling av innbetalt "
                f"overkurs i {aar}."]
    avvik = []
    if t["belop"] != betalt:
        avvik.append(f"Transaksjonsloggen fører {kr(betalt)} som tilbakebetaling av innbetalt "
                     f"overkurs, men generalforsamlingen vedtok {vedtatt} å betale tilbake "
                     f"{kr(t['belop'])} etter selskap.yaml.")
    tidlig = next((h for h in foert if h["dato"] < t["vedtatt"]), None)
    if tidlig:
        avvik.append(f"Utbetalingen {dato_no(tidlig['dato'])} er ført som tilbakebetaling av "
                     f"innbetalt overkurs, men tilbakebetalingen ble vedtatt {vedtatt}. En "
                     "utdeling må være vedtatt av generalforsamlingen før den betales ut "
                     "(aksjeloven § 8-2).")
    return avvik


def er_datter(post: dict) -> bool:
    if isinstance(post.get("datterselskap"), bool):
        return post["datterselskap"]
    andel = post.get("eierandel_prosent")
    if andel is None or float(andel) == 50:
        raise Feil(f"Eierposten {post.get('selskap')!r}: kontroll kan ikke avgjøres. "
                   "Sett datterselskap: true/false i selskap.yaml.")
    return float(andel) > 50


def kategori(post: dict) -> str:
    """Linjen i balansen (Kategorier i tla/Ekorn.tla): datterselskap ved kontroll
    (rskl. § 1-3), tilknyttet selskap ved 20 % eller mer (rskl. § 1-4), ellers andre."""
    if er_datter(post):
        return "datter"
    andel = post.get("eierandel_prosent")
    if andel is None:
        raise Feil(f"Eierposten {post.get('selskap')!r}: tilknyttet selskap eller andre "
                   "aksjer kan ikke avgjøres. Sett eierandel_prosent i selskap.yaml.")
    return "tilknyttet" if float(andel) >= 20 else "andre"


def nedskrivningsrader(r: dict) -> list[dict]:
    """Radene under «Nedskrivning av aksjer», én per selskap: linjen aksjene står på i
    balansen, og det de er skrevet ned med fra kostpris (regnskapsloven § 5-3)."""
    ut = []
    for rd in r["nedskrivninger"]:
        navn = rd[0].replace("*", "").strip() if rd else ""
        if norm(navn) == "sum" or len(rd) < 2 or til_ore(rd[1]) is None:
            continue
        i_parentes = norm(navn)[norm(navn).rfind("("):] if "(" in navn else ""
        slag = ("datter" if "datterselskap" in i_parentes else
                "tilknyttet" if "tilknyttet selskap" in i_parentes else
                "andre" if "andre aksjer" in i_parentes else None)
        if slag is None:
            raise Feil(f"«{navn}» under «Nedskrivning av aksjer» mangler linjen aksjene står "
                       "på. Skriv den slik: Navnet AS (andre aksjer).")
        belop = [til_ore(c) for c in rd[1:6]]
        if len(belop) != 5 or any(b is None for b in belop):
            raise Feil(f"«{navn}» under «Nedskrivning av aksjer» skal ha fem beløp: nedskrevet "
                       "01.01, nedskrevet i året, ført tilbake i året, gått ut ved salg og "
                       "nedskrevet 31.12.")
        inn, ned, tilbake, salg, ved_slutt = belop
        if min(belop) < 0 or inn + ned - tilbake - salg != ved_slutt:
            raise Feil(f"«{navn}» under «Nedskrivning av aksjer» går ikke opp: {kr(inn)} 01.01, "
                       f"pluss {kr(ned)} skrevet ned, minus {kr(tilbake)} ført tilbake og "
                       f"{kr(salg)} gått ut ved salg, er ikke {kr(ved_slutt)}.")
        ut.append({"selskap": navn[:navn.rfind("(")].strip(), "kategori": slag, "inn": inn,
                   "ned": ned, "tilbake": tilbake, "salg": salg})
    return ut


NEDFELT = {"datter": "nedDatter", "tilknyttet": "nedTilknyttet", "andre": "nedAndre"}


def aapningsbalanse(r: dict, selskap: dict | None) -> tuple[dict, list[str]]:
    """Åpningsbalansen 01.01, i øre. Fjorårskolonnen i regnskap.md hvis den har
    tall, ellers aapningsbalanse og eierposter i selskap.yaml."""
    merknader: list[str] = []
    b = r["balanse"]
    fjor = {k: balansetall(b, 2, k, p) for k, p in BALANSELINJER.items()}
    if fjor["bankinnskudd"] is not None and fjor["aksjekapital"] is not None:
        for navn in ("langsiktige fordringer", "skyldige offentlige avgifter",
                     "annen kortsiktig gjeld"):
            if tall(b, 2, navn):
                raise Feil(f"Åpningsbalansen har «{navn}» ulik 0. Det er utenfor modellen.")
        aap = {
            "bank": fjor["bankinnskudd"], "datter": fjor["aksjer_i_datterselskap"] or 0,
            "tilknyttet": fjor["investeringer_i_tilknyttet_selskap"] or 0,
            "andre": fjor["andre_aksjer"] or 0, "aksjekapital": fjor["aksjekapital"],
            "overkurs": fjor["overkursfond"] or 0, "annenEK": fjor["annen_egenkapital"] or 0,
            "laan": fjor["laan_fra_aksjonaer"] or 0,
            "andreLaan": fjor["andre_langsiktige_laan"] or 0, "lev": fjor["leverandoergjeld"] or 0,
            "banklaan": fjor["gjeld_til_kredittinstitusjoner"] or 0,
            "paalopt": fjor["paaloepte_renter"] or 0,
            "skattefordel": fjor["utsatt_skattefordel"] or 0,
            "skatt": fjor["betalbar_skatt"] or 0, "avsatt": fjor["avsatt_utbytte"] or 0,
            # Kostpris og nedskrivning 01.01 står under «Børsnoterte aksjer».
            "marked": tall(r["boers"], 1, "kostpris 01.01") or 0,
            "markedNed": tall(r["boers"], 1, "nedskrevet 01.01") or 0,
            "megler": fjor["innskudd_hos_megler"] or 0,
            # Utbytte til gode og salgssum til gode står på samme linje i balansen.
            # Delingen står under «Fordringer».
            "salgssum": tall(r["fordringer"], 1, "salgssum til gode 01.01") or 0,
            "fordring": fjor["kortsiktige_fordringer"] or 0,
            "utlaanDatter": fjor["laan_til_foretak_i_samme_konsern"] or 0,
            "utlaanTilknyttet": fjor["laan_til_tilknyttet_selskap"] or 0,
            "utlaanAndre": fjor["andre_langsiktige_fordringer"] or 0,
        }
        # Linjene for aksjer viser kostprisen minus nedskrivningen. Nedskrivningen 01.01 står
        # under «Nedskrivning av aksjer», og kostprisen er summen av de to.
        for k, felt in NEDFELT.items():
            aap[felt] = sum(rd["inn"] for rd in nedskrivningsrader(r) if rd["kategori"] == k)
            aap[k] += aap[felt]
        if aap["salgssum"] < 0 or aap["salgssum"] > aap["fordring"]:
            raise Feil(f"«Salgssum til gode 01.01» under Fordringer er "
                       f"{aap['salgssum'] / ORE:g} kr, men «Kortsiktige fordringer» i "
                       f"åpningsbalansen er {aap['fordring'] / ORE:g} kr.")
        aap["fordring"] -= aap["salgssum"]
    else:
        if not selskap:
            raise Feil("regnskap.md har ingen fjorårstall i balansen, og selskap.yaml "
                       "finnes ikke. Åpningsbalansen kan ikke fastslås.")
        a = selskap.get("aapningsbalanse") or {}
        kr = lambda v: int(Decimal(str(v or 0)) * ORE)  # noqa: E731
        poster = selskap.get("eierposter") or []
        # I det første året står nedskrivningen 01.01 på eierposten i selskap.yaml.
        i_selskap: dict[str, int] = {}
        for p in poster:
            i_selskap[norm(str(p.get("selskap") or ""))] = (
                i_selskap.get(norm(str(p.get("selskap") or "")), 0) + kr(p.get("nedskrevet")))
        i_regnskapet: dict[str, int] = {}
        for rd in nedskrivningsrader(r):
            i_regnskapet[norm(rd["selskap"])] = i_regnskapet.get(norm(rd["selskap"]), 0) + rd["inn"]
        for navn in sorted(set(i_selskap) | set(i_regnskapet)):
            if i_selskap.get(navn, 0) != i_regnskapet.get(navn, 0):
                raise Feil(f"Aksjene i {navn} var skrevet ned med "
                           f"{i_regnskapet.get(navn, 0) / ORE:g} kr 01.01 etter «Nedskrivning av "
                           f"aksjer», men eierposten i selskap.yaml sier "
                           f"{i_selskap.get(navn, 0) / ORE:g} kr («nedskrevet»). Det første året "
                           "i Ekorn starter fra selskap.yaml.")
        merknader.append("Åpningsbalansen er hentet fra selskap.yaml (ingen fjorårstall "
                         "i regnskap.md).")
        betalt_foer = [t for t in tilbakebetalinger(selskap) if t["vedtatt"][:4] < str(r["aar"])]
        if betalt_foer:
            raise Feil("selskap.yaml har en tilbakebetaling av overkurs som ble vedtatt "
                       f"{dato_no(betalt_foer[0]['vedtatt'])}, før {r['aar']}, som er det første "
                       "året du fører i Ekorn. Åpningsbalansen har den alt med. Skriv "
                       "overkursfond og innbetalt_overkurs slik de var ved inngangen til "
                       f"{r['aar']}, og ta tilbakebetalingen ut av kapitalendringer.")
        tidligere = [k for k in kapitalendringer(selskap) if k["registrert"][:4] < str(r["aar"])]
        if tidligere:
            raise Feil("selskap.yaml har en kapitalforhøyelse som ble registrert "
                       f"{dato_no(tidligere[0]['registrert'])}, før {r['aar']}, som er det første "
                       "året du fører i Ekorn. Åpningsbalansen har den alt med. Skriv "
                       "aksjekapitalen og aksjene øverst i fila slik de var ved inngangen til "
                       f"{r['aar']}, og ta forhøyelsen ut av kapitalendringer.")
        aap = {
            "bank": kr(a.get("bankinnskudd")),
            **{k: sum(kr(p.get("kostpris")) for p in poster if kategori(p) == k)
               for k in ("datter", "tilknyttet", "andre")},
            "aksjekapital": kr((selskap.get("selskap") or {}).get("aksjekapital")),
            "overkurs": kr(a.get("overkursfond")), "annenEK": kr(a.get("annen_egenkapital")),
            "laan": kr(a.get("laan_fra_aksjonaer")), "andreLaan": kr(a.get("andre_langsiktige_laan")),
            "banklaan": kr(a.get("gjeld_til_kredittinstitusjoner")),
            "paalopt": kr(a.get("paaloepte_renter")),
            "skattefordel": kr(a.get("utsatt_skattefordel")),
            "lev": kr(a.get("leverandoergjeld")),
            "skatt": kr(a.get("betalbar_skatt")), "avsatt": kr(a.get("avsatt_utbytte")),
            "marked": sum(kr(p.get("kostpris")) for p in selskap.get("boersnoterte_aksjer") or []),
            "markedNed": sum(kr(p.get("nedskrevet")) for p in selskap.get("boersnoterte_aksjer") or []),
            "megler": kr(a.get("innskudd_hos_megler")),
            "fordring": kr(a.get("utbytte_til_gode")),
            "salgssum": kr(a.get("salgssum_til_gode")),
            "utlaanDatter": kr(a.get("laan_til_foretak_i_samme_konsern")),
            "utlaanTilknyttet": kr(a.get("laan_til_tilknyttet_selskap")),
            "utlaanAndre": kr(a.get("andre_langsiktige_fordringer")),
            **{NEDFELT[k]: sum(kr(p.get("nedskrevet")) for p in poster if kategori(p) == k)
               for k in ("datter", "tilknyttet", "andre")},
        }
        # Et regnskap uten linjen for tilknyttet selskap har slike eierposter under andre aksjer.
        if tall(b, 1, BALANSELINJER["investeringer_i_tilknyttet_selskap"]) is None:
            aap["andre"] += aap.pop("tilknyttet")
            aap["tilknyttet"] = 0
            aap["nedAndre"] += aap.pop("nedTilknyttet")
            aap["nedTilknyttet"] = 0
    fremfoert = tall(r["skatt"], 1, "fremførbart underskudd 01.01")
    if fremfoert is None:
        merknader.append("Fant ikke «Fremførbart underskudd 01.01» under Skattemessig. "
                         "Regner med 0.")
        fremfoert = 0
    aap["fremfoert"] = fremfoert
    # Ekorn fører bare utsatt skattefordel av underskudd til fremføring: høyst 22 % av det,
    # rundet opp til hele kroner (som spor.rs).
    tak = (22 * fremfoert + 9_999) // 10_000 * 100
    if aap["skattefordel"] > tak:
        raise Feil(f"Utsatt skattefordel 01.01 er {aap['skattefordel'] / ORE:g} kr, men 22 % av "
                   f"underskuddet til fremføring ({fremfoert / ORE:g} kr) er {tak / ORE:g} kr. "
                   "Ekorn fører bare utsatt skattefordel av underskudd til fremføring. Kommer "
                   "den av andre forskjeller mellom regnskapet og skatten, er det utenfor det "
                   "Ekorn kan føre.")
    return aap, merknader


# --- Fra transaksjonslogg til hendelser --------------------------------------

def finn_andel(klass: str, beskrivelse: str, selskap: dict | None) -> int:
    """Eierandelen for et mottatt utbytte, i hundredels prosent."""
    m = re.search(r"(\d+(?:[.,]\d+)?)\s*%", klass)
    if m:
        return int(Decimal(m.group(1).replace(",", ".")) * 100)
    treff = [p for p in (selskap or {}).get("eierposter") or []
             if p.get("selskap") and norm(str(p["selskap"])) in norm(beskrivelse)]
    if len(treff) == 1 and treff[0].get("eierandel_prosent") is not None:
        return int(Decimal(str(treff[0]["eierandel_prosent"])) * 100)
    raise Feil(f"Utbyttet «{beskrivelse}» kan ikke knyttes til en eierandel. Skriv "
               "eierandelen i «Klassifisert som», f.eks. «Utbytte fra datterselskap (25 %)».")


def klassifiser(belop: int, klass: str, beskrivelse: str, selskap: dict | None) -> dict:
    """Gjør én rad i transaksjonsloggen om til en hendelse i modellen."""
    k = norm(klass)
    inn = belop > 0
    b = abs(belop)

    def krev(retning_inn: bool, typ: str) -> dict:
        if inn != retning_inn:
            raise Feil(f"«{beskrivelse}» er klassifisert som «{klass}», men beløpet går "
                       f"{'inn' if inn else 'ut'}.")
        return {"type": typ, "belop": b}

    # Kontoen hos megleren. Betegnelsene er de veiviseren skriver, og kjennes igjen på starten.
    for start, retning_inn, typ in MEGLERBETEGNELSER:
        if k.startswith(start):
            return krev(retning_inn, typ)
    if k.startswith("salg av børsnoterte aksjer"):
        funnet = [re.search(ord_ + r"\s*:?\s*([\d\s\u00a0.,]*\d)", klass, re.IGNORECASE)
                  for ord_ in ("kostpris", "nedskrevet")]
        kost, nedskrevet = (til_ore(m.group(1)) if m else None for m in funnet)
        if not kost or nedskrevet is None:
            raise Feil(f"Salget «{beskrivelse}» mangler kostpris eller nedskrivning. Skriv dem i "
                       "«Klassifisert som», f.eks. «Salg av børsnoterte aksjer (kostpris 50000, "
                       "nedskrevet 0)».")
        return {**krev(True, "salg_marked"), "kost": kost, "nedskrevet": nedskrevet}
    if "utbytte" in k and "vedtatt i" in k:
        return krev(False, "utbytte_vedtatt")
    if "avsatt utbytte" in k:
        return krev(False, "utbetaling_avsetning")
    # Lån selskapet har gitt et annet selskap: forholdet til låntakeren står i betegnelsen.
    for slag, kat, _, _ in UTLAANSSLAG:
        if f"lån til {slag}" in k:
            if k.startswith("renter på lån til"):
                return {**krev(True, "renter_utlaan"), "kategori": kat}
            return {"type": "utlaan_nedbetalt" if inn else "laan_gitt", "belop": b,
                    "kategori": kat}
    if "renter på lån fra selskap" in k:
        return {**krev(False, "renter_selskapslaan"), "konsern": "samme konsern" in k}
    # Lånet i banken: penger inn er et nytt lån, og penger ut er en betaling på lånet, med
    # avdrag, renter og gebyrer i samme beløp. Fordelingen står under «Lån i banken».
    if "lån i banken" in k:
        return {"type": "banklaan_opptatt" if inn else "banklaan_betalt", "belop": b}
    if "lån fra selskap" in k:
        return {"type": "laan_fra_selskap" if inn else "nedbetaling_selskapslaan", "belop": b}
    if "lån fra aksjonær" in k:
        return {"type": "innskudd_eier" if inn else "nedbetaling_laan", "belop": b}
    if "tilbakebetaling av innbetalt overkurs" in k:
        return krev(False, "overkurs_tilbakebetalt")
    # Aksjeinnskudd ved en kapitalforhøyelse: delingen mellom aksjekapital og overkurs står i
    # betegnelsen, og skal gå opp med beløpet.
    if k.startswith("kapitalforhøyelse"):
        funnet = [re.search(ord_ + r"\s*:?\s*([\d\s\u00a0.,]*\d)", klass, re.IGNORECASE)
                  for ord_ in ("aksjekapital", "overkurs")]
        aksjekapital, overkurs = (til_ore(m.group(1)) if m else None for m in funnet)
        if aksjekapital is None or overkurs is None:
            raise Feil(f"Kapitalforhøyelsen «{beskrivelse}» mangler aksjekapital eller overkurs. "
                       "Skriv dem i «Klassifisert som», f.eks. «Kapitalforhøyelse (aksjekapital "
                       "20000, overkurs 80000)».")
        if aksjekapital + overkurs != b:
            raise Feil(f"Kapitalforhøyelsen «{beskrivelse}» er på {b / ORE:g} kr, men aksjekapital "
                       f"{aksjekapital / ORE:g} kr og overkurs {overkurs / ORE:g} kr er til sammen "
                       f"{(aksjekapital + overkurs) / ORE:g} kr.")
        return {**krev(True, "kapitalforhoyelse"), "overkurs": overkurs}
    # Salgssum selskapet hadde til gode er oppgjør for et salg som alt er ført.
    if "salgssum selskapet hadde til gode" in k:
        return krev(True, "salgssum_innbetalt")
    if "hadde til gode" in k:
        return krev(True, "fordring_innbetalt")
    if "utbytte fra" in k:
        h = krev(True, "utbytte_mottatt")
        h["andel"] = finn_andel(klass, beskrivelse, selskap)
        linje_datter = "datterselskap" in k
        if linje_datter != (h["andel"] >= 2000):
            raise Feil(f"«{beskrivelse}»: eierandel {h['andel'] / 100:g} % hører hjemme på "
                       f"linjen «Utbytte fra {'datterselskap' if h['andel'] >= 2000 else 'andre aksjer'}», "
                       f"men er klassifisert som «{klass}».")
        return h
    if "leverandørgjeld" in k:
        return krev(False, "leverandor_betalt")
    if "betalbar skatt" in k:
        return krev(False, "skatt_betalt")
    # Fjorårets skatt fastsatt annerledes enn avsatt: det som manglet og er betalt, og det
    # som var betalt for mye og er kommet tilbake.
    if "fastsatt høyere" in k:
        return krev(False, "skatt_fastsatt_hoyere")
    if "fastsatt lavere" in k:
        return krev(True, "skatt_fastsatt_tilbake")
    if "renter på tilbakebetalt skatt" in k:
        return krev(True, "rente_skatt_tilbake")
    if "skatt til gode" in k:
        return {"type": "skatt_tilbake" if inn else "skatt_for_mye", "belop": b}
    if "renter på skatt" in k:
        return krev(False, "rente_av_skatt")
    if "eierpost" in k or "aksjer" in k:
        slag = "datter" if "datter" in k else "tilknyttet" if "tilknyttet" in k else "andre"
        if not inn:
            return {"type": "kjop", "belop": b, "kategori": slag}
        m = re.search(r"kostpris\s*:?\s*(-?[\d\s\u00a0.,]*\d)", klass, re.IGNORECASE)
        kost = til_ore(m.group(1)) if m else None
        # En del av salgssummen kan stå til gode: «til gode 20000» etter kostprisen.
        if "til gode" in k:
            m = re.search(r"til gode\s*:?\s*(-?[\d\s\u00a0.,]*\d)", klass, re.IGNORECASE)
            til_gode = til_ore(m.group(1)) if m else None
            if not kost or not til_gode:
                raise Feil(f"Salget «{beskrivelse}» mangler kostpris eller det som står til "
                           "gode. Skriv dem i «Klassifisert som», f.eks. «Salg av eierpost "
                           "(andre aksjer, kostpris 50000, til gode 20000)».")
            return {"type": "salg_delvis_betalt", "belop": b, "tilGode": til_gode,
                    "kost": kost, "kategori": slag}
        if not kost:
            raise Feil(f"Salget «{beskrivelse}» mangler kostpris. Skriv den i «Klassifisert "
                       "som», f.eks. «Salg av eierpost (andre aksjer, kostpris 50000)».")
        return {"type": "salg", "belop": b, "kost": kost, "kategori": slag}
    if "finansinntekt" in k or "renteinntekt" in k:
        return krev(True, "renteinntekt")
    if "rentekostnad" in k:
        return krev(False, "debetrente")
    if "driftskostnad" in k and "uten fradrag" in k:
        return krev(False, "kostnad_uten_fradrag")
    if "driftskostnad" in k:
        return krev(False, "driftskostnad")
    raise Feil(f"«{beskrivelse}»: kjenner ikke klassifiseringen «{klass}». Bruk "
               "betegnelsene i bokforing-skillen under «Transaksjonslogg».")


# Betegnelsene for kontoen hos megleren: (starten av betegnelsen, om beløpet går inn, hendelsen).
MEGLERBETEGNELSER = [
    ("overføring til konto hos megler", False, "til_megler"),
    ("overføring fra konto hos megler", True, "fra_megler"),
    ("kjøp av børsnoterte aksjer", False, "kjop_marked"),
    ("utbytte fra børsnoterte aksjer", True, "utbytte_marked"),
    ("kildeskatt på utbytte fra utlandet", False, "kildeskatt_marked"),
    ("renter på konto hos megler", True, "rente_megler"),
    ("gebyr hos megler", False, "kostnad_megler"),
]

# Raden under «Utbytte» for utbytte vedtatt i året som ikke er betalt.
VEDTATT_UBETALT = "utbytte vedtatt i året, ikke betalt per 31.12"


def bygg_spor(r: dict, selskap: dict | None) -> list[dict]:
    aar = r["aar"]
    hendelser: list[dict] = []
    for rd in r["logg"]:
        if len(rd) < 4 or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", rd[0].strip()):
            continue  # tabellhodet, eller en rad som ikke er en transaksjon
        dato, beskrivelse, belop_s, klass = rd[0].strip(), rd[1], rd[2], rd[3]
        if not dato.startswith(str(aar)):
            raise Feil(f"Transaksjonen «{beskrivelse}» ({dato}) ligger utenfor {aar}.")
        dt.date.fromisoformat(dato)
        belop = til_ore(belop_s)
        if not belop:
            raise Feil(f"Transaksjonen «{beskrivelse}» ({dato}) har ikke et gyldig beløp.")
        h = klassifiser(belop, klass, beskrivelse, selskap)
        h["dato"], h["beskrivelse"] = dato, beskrivelse
        h["bilag"] = rd[4].strip() if len(rd) > 4 else ""
        hendelser.append(h)
    hendelser.sort(key=lambda h: h["dato"])  # stabil: beholder rekkefølgen innen dagen
    # Dokumentasjonshenvisning (bokføringsforskriften § 3-1): bilaget brukeren har oppgitt,
    # ellers linjen transaksjonen kommer fra. Banken og megleren nummereres hver for seg.
    nr = {"Bankeksport": 0, "Megler": 0}
    for h in hendelser:
        kilde = "Megler" if h["type"] in MEGLERHENDELSER else "Bankeksport"
        nr[kilde] += 1
        h["bilag"] = h["bilag"] or f"{kilde} {aar} nr. {nr[kilde]}"

    # Verdsettingen 31.12 er ikke en linje på en konto. Den står under «Børsnoterte aksjer».
    for rad_, typ, beskrivelse in (
            ("reversering 31.12", "reversering_marked",
             "Reversering av nedskrivning av børsnoterte aksjer"),
            ("nedskrivning 31.12", "nedskrivning_marked",
             "Nedskrivning av børsnoterte aksjer til markedsverdi")):
        verdsatt = tall(r["boers"], 1, rad_)
        if verdsatt:
            hendelser.append({"type": typ, "belop": verdsatt, "dato": f"{aar}-12-31",
                              "beskrivelse": beskrivelse,
                              "bilag": f"Oppgaven fra megleren over beholdningen 31.12.{aar}"})

    # Fjorårets skatt fastsatt annerledes enn avsatt er ikke alltid en banklinje. Raden under
    # «Skattemessig» har hele endringen. Det av den som ikke står i transaksjonsloggen, går ut
    # av betalbar skatt når skatten ble fastsatt lavere, og ut av skatt til gode når den ble
    # fastsatt høyere.
    endring = skatt_fastsatt(r)
    if endring is not None:
        i_loggen = sum(h["belop"] if h["type"] == "skatt_fastsatt_hoyere" else -h["belop"]
                       for h in hendelser
                       if h["type"] in ("skatt_fastsatt_hoyere", "skatt_fastsatt_tilbake"))
        if endring - i_loggen > 0:
            # Veiviseren fører det samme dag som betalingen eller tilbakebetalingen det hører
            # til, rett foran den: resten av året møter da samme balanse. Det er den første
            # betalingen som er ført som fastsatt høyere, eller den første tilbakebetalingen
            # som er mindre enn det selskapet har til gode. Ellers 31.12.
            foran, til_gode = None, 0
            for i, h in enumerate(hendelser):
                if h["type"] == "skatt_fastsatt_hoyere" or (h["type"] == "skatt_tilbake" and h["belop"] < til_gode):
                    foran = i
                    break
                if h["type"] == "skatt_for_mye":
                    til_gode += h["belop"]
                elif h["type"] == "skatt_tilbake":
                    til_gode -= h["belop"]
            plass = len(hendelser) if foran is None else foran
            dato = f"{aar}-12-31" if foran is None else hendelser[foran]["dato"]
            hendelser.insert(plass, {"type": "skatt_fastsatt_mot_til_gode", "belop": endring - i_loggen,
                              "dato": dato,
                              "beskrivelse": f"Skatt for {aar - 1} mer enn avsatt, mot skatt til gode",
                              "bilag": f"Skatteoppgjøret for {aar - 1}"})
        if i_loggen - endring > 0:
            # Kom det også penger tilbake, går resten ut samme dag, rett etter innbetalingen:
            # betalinger senere i året møter da en balanse uten betalbar skatt. Ellers 31.12.
            tilbake = [i for i, h in enumerate(hendelser) if h["type"] == "skatt_fastsatt_tilbake"]
            plass = tilbake[-1] + 1 if tilbake else len(hendelser)
            dato = hendelser[tilbake[-1]]["dato"] if tilbake else f"{aar}-12-31"
            hendelser.insert(plass, {"type": "skatt_fastsatt_lavere", "belop": i_loggen - endring,
                              "dato": dato,
                              "beskrivelse": f"Skatt for {aar - 1} fastsatt lavere enn avsatt",
                              "bilag": f"Skatteoppgjøret for {aar - 1}"})
    # Fjorårets skatt som ikke kreves inn, er ikke en banklinje. Den står under «Skattemessig»,
    # og går ut til slutt: grensen på 100 kr gjelder det som da er igjen å betale.
    ikke_krevd = skatt_ikke_krevd(r)
    if ikke_krevd:
        hendelser.append({"type": "skatt_ikke_krevd", "belop": ikke_krevd,
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Betalbar skatt for {aar - 1} som ikke kreves inn",
                          "bilag": f"Skatteoppgjøret for {aar - 1}"})
    # Renter långiveren har lagt til lånet, er ikke en banklinje. De står under «Lån fra selskap».
    renter = tall(r["selskapslaan"], 1, "renter lagt til lånet")
    if renter:
        hendelser.append({"type": "renter_lagt_til_laan", "belop": renter,
                          "konsern": bool(r.get("selskapslaan_konsern")),
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Renter for {aar} lagt til lånet fra selskap",
                          "bilag": f"Renteoppgaven fra långiveren for {aar}"})
    # Rentene og gebyrene banken har belastet lånet, og de påløpte rentene 31.12, er ikke
    # banklinjer. De står under «Lån i banken», og årsoppgaven fra banken er bilaget.
    betalt_paa_laanet = any(h["type"] == "banklaan_betalt" for h in hendelser)
    belastet = tall(r["banklaan"], 1, "renter og gebyrer belastet lånet")
    if belastet is not None and (belastet != 0 or betalt_paa_laanet):
        hendelser.append({"type": "renter_banklaan", "belop": belastet,
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Renter og gebyrer på lånet i banken for {aar}",
                          "bilag": f"Årsoppgaven fra banken for {aar}"})
    paalopt = tall(r["banklaan"], 1, "påløpte renter 31.12")
    if paalopt is not None and paalopt != (tall(r["banklaan"], 1, "påløpte renter 01.01") or 0):
        hendelser.append({"type": "renter_paaloept", "belop": paalopt,
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Påløpte renter på lånet i banken 31.12.{aar}",
                          "bilag": f"Årsoppgaven fra banken for {aar}"})
    # Utsatt skattefordel er ikke en banklinje. Det den står med 31.12, står under «Utsatt
    # skattefordel», og endringen fra 01.01 er skattekostnad.
    fordel = tall(r["skattefordel"], 1, "utsatt skattefordel 31.12")
    if fordel is not None and fordel != (tall(r["skattefordel"], 1, "utsatt skattefordel 01.01") or 0):
        hendelser.append({"type": "utsatt_skattefordel", "belop": fordel,
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Utsatt skattefordel 31.12.{aar}",
                          "bilag": f"Beregningen under «Utsatt skattefordel» i regnskapet for {aar}"})
    # Renter som er lagt til et lån selskapet har gitt, er ikke en banklinje. De står under
    # «Lån til selskap», én rad per forhold til låntakeren.
    for slag, kat, _, _ in UTLAANSSLAG:
        lagt_til = tall(r["utlaan"], 1, f"renter lagt til lånet til {slag}")
        if lagt_til:
            hendelser.append({"type": "renter_lagt_til_utlaan", "belop": lagt_til,
                              "kategori": kat, "dato": f"{aar}-12-31",
                              "beskrivelse": f"Renter for {aar} lagt til lånet til {slag}",
                              "bilag": f"Låneavtalen og renteberegningen for {aar}"})
    # Utbytte en eierpost har vedtatt og ikke betalt, er ikke en banklinje. Det står under
    # «Fordringer», én rad per eierpost, med eierandelen.
    for rd in r["fordringer"]:
        if not rd or not norm(rd[0]).startswith(TIL_GODE_RAD):
            continue
        til_gode = til_ore(rd[1]) if len(rd) > 1 else None
        if not til_gode:
            continue
        m = re.search(r"eierandel\s+(\d+(?:[.,]\d+)?)\s*%", rd[0])
        if not m:
            raise Feil(f"«{rd[0]}» under Fordringer mangler eierandelen. "
                       "Skriv den slik: (eierandel 25 %).")
        hendelser.append({"type": "utbytte_til_gode", "belop": til_gode,
                          "andel": int(Decimal(m.group(1).replace(",", ".")) * 100),
                          "dato": f"{aar}-12-31", "beskrivelse": rd[0],
                          "bilag": "Protokollen fra generalforsamlingen i selskapet som "
                                   "vedtok utbyttet"})
    # Aksjer som er solgt uten at noe av salgssummen er betalt, er ikke en banklinje. Salget
    # står under «Fordringer», med slaget eierpost og kostprisen.
    for rd in r["fordringer"]:
        if not rd or not norm(rd[0]).startswith(SOLGT_RAD):
            continue
        salgssum = til_ore(rd[1]) if len(rd) > 1 else None
        if not salgssum:
            continue
        i_parentes = norm(rd[0])[norm(rd[0]).rfind("("):] if "(" in rd[0] else ""
        m = re.search(r"kostpris\s*:?\s*([\d\s\u00a0.,]*\d)", i_parentes)
        kost = til_ore(m.group(1)) if m else None
        if not kost:
            raise Feil(f"«{rd[0]}» under Fordringer mangler kostprisen. "
                       "Skriv den slik: (andre aksjer, kostpris 50000).")
        slag = ("datter" if "datter" in i_parentes else
                "tilknyttet" if "tilknyttet" in i_parentes else "andre")
        hendelser.append({"type": "salg_paa_kreditt", "belop": salgssum, "kost": kost,
                          "kategori": slag, "dato": f"{aar}-12-31", "beskrivelse": rd[0],
                          "bilag": "Avtalen om salget av aksjene"})
    # Det som er gjort opp mot lånet fra selskap ved motregning, er ikke en banklinje. Det står
    # under «Lån fra selskap», og kommer etter det som er blitt til gode i året.
    for rad_, typ, hva in ((MOTREGNET_RADER[0], "fordring_motregnet", "Utbytte"),
                           (MOTREGNET_RADER[1], "salgssum_motregnet", "Salgssum")):
        motregnet = abs(tall(r["selskapslaan"], 1, rad_) or 0)
        if motregnet:
            hendelser.append({"type": typ, "belop": motregnet, "dato": f"{aar}-12-31",
                              "beskrivelse": f"{hva} til gode gjort opp mot lånet fra selskap",
                              "bilag": "Avtalen om motregningen"})
    # Aksjer som er skrevet ned, eller der nedskrivningen er ført tilbake, er ikke en banklinje.
    # Det står under «Nedskrivning av aksjer», én rad per selskap.
    for rd in nedskrivningsrader(r):
        # Nedskrivningen på aksjer som er solgt, går ut rett før salget: da regnes gevinsten
        # eller tapet mot kostprisen. Helst salget som navngir selskapet, ellers det første
        # fra linjen.
        if rd["salg"]:
            salg = [i for i, h in enumerate(hendelser)
                    if h["type"] in ("salg", "salg_paa_kreditt", "salg_delvis_betalt")
                    and h["kategori"] == rd["kategori"]]
            if not salg:
                raise Feil(f"«{rd['selskap']}» under «Nedskrivning av aksjer» har {kr(rd['salg'])} "
                           "som er gått ut ved salg, men regnskapet har ikke noe salg av aksjer "
                           "fra den linjen i året.")
            i = next((i for i in salg if norm(rd["selskap"]) in norm(hendelser[i]["beskrivelse"])),
                     salg[0])
            hendelser.insert(i, {"type": "reversering_eierpost", "belop": rd["salg"],
                                 "kategori": rd["kategori"], "dato": hendelser[i]["dato"],
                                 "bilag": hendelser[i]["bilag"],
                                 "beskrivelse": "Nedskrivningen på de solgte aksjene i "
                                                f"{rd['selskap']} ført tilbake"})
        felles = {"kategori": rd["kategori"], "dato": f"{aar}-12-31",
                  "bilag": "Grunnlaget for vurderingen av verdien av aksjene 31.12"}
        if rd["tilbake"]:
            hendelser.append({"type": "reversering_eierpost", "belop": rd["tilbake"], **felles,
                              "beskrivelse": f"Nedskrivningen av aksjene i {rd['selskap']} "
                                             "ført tilbake"})
        if rd["ned"]:
            hendelser.append({"type": "nedskrivning_eierpost", "belop": rd["ned"], **felles,
                              "beskrivelse": f"Aksjene i {rd['selskap']} skrevet ned til "
                                             "virkelig verdi"})
    # Utbytte vedtatt i året som ikke er betalt, er ikke en banklinje. Det står under «Utbytte».
    utbytte = tall(r["utbytte"], 1, VEDTATT_UBETALT)
    if utbytte:
        hendelser.append({"type": "utbytte_vedtatt_ubetalt", "belop": utbytte,
                          "dato": f"{aar}-12-31",
                          "beskrivelse": f"Utbytte vedtatt i {aar}, ikke betalt per 31.12",
                          "bilag": "Protokollen fra generalforsamlingen som vedtok utbyttet"})
    ubetalt = tall(r["ubetalte"], 1, "ubetalte regninger per 31.12") or 0
    avsetning = tall(r["utbytte"], 1, "avsatt for året") or 0
    hendelser.append({"type": "aarsslutt", "ubetalt": ubetalt, "avsetning": avsetning,
                      "dato": f"{aar}-12-31", "beskrivelse": "Årsavslutning",
                      "bilag": f"Årsoppgjør {aar}"})
    return hendelser


# Radene under «Fordringer» for utbytte en eierpost har vedtatt i året og ikke betalt.
TIL_GODE_RAD = "vedtatt og ikke betalt 31.12"
# Raden under «Fordringer» for aksjer solgt i året uten at noe av salgssummen er betalt.
SOLGT_RAD = "solgt og ikke betalt 31.12"
# Radene under «Lån fra selskap» for det som er gjort opp mot utbytte og mot salgssum
# selskapet hadde til gode hos långiveren (motregning).
MOTREGNET_RADER = ("motregnet mot utbytte til gode", "motregnet mot salgssum til gode")


def skatt_fastsatt(r: dict) -> int | None:
    """Raden under «Skattemessig» for fjorårets skatt som er fastsatt til et annet beløp enn
    det som var avsatt. Positiv når den ble fastsatt høyere."""
    return tall(r["skatt"], 1, "for lite (+) / for mye (−) avsatt skatt")


def skatt_ikke_krevd(r: dict) -> int | None:
    """Raden under «Skattemessig» for fjorårets skatt som ikke kreves inn, som et positivt
    beløp. Raden står med minus, fordi den trekkes fra skattekostnaden."""
    v = tall(r["skatt"], 1, "avsatt skatt for")
    return None if v is None else abs(v)


def kildeskatt(r: dict) -> int | None:
    """Raden under «Skattemessig» for kildeskatt trukket i utlandet på årets utbytte."""
    return tall(r["skatt"], 1, "kildeskatt på utbytte fra utlandet")


def endring_utsatt(r: dict) -> int | None:
    """Raden under «Skattemessig» for endringen i utsatt skattefordel: en nedgang står med
    pluss, fordi den er skattekostnad."""
    return tall(r["skatt"], 1, "endring i utsatt skattefordel")


def rapportert(r: dict) -> dict[str, int]:
    """Tallene regnskap.md oppgir for året, i øre. Bare de som finnes."""
    ut: dict[str, int | None] = {}
    for felt, p in RESULTATLINJER.items():
        ut[felt] = tall(r["resultat"], 1, p)
    for felt, p in BALANSELINJER.items():
        ut[felt] = balansetall(r["balanse"], 1, felt, p)
    s, u = r["skatt"], r["utbytte"]
    ut["skattepliktig_utbytte"] = tall(s, 1, "skattepliktig del av utbyttet")
    ut["skattepliktig_inntekt_foer_fradrag"] = tall(s, 1, "skattepliktig inntekt før fradrag")
    ut["anvendt_fremfoert_underskudd"] = tall(s, 1, "anvendt fremført underskudd")
    ut["underskudd_til_fremfoering_neste_aar"] = tall(s, 1, "underskudd til fremføring neste år")
    ut["skatt_ikke_krevd"] = skatt_ikke_krevd(r)
    ut["skatt_fastsatt_endring"] = skatt_fastsatt(r)
    ut["kildeskatt"] = kildeskatt(r)
    ut["kostnader_uten_fradrag"] = tall(s, 1, "driftskostnader uten fradrag")
    ut["renter_paa_skatt"] = tall(s, 1, "renter på skatt uten fradrag")
    ut["renter_paa_tilbakebetalt_skatt"] = tall(s, 1, "renter på tilbakebetalt skatt, skattefrie")
    ut["endring_utsatt_skatt"] = endring_utsatt(r)
    mot = tall(u, 1, "utbetalt i året mot den avsetningen")
    vedtatt_betalt = tall(u, 1, "utbytte vedtatt og utbetalt i året")
    if vedtatt_betalt is not None:
        ut["utbytte_vedtatt_ubetalt"] = tall(u, 1, VEDTATT_UBETALT) or 0
        ut["utbytte_vedtatt_i_aaret"] = vedtatt_betalt + ut["utbytte_vedtatt_ubetalt"]
        if mot is not None:
            ut["utbytte_utbetalt"] = mot + vedtatt_betalt
    return {k: v for k, v in ut.items() if v is not None}


def egenkontroll(r: dict, aap: dict) -> list[str]:
    """Kontroller som ikke trenger modellen: linjer utenfor modellen skal være 0,
    og seksjonene i regnskap.md skal ikke si mot hverandre."""
    avvik = []
    for hvor, navn in UTENFOR_MODELLEN:
        v = tall(r[hvor], 1, navn)
        if v:
            avvik.append(f"«{navn.capitalize()}» er {kr(v)}, men linjen er utenfor den "
                         "låste modellen og skal være 0.")
    par = [
        ("Utestående avsatt utbytte 01.01", tall(r["utbytte"], 1, "utestående avsatt utbytte 01.01"),
         aap["avsatt"]),
        ("Leverandørgjeld 01.01", tall(r["ubetalte"], 1, "leverandørgjeld 01.01"), aap["lev"]),
        ("Lån fra selskap 01.01", tall(r["selskapslaan"], 1, "lån fra selskap 01.01"),
         aap["andreLaan"]),
        ("Lån i banken 01.01", tall(r["banklaan"], 1, "lån i banken 01.01"), aap["banklaan"]),
        ("Påløpte renter 01.01", tall(r["banklaan"], 1, "påløpte renter 01.01"), aap["paalopt"]),
        ("Utsatt skattefordel 01.01", tall(r["skattefordel"], 1, "utsatt skattefordel 01.01"),
         aap["skattefordel"]),
        ("Utbytte til gode 01.01", tall(r["fordringer"], 1, "utbytte til gode 01.01"),
         aap["fordring"]),
        ("Salgssum til gode 01.01", tall(r["fordringer"], 1, "salgssum til gode 01.01"),
         aap["salgssum"]),
        ("Markedsbaserte aksjer 01.01", tall(r["balanse"], 2, "markedsbaserte aksjer"),
         aap["marked"] - aap["markedNed"]),
        ("Innskudd hos megler 01.01", tall(r["boers"], 1, "innskudd hos megler 01.01"),
         aap["megler"]),
    ]
    for navn, oppgitt, aapning in par:
        if oppgitt is not None and oppgitt != aapning:
            avvik.append(f"«{navn}» er {kr(oppgitt)}, men åpningsbalansen har {kr(aapning)}.")
    # Lånet i banken: det som står under «Lån i banken», er det samme som i balansen, og
    # tallene til noten om gjelden er aldri større enn restgjelden.
    for rad_, linje in (("lån i banken 31.12", "gjeld til kredittinstitusjoner"),
                        ("påløpte renter 31.12", "påløpte renter")):
        o = tall(r["banklaan"], 1, rad_)
        if o is not None:
            i_balansen = tall(r["balanse"], 1, linje) or 0
            if o != i_balansen:
                avvik.append(f"«{rad_.capitalize()}» under Lån i banken er {kr(o)}, men "
                             f"«{linje.capitalize()}» i balansen er {kr(i_balansen)}.")
    restgjeld = tall(r["balanse"], 1, "gjeld til kredittinstitusjoner") or 0
    for rad_ in ("forfaller mer enn fem år etter 31.12", "sikret med pant i selskapets eiendeler"):
        o = tall(r["banklaan"], 1, rad_)
        if o is not None and (o < 0 or o > restgjeld):
            avvik.append(f"«{rad_.capitalize()}» under Lån i banken er {kr(o)}, men restgjelden "
                         f"i balansen er {kr(restgjeld)}.")
    # Lån til andre selskaper: det som står under «Lån til selskap», er det samme som i
    # åpningsbalansen og i balansen.
    for slag, _, linje, felt in UTLAANSSLAG:
        inn_ = tall(r["utlaan"], 1, f"lån til {slag} 01.01")
        if inn_ is not None and inn_ != aap[felt]:
            avvik.append(f"«Lån til {slag} 01.01» er {kr(inn_)}, men åpningsbalansen har "
                         f"{kr(aap[felt])}.")
        ut_ = tall(r["utlaan"], 1, f"lån til {slag} 31.12")
        if ut_ is not None:
            i_balansen = tall(r["balanse"], 1, linje) or 0
            if ut_ != i_balansen:
                avvik.append(f"«Lån til {slag} 31.12» er {kr(ut_)}, men «{linje.capitalize()}» "
                             f"i balansen er {kr(i_balansen)}.")
    # Det selskapet har til gode 31.12 er det samme under «Fordringer» som i balansen.
    til_gode = tall(r["fordringer"], 1, "utbytte til gode 31.12")
    salgssum = tall(r["fordringer"], 1, "salgssum til gode 31.12")
    i_balansen = tall(r["balanse"], 1, "kortsiktige fordringer") or 0
    if salgssum is not None:
        if (til_gode or 0) + salgssum != i_balansen:
            avvik.append(f"«Utbytte til gode 31.12» ({kr(til_gode or 0)}) og «Salgssum til gode "
                         f"31.12» ({kr(salgssum)}) er {kr((til_gode or 0) + salgssum)} til "
                         f"sammen, men «Kortsiktige fordringer» i balansen er {kr(i_balansen)}.")
    elif til_gode is not None and til_gode != i_balansen:
        avvik.append(f"«Utbytte til gode 31.12» er {kr(til_gode)}, men «Kortsiktige "
                     f"fordringer» i balansen er {kr(i_balansen)}.")
    # Utsatt skattefordel: det som står under «Utsatt skattefordel», er det samme som i balansen.
    fordel = tall(r["skattefordel"], 1, "utsatt skattefordel 31.12")
    if fordel is not None and fordel != (tall(r["balanse"], 1, "utsatt skattefordel") or 0):
        avvik.append(f"«Utsatt skattefordel 31.12» under Utsatt skattefordel er {kr(fordel)}, men "
                     f"«Utsatt skattefordel» i balansen er "
                     f"{kr(tall(r['balanse'], 1, 'utsatt skattefordel') or 0)}.")
    beregnet_skatt = tall(r["skatt"], 1, "beregnet skatt")
    skattekostnad = tall(r["resultat"], 1, "skattekostnad")
    ikke_krevd = skatt_ikke_krevd(r) or 0
    kilde = kildeskatt(r) or 0
    utsatt = endring_utsatt(r) or 0
    fastsatt = skatt_fastsatt(r) or 0
    if (beregnet_skatt is not None and skattekostnad is not None
            and beregnet_skatt + kilde + utsatt - ikke_krevd + fastsatt != skattekostnad):
        if fastsatt:
            avvik.append(f"«Beregnet skatt» ({kr(beregnet_skatt)}) med tilleggene og fradragene "
                         f"under «Skattemessig», der skatten for fjoråret er fastsatt annerledes "
                         f"enn avsatt ({kr(fastsatt)}), skal være «Skattekostnad» "
                         f"({kr(skattekostnad)}).")
        elif utsatt:
            avvik.append(f"«Beregnet skatt» ({kr(beregnet_skatt)}) pluss kildeskatt ({kr(kilde)}) "
                         f"og endringen i utsatt skattefordel ({kr(utsatt)}), minus skatt som "
                         f"ikke kreves inn ({kr(ikke_krevd)}), skal være «Skattekostnad» "
                         f"({kr(skattekostnad)}).")
        elif kilde:
            avvik.append(f"«Beregnet skatt» ({kr(beregnet_skatt)}) pluss kildeskatt ({kr(kilde)}) "
                         f"minus skatt som ikke kreves inn ({kr(ikke_krevd)}) skal være "
                         f"«Skattekostnad» ({kr(skattekostnad)}).")
        elif ikke_krevd:
            avvik.append(f"«Beregnet skatt» ({kr(beregnet_skatt)}) minus skatt som ikke kreves "
                         f"inn ({kr(ikke_krevd)}) skal være «Skattekostnad» ({kr(skattekostnad)}).")
        else:
            avvik.append(f"«Beregnet skatt» ({kr(beregnet_skatt)}) og «Skattekostnad» "
                         f"({kr(skattekostnad)}) er ulike.")
    return avvik


# --- TLC ----------------------------------------------------------------------

def tla_verdi(v) -> str:
    if isinstance(v, bool):
        return "TRUE" if v else "FALSE"
    if isinstance(v, int):
        return str(v)
    return '"' + str(v).replace("\\", "\\\\").replace('"', '\\"') + '"'


MODELLFELT = ("type", "belop", "tilGode", "andel", "kost", "nedskrevet", "overkurs", "kategori",
              "ubetalt", "avsetning", "konsern")


def tla_record(d: dict, felt=None) -> str:
    nokler = [k for k in (felt or d) if k in d]
    return "[" + ", ".join(f"{k} |-> {tla_verdi(d[k])}" for k in nokler) + "]"


def egenskaper_i_modellen() -> tuple[list[str], list[str]]:
    """Alt tla/Ekorn.tla sier skal gjelde: i hver tilstand, og for hvert steg."""
    tekst = (TLA_MAPPE / "Ekorn.tla").read_text(encoding="utf-8")
    navn = re.findall(r"^([A-Z]\w*) ==\s*(\S+)", tekst[tekst.index("(* Egenskaper."):], re.MULTILINE)
    return ([n for n, start in navn if not start.startswith("[][")],
            [n for n, start in navn if start.startswith("[][")])


def skriv_modul(mappe: Path, aap: dict, spor: list[dict]) -> None:
    invarianter, egenskaper = egenskaper_i_modellen()
    for f in ("Ekorn.tla", "Spor.tla"):
        shutil.copy(TLA_MAPPE / f, mappe / f)
    hendelser = ",\n    ".join(tla_record(h, MODELLFELT) for h in spor)
    (mappe / "SporData.tla").write_text(
        "------------------------------ MODULE SporData ------------------------------\n"
        "EXTENDS Spor\n\n"
        f"d_Aapning == {tla_record(aap)}\n\n"
        f"d_Spor == <<\n    {hendelser}\n>>\n\n"
        "d_Hendelser == {}\n"
        "=============================================================================\n",
        encoding="utf-8")
    (mappe / "SporData.cfg").write_text(
        "SPECIFICATION SporSpec\n"
        "CONSTANTS\n"
        f"    Krone = {ORE}\n"
        "    Aapning <- d_Aapning\n"
        "    Hendelser <- d_Hendelser\n"
        "    Spor <- d_Spor\n"
        + "".join(f"{hode}\n" + "".join(f"    {navn}\n" for navn in liste) for hode, liste in (
            ("INVARIANTS", invarianter + ["SporResultat"]), ("PROPERTIES", egenskaper))),
        encoding="utf-8")


def finn_jar(valgt: str | None) -> Path:
    for kandidat in (valgt, os.environ.get("TLA2TOOLS_JAR"), TLA_MAPPE / "tla2tools.jar"):
        if kandidat and Path(kandidat).is_file():
            return Path(kandidat)
    raise Feil("Fant ikke tla2tools.jar. Last den ned til tla/tla2tools.jar (se docs/tla.md), "
               "eller pek på den med --jar eller miljøvariabelen TLA2TOOLS_JAR.")


def kjor_tlc(jar: Path, mappe: Path) -> str:
    if not shutil.which("java"):
        raise Feil("Fant ikke java. TLC trenger en Java-kjøretid (11 eller nyere).")
    res = subprocess.run(
        ["java", "-XX:+UseParallelGC", "-cp", str(jar), "tlc2.TLC", "-workers", "1",
         "-metadir", str(mappe / "states"), "-config", "SporData.cfg", "SporData.tla"],
        cwd=mappe, capture_output=True, text=True)
    return res.stdout + res.stderr


def les_verdi(tekst: str):
    """Leser en TLA+-verdi slik TLC skriver den: <<...>>, {...}, heltall, strenger."""
    tokens = re.findall(r'<<|>>|[{},]|"(?:[^"\\]|\\.)*"|-?\d+', tekst)
    pos = 0

    def les():
        nonlocal pos
        t = tokens[pos]
        pos += 1
        if t in ("<<", "{"):
            slutt = ">>" if t == "<<" else "}"
            ut = []
            while tokens[pos] != slutt:
                if tokens[pos] == ",":
                    pos += 1
                    continue
                ut.append(les())
            pos += 1
            return ut
        if t.startswith('"'):
            return t[1:-1]
        return int(t)

    return les()


def tolk_tlc(utdata: str, spor: list[dict]) -> dict:
    """Returnerer {'ok': bool, 'feil': [...], og ved ok: beregnet, journal, ib, ub}."""
    steg = [int(x) for x in re.findall(r"^/\\ i = (\d+)", utdata, re.MULTILINE)]
    siste = steg[-1] if steg else 1
    m = re.search(r"(?:Invariant|Action property) (\w+) is violated", utdata)
    if m:
        hvor = ("i åpningsbalansen" if siste <= 1 else
                f"etter hendelse {siste - 1}: {beskriv(spor[siste - 2])}")
        forklaring = {
            "Proevebalanse": "Hovedboken går ikke i null (debet er ulik kredit).",
            "BalansenGaarOpp": "Balansen går ikke opp: sum eiendeler er ulik sum "
                               "egenkapital og gjeld.",
        }.get(m.group(1), f"Egenskapen {m.group(1)} i tla/Ekorn.tla er brutt.")
        return {"ok": False, "feil": [f"{forklaring} Oppstod {hvor}."]}
    if "Deadlock reached" in utdata:
        h = spor[siste - 1]
        hvorfor = HVORFOR.get(h["type"], "Hendelsen er ikke tillatt i denne tilstanden.")
        # Tilstanden hendelsen ble nektet i, er den siste TLC skrev ut.
        til_gode = re.findall(r"skattTilGode \|-> (\d+)", utdata)
        bank = re.findall(r"\bbank \|-> (-?\d+)", utdata)
        if h["type"] == "aarsslutt" and bank and int(bank[-1]) < 0:
            hvorfor = (f"Bankinnskuddet er i minus 31.12 ({kr(int(bank[-1]))}). En konto i minus er "
                       "gjeld til banken (kassekreditt eller overtrekk), og det er utenfor det "
                       "Ekorn kan føre.")
        elif h["type"] == "aarsslutt" and til_gode and int(til_gode[-1]) > 0:
            hvorfor = ("Året kan ikke avsluttes: selskapet har skatt til gode 31.12, og Ekorn "
                       "fører ikke skatt til gode over årsskiftet. Pengene skal ha kommet "
                       "tilbake i året («Skatt til gode» i transaksjonsloggen). Kommer de ikke "
                       "tilbake, fordi beløpet er under 100 kr eller skatten ble fastsatt høyere, "
                       "står de på raden «For lite (+) / for mye (−) avsatt skatt» under "
                       "«Skattemessig». Avklar med regnskapsfører.")
        return {"ok": False, "feil": [
            f"Modellen tillater ikke hendelse {siste}: {beskriv(h)}. " + hvorfor]}
    m = re.search(r'<<\s*"EKORN-RESULTAT"', utdata)
    if not m or "No error has been found" not in utdata:
        raise Feil("TLC ga et uventet svar:\n" + utdata[-3000:])
    _, beregnet, journal, ib, ub = les_verdi(utdata[m.start():])
    return {"ok": True, "feil": [], "beregnet": dict(map(tuple, beregnet)),
            "journal": [(nr, dict(map(tuple, linjer))) for nr, linjer in journal],
            "ib": dict(map(tuple, ib)), "ub": dict(map(tuple, ub))}


def beskriv(h: dict) -> str:
    if h["type"] == "aarsslutt":
        return "årsavslutningen"
    return f"{h['dato']} «{h['beskrivelse']}» ({h['type']}, {kr(h['belop'])})"


def kr(ore: int) -> str:
    fortegn = "-" if ore < 0 else ""
    hele, rest = divmod(abs(ore), ORE)
    tekst = f"{hele:,}".replace(",", " ")
    return f"{fortegn}{tekst}" + (f",{rest:02d}" if rest else "") + " kr"


# --- SAF-T Financial ----------------------------------------------------------

def belop(ore: int) -> str:
    return f"{Decimal(abs(ore)) / ORE:.2f}"


def el(navn: str, verdi) -> str:
    return f"<{navn}>{escape(str(verdi))}</{navn}>"


def del_adresse(adresse: str) -> tuple[str, str, str]:
    m = re.match(r"^(.*?),?\s*(\d{4})\s+(.+)$", adresse.strip())
    return (m.group(1).strip(), m.group(2), m.group(3).strip()) if m else (adresse.strip(), "", "")


LEVERANDOR_ID = "L1"
SAFT_NS = "{urn:StandardAuditFile-Taxation-Financial:NO}"


def grupperingskoder(aar: int) -> tuple[set[tuple[str, str]], str]:
    """Skatteetatens kodeliste (næringsspesifikasjon) som gjelder for året. Finnes
    ingen liste for året, brukes den nyeste."""
    lister = {}
    for f in sorted((ROT / "skjema" / "saf-t").glob("naeringsspesifikasjon.*.csv")):
        m = re.search(r"\.(\d{4})(?:-(\d{4}))?\.csv$", f.name)
        if m:
            lister[(int(m.group(1)), int(m.group(2) or m.group(1)))] = f
    if not lister:
        raise Feil("Fant ingen kodeliste i skjema/saf-t/.")
    treff = [f for (fra, til), f in lister.items() if fra <= aar <= til]
    fil = treff[0] if treff else lister[max(lister)]
    koder = set()
    for linje in fil.read_text(encoding="utf-8-sig").splitlines()[1:]:
        d = linje.split(";")
        if len(d) > 3 and d[0] and d[3]:
            koder.add((d[0], d[3]))
    return koder, fil.name


def kontroller_saft(xml_sti: Path, aar: int | None = None) -> list[str]:
    """Innholdskontroll av en SAF-T-fil, uavhengig av koden som skrev den. XSD-en
    sjekker formen; dette sjekker at fila henger sammen."""
    import xml.etree.ElementTree as ET
    rot = ET.parse(xml_sti).getroot()
    N = SAFT_NS

    def tekst(e, sti):
        t = e.find("/".join(N + d for d in sti.split("/")))
        return t.text.strip() if t is not None and t.text else None

    def ore(e, sti):
        t = tekst(e, sti)
        return round(float(t) * 100) if t else 0

    feil: list[str] = []
    hode = rot.find(N + "Header")
    aar = aar or int(tekst(hode, "SelectionCriteria/PeriodStartYear") or 0)
    koder, liste = grupperingskoder(aar)
    kontoer = {}
    for a in rot.iter(N + "Account"):
        kid = tekst(a, "AccountID")
        par = (tekst(a, "GroupingCategory"), tekst(a, "GroupingCode"))
        if par not in koder:
            feil.append(f"Konto {kid}: {par[0]}/{par[1]} finnes ikke i Skatteetatens "
                        f"kodeliste ({liste}).")
        kontoer[kid] = [ore(a, "OpeningDebitBalance") - ore(a, "OpeningCreditBalance"),
                        ore(a, "ClosingDebitBalance") - ore(a, "ClosingCreditBalance"), 0]
    for i, navn in ((0, "inngående"), (1, "utgående")):
        if sum(k[i] for k in kontoer.values()):
            feil.append(f"Sum {navn} saldo er ikke null: {kr(sum(k[i] for k in kontoer.values()))}.")
    leverandorer = {tekst(x, "SupplierID"): x for x in rot.iter(N + "Supplier")}
    kunder = {tekst(x, "CustomerID") for x in rot.iter(N + "Customer")}
    for x in rot.iter(N + "Owner"):
        for k in x.findall(N + "AccountID"):
            if k.text not in kontoer:
                feil.append(f"Eier {tekst(x, 'OwnerID')}: konto {k.text} finnes ikke i kontoplanen.")

    gle = rot.find(N + "GeneralLedgerEntries")
    antall = debet = kredit = 0
    lev_bevegelse: dict[str, int] = {}
    sett_id: set[str] = set()
    fra = tekst(hode, "SelectionCriteria/PeriodStartYear")
    til = tekst(hode, "SelectionCriteria/PeriodEndYear")
    for t in (gle.iter(N + "Transaction") if gle is not None else []):
        antall += 1
        tid = tekst(t, "TransactionID")
        if tid in sett_id:
            feil.append(f"Bilag {tid}: nummeret er brukt flere ganger.")
        sett_id.add(tid)
        if fra and til and not fra <= (tekst(t, "TransactionDate") or "")[:4] <= til:
            feil.append(f"Bilag {tid}: datoen {tekst(t, 'TransactionDate')} er utenfor perioden.")
        sum_bilag = 0
        for l in t.findall(N + "Line"):
            d, k = ore(l, "DebitAmount/Amount"), ore(l, "CreditAmount/Amount")
            debet += d
            kredit += k
            sum_bilag += d - k
            konto = tekst(l, "AccountID")
            if konto not in kontoer:
                feil.append(f"Bilag {tid}: konto {konto} finnes ikke i kontoplanen.")
            else:
                kontoer[konto][2] += d - k
            lid, cid = tekst(l, "SupplierID"), tekst(l, "CustomerID")
            if lid:
                if lid not in leverandorer:
                    feil.append(f"Bilag {tid}: leverandør {lid} finnes ikke i leverandørregisteret.")
                lev_bevegelse[lid] = lev_bevegelse.get(lid, 0) + d - k
            if cid and cid not in kunder:
                feil.append(f"Bilag {tid}: kunde {cid} finnes ikke i kunderegisteret.")
            if not tekst(l, "SourceDocumentID") and not tekst(l, "ReferenceNumber"):
                feil.append(f"Bilag {tid}: en linje mangler dokumentasjonshenvisning.")
        if sum_bilag:
            feil.append(f"Bilag {tid} går ikke i null: {kr(sum_bilag)}.")
    if gle is not None:
        if int(tekst(gle, "NumberOfEntries") or 0) != antall:
            feil.append(f"NumberOfEntries er {tekst(gle, 'NumberOfEntries')}, fila har {antall} bilag.")
        if ore(gle, "TotalDebit") != debet or ore(gle, "TotalCredit") != kredit:
            feil.append("TotalDebit/TotalCredit stemmer ikke med summen av linjene.")
    for kid, (inn, ut_, bev) in sorted(kontoer.items()):
        if inn + bev != ut_:
            feil.append(f"Konto {kid}: inngående {kr(inn)} + bevegelse {kr(bev)} er ikke "
                        f"utgående {kr(ut_)}.")
    for lid, x in leverandorer.items():
        b = x.find(N + "BalanceAccount")
        if b is None:
            continue
        inn = ore(b, "OpeningDebitBalance") - ore(b, "OpeningCreditBalance")
        ut_ = ore(b, "ClosingDebitBalance") - ore(b, "ClosingCreditBalance")
        if inn + lev_bevegelse.get(lid, 0) != ut_:
            feil.append(f"Leverandør {lid}: inngående + bevegelse er ikke utgående saldo.")
    reskontro = [x.find(N + "BalanceAccount") for x in leverandorer.values()]
    if "2400" in kontoer and reskontro and all(b is not None for b in reskontro):
        sum_ut = sum(ore(b, "ClosingDebitBalance") - ore(b, "ClosingCreditBalance")
                     for b in reskontro if tekst(b, "AccountID") == "2400")
        if sum_ut != kontoer["2400"][1]:
            feil.append("Leverandørreskontroen stemmer ikke med konto 2400.")
    return feil


def bilagsliste(spor: list[dict], res: dict) -> list[dict]:
    """Bilagene modellen førte, fortløpende nummerert, uten nullinjer."""
    bilag: list[dict] = []
    nr_i_hendelse: dict[int, int] = {}
    for nr, linjer in res["journal"]:
        j = nr_i_hendelse.get(nr, 0)  # årsavslutningen gir flere bilag, i fast rekkefølge
        nr_i_hendelse[nr] = j + 1
        linjer = {k: v for k, v in linjer.items() if v}
        if not linjer:
            continue
        h = spor[nr - 1]
        bilag.append({
            "nr": len(bilag) + 1, "dato": h["dato"], "ref": h["bilag"], "type": h["type"],
            "tekst": AARSSLUTT_TEKST[j] if h["type"] == "aarsslutt" else h["beskrivelse"],
            "linjer": sorted(linjer.items(), key=lambda x: (x[1] < 0, x[0]))})
    return bilag


def bygg_saft(r: dict, selskap: dict, spor: list[dict], res: dict, versjon: str) -> str:
    aar = r["aar"]
    s = selskap.get("selskap") or {}
    orgnr = re.sub(r"\D", "", str(s.get("org_nummer", "")))
    if len(orgnr) != 9:
        raise Feil("selskap.yaml mangler et gyldig org_nummer (9 siffer).")
    gate, postnr, sted = del_adresse(str(s.get("forretningsadresse", "")))
    kontakt = str(s.get("daglig_leder") or s.get("styreleder") or "Ukjent").split()
    i_dag = dt.date.today().isoformat()
    ib, ub = res["ib"], res["ub"]
    bilag = bilagsliste(spor, res)

    brukt = sorted(k for k in KONTOER
                   if ib.get(k) or ub.get(k) or any(k == konto for b in bilag for konto, _ in b["linjer"]))
    ut = ['<?xml version="1.0" encoding="UTF-8"?>',
          '<AuditFile xmlns="urn:StandardAuditFile-Taxation-Financial:NO">',
          "<Header>",
          el("AuditFileVersion", versjon), el("AuditFileCountry", "NO"),
          el("AuditFileDateCreated", i_dag), el("SoftwareCompanyName", "Ekorn"),
          el("SoftwareID", "Ekorn"), el("SoftwareVersion", "tla_sjekk"),
          "<Company>", el("RegistrationNumber", orgnr), el("Name", s.get("navn") or r["navn"]),
          "<Address>", el("StreetName", gate or "Ukjent"), el("City", sted or "Ukjent"),
          el("PostalCode", postnr or "0000"), el("Country", "NO"), "</Address>",
          "<Contact><ContactPerson>", el("FirstName", " ".join(kontakt[:-1]) or kontakt[0]),
          el("LastName", kontakt[-1]), "</ContactPerson></Contact>",
          "</Company>",
          el("DefaultCurrencyCode", "NOK"),
          "<SelectionCriteria>", el("PeriodStart", 1), el("PeriodStartYear", aar),
          el("PeriodEnd", 12), el("PeriodEndYear", aar), "</SelectionCriteria>",
          el("HeaderComment", "Passivt holdingselskap, ikke registrert i Merverdiavgiftsregisteret. "
                              "Hovedbok og reskontro fra samme system."),
          el("TaxAccountingBasis", "A"),
          "</Header>",
          "<MasterFiles><GeneralLedgerAccounts>"]
    for k in brukt:
        navn, kategori, kode = KONTOER[k]
        if k == 2050 and ub.get(k, 0) > 0:
            kode = "2080"  # negativ egenkapital (udekket tap)
        if k == 8320 and ub.get(k, 0) < 0:
            kode = "8322"  # økning i utsatt skattefordel trekker skattekostnaden ned
        if k == 2250:
            # Kortsiktig eller langsiktig etter vilkårene; «annen» gjeld når et selskap er
            # blant eierne (som saft.rs).
            personlige = all(len(re.sub(r"\D", "", str(a.get("org_nummer") or ""))) != 9
                             for a in (selskap.get("aksjonaerer") or []))
            kategori, kode = {(False, True): ("langsiktigGjeld", "2250"), (False, False): ("langsiktigGjeld", "2290"),
                              (True, True): ("kortsiktigGjeld", "2910"), (True, False): ("kortsiktigGjeld", "2990")}[
                (bool(r.get("laan_kortsiktig")), personlige)]
        if k == 2290:
            # Lån fra et annet selskap: kortsiktig når det skal betales tilbake innen ett år,
            # og gjeld til selskap i samme konsern når långiveren er i konsernet (som saft.rs).
            kategori, kode = {(False, False): ("langsiktigGjeld", "2290"), (False, True): ("langsiktigGjeld", "2260"),
                              (True, False): ("kortsiktigGjeld", "2990"), (True, True): ("kortsiktigGjeld", "2920")}[
                (bool(r.get("selskapslaan_kortsiktig")), bool(r.get("selskapslaan_konsern")))]
        ut += ["<Account>", el("AccountID", k), el("AccountDescription", navn),
               el("GroupingCategory", kategori), el("GroupingCode", kode),
               el("AccountType", "GL"),
               el("OpeningDebitBalance" if ib.get(k, 0) >= 0 else "OpeningCreditBalance",
                  belop(ib.get(k, 0))),
               el("ClosingDebitBalance" if ub.get(k, 0) >= 0 else "ClosingCreditBalance",
                  belop(ub.get(k, 0))),
               "</Account>"]
    ut.append("</GeneralLedgerAccounts>")

    def saldo(prefiks: str, v: int) -> str:
        return el(f"{prefiks}{'Debit' if v > 0 else 'Credit'}Balance", belop(v))

    if 2400 in brukt:
        # Modellen fører leverandørgjeld som én post, uten navn på leverandøren.
        ut += ["<Suppliers><Supplier>", el("Name", "Diverse leverandører"),
               el("SupplierID", LEVERANDOR_ID),
               "<BalanceAccount>", el("AccountID", 2400), saldo("Opening", ib.get(2400, 0)),
               saldo("Closing", ub.get(2400, 0)), "</BalanceAccount>",
               "</Supplier></Suppliers>"]
    eiere = [a for a in (selskap.get("aksjonaerer") or []) if a.get("navn")]
    if eiere:
        eierkontoer = [k for k in (2250, 2800) if k in brukt]
        if versjon == "1.30":
            eierkontoer = eierkontoer[:1]  # 1.30 tillater én konto per eier
        ut.append("<Owners>")
        for n, a in enumerate(eiere, start=1):
            # Fødselsnummer skrives aldri ut. Org.nr. tas med for eiere som er selskap.
            orgnr_eier = re.sub(r"\D", "", str(a.get("org_nummer") or ""))
            ut += ["<Owner>"] + ([el("RegistrationNumber", orgnr_eier)] if len(orgnr_eier) == 9 else []) \
                + [el("Name", a["navn"]), el("OwnerID", f"E{n}")] \
                + [el("AccountID", k) for k in eierkontoer] + ["</Owner>"]
        ut.append("</Owners>")
    ut.append("</MasterFiles>")

    debet = sum(v for b in bilag for _, v in b["linjer"] if v > 0)
    kredit = -sum(v for b in bilag for _, v in b["linjer"] if v < 0)
    ut += ["<GeneralLedgerEntries>", el("NumberOfEntries", len(bilag)),
           el("TotalDebit", belop(debet)), el("TotalCredit", belop(kredit)),
           "<Journal>", el("JournalID", "GL"), el("Description", "Hovedbok"), el("Type", "GL")]
    for b in bilag:
        nr, dato, tekst = b["nr"], b["dato"], b["tekst"]
        ut += ["<Transaction>", el("TransactionID", nr), el("Period", int(dato[5:7])),
               el("PeriodYear", aar), el("TransactionDate", dato),
               el("SourceID", "Ekorn"),
               el("VoucherType", "BANK" if b["type"] in BANKHENDELSER else "AARS"),
               el("VoucherDescription",
                  "Banktransaksjon" if b["type"] in BANKHENDELSER else "Årsoppgjør"),
               el("TransactionType", "Normal"), el("Description", tekst),
               el("SystemEntryDate", i_dag), el("GLPostingDate", dato)]
        for lnr, (konto, v) in enumerate(b["linjer"], start=1):
            ut += ["<Line>", el("RecordID", f"{nr}-{lnr}"), el("AccountID", konto),
                   el("ValueDate", dato), el("SourceDocumentID", b["ref"][-35:])] \
                + ([el("SupplierID", LEVERANDOR_ID)] if konto == 2400 else []) \
                + [el("Description", tekst),
                   f"<{'Debit' if v > 0 else 'Credit'}Amount>{el('Amount', belop(v))}"
                   f"</{'Debit' if v > 0 else 'Credit'}Amount>",
                   "</Line>"]
        ut.append("</Transaction>")
    ut += ["</Journal>", "</GeneralLedgerEntries>", "</AuditFile>"]
    return "\n".join(ut) + "\n"


EIERTYPER = {
    "innskudd_eier": "Lån fra aksjonær, innskudd",
    "kapitalforhoyelse": "Kapitalforhøyelse, innbetalt aksjeinnskudd",
    "overkurs_tilbakebetalt": "Overkurs, tilbakebetalt til aksjonærene",
    "nedbetaling_laan": "Lån fra aksjonær, nedbetaling",
    "utbetaling_avsetning": "Utbytte, utbetaling av avsetning",
    "utbytte_vedtatt": "Utbytte, vedtatt og utbetalt i året",
    "utbytte_vedtatt_ubetalt": "Utbytte, vedtatt i året og ikke betalt",
}


def tall_md(ore: int) -> str:
    return kr(ore).removesuffix(" kr") if ore else ""


def bygg_spesifikasjoner(r: dict, spor: list[dict], res: dict) -> str:
    """Bokføringsspesifikasjon, kontospesifikasjon og transaksjoner med eier, i
    lesbar form (bokføringsloven § 5 og § 13, bokføringsforskriften § 3-1)."""
    aar, ib, ub = r["aar"], res["ib"], res["ub"]
    bilag = bilagsliste(spor, res)
    ut = [f"# Spesifikasjoner {aar}, {r['navn']}", "",
          "Laget av `scripts/tla_sjekk.py` fra hovedboken den formelle modellen førte. "
          "Ikke rediger for hånd: rett `regnskap.md` og kjør sjekken på nytt.", "",
          "## Bokføringsspesifikasjon", "",
          "| Bilag | Dato | Dokumentasjon | Tekst | Konto | Debet | Kredit |",
          "|--:|---|---|---|---|--:|--:|"]
    for b in bilag:
        for konto, v in b["linjer"]:
            ut.append(f"| {b['nr']} | {b['dato']} | {b['ref']} | {b['tekst']} | "
                      f"{konto} {KONTOER[konto][0]} | {tall_md(max(v, 0))} | "
                      f"{tall_md(max(-v, 0))} |")
    ut += ["", "## Kontospesifikasjon", ""]
    for k in sorted(KONTOER):
        poster = [(b, v) for b in bilag for konto, v in b["linjer"] if konto == k]
        if not poster and not ib.get(k) and not ub.get(k):
            continue
        ut += [f"### {k} {KONTOER[k][0]}", "",
               "| Bilag | Dato | Dokumentasjon | Tekst | Debet | Kredit | Saldo |",
               "|--:|---|---|---|--:|--:|--:|",
               f"| | {aar}-01-01 | | Inngående saldo | | | {kr(ib.get(k, 0))} |"]
        saldo = ib.get(k, 0)
        for b, v in poster:
            saldo += v
            ut.append(f"| {b['nr']} | {b['dato']} | {b['ref']} | {b['tekst']} | "
                      f"{tall_md(max(v, 0))} | {tall_md(max(-v, 0))} | {kr(saldo)} |")
        ut += [f"| | {aar}-12-31 | | Utgående saldo | | | {kr(ub.get(k, 0))} |", ""]
        if saldo != ub.get(k, 0):
            raise Feil(f"Konto {k}: postene summerer seg til {kr(saldo)}, men modellen har "
                       f"utgående saldo {kr(ub.get(k, 0))}.")
    ut += ["## Transaksjoner med eier", "",
           "Innskudd, nedbetaling av lån og utbytte. Selskapet har ikke uttak av eiendeler "
           "eller tjenester til eier i den låste modellen.", "",
           "| Bilag | Dato | Dokumentasjon | Art | Beløp |", "|--:|---|---|---|--:|"]
    eier = [b for b in bilag if b["type"] in EIERTYPER]
    for b in eier:
        ut.append(f"| {b['nr']} | {b['dato']} | {b['ref']} | {EIERTYPER[b['type']]} | "
                  f"{kr(max(v for _, v in b['linjer']))} |")
    if not eier:
        ut.append("| | | | Ingen | |")
    return "\n".join(ut) + "\n"


def valider_xsd(xml_sti: Path, versjon: str) -> tuple[bool | None, str]:
    """(True/False, melding), eller (None, grunn) hvis ingen validator finnes."""
    xsd = XSD_MAPPE / f"Norwegian_SAF-T_Financial_Schema_v_{versjon}.xsd"
    if not xsd.exists():
        return None, f"fant ikke {xsd.relative_to(ROT)}"
    try:
        from lxml import etree
    except ImportError:
        etree = None
    if etree is not None:
        skjema = etree.XMLSchema(etree.parse(str(xsd)))
        if skjema.validate(etree.parse(str(xml_sti))):
            return True, ""
        return False, "; ".join(f"linje {e.line}: {e.message}" for e in skjema.error_log[:5])
    if shutil.which("xmllint"):
        p = subprocess.run(["xmllint", "--noout", "--schema", str(xsd), str(xml_sti)],
                           capture_output=True, text=True)
        return p.returncode == 0, p.stderr.strip()[:800]
    return None, "verken lxml eller xmllint er installert"


# --- Hovedflyt ----------------------------------------------------------------

ETIKETT = {**{k: v.capitalize() for k, v in RESULTATLINJER.items()},
           **{k: v.capitalize() for k, v in BALANSELINJER.items()},
           "skattepliktig_utbytte": "Skattepliktig del av utbyttet",
           "skattepliktig_inntekt_foer_fradrag": "Skattepliktig inntekt før fradrag",
           "anvendt_fremfoert_underskudd": "Anvendt fremført underskudd",
           "underskudd_til_fremfoering_neste_aar": "Underskudd til fremføring neste år",
           "skatt_ikke_krevd": "Avsatt skatt for fjoråret som ikke kreves inn",
           "skatt_fastsatt_endring": "Skatt for fjoråret fastsatt annerledes enn avsatt",
           "kildeskatt": "Kildeskatt på utbytte fra utlandet",
           "kostnader_uten_fradrag": "Driftskostnader uten fradrag",
           "renter_paa_skatt": "Renter på skatt uten fradrag",
           "renter_paa_tilbakebetalt_skatt": "Renter på tilbakebetalt skatt, skattefrie",
           "endring_utsatt_skatt": "Endring i utsatt skattefordel",
           "utbytte_vedtatt_i_aaret": "Utbytte vedtatt i året (sum)",
           "utbytte_vedtatt_ubetalt": "Utbytte vedtatt i året, ikke betalt per 31.12",
           "utbytte_utbetalt": "Utbytte utbetalt i året (sum)"}


def sjekk(regnskap_sti: Path, selskap_sti: Path, jar: Path, toleranse_kr: int = 0) -> dict:
    """Kjører sporsjekken. Returnerer alt hovedflyten trenger."""
    r = les_regnskap(regnskap_sti)
    selskap = les_selskap(selskap_sti)
    aap, merknader = aapningsbalanse(r, selskap)
    spor = bygg_spor(r, selskap)
    avvik = (egenkontroll(r, aap) + kapitalforhoyelse_mot_selskap(r, spor, selskap)
             + tilbakebetaling_mot_selskap(r, spor, selskap))
    with tempfile.TemporaryDirectory(prefix="ekorn-tla-") as tmp:
        skriv_modul(Path(tmp), aap, spor)
        res = tolk_tlc(kjor_tlc(jar, Path(tmp)), spor)
    avvik += res["feil"]
    if res["ok"]:
        for felt, oppgitt in rapportert(r).items():
            modell = res["beregnet"][felt]
            if abs(modell - oppgitt) > toleranse_kr * ORE:
                avvik.append(f"{ETIKETT[felt]}: regnskap.md har {kr(oppgitt)}, "
                             f"modellen gir {kr(modell)}.")
    return {"regnskap": r, "selskap": selskap, "spor": spor, "res": res,
            "avvik": avvik, "merknader": merknader}


def main() -> int:
    p = argparse.ArgumentParser(description="Kontroller <år>/regnskap.md mot TLA+-modellen "
                                            "og skriv hovedboken som SAF-T Financial.")
    p.add_argument("aar", type=int, help="Regnskapsåret, f.eks. 2025")
    p.add_argument("--regnskap", help="Sti til regnskap.md (standard: <år>/regnskap.md)")
    p.add_argument("--selskap", default="selskap.yaml", help="Sti til selskap.yaml")
    p.add_argument("--jar", help="Sti til tla2tools.jar")
    p.add_argument("--saft", help="Hvor SAF-T-fila skrives (standard: <år>/saf-t.xml)")
    p.add_argument("--saft-versjon", choices=["1.30", "1.40"],
                   help="Standard: 1.30 til og med 2026, 1.40 fra regnskapsåret 2027")
    p.add_argument("--uten-saft", action="store_true", help="Ikke skriv SAF-T-fil")
    p.add_argument("--toleranse", type=int, default=0, metavar="KR",
                   help="Godta avvik opp til så mange kroner per linje (standard 0)")
    args = p.parse_args()

    regnskap_sti = Path(args.regnskap or f"{args.aar}/regnskap.md")
    try:
        if not regnskap_sti.exists():
            raise Feil(f"Fant ikke {regnskap_sti}. Kjør bokforing først.")
        ut = sjekk(regnskap_sti, Path(args.selskap), finn_jar(args.jar), args.toleranse)
        r, res, avvik = ut["regnskap"], ut["res"], ut["avvik"]
        if r["aar"] != args.aar:
            raise Feil(f"{regnskap_sti} gjelder {r['aar']}, ikke {args.aar}.")
        for m in ut["merknader"]:
            print(f"Merk: {m}")
        print(f"Sporsjekk {args.aar}: {len(ut['spor']) - 1} transaksjoner + årsavslutning.")

        # Et låst år får ikke nye utdata. Om filene er de samme som da året ble låst,
        # kontrollerer `ekorn kontroller`.
        laast = False
        if not args.regnskap:
            laast = (ROT / str(args.aar) / "laast.json").exists()
            if laast:
                print(f"{args.aar} er låst: spesifikasjoner og SAF-T skrives ikke på nytt.")

        if res["ok"] and not args.uten_saft and not laast:
            if not ut["selskap"]:
                print(f"SAF-T: ikke skrevet, fant ikke {args.selskap}.")
            else:
                versjon = args.saft_versjon or ("1.40" if args.aar >= 2027 else "1.30")
                spes_sti = regnskap_sti.with_name("spesifikasjoner.md")
                spes_sti.write_text(bygg_spesifikasjoner(r, ut["spor"], res), encoding="utf-8")
                print(f"Spesifikasjoner: skrevet til {spes_sti}.")
                saft_sti = Path(args.saft or f"{args.aar}/saf-t.xml")
                saft_sti.parent.mkdir(parents=True, exist_ok=True)
                saft_sti.write_text(bygg_saft(r, ut["selskap"], ut["spor"], res, versjon),
                                    encoding="utf-8")
                gyldig, melding = valider_xsd(saft_sti, versjon)
                if gyldig is None:
                    print(f"SAF-T {versjon}: skrevet til {saft_sti}, IKKE validert ({melding}).")
                elif gyldig:
                    print(f"SAF-T {versjon}: skrevet til {saft_sti}, gyldig mot "
                          "Skatteetatens XSD.")
                else:
                    avvik.append(f"SAF-T-fila er ugyldig mot Skatteetatens XSD: {melding}")
                if gyldig is not False:
                    innhold = kontroller_saft(saft_sti, args.aar)
                    avvik += [f"SAF-T-fila henger ikke sammen: {f}" for f in innhold]
                    if not innhold:
                        print("SAF-T: kontoer, bilag, reskontro og grupperingskoder henger "
                              "sammen (kodeliste fra Skatteetaten).")
    except Feil as e:
        print(f"Kunne ikke kjøre sjekken: {e}", file=sys.stderr)
        return 2

    if avvik:
        print(f"\n{len(avvik)} avvik:")
        for a in avvik:
            print(f"  - {a}")
        return 1
    print("OK: transaksjonsloggen er et lovlig forløp i modellen, og alle tall i "
          "regnskap.md stemmer med det modellen gir.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
