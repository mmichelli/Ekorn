#!/usr/bin/env python3
"""Lager regnskapsmapper med innhold, så hver skjerm i Mac-appen kan avbildes i CI.

    apps/mac/ci-seed.py <ekorn-tjeneste> <mappe>

<ekorn-tjeneste> skal være bygget med `--features falsk-transport`: sendingen til
testmiljøet går da til en falsk transport, og ingenting forlater maskinen. Alt havner
under <mappe>, også look.json, nøklene og lagringsstedet. Skriver `export`-linjer for
miljøet appen skal startes med.

  Eksempel Holding/   2024 låst og sikret, 2025 ført, med aksjonærregisteret sendt i testmiljøet
  Nordlys Invest/     2025 midt i veiviseren
  Nytt selskap/       tom mappe
  Fjellbekk Invest/   lagret fra skjemaet med to aksjonærer og en åpningsbalanse som ikke går opp
"""
import json, os, shutil, subprocess, sys

HER = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HER, "..", ".."))
tjeneste, rot = sys.argv[1], os.path.abspath(sys.argv[2])
shutil.rmtree(rot, ignore_errors=True)

miljo = {
    "EKORN_UTSEENDE": f"{rot}/utseende",
    "EKORN_OPPSETT": f"{rot}/maskinporten",
    "EKORN_LAGER": f"{rot}/lager",
    "EKORN_NOKKEL": f"{rot}/nokkel/ekorn-nokkel.txt",
    "EKORN_SPRAK": "nb",
}
for d in ["utseende", "maskinporten", "lager", "nokkel", "kopier", "Nytt selskap"]:
    os.makedirs(f"{rot}/{d}", exist_ok=True)

SELSKAP = open(f"{REPO}/selskap.example.yaml", encoding="utf-8").read()
BANK = open(f"{REPO}/bankeksport.example.csv", encoding="utf-8").read()


class Okt:
    def __init__(self, mappe):
        env = dict(os.environ, **miljo, EKORN_MAPPE=mappe, HOME=f"{rot}/utseende")
        self.p = subprocess.Popen([tjeneste], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, text=True, encoding="utf-8")
        self.id = 0

    def kall(self, **kw):
        self.id += 1
        kw["id"] = self.id
        self.p.stdin.write(json.dumps(kw) + "\n")
        self.p.stdin.flush()
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("id") == self.id:
                return r

    def ok(self, **kw):
        r = self.kall(**kw)
        if not r["ok"]:
            sys.exit(f"{kw} ga: {r['error']}")
        return r

    def bekreft(self, dialog, skrevet):
        """Svarer på en dialog som eieren gjør: kommandoen og argumentene står i den."""
        d = self.ok(cmd="dialog", **dialog)["result"]
        return self.ok(cmd=d["cmd"], **d["args"], bekreftelse=skrevet)

    def vent(self, jobb):
        while True:
            r = json.loads(self.p.stdout.readline())
            if r.get("event") == "ferdig" and r.get("jobb") == jobb:
                if not r["ok"]:
                    sys.exit(f"{jobb} ga: {r['error']}")
                return r

    def slutt(self):
        self.p.stdin.close()
        self.p.wait()


def svar_for(q, aar, saldo):
    """Svaret eksempelselskapet gir på hvert spørsmål."""
    sid, tittel = q["id"], q["tittel"]
    if sid.startswith("linje-"):
        if tittel.startswith("Inn"):
            return {"valg": "laan_inn"}
        return {"valg": "vedtatt", "felt": {"vedtaksdato": f"{aar}-06-01", "slag": "ordinaert", "fjor_godkjent": f"{aar}-06-01"}}
    return {
        "fremfoert": {"valg": "ingen"},
        "fjor": {"valg": "tall", "felt": {"andre_driftskostnader": "100"}},
        "fremfoert_kontroll": {"valg": "stemmer"},
        "kontoer": {"valg": "nei"},
        "utenfor_ekorn": {"valg": "nei"},
        "verdifall": {"valg": "ja"},
        "laan": {"valg": "langsiktig"},
        "saldo": {"valg": "oppgi", "felt": {"belop": str(saldo)}},
        "ubetalte": {"valg": "ingen"},
        "utbytte": {"valg": "ingen"},
        "skatteoppgjoer": {"valg": "under_100"},
    }.get(sid) or {"valg": next(v["id"] for v in q["valg"] if not v["sperret"])}


