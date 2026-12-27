#!/usr/bin/env python3
"""Tester for TLA-sjekken (scripts/tla_sjekk.py).

To lag:
  * Rene tester av lesingen av regnskap.md og klassifiseringen (ingen Java).
  * Sporsjekker som kjører TLC mot tla/Ekorn.tla: det gyldige fixturet skal gå
    gjennom, og hver bevisst feil skal bli fanget. Krever Java og tla2tools.jar
    (TLA2TOOLS_JAR eller tla/tla2tools.jar). Mangler de, hoppes disse over, med
    mindre EKORN_KREV_TLC=1 er satt (som i CI): da feiler testen.

Exit 0 = alle tester passerer. Exit 1 = minst én feilet.
"""

from __future__ import annotations

import os
import shutil
import sys
import tempfile
from pathlib import Path

ROT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROT))

import scripts.tla_sjekk as t  # noqa: E402

FIXTURE = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.2025.md"
SELSKAP = ROT / "selskap.example.yaml"


def _jar() -> Path | None:
    try:
        return t.finn_jar(None) if shutil.which("java") else None
    except t.Feil:
        return None


def _kjor(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på fixturet, med tekstbytter som innfører en feil."""
    tekst = FIXTURE.read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


# --- Uten TLC -----------------------------------------------------------------

def test_belop_tolkes() -> None:
    assert t.til_ore("12 500") == 1250000
    assert t.til_ore("−125") == -12500          # unicode-minus
    assert t.til_ore("**1 234,50**") == 123450
    assert t.til_ore("1.234") == 123400          # punktum som tusenskille
    assert t.til_ore("38.17") == 3817
    assert t.til_ore("...") is None and t.til_ore("") is None


def test_klassifisering() -> None:
    k = t.klassifiser
    assert k(2000000, "Lån fra aksjonær (innskudd)", "x", None)["type"] == "innskudd_eier"
    assert k(-500000, "Reduserer lån fra aksjonær", "x", None)["type"] == "nedbetaling_laan"
    h = k(10000000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 80000)", "x", None)
    assert (h["type"], h["belop"], h["overkurs"]) == ("kapitalforhoyelse", 10000000, 8000000), h
    assert k(-100, "Reduserer avsatt utbytte", "x", None)["type"] == "utbetaling_avsetning"
    assert k(-100, "Utbytte vedtatt i året", "x", None)["type"] == "utbytte_vedtatt"
    assert k(-100, "Betalbar skatt", "x", None)["type"] == "skatt_betalt"
    h = k(100, "Utbytte fra andre aksjer (12,5 %)", "x", None)
    assert h["type"] == "utbytte_mottatt" and h["andel"] == 1250
    h = k(6000000, "Salg av eierpost (andre aksjer, kostpris 50 000)", "x", None)
    assert (h["type"], h["kost"], h["kategori"]) == ("salg", 5000000, "andre")
    assert k(-100, "Kjøp av eierpost (datterselskap)", "x", None) == {
        "type": "kjop", "belop": 100, "kategori": "datter"}
    assert k(-100, "Kjøp av eierpost (tilknyttet selskap)", "x", None) == {
        "type": "kjop", "belop": 100, "kategori": "tilknyttet"}


def test_eierandelen_avgjoer_linjen_i_balansen() -> None:
    assert t.kategori({"selskap": "A", "eierandel_prosent": 25}) == "tilknyttet"
    assert t.kategori({"selskap": "A", "eierandel_prosent": 19.99}) == "andre"
    assert t.kategori({"selskap": "A", "eierandel_prosent": 60}) == "datter"
    assert t.kategori({"selskap": "A", "eierandel_prosent": 25, "datterselskap": True}) == "datter"
    for post in ({"selskap": "A", "eierandel_prosent": 50}, {"selskap": "A", "datterselskap": False}):
        try:
            t.kategori(post)
        except t.Feil:
            continue
        raise AssertionError(f"skulle vært avvist: {post}")


def test_feil_fortegn_og_ukjent_avvises() -> None:
    for belop, klass in [(100, "Andre driftskostnader"), (-100, "Andre finansinntekter"),
                         (-100, "Noe helt annet"), (100, "Salg av eierpost (andre aksjer)"),
                         (100, "Utbytte fra andre aksjer (25 %)"),
                         (10000000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 70000)"),
                         (10000000, "Kapitalforhøyelse"),
                         (-10000000, "Kapitalforhøyelse (aksjekapital 20000, overkurs 80000)")]:
        try:
            t.klassifiser(belop, klass, "x", None)
        except t.Feil:
            continue
        raise AssertionError(f"skulle vært avvist: {belop} {klass!r}")


def test_eierandel_fra_selskap_yaml() -> None:
    selskap = t.les_selskap(SELSKAP)
    h = t.klassifiser(100, "Utbytte fra datterselskap", "Utbytte fra Fjordheim Teknologi AS",
                      selskap)
    assert h["andel"] == 2500


def test_spor_fra_fixture() -> None:
    r = t.les_regnskap(FIXTURE)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == [
        "driftskostnad", "utbytte_mottatt", "innskudd_eier", "utbytte_vedtatt",
        "driftskostnad", "driftskostnad", "renteinntekt", "aarsslutt"]
    aap, _ = t.aapningsbalanse(r, None)
    assert aap["bank"] == 4500000 and aap["annenEK"] == 1500000 and aap["laan"] == 5000000


# --- Med TLC ------------------------------------------------------------------

def test_gyldig_aar_gaar_gjennom() -> None:
    ut = _kjor()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert b["skattekostnad"] == 6300 and b["bankinnskudd"] == 6741300
    assert b["annen_egenkapital"] == 1735000


def test_feil_sluttall_fanges() -> None:
    ut = _kjor([("| Bankinnskudd | 67 413 |", "| Bankinnskudd | 67 400 |")])
    assert any("Bankinnskudd" in a for a in ut["avvik"]), ut["avvik"]


def test_feil_skatt_fanges() -> None:
    ut = _kjor([("| Skattekostnad | 63 |", "| Skattekostnad | 64 |")])
    assert any("Skattekostnad" in a for a in ut["avvik"]), ut["avvik"]


def test_feilklassifisert_transaksjon_fanges() -> None:
    """Utbyttet til eier ført som nedbetaling av lån: lovlig forløp, men tallene
    i regnskap.md (annen egenkapital, lån) stemmer ikke lenger."""
    ut = _kjor([("| Utbytte vedtatt i året |", "| Lån fra aksjonær (nedbetaling) |")])
    assert any("Annen egenkapital" in a for a in ut["avvik"]), ut["avvik"]
    assert any("Lån fra aksjonær" in a for a in ut["avvik"]), ut["avvik"]


def test_nedbetaling_over_laanet_nektes() -> None:
    ut = _kjor([("| Utbytte til aksjonaer | -10 000 | Utbytte vedtatt i året |",
                 "| Utbytte til aksjonaer | -80 000 | Lån fra aksjonær (nedbetaling) |")])
    assert any("tillater ikke" in a and "utestående lån" in a for a in ut["avvik"]), ut["avvik"]


def test_utbytte_uten_dekning_nektes() -> None:
    """Fri egenkapital i fjorårets balanse er 15 000."""
    ut = _kjor([("| Utbytte til aksjonaer | -10 000 |", "| Utbytte til aksjonaer | -20 000 |")])
    assert any("§ 8-1" in a for a in ut["avvik"]), ut["avvik"]


def test_avsetning_uten_dekning_nektes() -> None:
    ut = _kjor([("| Avsatt for året (styrets forslag, vedtas i protokollen) | 0 |",
                 "| Avsatt for året (styrets forslag, vedtas i protokollen) | 30 000 |")])
    assert any("kan ikke avsluttes" in a for a in ut["avvik"]), ut["avvik"]


def test_ubalansert_aapningsbalanse_fanges() -> None:
    ut = _kjor([("| Bankinnskudd | 67 413 | 45 000 |", "| Bankinnskudd | 67 413 | 44 000 |")])
    assert any("åpningsbalansen" in a for a in ut["avvik"]), ut["avvik"]


def test_saft_er_gyldig_og_feil_fanges() -> None:
    ut = _kjor()
    xml = t.bygg_saft(ut["regnskap"], ut["selskap"], ut["spor"], ut["res"], "1.30")
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "saf-t.xml"
        sti.write_text(xml, encoding="utf-8")
        gyldig, melding = t.valider_xsd(sti, "1.30")
        if gyldig is None:
            print(f"    (XSD-validering hoppet over: {melding})")
            return
        assert gyldig, melding
        # Samme hovedbok skal også være gyldig som 1.40 (påkrevd fra 2027).
        sti.write_text(t.bygg_saft(ut["regnskap"], ut["selskap"], ut["spor"], ut["res"], "1.40"),
                       encoding="utf-8")
        assert t.valider_xsd(sti, "1.40")[0], t.valider_xsd(sti, "1.40")[1]
        # En konto uten grupperingskode skal avvises av skjemaet.
        sti.write_text(xml.replace("<GroupingCode>1920</GroupingCode>", ""), encoding="utf-8")
        assert t.valider_xsd(sti, "1.30")[0] is False
    # Hovedboken går i null, og banksaldoen i SAF-T er den i regnskapet.
    assert "<TotalDebit>" in xml and xml.count("<Transaction>") == 9
    debet = xml.split("<TotalDebit>")[1].split("<")[0]
    kredit = xml.split("<TotalCredit>")[1].split("<")[0]
    assert debet == kredit, (debet, kredit)
    assert "<ClosingDebitBalance>67413.00</ClosingDebitBalance>" in xml


IKKE_KREVD = [
    ("| Bankinnskudd | 67 413 | 45 000 |", "| Bankinnskudd | 67 476 | 45 063 |"),
    ("| **Sum eiendeler** | 117 413 | 95 000 |", "| **Sum eiendeler** | 117 476 | 95 063 |"),
    ("| Betalbar skatt | 63 | 0 |", "| Betalbar skatt | 63 | 63 |"),
    ("| **Sum egenkapital og gjeld** | 117 413 | 95 000 |",
     "| **Sum egenkapital og gjeld** | 117 476 | 95 063 |"),
    ("| Skattekostnad | 63 | 0 |", "| Skattekostnad | 0 | 0 |"),
    ("| **Årsresultat** | 12 350 |", "| **Årsresultat** | 12 413 |"),
    ("| Annen egenkapital | 17 350 | 15 000 |", "| Annen egenkapital | 17 413 | 15 000 |"),
    ("| Beregnet skatt (22 %) | 63 |\n",
     "| Beregnet skatt (22 %) | 63 |\n| Avsatt skatt for 2024 som ikke kreves inn "
     "(skattebetalingsforskriften § 10-4-1) | -63 |\n"),
]


def test_skatt_som_ikke_kreves_inn() -> None:
    """63 kr i skatt for 2024 kreves ikke inn (under 100 kr): gjelden går ut mot
    skattekostnaden, uten banktransaksjon."""
    ut = _kjor(IKKE_KREVD)
    assert ut["avvik"] == [], ut["avvik"]
    assert ut["spor"][-2]["type"] == "skatt_ikke_krevd" and ut["spor"][-2]["belop"] == 6300
    assert ut["res"]["beregnet"]["skatt_ikke_krevd"] == 6300
    assert ut["res"]["beregnet"]["skattekostnad"] == 0
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            xml = sti.read_text(encoding="utf-8")
            trans = [x for x in xml.split("<Transaction>") if "som ikke kreves inn" in x]
            assert len(trans) == 1 and "<VoucherType>AARS</VoucherType>" in trans[0], trans
    # Uten raden stemmer ikke skattekostnaden, og 100 kr eller mer kreves inn.
    ut = _kjor(IKKE_KREVD[:-1])
    assert any("Skattekostnad" in a for a in ut["avvik"]), ut["avvik"]
    stor = [(g, n.replace("| 63 | 63 |", "| 63 | 100 |").replace("45 063", "45 100")
             .replace("95 063", "95 100").replace("| -63 |", "| -100 |")
             .replace("67 476", "67 513").replace("117 476", "117 513")
             .replace("12 413", "12 450").replace("17 413", "17 450")
             .replace("| Skattekostnad | 0 |", "| Skattekostnad | -37 |")) for g, n in IKKE_KREVD]
    ut = _kjor(stor)
    assert any("skatt_ikke_krevd" in a and "100 kr" in a for a in ut["avvik"]), ut["avvik"]


# 3 000 kr til vedtatt i 2025, i tillegg til de 10 000 som ble betalt. Fri egenkapital i fjor: 15 000.
VEDTATT_UBETALT = [
    ("| Annen egenkapital | 17 350 | 15 000 |", "| Annen egenkapital | 14 350 | 15 000 |"),
    ("| Avsatt utbytte | 0 | 0 |", "| Avsatt utbytte | 3 000 | 0 |"),
    ("| **Utestående avsatt utbytte 31.12** | 0 |\n",
     "| **Utestående avsatt utbytte 31.12** | 3 000 |\n"
     "| Utbytte vedtatt i året, ikke betalt per 31.12 | 3 000 |\n"),
]


def test_utbytte_vedtatt_og_ikke_betalt() -> None:
    """Gjeld til eierne uten banktransaksjon, med samme dekning som et utbytte betalt i året."""
    ut = _kjor(VEDTATT_UBETALT)
    assert ut["avvik"] == [], ut["avvik"]
    assert ut["spor"][-2]["type"] == "utbytte_vedtatt_ubetalt" and ut["spor"][-2]["belop"] == 300000
    assert ut["res"]["beregnet"]["avsatt_utbytte"] == 300000
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
    # Uten raden forklarer ingenting gjelden, og over 5 000 til er det ikke dekning for.
    ut = _kjor(VEDTATT_UBETALT[:-1])
    assert any("vsatt utbytte" in a for a in ut["avvik"]), ut["avvik"]
    ut = _kjor([(g, n.replace("3 000", "6 000").replace("14 350", "11 350")) for g, n in VEDTATT_UBETALT])
    assert any("sist godkjente" in a for a in ut["avvik"]), ut["avvik"]


TILKNYTTET = [("| Andre aksjer | 50 000 | 50 000 |",
               "| Investeringer i tilknyttet selskap | 50 000 | 50 000 |\n| Andre aksjer | 0 | 0 |")]


def test_tilknyttet_selskap() -> None:
    """Eierposten på 25 % står på linjen for tilknyttet selskap (konto 1330, kode 1332)."""
    ut = _kjor(TILKNYTTET)
    assert ut["avvik"] == [], ut["avvik"]
    assert ut["res"]["beregnet"]["investeringer_i_tilknyttet_selskap"] == 5000000
    assert ut["res"]["beregnet"]["andre_aksjer"] == 0
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            xml = sti.read_text(encoding="utf-8")
            konto = xml.split("<AccountID>1330</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCode>1332</GroupingCode>" in konto, konto
    # Et regnskap uten linjen stemmer fortsatt, med eierposten under andre aksjer.
    assert _kjor()["avvik"] == []


def _saft(ut: dict, versjon: str, mappe: str) -> Path:
    sti = Path(mappe) / f"saf-t.{versjon}.xml"
    sti.write_text(t.bygg_saft(ut["regnskap"], ut["selskap"], ut["spor"], ut["res"], versjon),
                   encoding="utf-8")
    return sti


def test_saft_innhold_henger_sammen() -> None:
    ut = _kjor()
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            xml = sti.read_text(encoding="utf-8")
            assert "<Owners>" in xml and "<OwnerID>E1</OwnerID>" in xml
            assert "01010112345" not in xml          # fødselsnummer skal aldri ut
            assert xml.count("<VoucherType>AARS</VoucherType>") >= 1
        # Feil som XSD-en ikke ser, skal innholdskontrollen fange.
        for gammel, ny, ventet in (
                ("<GroupingCode>1920</GroupingCode>", "<GroupingCode>1921</GroupingCode>", "kodeliste"),
                ("<ClosingDebitBalance>67413.00<", "<ClosingDebitBalance>67414.00<", "utgående"),
                ("<AccountID>7790</AccountID>\n<ValueDate>", "<AccountID>7791</AccountID>\n<ValueDate>",
                 "finnes ikke i kontoplanen"),
                ("<NumberOfEntries>9<", "<NumberOfEntries>8<", "NumberOfEntries")):
            assert gammel in xml, gammel
            feil_sti = Path(tmp) / "feil.xml"
            feil_sti.write_text(xml.replace(gammel, ny, 1), encoding="utf-8")
            funn = t.kontroller_saft(feil_sti, 2025)
            assert any(ventet in f for f in funn), (ventet, funn)


def test_saft_med_leverandorgjeld() -> None:
    ut = _kjor([("| Ubetalte regninger per 31.12 | 0 |", "| Ubetalte regninger per 31.12 | 1 500 |")])
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            xml = sti.read_text(encoding="utf-8")
            assert "<Suppliers>" in xml and "<SupplierID>L1</SupplierID>" in xml
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig is not False, melding


def test_skatteetatens_eksempelfiler() -> None:
    """Kontrollene skal godta Skatteetatens egne eksempelfiler: ellers er det
    kontrollen som er feil, ikke fila."""
    for versjon in ("1.30", "1.40"):
        sti = ROT / "tests" / "fixtures" / "saf-t" / f"skatteetaten-eksempel.{versjon}.xml"
        gyldig, melding = t.valider_xsd(sti, versjon)
        assert gyldig is not False, melding
        # Eksempelfilene viser til eierkontoer som ikke står i deres egen kontoplan.
        # Det er de eneste funnene, og de er riktig funnet.
        funn = t.kontroller_saft(sti)
        assert funn and all(f.startswith("Eier 1234: konto ") for f in funn), funn


def test_spesifikasjoner() -> None:
    ut = _kjor()
    md = t.bygg_spesifikasjoner(ut["regnskap"], ut["spor"], ut["res"])
    assert "## Bokføringsspesifikasjon" in md and "### 1920 Bankinnskudd" in md
    assert "Utgående saldo | | | 67 413 kr" in md
    assert "Bankeksport 2025 nr. 2" in md     # dokumentasjonshenvisning
    assert "Utbytte, vedtatt og utbetalt i året | 10 000 kr" in md
    assert "Lån fra aksjonær, innskudd | 20 000 kr" in md
    xml = t.bygg_saft(ut["regnskap"], ut["selskap"], ut["spor"], ut["res"], "1.30")
    assert "<SourceDocumentID>Bankeksport 2025 nr. 2</SourceDocumentID>" in xml


def test_bilag_fra_loggen_brukes() -> None:
    r = t.les_regnskap(FIXTURE)
    r["logg"] = [rad + ["2025/bilag/faktura-17.pdf"] if rad[1] == "Gebyr betaling" else rad
                 for rad in r["logg"]]
    spor = t.bygg_spor(r, None)
    assert [h["bilag"] for h in spor if h["beskrivelse"] == "Gebyr betaling"] == [
        "2025/bilag/faktura-17.pdf"]


SELSKAPSLAAN = ROT / "tests" / "fixtures" / "regnskap" / "selskapslaan.2025.md"


def test_selskapslaan_leses() -> None:
    """Lån fra et annet selskap: åpningsbalansen har lånet, og rentene som er lagt til
    lånet blir en hendelse uten banklinje rett før årsavslutningen."""
    r = t.les_regnskap(SELSKAPSLAAN)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == [
        "driftskostnad", "driftskostnad", "renter_lagt_til_laan", "aarsslutt"]
    assert spor[-2]["belop"] == 2500000 and spor[-2]["dato"] == "2025-12-31"
    aap, _ = t.aapningsbalanse(r, None)
    assert aap["andreLaan"] == 100000000
    assert t.egenkontroll(r, aap) == []
    for klass, inn, typ in [("Lån fra selskap (innbetaling)", True, "laan_fra_selskap"),
                            ("Lån fra selskap (nedbetaling)", False, "nedbetaling_selskapslaan"),
                            ("Renter på lån fra selskap", False, "renter_selskapslaan")]:
        assert t.klassifiser(100 if inn else -100, klass, "x", None)["type"] == typ


def test_selskapslaan_gaar_gjennom_tlc() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        tekst = SELSKAPSLAAN.read_text(encoding="utf-8")
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert ut["avvik"] == [], ut["avvik"]
        b = ut["res"]["beregnet"]
        assert b["andre_langsiktige_laan"] == 102500000 and b["rentekostnader"] == 2500000
        for versjon in ("1.30", "1.40"):
            fil = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(fil, 2025) == [], t.kontroller_saft(fil, 2025)
            gyldig, melding = t.valider_xsd(fil, versjon)
            assert gyldig in (None, True), melding
            xml = fil.read_text(encoding="utf-8")
            assert "<AccountID>2290</AccountID>" in xml
        # Uten rentene stemmer ikke lånet 31.12.
        sti.write_text(tekst.replace("| Renter lagt til lånet | 25 000 |",
                                     "| Renter lagt til lånet | 0 |"), encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("Andre langsiktige lån" in a for a in ut["avvik"]), ut["avvik"]


BANKLAAN = ROT / "tests" / "fixtures" / "regnskap" / "banklaan.2025.md"


def test_banklaan_leses() -> None:
    """Lån i banken: åpningsbalansen har lånet og de påløpte rentene, betalingene på lånet
    står for seg, og årsoppgaven fra banken gir to hendelser uten banklinje rett før
    årsavslutningen: rentene og gebyrene som er belastet lånet, og det som er påløpt 31.12."""
    r = t.les_regnskap(BANKLAAN)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == [
        "driftskostnad", "banklaan_betalt", "banklaan_betalt", "renter_banklaan",
        "renter_paaloept", "aarsslutt"]
    assert (spor[-3]["belop"], spor[-2]["belop"]) == (5200000, 450000)
    assert spor[-3]["dato"] == spor[-2]["dato"] == "2025-12-31"
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["banklaan"], aap["paalopt"]) == (100000000, 500000)
    assert t.egenkontroll(r, aap) == []
    for klass, inn, typ in [("Lån i banken (nytt lån)", True, "banklaan_opptatt"),
                            ("Lån i banken (betaling)", False, "banklaan_betalt")]:
        assert t.klassifiser(100 if inn else -100, klass, "x", None)["type"] == typ


def test_banklaan_gaar_gjennom_tlc() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        tekst = BANKLAAN.read_text(encoding="utf-8")
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert ut["avvik"] == [], ut["avvik"]
        b = ut["res"]["beregnet"]
        assert (b["gjeld_til_kredittinstitusjoner"], b["paaloepte_renter"],
                b["rentekostnader"]) == (97200000, 450000, 5150000)
        for versjon in ("1.30", "1.40"):
            fil = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(fil, 2025) == [], t.kontroller_saft(fil, 2025)
            gyldig, melding = t.valider_xsd(fil, versjon)
            assert gyldig in (None, True), melding
            xml = fil.read_text(encoding="utf-8")
            for konto in (1580, 2220, 2950):
                assert f"<AccountID>{konto}</AccountID>" in xml, konto
        # Med andre renter enn i årsoppgaven stemmer verken lånet eller rentekostnaden.
        sti.write_text(tekst.replace("| Renter og gebyrer belastet lånet | 52 000 |",
                                     "| Renter og gebyrer belastet lånet | 50 000 |"),
                       encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("Gjeld til kredittinstitusjoner" in a for a in ut["avvik"]), ut["avvik"]
        # Uten fordelingen står betalingene igjen, og året kan ikke avsluttes.
        # (De påløpte rentene står som 01.01, så ingen hendelse kommer i veien.)
        sti.write_text(tekst.replace("| Renter og gebyrer belastet lånet | 52 000 |\n", "")
                       .replace("| Påløpte renter 31.12 | 4 500 |", "| Påløpte renter 31.12 | 5 000 |"),
                       encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("ikke fordelt på avdrag og renter" in a for a in ut["avvik"]), ut["avvik"]
        # Det som står under «Lån i banken», skal være det samme som i balansen.
        sti.write_text(tekst.replace("| **Lån i banken 31.12** | 972 000 |",
                                     "| **Lån i banken 31.12** | 970 000 |"), encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("under Lån i banken" in a for a in ut["avvik"]), ut["avvik"]


KILDESKATT = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.kildeskatt.2026.md"


def _kildeskatt(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året med kildeskatt på utbytte fra utlandet, slik veiviseren
    skriver det."""
    tekst = KILDESKATT.read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


def test_kildeskatt_er_skattekostnad_uten_fradrag() -> None:
    r = t.les_regnskap(KILDESKATT)
    assert [h["type"] for h in t.bygg_spor(r, None)] == [
        "til_megler", "kjop_marked", "driftskostnad", "utbytte_marked", "kildeskatt_marked",
        "aarsslutt"]
    ut = _kildeskatt()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Utbyttet er 1 000 kr og kildeskatten 150 kr. Tre prosent regnes av hele utbyttet, og
    # det blir ingen norsk skatt: skattekostnaden er kildeskatten alene.
    assert (b["kildeskatt"], b["skattekostnad"], b["betalbar_skatt"]) == (15000, 15000, 0), b
    assert (b["skattepliktig_utbytte"], b["aarsresultat"]) == (3000, 55000), b
    assert b["underskudd_til_fremfoering_neste_aar"] == 27000, b


def test_kildeskatt_som_ikke_stemmer_fanges() -> None:
    # Et annet beløp i raden under «Skattemessig» enn i fila fra megleren.
    rad = "| Kildeskatt på utbytte fra utlandet, uten fradrag i norsk skatt (skatteloven § 16-20) | 150 |"
    ut = _kildeskatt([(rad, rad.replace("| 150 |", "| 100 |"))])
    assert any("kildeskatt" in a.lower() for a in ut["avvik"]), ut["avvik"]


FORDRING = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.fordring.2027.md"


def _fordring(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der et utbytte til gode kommer inn og et nytt står ubetalt,
    slik veiviseren skriver det."""
    tekst = FORDRING.read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


def test_utbytte_til_gode_leses() -> None:
    r = t.les_regnskap(FORDRING)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == [
        "fordring_innbetalt", "driftskostnad", "utbytte_til_gode", "aarsslutt"], spor
    assert (spor[2]["belop"], spor[2]["andel"]) == (1500000, 1000), spor[2]
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["bank"], aap["fordring"], aap["andre"]) == (4910000, 2000000, 5000000), aap


def test_utbytte_til_gode_er_inntekt_i_vedtaksaaret() -> None:
    ut = _fordring()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # 20 000 kr fra i fjor kommer inn og er ikke inntekt en gang til. Bare årets 15 000 kr er.
    assert (b["utbytte_fra_andre_aksjer"], b["kortsiktige_fordringer"]) == (1500000, 1500000), b
    assert (b["bankinnskudd"], b["aarsresultat"], b["skattepliktig_utbytte"]) == (6820000, 1410000, 45000), b


def test_utbytte_til_gode_som_ikke_stemmer_fanges() -> None:
    # Mer inn enn selskapet har til gode: modellen nekter.
    ut = _fordring([("| 20 000 | Utbytte selskapet hadde til gode |",
                     "| 25 000 | Utbytte selskapet hadde til gode |")])
    assert any("til gode" in a for a in ut["avvik"]), ut["avvik"]
    # Balansen og seksjonen «Fordringer» sier ikke det samme.
    ut = _fordring([("| **Utbytte til gode 31.12** | 15 000 |", "| **Utbytte til gode 31.12** | 10 000 |")])
    assert any("Utbytte til gode 31.12" in a for a in ut["avvik"]), ut["avvik"]
    # Et annet utbytte til gode enn det som er inntektsført.
    rad = "| Vedtatt og ikke betalt 31.12: Fjordheim Teknologi AS (eierandel 10 %) | 15 000 |"
    assert _fordring([(rad, rad.replace("| 15 000 |", "| 12 000 |"))])["avvik"]
    # Uten eierandelen kan ikke utbyttet føres.
    try:
        _fordring([(rad, rad.replace(" (eierandel 10 %)", ""))])
    except t.Feil as e:
        assert "eierandelen" in str(e), e
    else:
        raise AssertionError("raden uten eierandel ble godtatt")


SALGSSUM = {aar: ROT / "tests" / "fixtures" / "regnskap" / f"regnskap.salgssum.{aar}.md"
            for aar in (2026, 2027)}


def _salgssum(aar: int, endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året aksjene selges uten betaling (2026), eller året etter, når
    salgssummen kommer inn (2027), slik veiviseren skriver dem."""
    tekst = SALGSSUM[aar].read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


def test_salgssum_til_gode_leses() -> None:
    r = t.les_regnskap(SALGSSUM[2026])
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == ["driftskostnad", "salg_paa_kreditt", "aarsslutt"], spor
    assert (spor[1]["belop"], spor[1]["kost"], spor[1]["kategori"]) == (8000000, 5000000, "andre"), spor[1]
    r = t.les_regnskap(SALGSSUM[2027])
    assert [h["type"] for h in t.bygg_spor(r, None)] == [
        "salgssum_innbetalt", "driftskostnad", "aarsslutt"]
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["bank"], aap["salgssum"], aap["fordring"], aap["andre"]) == (4910000, 8000000, 0, 0), aap
    # En del betalt: resten står til gode, og begge tallene står i betegnelsen.
    h = t.klassifiser(3000000, "Salg av eierpost (andre aksjer, kostpris 50000, til gode 50000)",
                      "Oppgjør aksjer", None)
    assert h == {"type": "salg_delvis_betalt", "belop": 3000000, "tilGode": 5000000,
                 "kost": 5000000, "kategori": "andre"}, h
    try:
        t.klassifiser(3000000, "Salg av eierpost (andre aksjer, til gode 50000)", "Oppgjør", None)
    except t.Feil as e:
        assert "mangler kostpris eller det som står til gode" in str(e), e
    else:
        raise AssertionError("salget uten kostpris ble godtatt")


def test_salgssum_til_gode_gir_gevinsten_i_salgsaaret() -> None:
    ut = _salgssum(2026)
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["gevinst_ved_realisasjon_av_aksjer"], b["kortsiktige_fordringer"], b["andre_aksjer"]) == (
        3000000, 8000000, 0), b
    assert (b["bankinnskudd"], b["aarsresultat"]) == (4910000, 2910000), b
    # Året etter kommer pengene inn, og det er ikke en gevinst en gang til.
    ut = _salgssum(2027)
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["gevinst_ved_realisasjon_av_aksjer"], b["kortsiktige_fordringer"]) == (0, 0), b
    assert (b["bankinnskudd"], b["aarsresultat"]) == (12820000, -90000), b
    # Salgssummen står på sin egen konto i hovedboken.
    assert ut["res"]["ib"][1575] == 8000000 and not ut["res"]["ub"].get(1575), ut["res"]


