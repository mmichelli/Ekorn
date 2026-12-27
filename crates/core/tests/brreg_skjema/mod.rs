//! Kontroll av et dokument mot skjemaene Brønnøysunds tjeneste for årsregnskapet selv oppgir
//! (skjema/aarsregnskap/): hvert element finnes der det står, i skjemaets rekkefølge, med
//! skjemaets orid, og det påkrevde er med.

use std::path::Path;

use serde_json::Value;

/// `RR0002H_M.schema.json` (hovedskjema) eller `RR0002U_M.schema.json` (underskjema).
pub fn skjema(navn: &str) -> Value {
    let fil = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skjema/aarsregnskap").join(navn);
    serde_json::from_str(&std::fs::read_to_string(&fil).unwrap_or_else(|e| panic!("{}: {e}", fil.display()))).unwrap()
}

/// Typen etter `#/$defs/`.
fn type_i(spes: &Value) -> Option<&str> {
    spes.get("$ref").or_else(|| spes.get("items").and_then(|i| i.get("$ref"))).and_then(Value::as_str).map(|r| r.trim_start_matches("#/$defs/"))
}

/// Egenskapene til en type i skjemaets rekkefølge, og navnene som er påkrevd.
fn egenskaper<'a>(defs: &'a Value, navn: &str) -> (Vec<(&'a str, &'a Value)>, Vec<&'a str>) {
    let t = &defs[navn];
    let blokker: Vec<&Value> = std::iter::once(t).chain(t.get("allOf").and_then(Value::as_array).into_iter().flatten()).collect();
    let mut alle = Vec::new();
    let mut krav = Vec::new();
    for b in blokker {
        alle.extend(b.get("properties").and_then(Value::as_object).into_iter().flatten().map(|(k, v)| (k.as_str(), v)));
        krav.extend(b.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str));
    }
    (alle, krav)
}

fn er_attributt(spes: &Value) -> bool {
    spes.get("@xsdAttribute").and_then(Value::as_bool).unwrap_or(false)
}

fn sjekk_element(n: roxmltree::Node, type_navn: &str, defs: &Value, sti: &str, feil: &mut Vec<String>) {
    let (alle, krav) = egenskaper(defs, type_navn);
    for a in n.attributes() {
        // Altinn legger selv en rad-id på rader som kan gjentas. Den står ikke i skjemaet.
        if a.name() == "altinnRowId" {
            continue;
        }
        match alle.iter().find(|(k, s)| *k == a.name() && er_attributt(s)) {
            None => feil.push(format!("{sti}: attributtet {} finnes ikke i skjemaet", a.name())),
            Some((_, s)) => {
                if let Some(fast) = s.get("const").and_then(Value::as_str).filter(|fast| *fast != a.value()) {
                    feil.push(format!("{sti}: {}=\"{}\", skjemaet har \"{fast}\"", a.name(), a.value()));
                }
            }
        }
    }
    for (k, s) in &alle {
        if er_attributt(s) && krav.contains(k) && n.attribute(*k).is_none() {
            feil.push(format!("{sti}: attributtet {k} mangler"));
        }
    }
    let barn: Vec<roxmltree::Node> = n.children().filter(|b| b.is_element()).collect();
    let elementer: Vec<(&str, &Value)> = alle.iter().filter(|(k, s)| !er_attributt(s) && *k != "value").copied().collect();
    if alle.iter().any(|(k, _)| *k == "value") || elementer.is_empty() {
        // Et felt med en verdi: tekst, og ingen elementer under.
        if !barn.is_empty() {
            feil.push(format!("{sti}: har elementer under seg, men er et felt med en verdi"));
        }
        if let Some((_, s)) = alle.iter().find(|(k, _)| *k == "value") {
            let verdi = n.text().unwrap_or("");
            let heltall = type_i(s).map(|t| &defs[t]).is_some_and(|t| t.get("type").and_then(Value::as_str) == Some("integer"));
            if heltall && verdi.parse::<i64>().is_err() {
                feil.push(format!("{sti}: «{verdi}» er ikke et helt tall"));
            }
        }
        return;
    }
    let mut forrige = 0;
    let mut sett: Vec<&str> = Vec::new();
    for b in &barn {
        let navn = b.tag_name().name();
        let Some(plass) = elementer.iter().position(|(k, _)| *k == navn) else {
            feil.push(format!("{sti}: elementet {navn} finnes ikke her i skjemaet"));
            continue;
        };
        let spes = elementer[plass].1;
        if plass < forrige {
            feil.push(format!("{sti}: {navn} står etter {}, skjemaet har det foran", elementer[forrige].0));
        }
        forrige = forrige.max(plass);
        let kan_gjentas = spes.get("type").and_then(Value::as_str) == Some("array");
        if sett.contains(&navn) && !kan_gjentas {
            feil.push(format!("{sti}: {navn} står flere ganger, men kan bare stå én gang"));
        }
        sett.push(navn);
        if let Some(t) = type_i(spes) {
            sjekk_element(*b, t, defs, &format!("{sti}/{navn}"), feil);
        }
    }
    for k in krav {
        if elementer.iter().any(|(e, _)| *e == k) && !sett.contains(&k) {
            feil.push(format!("{sti}: elementet {k} mangler"));
        }
    }
}

/// Alt som er galt med dokumentet etter skjemaet. Tom liste betyr at det følger skjemaet.
pub fn avvik(xml: &str, skjema: &Value) -> Vec<String> {
    let dok = roxmltree::Document::parse(xml).unwrap();
    let rot = dok.root_element();
    let mut feil = Vec::new();
    let navnerom = skjema["@xsdSchemaAttributes"]["TargetNamespace"].as_str().unwrap();
    if rot.tag_name().name() != skjema["@xsdRootElement"].as_str().unwrap() || rot.tag_name().namespace() != Some(navnerom) {
        feil.push(format!("roten er {:?}", rot.tag_name()));
    }
    sjekk_element(rot, type_i(&skjema["oneOf"][0]).unwrap(), &skjema["$defs"], "melding", &mut feil);
    feil
}