def foer(o, mappe, aar, saldo, stopp_etter=None):
    open(f"{rot}/bank{aar}.csv", "w", encoding="utf-8").write(BANK.replace("2025-", f"{aar}-"))
    os.makedirs(f"{mappe}/{aar}", exist_ok=True)
    o.ok(cmd="vis", skjerm="veiviser", aar=aar)
    o.ok(cmd="veiviser_bank", aar=aar, path=f"{rot}/bank{aar}.csv")
    for n in range(30):
        if stopp_etter is not None and n == stopp_etter:
            return
        q = o.ok(cmd="state")["state"]["side"]["innhold"]
        if q["slag"] != "spoersmaal":
            break
        o.ok(cmd="veiviser_svar", aar=aar, svar=q["id"], **svar_for(q, aar, saldo))
    o.ok(cmd="veiviser_skriv", aar=aar, erstatt=False)


# --- Eksempel Holding ------------------------------------------------------------------
mappe = f"{rot}/Eksempel Holding"
os.makedirs(mappe)
open(f"{mappe}/selskap.yaml", "w", encoding="utf-8").write(SELSKAP)
o = Okt(mappe)
foer(o, mappe, 2024, 67413)
o.ok(cmd="protokoll", aar=2024, dato="20.05.2025")
o.kall(cmd="tallgrunnlag", aar=2024, verdi="50000")
o.kall(cmd="filer", aar=2024)  # Skattemeldingen for 2024 kan ikke lages lenger: resten blir laget
o.bekreft(dict(hva="laas", aar=2024), "2024")

foer(o, mappe, 2025, 89826)
o.ok(cmd="protokoll", aar=2025, dato="20.05.2026")
o.kall(cmd="tallgrunnlag", aar=2025, verdi="50000")
o.ok(cmd="filer", aar=2025)

# Maskinporten i testmiljøet, og aksjonærregisteret sendt dit gjennom den falske transporten.
o.ok(cmd="vis", skjerm="send", aar=2025)
o.ok(cmd="send_lag_noekkel", bekreftelse="nøkkel")
o.ok(cmd="send_lagre_klient", klient_id="eksempel-klient", kid="eksempel-kid")
if o.ok(cmd="state")["state"]["side"]["miljo"]["id"] != "test":
    sys.exit("Maskinporten skulle stått på testmiljøet")
o.bekreft(dict(hva="send", aar=2025, dokument="aksjonaerregister"), "send")
o.vent("send")

# Lagring: en mappe på maskinen som lagringssted, og en kryptert kopi av 2024 der.
o.ok(cmd="vis", skjerm="lagring")
o.ok(cmd="lager_mappe", path=f"{rot}/kopier", land="NO", bekreftelse="legg til")
o.vent("lager_proev")
o.ok(cmd="lager_sikre", aar=2024)
o.vent("lager_sikre")
o.ok(cmd="vis", skjerm="oversikt")
o.slutt()

# --- Nordlys Invest: midt i veiviseren -------------------------------------------------
mappe2 = f"{rot}/Nordlys Invest"
os.makedirs(mappe2)
open(f"{mappe2}/selskap.yaml", "w", encoding="utf-8").write(SELSKAP.replace("Eksempel Holding AS", "Nordlys Invest AS"))
o = Okt(mappe2)
foer(o, mappe2, 2025, 67413, stopp_etter=3)
o.slutt()

# --- Fjellbekk Invest: lagret fra skjemaet, åpningsbalansen er ikke ferdig ----------------
# Fødselsnumrene er de oppdiktede fra testene.
mappe3 = f"{rot}/Fjellbekk Invest"
os.makedirs(mappe3)
o = Okt(mappe3)
o.ok(cmd="skjema_lagre",
     felt={"navn": "Fjellbekk Invest AS", "org_nummer": "915429882", "stiftelsesdato": "01.06.2019", "aksjekapital": "30000",
           "antall_aksjer": "300", "adresse": "Bekkveien 2, 0450 Oslo", "leder": "Jonas Fjell", "epost": "jonas@example.no",
           "bankinnskudd": "100000", "annen_egenkapital": "40000"},
     aksjonaerer=[{"navn": "Jonas Fjell", "fodselsnummer": "24847799354", "antall_aksjer": "150"},
                  {"navn": "Kari Fjell", "fodselsnummer": "15876510089", "antall_aksjer": "150"}],
     poster=[])
if o.ok(cmd="dialog", hva="skjema")["result"]["lagret"] is None:
    sys.exit("Skjemaet skulle åpnes igjen for åpningsbalansen")
o.slutt()

for k, v in miljo.items():
    print(f"export {k}='{v}'")