def test_salgssum_som_ikke_stemmer_fanges() -> None:
    # Mer inn enn selskapet har til gode: modellen nekter.
    ut = _salgssum(2027, [("| 80 000 | Salgssum selskapet hadde til gode |",
                           "| 85 000 | Salgssum selskapet hadde til gode |")])
    assert any("salgssummen selskapet har til gode" in a for a in ut["avvik"]), ut["avvik"]
    # Balansen og seksjonen «Fordringer» sier ikke det samme.
    ut = _salgssum(2026, [("| **Salgssum til gode 31.12** | 80 000 |",
                           "| **Salgssum til gode 31.12** | 70 000 |")])
    assert any("Salgssum til gode 31.12" in a for a in ut["avvik"]), ut["avvik"]
    # En annen salgssum enn den gevinsten er regnet av.
    rad = "| Solgt og ikke betalt 31.12: Fjordheim Teknologi AS (andre aksjer, kostpris 50000) | 80 000 |"
    assert _salgssum(2026, [(rad, rad.replace("| 80 000 |", "| 75 000 |"))])["avvik"]
    # En kostpris større enn det som står på linjen: modellen nekter.
    ut = _salgssum(2026, [(rad, rad.replace("kostpris 50000", "kostpris 60000"))])
    assert any("Kostprisen" in a for a in ut["avvik"]), ut["avvik"]
    # Uten kostprisen kan ikke salget føres.
    try:
        _salgssum(2026, [(rad, rad.replace(", kostpris 50000", ""))])
    except t.Feil as e:
        assert "kostprisen" in str(e), e
    else:
        raise AssertionError("raden uten kostpris ble godtatt")


