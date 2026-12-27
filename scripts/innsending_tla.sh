#!/usr/bin/env bash
# Modellsjekker tla/Innsending.tla (innsendingen til myndighetene), og viser at hver vakt
# i utformingen trengs: hver motprøve fjerner én vakt, og TLC skal da finne et brudd på
# invarianten vakta beskytter. Finner den ikke bruddet, er vakta (eller invarianten) tom.
# Trenger Java og tla2tools.jar (TLA2TOOLS_JAR eller tla/tla2tools.jar).
# Dette er en kontroll av utformingen. Brukere av Ekorn trenger den ikke.
set -euo pipefail
rot="$(cd "$(dirname "$0")/.." && pwd)"
jar="${TLA2TOOLS_JAR:-$rot/tla/tla2tools.jar}"
[ -f "$jar" ] || { echo "Fant ikke tla2tools.jar ($jar)." >&2; exit 2; }
command -v java >/dev/null || { echo "Fant ikke java." >&2; exit 2; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

kjor() { # <mappe> <cfg> -> TLCs utdata
  (cd "$1" && java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -workers auto -metadir "$1/states" -config "$2" Innsending.tla 2>&1) || true
}

m="$tmp/hel"; mkdir -p "$m"; cp "$rot"/tla/Innsending.tla "$rot"/tla/MCInnsending.cfg "$m"/
ut="$(kjor "$m" MCInnsending.cfg)"
grep -q "No error has been found" <<<"$ut" || { echo "Innsending.tla bryter en invariant:"; grep -E "Invariant|Error" <<<"$ut" | head; exit 1; }
tilstander="$(grep -oE '[0-9]+ distinct states found' <<<"$ut" | tail -1)"

# Motprøve: <navn> <invariant som skal brytes> <perl-uttrykk som fjerner vakta>
motproeve() {
  local navn="$1" inv="$2" endring="$3" m="$tmp/$1"
  mkdir -p "$m"; cp "$rot"/tla/Innsending.tla "$m"/
  perl -0pi -e "$endring" "$m/Innsending.tla"
  cmp -s "$rot/tla/Innsending.tla" "$m/Innsending.tla" && { echo "Motprøven «$navn» endret ingenting i Innsending.tla."; exit 1; }
  sed "s/^INVARIANTS.*/INVARIANTS $inv/; /^    [A-Z][A-Za-z]*$/d" "$rot/tla/MCInnsending.cfg" > "$m/MC.cfg"
  kjor "$m" MC.cfg | grep -q "Invariant $inv is violated" || { echo "Motprøven «$navn» ble ikke fanget av $inv."; exit 1; }
  echo "  fanget: $navn ($inv)"
}

echo "Motprøver (hver fjerner én vakt):"
motproeve laas-under-sending LaastErLaast 's/(Laas ==\n    \/\\ ~laast\n)    \/\\ sender = "ingen"\n/$1/'
motproeve laas-mens-usikkert LaastErAvklart 's/    \/\\ \\A d \\in Dok : ~usikker\[d\]\n//'
motproeve send-fra-laast-aar LaastErLaast 's/(KanStarte\(d\) ==\n    \/\\ sender = "ingen"\n)    \/\\ ~laast\n/$1/'
motproeve uklart-svar-ikke-usikkert IngenStilleLevering 's/(Kanskje kom det fram\. Ekorn vet ikke, og sier det\.\n.*?\n.*?\n)              \/\\ usikker. = \[usikker EXCEPT !\[d\] = TRUE\]\n/$1              \/\\ UNCHANGED usikker\n/'
motproeve paa-nytt-mens-usikkert IngenStilleLevering 's/    \/\\ ~usikker\[d\]\n    \/\\ ~\(d = "aars/    \/\\ ~(d = "aars/'
motproeve aarsregnskap-paa-nytt EnTilSignering 's/    \/\\ ~\(d = "aarsregnskap" \/\\ kvittering\[d\] # 0\)\n//'
motproeve produksjon-uten-port IngenSendingUtenPort 's/    \/\\ Port\(orgnr\)\n//'
motproeve to-sendinger-samtidig EnOmGangen 's/(KanStarte\(d\) ==\n)    \/\\ sender = "ingen"\n/$1    \/\\ steg[d] = 0\n/'
motproeve feilet-forsoek-sletter-kvittering IngenStilleLevering 's/(u = "avvist" ->\n)              \/\\ UNCHANGED <<kvittering, usikker, hosMyndigheten>>/$1              \/\\ kvittering\x27 = [kvittering EXCEPT ![d] = 0]\n              \/\\ UNCHANGED <<usikker, hosMyndigheten>>/'
motproeve sendt-uten-versjon SendtErGjeldende 's/    ELSE IF kvittering\[d\] # versjon THEN "sendt_men_endret"\n//'
motproeve sett-etter-finner-en-eldre SendtErGjeldende 's/fant == framme\[d\] = sendtVersjon\[d\]/fant == levert[d] \\\/ venter[d] > 0/'
motproeve skattemeldingen-vises-som-levert LevertErSant 's/VisesSomLevert\(d\) == Vist\(d\) = "sendt" \/\\ ~VedEieren\(d\)/VisesSomLevert(d) == Vist(d) = "sendt"/'
motproeve sett-etter-gjetter KvitteringErSann 's/IN kvittering\x27 = IF fant THEN/IN kvittering\x27 = IF TRUE THEN/'

# Og flytene kan faktisk nås: disse skal brytes, ellers sjekker modellen et tomt rom.
for inv in KanLevere KanFullfoeres KanVenteTo KanBliUsikker KanBliEndretEtterSending; do
  m="$tmp/naas-$inv"; mkdir -p "$m"; cp "$rot"/tla/Innsending.tla "$m"/
  sed "s/^INVARIANTS.*/INVARIANTS $inv/; /^    [A-Z][A-Za-z]*$/d" "$rot/tla/MCInnsending.cfg" > "$m/MC.cfg"
  kjor "$m" MC.cfg | grep -q "Invariant $inv is violated" || { echo "$inv brytes ikke: den delen av modellen nås aldri."; exit 1; }
done
echo "OK: Innsending.tla holder ($tilstander), alle 13 motprøvene ble fanget, og levering, fullføring i Altinn, usikkerhet og endring etter sending nås."