UTLAAN = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.utlaan.2027.md"


def _utlaan(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der selskapet har et lån til datterselskapet: det låner ut
    mer, får avdrag og renter, og rentene som ikke er betalt, legges til lånet."""
    tekst = UTLAAN.read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


NEDSKRIVNING = {aar: ROT / "tests" / "fixtures" / "regnskap" / f"regnskap.nedskrivning.{aar}.md"
                for aar in (2026, 2027)}
NEDSKRIVNING["salg"] = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.nedskrivning.salg.2027.md"
NEDSKREVET_RAD = "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 0 | 30 000 |"
SOLGT_NEDSKREVET_RAD = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 30 000 | 0 |"


def _nedskrivning(aar: int | str, endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året aksjene i et annet selskap skrives ned (2026), året etter,
    når en del av nedskrivningen føres tilbake (2027), eller året etter når aksjene i stedet
    selges ("salg"), slik veiviseren skriver dem."""
    tekst = NEDSKRIVNING[aar].read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


def test_nedskrivning_av_aksjer_leses() -> None:
    r = t.les_regnskap(NEDSKRIVNING[2026])
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == ["driftskostnad", "nedskrivning_eierpost", "aarsslutt"], spor
    assert (spor[1]["belop"], spor[1]["kategori"]) == (3000000, "andre"), spor[1]
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["andre"], aap["nedAndre"], aap["datter"], aap["nedDatter"]) == (5000000, 0, 4000000, 0), aap
    # Året etter: linjen viser 20 000 kr, og kostprisen er den og nedskrivningen til sammen.
    r = t.les_regnskap(NEDSKRIVNING[2027])
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == ["driftskostnad", "reversering_eierpost", "aarsslutt"], spor
    assert (spor[1]["belop"], spor[1]["kategori"]) == (1500000, "andre"), spor[1]
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["andre"], aap["nedAndre"]) == (5000000, 3000000), aap


def test_nedskrivning_av_aksjer_er_kostnad_uten_fradrag() -> None:
    ut = _nedskrivning(2026)
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["nedskrivning_av_finansielle_eiendeler"], b["andre_aksjer"], b["aksjer_i_datterselskap"]) == (
        3000000, 2000000, 4000000), b
    assert (b["aarsresultat"], b["skattekostnad"]) == (-3090000, 0), b
    # Nedskrivningen står mot kontoen for aksjene i hovedboken.
    assert ut["res"]["ub"][1350] == 2000000 and ut["res"]["ib"][1350] == 5000000, ut["res"]
    # Året etter føres halvparten tilbake, og det er ikke skattepliktig inntekt.
    ut = _nedskrivning(2027)
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["reversering_av_nedskrivning"], b["andre_aksjer"]) == (1500000, 3500000), b
    assert (b["aarsresultat"], b["skattekostnad"]) == (1410000, 0), b
    assert ut["res"]["ib"][1350] == 2000000 and ut["res"]["ub"][1350] == 3500000, ut["res"]


def test_nedskrivning_som_ikke_stemmer_fanges() -> None:
    # Mer enn aksjene står til: modellen nekter.
    ut = _nedskrivning(2026, [(NEDSKREVET_RAD, NEDSKREVET_RAD.replace("30 000", "60 000"))])
    assert any("større enn det aksjene står til" in a for a in ut["avvik"]), ut["avvik"]
    # Et annet beløp enn det resultatet og balansen bygger på.
    assert _nedskrivning(2026, [(NEDSKREVET_RAD, NEDSKREVET_RAD.replace("30 000", "25 000"))])["avvik"]
    # En rad som ikke går opp, som fører mer tilbake enn det som er skrevet ned, eller som
    # mangler linjen aksjene står på.
    rad = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 15 000 | 0 | 15 000 |"
    for aar, gammel, ny, bit in [
            (2026, NEDSKREVET_RAD, "| Fjordheim Teknologi AS (andre aksjer) | 0 | 30 000 | 0 | 0 | 20 000 |", "går ikke opp"),
            (2027, rad, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 35 000 | 0 | -5 000 |", "går ikke opp"),
            (2027, rad, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 15 000 | 15 000 |", "fem beløp"),
            (2027, rad, "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 15 000 | 15 000 |", "ikke noe salg"),
            (2026, NEDSKREVET_RAD, "| Fjordheim Teknologi AS | 0 | 30 000 | 0 | 0 | 30 000 |", "mangler linjen")]:
        try:
            _nedskrivning(aar, [(gammel, ny)])
        except t.Feil as e:
            assert bit in str(e), e
        else:
            raise AssertionError(f"raden ble godtatt: {ny}")


def test_salg_av_nedskrevne_aksjer_leses() -> None:
    r = t.les_regnskap(NEDSKRIVNING["salg"])
    spor = t.bygg_spor(r, None)
    # Nedskrivningen på aksjene går ut rett før salget, på samme dag.
    assert [h["type"] for h in spor] == ["driftskostnad", "reversering_eierpost", "salg", "aarsslutt"], spor
    assert (spor[1]["belop"], spor[1]["kategori"], spor[1]["dato"]) == (3000000, "andre", spor[2]["dato"]), spor[1]
    assert (spor[2]["belop"], spor[2]["kost"]) == (2500000, 5000000), spor[2]


def test_salg_av_nedskrevne_aksjer_tar_nedskrivningen_med_seg() -> None:
    ut = _nedskrivning("salg")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Tapet mot kostprisen er 25 000 kr, og nedskrivningen på 30 000 kr er ført tilbake:
    # til sammen 5 000 kr over det aksjene sto til. Ingen av delene virker på skatten.
    assert (b["tap_ved_realisasjon_av_aksjer"], b["reversering_av_nedskrivning"], b["andre_aksjer"]) == (
        2500000, 3000000, 0), b
    assert (b["aarsresultat"], b["skattekostnad"]) == (410000, 0), b
    assert ut["res"]["ib"][1350] == 2000000 and ut["res"].get("ub", {}).get(1350, 0) == 0, ut["res"]
    # Ført tilbake 31.12 i stedet: da var aksjene fortsatt skrevet ned da de ble solgt.
    feil = SOLGT_NEDSKREVET_RAD.replace("| 0 | 30 000 | 0 |", "| 30 000 | 0 | 0 |")
    assert any("større enn det som står" in a for a in _nedskrivning("salg", [(SOLGT_NEDSKREVET_RAD, feil)])["avvik"])
    # Nedskrivningen står igjen etter at aksjene er solgt.
    feil = SOLGT_NEDSKREVET_RAD.replace("| 0 | 30 000 | 0 |", "| 0 | 0 | 30 000 |")
    assert _nedskrivning("salg", [(SOLGT_NEDSKREVET_RAD, feil)])["avvik"]


# Selskapet i tests/fixtures/regnskap/regnskap.nedskrivning.foerste.2026.md: aksjene i Fjordheim
# kostet 50 000 kr og var skrevet ned med 30 000 kr før det første året i Ekorn. Syntetisk.
SELSKAP_NEDSKREVET = """
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  aksjekapital: 30000
aapningsbalanse:
  bankinnskudd: 50000
  annen_egenkapital: 80000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 50000
    nedskrevet: 30000
  - selskap: "Nordlys Drift AS"
    org_nummer: "912345678"
    eierandel_prosent: 60
    kostpris: 40000
"""


def _foerste_aar(selskap: str = SELSKAP_NEDSKREVET, endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på et første år uten fjorårstall, der åpningsbalansen og
    nedskrivningen 01.01 kommer fra selskap.yaml."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.nedskrivning.foerste.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(selskap, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_aksjer_skrevet_ned_foer_det_foerste_aaret() -> None:
    ut = _foerste_aar()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Aksjene står til kostprisen minus nedskrivningen fra selskap.yaml, og året endrer den ikke.
    assert (b["andre_aksjer"], b["aksjer_i_datterselskap"], b["aarsresultat"]) == (2000000, 4000000, -90000), b
    assert ut["res"]["ib"][1350] == 2000000 and ut["res"]["ub"][1350] == 2000000, ut["res"]
    # Regnskapet og selskap.yaml må si det samme om nedskrivningen 01.01.
    rad = "| Fjordheim Teknologi AS (andre aksjer) | 30 000 | 0 | 0 | 0 | 30 000 |"
    for selskap, endringer in [
            (SELSKAP_NEDSKREVET, [(rad, rad.replace("30 000", "20 000"))]),
            (SELSKAP_NEDSKREVET.replace("    nedskrevet: 30000\n", "").replace("80000", "110000"), [])]:
        try:
            _foerste_aar(selskap, endringer)
        except t.Feil as e:
            assert "fjordheim teknologi as" in str(e).lower() and "selskap.yaml" in str(e), e
        else:
            raise AssertionError("nedskrivningen 01.01 ble godtatt uten å stemme med selskap.yaml")


SELSKAP_KAPITAL = """
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 60
  - navn: "Ola Eier"
    antall_aksjer: 40
aapningsbalanse:
  bankinnskudd: 30000
kapitalendringer:
  - type: nye_aksjer
    vedtatt: 2026-04-02
    registrert: 2026-05-12
    aksjekapital: 30000
    overkurs: 70000
    nye_aksjer:
      - aksjonaer: "Kari Eier"
        antall: 60
      - aksjonaer: "Ola Eier"
        antall: 40
"""


def _kapital(selskap: str = SELSKAP_KAPITAL, endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året med en kapitalforhøyelse, mot selskap.yaml."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.kapital.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(selskap, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_kapitalforhoyelse() -> None:
    ut = _kapital()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Aksjeinnskuddene er aksjekapital og overkurs, ikke inntekt og ikke annen egenkapital.
    assert (b["aksjekapital"], b["overkursfond"], b["annen_egenkapital"], b["aarsresultat"]) == (
        6000000, 7000000, -90000, -90000), b
    assert ut["res"]["ub"][2000] == -6000000 and ut["res"]["ub"][2020] == -7000000, ut["res"]["ub"]
    # selskap.yaml og regnskapet må si det samme om forhøyelsen.
    uten = SELSKAP_KAPITAL.split("kapitalendringer:")[0]
    assert any("selskap.yaml har ingen" in a for a in _kapital(uten)["avvik"])
    annen = SELSKAP_KAPITAL.replace("    aksjekapital: 30000", "    aksjekapital: 15000").replace("70000", "85000")
    assert any("30 000 kr" in a and "15 000 kr" in a for a in _kapital(annen)["avvik"])
    sent = SELSKAP_KAPITAL.replace("registrert: 2026-05-12", "registrert: 2026-04-20")
    assert any("§ 10-9" in a and "21.04.2026" in a for a in _kapital(sent)["avvik"])
    # Delingen i loggen er det modellen fører: en annen deling gir et annet regnskap.
    rad = "Kapitalforhøyelse (aksjekapital 12000, overkurs 28000)"
    feil = _kapital(endringer=[(rad, "Kapitalforhøyelse (aksjekapital 20000, overkurs 20000)")])["avvik"]
    assert any("Aksjekapital" in a for a in feil) and any("Overkurs" in a for a in feil), feil


SELSKAP_OVERKURS = """
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  aksjekapital: 30000
  innbetalt_overkurs: 100000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 60
  - navn: "Ola Eier"
    antall_aksjer: 40
aapningsbalanse:
  bankinnskudd: 150000
  overkursfond: 100000
  annen_egenkapital: 20000
kapitalendringer:
  - type: overkurs_tilbakebetalt
    vedtatt: 2026-06-10
    belop: 60000
"""


SELSKAP_BLANDET = """
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  stiftelsesaar: 2020
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 100
aapningsbalanse:
  bankinnskudd: 50000
  annen_egenkapital: 90000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 30
    kostpris: 50000
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 100
    kostpris: 20000
"""


def test_utbytte_fra_begge_sider_av_90_prosent() -> None:
    """Et år med utbytte både fra et heleid datterselskap og fra en eierpost på 30 %."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.utbytte-blandet.2026.md").read_text(encoding="utf-8")
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_BLANDET, encoding="utf-8")
        ut = t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Begge utbyttene står på samme linje. Bare de 100 000 kr fra eierposten på 30 % gir sjablonen.
    assert (b["utbytte_fra_datterselskap"], b["skattepliktig_utbytte"], b["skattekostnad"]) == (110000000, 300000, 46200), b


SELSKAP_UTEN_FRADRAG = """
selskap:
  navn: "Test Holding AS"
  org_nummer: "999999999"
  stiftelsesaar: 2020
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Eier"
    antall_aksjer: 100
aapningsbalanse:
  bankinnskudd: 50000
  annen_egenkapital: 40000
eierposter:
  - selskap: "Alfa AS"
    org_nummer: "912345678"
    eierandel_prosent: 100
    kostpris: 20000
"""


def _uten_fradrag(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året med forsinkelsesgebyr og tvangsmulkt ført uten fradrag."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.uten-fradrag.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_UTEN_FRADRAG, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_kostnad_uten_fradrag() -> None:
    k = t.klassifiser
    h = k(-134000, "Andre driftskostnader uten fradrag", "Forsinkelsesgebyr Regnskapsregisteret", None)
    assert (h["type"], h["belop"]) == ("kostnad_uten_fradrag", 134000), h
    assert k(-90000, "Andre driftskostnader", "Gebyr nettbank", None)["type"] == "driftskostnad"
    ut = _uten_fradrag()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Begge kostnadene står i resultatet, og bare bankgebyret på 900 kr er trukket fra i skatten.
    assert (b["andre_driftskostnader"], b["kostnader_uten_fradrag"], b["skattepliktig_inntekt_foer_fradrag"], b["skattekostnad"]) == (
        290800, 200800, 410000, 90200), b
    assert ut["res"]["ub"][7791] == 200800 and ut["res"]["ub"][7790] == 90000, ut["res"]["ub"]
    # Ført som en vanlig kostnad gir mulkten fradrag, og da stemmer ikke skatten i regnskapet.
    rad = "| 2026-09-10 | Tvangsmulkt Skatteetaten | -668 | Andre driftskostnader uten fradrag |"
    feil = _uten_fradrag([(rad, rad.replace(" uten fradrag", ""))])["avvik"]
    assert any("Skattekostnad" in a for a in feil) and any("uten fradrag" in a for a in feil), feil


SELSKAP_RENTE_AV_SKATT = SELSKAP_UTEN_FRADRAG.replace("annen_egenkapital: 40000", "annen_egenkapital: 35000\n  betalbar_skatt: 5000").replace(
    "eierandel_prosent: 100", "eierandel_prosent: 10")


def _rente_av_skatt(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der skatten for i fjor er betalt med rentetillegg."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.rente-av-skatt.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_RENTE_AV_SKATT, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_rente_av_skatt() -> None:
    k = t.klassifiser
    h = k(-5800, "Renter på skatt uten fradrag", "Skatteetaten restskatt 2025", None)
    assert (h["type"], h["belop"]) == ("rente_av_skatt", 5800), h
    assert k(-5800, "Rentekostnader", "Debetrenter", None)["type"] == "debetrente"
    assert "betalbar_skatt: 5000" in SELSKAP_RENTE_AV_SKATT and "eierandel_prosent: 10\n" in SELSKAP_RENTE_AV_SKATT
    ut = _rente_av_skatt()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Rentene står i resultatet, og bare bankgebyret på 900 kr er trukket fra i skatten.
    assert (b["rentekostnader"], b["renter_paa_skatt"], b["skattepliktig_inntekt_foer_fradrag"], b["skattekostnad"], b["betalbar_skatt"]) == (
        5800, 5800, 410000, 90200, 90200), b
    assert ut["res"]["ub"][8155] == 5800 and ut["res"]["ub"][8150] == 0, ut["res"]["ub"]
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2026) == [], t.kontroller_saft(sti, 2026)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            konto = sti.read_text(encoding="utf-8").split("<AccountID>8155</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCategory>finanskostnad</GroupingCategory>" in konto and "<GroupingCode>8150</GroupingCode>" in konto, konto
    # Ført som en vanlig rentekostnad gir rentetillegget fradrag, og da stemmer ikke skatten i regnskapet.
    rad = "| 2026-10-20 | Skatteetaten restskatt 2025 | -58 | Renter på skatt uten fradrag |"
    feil = _rente_av_skatt([(rad, rad.replace("Renter på skatt uten fradrag", "Rentekostnader"))])["avvik"]
    assert any("Skattekostnad" in a for a in feil) and any("Renter på skatt" in a for a in feil), feil


def _skatt_til_gode(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der forskuddsskatten var større enn skatten."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.skatt-til-gode.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_RENTE_AV_SKATT, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_skatt_til_gode() -> None:
    k = t.klassifiser
    assert k(-300000, "Skatt til gode", "Skatteetaten forskuddsskatt 2. termin", None) == {"type": "skatt_for_mye", "belop": 300000}
    assert k(300000, "Skatt til gode", "Skatteetaten tilbakebetaling", None) == {"type": "skatt_tilbake", "belop": 300000}
    h = k(3400, "Renter på tilbakebetalt skatt", "Skatteetaten tilbakebetaling", None)
    assert (h["type"], h["belop"]) == ("rente_skatt_tilbake", 3400), h
    assert k(-5800, "Renter på skatt uten fradrag", "Skatteetaten restskatt 2025", None)["type"] == "rente_av_skatt"
    ut = _skatt_til_gode()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Rentene står i finansinntektene, og bare rentene fra banken på 5 000 kr er skattepliktige.
    assert (b["andre_finansinntekter"], b["renter_paa_tilbakebetalt_skatt"], b["skattepliktig_inntekt_foer_fradrag"], b["skattekostnad"], b["betalbar_skatt"]) == (
        503400, 3400, 410000, 90200, 90200), b
    assert ut["res"]["ub"][8055] == -3400 and ut["res"]["ub"][8050] == -500000 and ut["res"]["ub"][1579] == 0, ut["res"]["ub"]
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2026) == [], t.kontroller_saft(sti, 2026)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            konto = sti.read_text(encoding="utf-8").split("<AccountID>8055</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCategory>finansinntekt</GroupingCategory>" in konto and "<GroupingCode>8050</GroupingCode>" in konto, konto
    # Ført som en vanlig renteinntekt er rentene skattepliktige, og da stemmer ikke skatten i regnskapet.
    rad = "| 2026-10-20 | Skatteetaten tilbakebetaling | 34 | Renter på tilbakebetalt skatt |"
    feil = _skatt_til_gode([(rad, rad.replace("Renter på tilbakebetalt skatt", "Andre finansinntekter"))])["avvik"]
    assert any("Skattekostnad" in a for a in feil) and any("Renter på tilbakebetalt skatt" in a for a in feil), feil
    # Uten tilbakebetalingen står skatten til gode 31.12, og året kan ikke avsluttes.
    tilbake = "| 2026-10-20 | Skatteetaten tilbakebetaling | 3 000 | Skatt til gode |\n"
    feil = _skatt_til_gode([(tilbake, "")])["avvik"]
    assert any("skatt til gode 31.12" in a for a in feil), feil


def _skatt_fastsatt(navn: str, endringer: list[tuple[str, str]] = (), start: str = "skatt-fastsatt-") -> dict:
    """Kjører sporsjekken på et år der fjorårets skatt ble fastsatt annerledes enn avsatt."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / f"regnskap.{start}{navn}.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_RENTE_AV_SKATT, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_skatt_fastsatt() -> None:
    k = t.klassifiser
    assert k(-50000, "Skatt fastsatt høyere enn avsatt", "Skatteetaten restskatt", None) == {"type": "skatt_fastsatt_hoyere", "belop": 50000}
    assert k(50000, "Skatt fastsatt lavere enn avsatt", "Skatteetaten tilbakebetaling", None) == {"type": "skatt_fastsatt_tilbake", "belop": 50000}
    # Fastsatt 500 kr høyere, og betalt: skattekostnaden er årets skatt og de 500.
    ut = _skatt_fastsatt("hoyere")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"], b["skattepliktig_inntekt_foer_fradrag"]) == (50000, 140200, 90200, 410000), b
    assert ut["res"]["ub"][8300] == 140200 and ut["res"]["ub"][2500] == -90200, ut["res"]["ub"]
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2026) == [], t.kontroller_saft(sti, 2026)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
    # Fastsatt 1 000 kr lavere: resten går ut av balansen uten en linje i banken.
    ut = _skatt_fastsatt("lavere")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"]) == (-100000, -9800, 90200), b
    # Fastsatt 1 000 kr lavere: 500 kommer tilbake med renter, og 500 går ut av balansen.
    # Skatteoppgjøret kom tidlig, og en termin ble betalt etterpå: resten går ut av balansen
    # samme dag som pengene kom tilbake, så den senere betalingen er betalt for mye.
    ut = _skatt_fastsatt("tidlig")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"]) == (-300000, -209800, 90200), b
    ut = _skatt_fastsatt("tilbake")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"], b["renter_paa_tilbakebetalt_skatt"]) == (-100000, -9800, 90200, 1000), b
    # Fastsatt 500 kr høyere mens selskapet hadde 1 000 kr til gode: bare 500 kommer tilbake.
    ut = _skatt_fastsatt("mindre-tilbake")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"]) == (50000, 140200, 90200), b
    assert ut["res"]["ub"][1579] == 0 and ut["res"]["ub"][8300] == 140200, ut["res"]["ub"]
    # Fastsatt 1 500 kr høyere mens selskapet hadde 1 000 kr til gode: 500 kr betales.
    ut = _skatt_fastsatt("restskatt-til-gode")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"]) == (150000, 240200, 90200), b
    # Avsatt 5 000 kr, fastsatt til 63 kr: 4 937 er for mye avsatt, og de 63 kreves ikke inn.
    ut = _skatt_fastsatt("under-100")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skatt_ikke_krevd"], b["skattekostnad"], b["betalbar_skatt"]) == (-493700, 6300, -409800, 90200), b
    # Er det 100 kr igjen å betale, kreves det inn.
    feil = _skatt_fastsatt("under-100", [("| -4 937 |", "| -4 900 |"), ("| -63 |", "| -100 |")])["avvik"]
    assert any("igjen å betale, er under 100 kr" in a for a in feil), feil
    # 4 950 av 5 000 kr er betalt: de siste 50 kreves ikke inn.
    ut = _skatt_fastsatt("under-100", start="restskatt-")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skatt_ikke_krevd"], b["skattekostnad"], b["betalbar_skatt"]) == (0, 5000, 85200, 90200), b
    # 50 kr til gode kommer ikke tilbake, og er skattekostnad.
    ut = _skatt_fastsatt("under-100", start="skatt-til-gode-")
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    assert (b["skatt_fastsatt_endring"], b["skattekostnad"], b["betalbar_skatt"]) == (5000, 95200, 90200), b
    assert ut["res"]["ub"][1579] == 0, ut["res"]["ub"]
    # Uten raden står de 500 fortsatt til gode 31.12, og året kan ikke avsluttes.
    rad = "| For lite (+) / for mye (−) avsatt skatt for 2025 (skatteoppgjøret) | 500 |\n"
    feil = _skatt_fastsatt("mindre-tilbake", [(rad, "")])["avvik"]
    assert any("skatt til gode 31.12" in a for a in feil), feil
    # Uten raden under «Skattemessig» er de 500 som kom tilbake alt, og skatten står igjen i balansen.
    rad = "| For lite (+) / for mye (−) avsatt skatt for 2025 (skatteoppgjøret) | -1 000 |\n"
    feil = _skatt_fastsatt("tilbake", [(rad, "")])["avvik"]
    assert any("Betalbar skatt" in a for a in feil), feil
    # Ført som betaling av skatt selskapet ikke skylder, nektes linjen.
    rad = "| 2026-09-20 | Skatteetaten restskatt | -500 | Skatt fastsatt høyere enn avsatt |"
    feil = _skatt_fastsatt("hoyere", [(rad, rad.replace("Skatt fastsatt høyere enn avsatt", "Betalbar skatt"))])["avvik"]
    assert any("betalbar skatt" in a.lower() for a in feil), feil
    # En skatt fastsatt til 0 fører ikke modellen: da kan selskapet ha et underskudd den ikke kjenner.
    rad = "| For lite (+) / for mye (−) avsatt skatt for 2025 (skatteoppgjøret) | -1 000 |"
    feil = _skatt_fastsatt("tilbake", [(rad, rad.replace("-1 000", "-5 000"))])["avvik"]
    assert any("over 0" in a for a in feil), feil


SELSKAP_MOTREGNING = """
selskap:
  navn: "Eksempel Holding AS"
  org_nummer: "123456789"
  stiftelsesaar: 2022
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Nordmann"
    antall_aksjer: 1000
aapningsbalanse:
  bankinnskudd: 20000
  annen_egenkapital: 490000
  andre_langsiktige_laan: 1000000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 25
    kostpris: 1000000
  - selskap: "Bakke Invest AS"
    org_nummer: "912345678"
    eierandel_prosent: 10
    kostpris: 500000
laangivere:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
"""


def _motregning(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der utbytte til gode er gjort opp mot lånet fra selskap."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.motregning.2025.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_MOTREGNING, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_motregning_mot_laan_fra_selskap() -> None:
    ut = _motregning()
    assert ut["avvik"] == [], ut["avvik"]
    typer = [h["type"] for h in ut["spor"]]
    # Utbyttet blir til gode før det gjøres opp mot lånet.
    assert typer.index("utbytte_til_gode") < typer.index("fordring_motregnet"), typer
    b = ut["res"]["beregnet"]
    # Utbyttet er inntekt, ingenting står til gode, og lånet er gått ned uten at banken er rørt.
    assert (b["utbytte_fra_datterselskap"], b["kortsiktige_fordringer"], b["andre_langsiktige_laan"], b["bankinnskudd"]) == (
        20000000, 0, 82500000, 1970000), b
    assert ut["res"]["ub"][2290] == -82500000 and ut["res"]["ub"].get(1570, 0) == 0, ut["res"]["ub"]
    # Uten motregningen stemmer verken lånet eller det som står til gode.
    rad = "| Motregnet mot utbytte til gode | -200 000 |"
    feil = _motregning([(rad + "\n", "")])["avvik"]
    assert any("lån" in a.lower() for a in feil), feil
    # Mer enn det selskapet har til gode kan ikke gjøres opp.
    feil = _motregning([(rad, rad.replace("-200 000", "-200 001"))])["avvik"]
    assert any("Motregningen er større" in a for a in feil), feil


SELSKAP_KORTSIKTIG = """
selskap:
  navn: "Eksempel Holding AS"
  org_nummer: "123456789"
  stiftelsesaar: 2022
  aksjekapital: 30000
aksjonaerer:
  - navn: "Kari Nordmann"
    antall_aksjer: 1000
aapningsbalanse:
  bankinnskudd: 20000
  annen_egenkapital: -10000
  andre_langsiktige_laan: 1000000
eierposter:
  - selskap: "Fjordheim Teknologi AS"
    org_nummer: "987654321"
    eierandel_prosent: 10
    kostpris: 1000000
laangivere:
  - selskap: "Långiver Eiendom AS"
    org_nummer: "911111128"
"""


def _kortsiktig(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der lånet fra selskap ble kortsiktig: årets tall står på
    raden under kortsiktig gjeld, og fjorårets på raden under langsiktig."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.selskapslaan-kortsiktig.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_KORTSIKTIG, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_laan_fra_selskap_som_er_blitt_kortsiktig() -> None:
    ut = _kortsiktig()
    assert ut["avvik"] == [], ut["avvik"]
    # Lånet er ett felt, hvilken rad det enn står på: 1 025 000 inn i året og 1 050 000 ut.
    assert ut["res"]["beregnet"]["andre_langsiktige_laan"] == 105000000, ut["res"]["beregnet"]
    assert ut["res"]["ib"][2290] == -102500000 and ut["res"]["ub"][2290] == -105000000, ut["res"]
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2026) == [], t.kontroller_saft(sti, 2026)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            konto = sti.read_text(encoding="utf-8").split("<AccountID>2290</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCategory>kortsiktigGjeld</GroupingCategory>" in konto and "<GroupingCode>2990</GroupingCode>" in konto, konto
    # Et tall som ikke stemmer på raden under kortsiktig gjeld, fanges.
    rad = "| Lån fra selskap (kortsiktig) | 1 050 000 | 0 |"
    feil = _kortsiktig([(rad, rad.replace("1 050 000", "1 050 001"))])["avvik"]
    assert any("lån" in a.lower() for a in feil), feil
    # Og fjorårets tall på raden under langsiktig gjeld er åpningsbalansen.
    rad = "| Andre langsiktige lån | 0 | 1 025 000 |"
    feil = _kortsiktig([(rad, rad.replace("1 025 000", "1 020 000"))])["avvik"]
    assert feil, "en åpningsbalanse som ikke stemmer, skal fanges"


SELSKAP_KONSERN = SELSKAP_KORTSIKTIG.replace(
    'selskap: "Fjordheim Teknologi AS"\n    org_nummer: "987654321"\n    eierandel_prosent: 10',
    'selskap: "Datter Drift AS"\n    org_nummer: "911111128"\n    eierandel_prosent: 100',
).replace('selskap: "Långiver Eiendom AS"', 'selskap: "Datter Drift AS"')


def _konsernlaan(endringer: list[tuple[str, str]] = (), fixtur: str = "regnskap.konsernlaan.2025.md") -> dict:
    """Kjører sporsjekken på året med lån fra et datterselskap: rentene står på linjen for
    rentekostnad til foretak i samme konsern."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / fixtur).read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(SELSKAP_KONSERN, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_renter_til_selskap_i_samme_konsern() -> None:
    assert "Datter Drift AS" in SELSKAP_KONSERN and "Fjordheim" not in SELSKAP_KONSERN
    ut = _konsernlaan()
    assert ut["avvik"] == [], ut["avvik"]
    # 5 000 kr betalt fra kontoen og 25 000 kr lagt til lånet: alt på konto 8130.
    assert ut["res"]["beregnet"]["rentekostnad_til_foretak_i_samme_konsern"] == 3000000, ut["res"]["beregnet"]
    assert ut["res"]["beregnet"]["rentekostnader"] == 0, ut["res"]["beregnet"]
    assert ut["res"]["ub"][8130] == 3000000 and ut["res"]["ub"][8150] == 0, ut["res"]["ub"]
    with tempfile.TemporaryDirectory() as tmp:
        for versjon in ("1.30", "1.40"):
            sti = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(sti, 2025) == [], t.kontroller_saft(sti, 2025)
            gyldig, melding = t.valider_xsd(sti, versjon)
            assert gyldig in (None, True), melding
            xml = sti.read_text(encoding="utf-8")
            gjeld = xml.split("<AccountID>2290</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCategory>langsiktigGjeld</GroupingCategory>" in gjeld and "<GroupingCode>2260</GroupingCode>" in gjeld, gjeld
            rente = xml.split("<AccountID>8130</AccountID>")[1].split("</Account>")[0]
            assert "<GroupingCategory>finanskostnad</GroupingCategory>" in rente and "<GroupingCode>8130</GroupingCode>" in rente, rente
    # Rentene flyttet til linjen for andre rentekostnader, mens loggen og overskriften
    # sier konsern, fanges.
    feil = _konsernlaan([("| Rentekostnad til foretak i samme konsern | 30 000 | 0 |", "| Rentekostnad til foretak i samme konsern | 0 | 0 |"),
                         ("| Rentekostnader | 0 | 0 |", "| Rentekostnader | 30 000 | 0 |")])["avvik"]
    assert any("rentekostnad" in a.lower() for a in feil), feil


def test_rentebegrensning_er_ikke_bokfoering() -> None:
    """«Rentebegrensning» i regnskap.md er opplysninger til skattemeldingen. Tabellen over
    netto rentekostnader i konsernet har beløp, men de er ikke transaksjoner: sporsjekken gir
    de samme tallene som uten den."""
    fixtur = "regnskap.rentebegrensning-selv.2025.md"
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / fixtur).read_text(encoding="utf-8")
    assert "## Rentebegrensning" in tekst and "| Datter Drift AS | 911111128 | -30 000 |" in tekst
    ut = _konsernlaan(fixtur=fixtur)
    assert ut["avvik"] == [], ut["avvik"]
    assert ut["res"]["beregnet"] == _konsernlaan()["res"]["beregnet"], ut["res"]["beregnet"]


def _overkurs(selskap: str = SELSKAP_OVERKURS, endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året der overkurs er betalt tilbake, mot selskap.yaml."""
    tekst = (ROT / "tests" / "fixtures" / "regnskap" / "regnskap.overkurs.2026.md").read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "regnskap.md").write_text(tekst, encoding="utf-8")
        (Path(tmp) / "selskap.yaml").write_text(selskap, encoding="utf-8")
        return t.sjekk(Path(tmp) / "regnskap.md", Path(tmp) / "selskap.yaml", _jar())


def test_overkurs_tilbakebetalt() -> None:
    k = t.klassifiser
    h = k(-3600000, "Tilbakebetaling av innbetalt overkurs", "x", None)
    assert (h["type"], h["belop"]) == ("overkurs_tilbakebetalt", 3600000), h
    try:
        k(3600000, "Tilbakebetaling av innbetalt overkurs", "x", None)
    except t.Feil as e:
        assert "går inn" in str(e), e
    else:
        raise AssertionError("en innbetaling ble godtatt som tilbakebetaling av overkurs")
    ut = _overkurs()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # Pengene går fra banken og overkursen. Resultatet og annen egenkapital merker det ikke.
    assert (b["aksjekapital"], b["overkursfond"], b["annen_egenkapital"], b["aarsresultat"], b["bankinnskudd"]) == (
        3000000, 4000000, 1910000, -90000, 8910000), b
    assert ut["res"]["ub"][2020] == -4000000 and ut["res"]["ub"][1920] == 8910000, ut["res"]["ub"]
    # selskap.yaml og regnskapet må si det samme om tilbakebetalingen.
    uten = SELSKAP_OVERKURS.split("kapitalendringer:")[0]
    assert any("selskap.yaml har ingen tilbakebetaling" in a for a in _overkurs(uten)["avvik"])
    annen = SELSKAP_OVERKURS.replace("belop: 60000", "belop: 70000")
    assert any("60 000 kr" in a and "70 000 kr" in a for a in _overkurs(annen)["avvik"])
    sent = SELSKAP_OVERKURS.replace("vedtatt: 2026-06-10", "vedtatt: 2026-06-20")
    assert any("§ 8-2" in a and "15.06.2026" in a for a in _overkurs(sent)["avvik"])
    # Mer enn overkursen i sist godkjente balanse kan ikke betales tilbake: modellen nekter.
    rad = "| 2026-06-15 | Tilbakebetaling overkurs Kari Eier | -36 000 |"
    try:
        feil = _overkurs(endringer=[(rad, rad.replace("-36 000", "-136 000"))])["avvik"]
    except t.Feil as e:
        feil = [str(e)]
    assert any("§ 8-1" in a and "overkurs" in a.lower() for a in feil), feil


def test_utlaan_leses() -> None:
    r = t.les_regnskap(UTLAAN)
    spor = t.bygg_spor(r, None)
    assert [(h["type"], h.get("kategori")) for h in spor] == [
        ("laan_gitt", "datter"), ("driftskostnad", None), ("utlaan_nedbetalt", "datter"),
        ("renter_utlaan", "datter"), ("skatt_betalt", None), ("renter_lagt_til_utlaan", "datter"),
        ("aarsslutt", None)], spor
    assert [h.get("belop") for h in spor[:6]] == [5000000, 90000, 10000000, 500000, 200200, 400000], spor
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["bank"], aap["utlaanDatter"], aap["utlaanTilknyttet"], aap["utlaanAndre"]) == (12310000, 18600000, 0, 0), aap


def test_utlaan_er_en_fordring_og_rentene_er_inntekt() -> None:
    ut = _utlaan()
    assert ut["avvik"] == [], ut["avvik"]
    b = ut["res"]["beregnet"]
    # 186 000 + 50 000 - 100 000 + 4 000 i renter som er lagt til.
    assert b["laan_til_foretak_i_samme_konsern"] == 14000000, b
    assert (b["laan_til_tilknyttet_selskap"], b["andre_langsiktige_fordringer"]) == (0, 0), b
    # Rentene er inntekt, betalt eller lagt til. Lånet og avdraget er det ikke.
    assert (b["renteinntekt_fra_foretak_i_samme_konsern"], b["andre_finansinntekter"]) == (900000, 0), b
    assert (b["bankinnskudd"], b["skattekostnad"], b["aarsresultat"]) == (17519800, 178200, 631800), b


def test_utlaan_som_ikke_stemmer_fanges() -> None:
    # Et avdrag som er større enn lånet: modellen nekter.
    ut = _utlaan([("| 100 000 | Lån til datterselskap (nedbetaling) |",
                   "| 300 000 | Lån til datterselskap (nedbetaling) |")])
    assert any("lånt ut" in a for a in ut["avvik"]), ut["avvik"]
    # Balansen og seksjonen «Lån til selskap» sier ikke det samme.
    ut = _utlaan([("| **Lån til datterselskap 31.12** | 140 000 |", "| **Lån til datterselskap 31.12** | 150 000 |")])
    assert any("Lån til datterselskap 31.12" in a for a in ut["avvik"]), ut["avvik"]
    # Lånet 01.01 er ikke det fjoråret endte med.
    ut = _utlaan([("| Lån til datterselskap 01.01 | 186 000 |", "| Lån til datterselskap 01.01 | 180 000 |")])
    assert any("Lån til datterselskap 01.01" in a for a in ut["avvik"]), ut["avvik"]
    # Andre renter lagt til lånet enn det resultatet og balansen bygger på.
    rad = "| Renter lagt til lånet til datterselskap | 4 000 |"
    assert _utlaan([(rad, rad.replace("| 4 000 |", "| 6 000 |"))])["avvik"]
    # Et lån ført som en kostnad gir et annet resultat enn regnskapet viser.
    assert _utlaan([("| Lån til datterselskap (utbetaling) |", "| Andre driftskostnader |")])["avvik"]
    # Renter ført på linjen for et annet forhold til låntakeren.
    assert _utlaan([("| Renter på lån til datterselskap |", "| Renter på lån til annet selskap |")])["avvik"]


MEGLER = ROT / "tests" / "fixtures" / "regnskap" / "regnskap.megler.2026.md"


def _megler(endringer: list[tuple[str, str]] = ()) -> dict:
    """Kjører sporsjekken på året med konto hos megler, slik veiviseren skriver det."""
    tekst = MEGLER.read_text(encoding="utf-8")
    for gammel, ny in endringer:
        assert gammel in tekst, f"fixturet har ikke lenger: {gammel!r}"
        tekst = tekst.replace(gammel, ny)
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        return t.sjekk(sti, SELSKAP, _jar())


def test_megler_leses() -> None:
    r = t.les_regnskap(MEGLER)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == [
        "til_megler", "kjop_marked", "driftskostnad", "utbytte_marked", "kostnad_megler",
        "salg_marked", "fra_megler", "nedskrivning_marked", "aarsslutt"], [h["type"] for h in spor]
    salg = next(h for h in spor if h["type"] == "salg_marked")
    assert (salg["belop"], salg["kost"], salg["nedskrevet"]) == (1300000, 1201160, 0), salg
    # Banken og megleren nummereres hver for seg.
    assert [h["bilag"] for h in spor[:4]] == [
        "Bankeksport 2026 nr. 1", "Megler 2026 nr. 1", "Bankeksport 2026 nr. 2", "Megler 2026 nr. 2"]
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["bank"], aap["megler"], aap["marked"], aap["markedNed"]) == (10000000, 0, 0, 0), aap


def test_megler_gaar_gjennom_tlc() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(MEGLER.read_text(encoding="utf-8"), encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert ut["avvik"] == [], ut["avvik"]
        # Hovedboken for året er gyldig SAF-T, med kontoene for megleren og aksjene der.
        for versjon in ("1.30", "1.40"):
            fil = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(fil, 2026) == [], t.kontroller_saft(fil, 2026)
            gyldig, melding = t.valider_xsd(fil, versjon)
            assert gyldig in (None, True), melding
            xml = fil.read_text(encoding="utf-8")
            for konto in ("1810", "1930", "8115"):
                assert f"<AccountID>{konto}</AccountID>" in xml, konto
    b = ut["res"]["beregnet"]
    assert (b["markedsbaserte_aksjer"], b["innskudd_hos_megler"]) == (1500000, 2827200), b
    assert b["nedskrivning_av_finansielle_eiendeler"] == 301740, b
    # Nedskrivningen er ikke med i skatten: underskuddet er gebyrene minus 3 % av utbyttet.
    assert b["underskudd_til_fremfoering_neste_aar"] == 38700, b
    # Et annet beløp i nedskrivningen, eller i kostprisen som går ut ved salget, gir andre tall.
    for fra, til in [("| Nedskrivning 31.12 | 3 017,40 |", "| Nedskrivning 31.12 | 3 000 |"),
                     ("(kostpris 12011,60, nedskrevet 0)", "(kostpris 13011,60, nedskrevet 0)")]:
        assert _megler([(fra, til)])["avvik"], fra
    # Modellen nekter et kjøp som er større enn det som står hos megleren.
    ut = _megler([("| -30 029 | Kjøp av børsnoterte aksjer |", "| -50 001 | Kjøp av børsnoterte aksjer |")])
    assert any("kontoen hos megleren" in a for a in ut["avvik"]), ut["avvik"]
    # Og en nedskrivning til under null.
    ut = _megler([("| Nedskrivning 31.12 | 3 017,40 |", "| Nedskrivning 31.12 | 19 000 |")])
    assert any("under null" in a for a in ut["avvik"]), ut["avvik"]


SKATTEFORDEL = ROT / "tests" / "fixtures" / "regnskap" / "skattefordel.2025.md"


def test_skattefordel_leses() -> None:
    """Utsatt skattefordel: åpningsbalansen har den, og det den står med 31.12 gir en hendelse
    uten banklinje rett før årsavslutningen."""
    r = t.les_regnskap(SKATTEFORDEL)
    spor = t.bygg_spor(r, None)
    assert [h["type"] for h in spor] == ["driftskostnad", "utsatt_skattefordel", "aarsslutt"]
    assert (spor[1]["belop"], spor[1]["dato"]) == (4620000, "2025-12-31")
    aap, _ = t.aapningsbalanse(r, None)
    assert (aap["skattefordel"], aap["fremfoert"]) == (4400000, 20000000)
    assert t.egenkontroll(r, aap) == []
    assert t.rapportert(r)["endring_utsatt_skatt"] == -220000


def test_skattefordel_gaar_gjennom_tlc() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        tekst = SKATTEFORDEL.read_text(encoding="utf-8")
        sti = Path(tmp) / "regnskap.md"
        sti.write_text(tekst, encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert ut["avvik"] == [], ut["avvik"]
        b = ut["res"]["beregnet"]
        assert (b["utsatt_skattefordel"], b["endring_utsatt_skatt"], b["skattekostnad"],
                b["aarsresultat"]) == (4620000, -220000, -220000, -780000)
        for versjon in ("1.30", "1.40"):
            fil = _saft(ut, versjon, tmp)
            assert t.kontroller_saft(fil, 2025) == [], t.kontroller_saft(fil, 2025)
            gyldig, melding = t.valider_xsd(fil, versjon)
            assert gyldig in (None, True), melding
            xml = fil.read_text(encoding="utf-8")
            for konto in (1070, 8320):
                assert f"<AccountID>{konto}</AccountID>" in xml, konto
            # Økningen trekker skattekostnaden ned: koden er 8322, ikke 8321.
            assert ">8322<" in xml and ">8321<" not in xml
        # Mer enn 22 % av underskuddet til fremføring neste år: året kan ikke avsluttes.
        sti.write_text(tekst.replace("| **Utsatt skattefordel 31.12** | 46 200 |",
                                     "| **Utsatt skattefordel 31.12** | 50 000 |"), encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("22 % av underskuddet" in a for a in ut["avvik"]), ut["avvik"]
        # Det som står under «Utsatt skattefordel», skal være det samme som i balansen.
        sti.write_text(tekst.replace("| Utsatt skattefordel | 46 200 | 44 000 |",
                                     "| Utsatt skattefordel | 46 000 | 44 000 |"), encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("«Utsatt skattefordel 31.12»" in a for a in ut["avvik"]), ut["avvik"]
        # En endring som ikke står i skattekostnaden, fanges.
        sti.write_text("".join(l for l in tekst.splitlines(keepends=True)
                               if not l.startswith("| Endring i utsatt skattefordel")),
                       encoding="utf-8")
        ut = t.sjekk(sti, SELSKAP, _jar())
        assert any("«Beregnet skatt»" in a for a in ut["avvik"]), ut["avvik"]
        # En skattefordel 01.01 uten underskuddet den kommer av, er utenfor det Ekorn fører.
        sti.write_text(tekst.replace("| 200 000 |\n| Mottatt utbytte", "| 100 000 |\n| Mottatt utbytte"),
                       encoding="utf-8")
        try:
            t.sjekk(sti, SELSKAP, _jar())
        except t.Feil as e:
            assert "underskudd til fremføring" in str(e), e
        else:
            raise AssertionError("en skattefordel uten underskudd ble godtatt")


def main() -> int:
    uten_tlc = [test_belop_tolkes, test_klassifisering, test_feil_fortegn_og_ukjent_avvises,
                test_eierandel_fra_selskap_yaml, test_spor_fra_fixture,
                test_bilag_fra_loggen_brukes, test_selskapslaan_leses, test_banklaan_leses,
                test_skattefordel_leses,
                test_megler_leses,
                test_utbytte_til_gode_leses, test_utlaan_leses, test_salgssum_til_gode_leses,
                test_nedskrivning_av_aksjer_leses, test_salg_av_nedskrevne_aksjer_leses]
    med_tlc = [test_gyldig_aar_gaar_gjennom, test_feil_sluttall_fanges, test_feil_skatt_fanges,
               test_feilklassifisert_transaksjon_fanges, test_nedbetaling_over_laanet_nektes,
               test_utbytte_uten_dekning_nektes, test_avsetning_uten_dekning_nektes,
               test_ubalansert_aapningsbalanse_fanges, test_saft_er_gyldig_og_feil_fanges,
               test_spesifikasjoner, test_saft_innhold_henger_sammen,
               test_saft_med_leverandorgjeld, test_skatteetatens_eksempelfiler,
               test_skatt_som_ikke_kreves_inn, test_tilknyttet_selskap,
               test_utbytte_vedtatt_og_ikke_betalt,
               test_selskapslaan_gaar_gjennom_tlc, test_banklaan_gaar_gjennom_tlc,
               test_skattefordel_gaar_gjennom_tlc,
               test_megler_gaar_gjennom_tlc,
               test_kildeskatt_er_skattekostnad_uten_fradrag,
               test_kildeskatt_som_ikke_stemmer_fanges,
               test_utbytte_til_gode_er_inntekt_i_vedtaksaaret,
               test_utbytte_til_gode_som_ikke_stemmer_fanges,
               test_utlaan_er_en_fordring_og_rentene_er_inntekt,
               test_utlaan_som_ikke_stemmer_fanges,
               test_salgssum_til_gode_gir_gevinsten_i_salgsaaret,
               test_salgssum_som_ikke_stemmer_fanges,
               test_nedskrivning_av_aksjer_er_kostnad_uten_fradrag,
               test_nedskrivning_som_ikke_stemmer_fanges,
               test_salg_av_nedskrevne_aksjer_tar_nedskrivningen_med_seg,
               test_aksjer_skrevet_ned_foer_det_foerste_aaret, test_kapitalforhoyelse,
               test_overkurs_tilbakebetalt, test_utbytte_fra_begge_sider_av_90_prosent,
               test_kostnad_uten_fradrag, test_motregning_mot_laan_fra_selskap,
               test_laan_fra_selskap_som_er_blitt_kortsiktig,
               test_renter_til_selskap_i_samme_konsern, test_rentebegrensning_er_ikke_bokfoering,
               test_rente_av_skatt, test_skatt_til_gode, test_skatt_fastsatt]
    tester = list(uten_tlc)
    if _jar():
        tester += med_tlc
    elif os.environ.get("EKORN_KREV_TLC") == "1":
        print("FEIL: EKORN_KREV_TLC=1, men fant ikke java og tla2tools.jar.")
        return 1
    else:
        print(f"Hopper over {len(med_tlc)} TLC-tester (fant ikke java og tla2tools.jar).")
    feilet = 0
    for test in tester:
        try:
            test()
            print(f"  ok    {test.__name__}")
        except Exception as e:  # noqa: BLE001
            feilet += 1
            print(f"  FEIL  {test.__name__}: {e!r}")
    print(f"\n{len(tester) - feilet}/{len(tester)} tester passerte.")
    return 1 if feilet else 0


if __name__ == "__main__":
    sys.exit(main())
