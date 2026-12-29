//! Round-trip real record envelopes and their typed association lists.
//! Preserve unknown per-class bytes. All GUIDs use file order.
use super::*;
use std::collections::BTreeSet;
const STOREY: &str = "0312b67984ae884da9c620ead705e0bc";
const DOOR: &str = "02fe6b1f0cd6ae409ac8c3953ce12814";
const WINDOW: &str = "e67943c5d0af9a4b9887af5baeeccf84";

/// Rebuild length fields, opcodes, vector counts and GUIDs. Unknown opcodes
/// stop serialisation; bytes following the terminator stay opaque.
pub(super) fn rebuild(raw: &[u8]) -> R<Vec<u8>> {
    let end = 39 + u32at(raw, 35)?;
    let n = u32at(raw, end)?;
    if raw.len() != end + 4 + n || n < 2 {
        return Err("Registo incoerente".into());
    }
    let body = &raw[39..end];
    let a = &raw[end + 4..];
    let mut links = a[..2].to_vec();
    let mut i = 2;
    while i < a.len() {
        let op = a[i];
        links.push(op);
        i += 1;
        if op == 0 {
            links.extend(&a[i..]);
            break;
        }
        links.extend(guid(a, i)?.to_be_bytes());
        i += 16;
        let k = match op {
            17 | 18 => 1,
            1 | 2 => {
                let k = u32at(a, i)?;
                i += 4;
                links.extend((k as u32).to_le_bytes());
                k
            }
            _ => return Err("Operação desconhecida".into()),
        };
        if k > 2048 || i + 16 * k > a.len() {
            return Err("Associação truncada".into());
        }
        for _ in 0..k {
            links.extend(guid(a, i)?.to_be_bytes());
            i += 16;
        }
    }
    let mut b = guid(raw, 0)?.to_be_bytes().to_vec();
    b.extend(&raw[16..35]);
    b.extend((body.len() as u32).to_le_bytes());
    b.extend(body);
    b.extend((links.len() as u32).to_le_bytes());
    b.extend(links);
    if b != raw {
        return Err("Round-trip não exacto".into());
    }
    Ok(b)
}
fn number(b: &[u8], p: usize) -> Option<f64> {
    let x = f64::from_le_bytes(bytes(b, p).ok()?);
    (x.is_finite() && x.abs() < 1e5).then_some(x)
}
/// Open BIM Suite §8.9. Width, height, station and sill in metres.
pub(super) fn aperture(b: &[u8]) -> Option<(usize, [f64; 4])> {
    let (i, e) = (84..b.len().min(65536)).rev().find_map(|i| {
        if b[i - 2..i] != [1, 0] {
            return None;
        }
        let (s, p) = text(b, i)?;
        (s.is_ascii() && s.len() <= 64).then_some((i, p + s.len() * 2))
    })?;
    let d = [
        number(b, i - 84)?,
        number(b, i - 76)?,
        number(b, e + 24)?,
        number(b, e + 64)?,
    ];
    (d[0] > 0. && d[1] > 0. && d[0] < 50. && d[1] < 50.).then_some((i - 84, d))
}
pub(super) fn section(kind: &str, b: &[u8]) -> Option<[f64; 4]> {
    if kind == "wall" {
        let (s, p, _) = fields(kind, b)?;
        let q = p + s.encode_utf16().count() * 2;
        return Some([
            number(b, q + 77)?,
            number(b, q + 85)?,
            number(b, q + 153)?,
            number(b, q + 161)?,
        ]);
    }
    if matches!(kind, "door" | "window") {
        return Some(aperture(b)?.1);
    }
    None
}
pub(super) fn network(idx: &Index) -> R<Value> {
    let by: BTreeMap<_, _> = idx.records.iter().map(|r| (&r.guid, r)).collect();
    if by.len() != idx.records.len() {
        return Err("GUID repetido".into());
    }
    let mut owners = BTreeMap::new();
    let mut levels = 0;
    let mut resolved = 0;
    let mut outside = 0;
    let mut reverse: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
    for r in &idx.records {
        let mut count = 0;
        for (rel, to) in &r.links {
            if by.contains_key(to) {
                resolved += 1;
                reverse.entry(to).or_default().push(&r.guid)
            } else {
                outside += 1
            }
            if r.class != "wall" {
                continue;
            }
            let expected = match rel.as_str() {
                STOREY => {
                    levels += 1;
                    count += 1;
                    "storey"
                }
                DOOR => "door",
                WINDOW => "window",
                _ => continue,
            };
            if by.get(to).map(|r| r.class) != Some(expected) {
                return Err("Referência tipada inválida".into());
            }
            if expected != "storey" && owners.insert(to, &r.guid).is_some() {
                return Err("Vão com mais de uma associação de suporte".into());
            }
        }
        if r.class == "wall" && (count != 1 || !r.links_complete) {
            return Err("Parede sem piso único ou associação incompleta".into());
        }
    }
    let missing = idx
        .records
        .iter()
        .filter(|r| matches!(r.class, "door" | "window") && !owners.contains_key(&r.guid))
        .count();
    Ok(
        json!({"paredes_com_piso":levels,"vaos_com_suporte":owners.len(),"sem_suporte":missing,"arestas_resolvidas":resolved,"fora_do_indice":outside,"destinos_com_entrada":reverse.len(),"sha256_indice_inverso":hash(&serde_json::to_vec(&reverse)?)}),
    )
}
// Local X is distance along the wall; Z is relative to the storey.
// Return non-overlapping rectangular wall cells. Overlapping cuts are unioned.
fn cells(l: f64, z: f64, h: f64, cuts: &[[f64; 4]]) -> R<Vec<[f64; 4]>> {
    if !(l > 0. && h > 0.) || cuts.len() > 128 {
        return Err("Dimensões fora do perfil".into());
    }
    let mut xs = vec![0., l];
    let mut rects = vec![];
    for &[w, t, s, b] in cuts {
        let a = (s - w / 2.).max(0.);
        let c = (s + w / 2.).min(l);
        let lo = b.max(z);
        let hi = (b + t).min(z + h);
        if c <= a || hi <= lo {
            return Err("Vão exterior".into());
        }
        xs.extend([a, c]);
        rects.push([a, c, lo, hi])
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    rects.sort_by(|a, b| a[2].total_cmp(&b[2]));
    let mut out = vec![];
    for p in xs.windows(2) {
        let mut low = z;
        for &[a, c, b, t] in &rects {
            if a >= p[1] || c <= p[0] {
                continue;
            }
            if b > low {
                out.push([p[0], p[1], low, b])
            }
            low = low.max(t);
        }
        if low < z + h {
            out.push([p[0], p[1], low, z + h])
        }
    }
    Ok(out)
}
pub(super) fn geometry(idx: &Index) -> R<Value> {
    let by: BTreeMap<_, _> = idx.records.iter().map(|r| (&r.guid, r)).collect();
    let mut walls = vec![];
    let mut skipped = vec![];
    let mut cut_count = 0;
    for w in idx.records.iter().filter(|r| r.class == "wall") {
        let make = || -> R<Value> {
            let [x, y, u, v] = w.axis_m.ok_or("eixo")?;
            let l = (x - u).hypot(y - v);
            let [a, b, h, z] = w.measures.ok_or("secção")?;
            if a <= 0.
                || a > 5.
                || (a - b).abs() > 1e-6
                || h > 100.
                || w.links
                    .iter()
                    .any(|(r, _)| r == "47cc487b6772fd4c91339214ea18fb99")
            {
                return Err("secção variável ou topo ligado".into());
            }
            let mut apertures = vec![];
            let mut ids = vec![];
            for (rel, to) in &w.links {
                if matches!(rel.as_str(), DOOR | WINDOW) {
                    apertures.push(by.get(to).and_then(|r| r.measures).ok_or("vão ilegível")?);
                    ids.push(to)
                }
            }
            let pieces = cells(l, z, h, &apertures)?;
            let volume = pieces
                .iter()
                .map(|p| (p[1] - p[0]) * (p[3] - p[2]) * a)
                .sum::<f64>();
            let solids: Vec<_> = pieces
                .iter()
                .map(|&[s, t, z0, z1]| {
                    let pt = |p: f64, n: f64| {
                        [
                            x + ((u - x) * p - (v - y) * n) / l,
                            y + ((v - y) * p + (u - x) * n) / l,
                        ]
                    };
                    let half = a / 2.;
                    json!({"xy":[pt(s,-half),pt(t,-half),pt(t,half),pt(s,half)],"z":[z0,z1]})
                })
                .collect();
            Ok(
                json!({"guid":w.guid,"piso":w.links.iter().find(|(r,_)|r==STOREY).map(|p|&p.1),"vaos":ids,"prismas":solids,"volume_local_m3":volume}),
            )
        };
        match make() {
            Ok(v) => {
                cut_count += v["vaos"].as_array().unwrap().len();
                walls.push(v)
            }
            Err(e) => skipped.push(json!({"guid":w.guid,"motivo":e.to_string()})),
        }
    }
    Ok(
        json!({"modelo":"prismas centrados no eixo, Z local, sem encontros ou caches nativas","total":walls.len(),"vaos_recortados":cut_count,"paredes":walls,"omitidas":skipped}),
    )
}
pub(crate) fn run(p: &Path, dir: &Path) -> R<Value> {
    let mut b = super::super::limited(p, 64 * 1024 * 1024)?;
    let index = scan(&mut b, None)?;
    let graph = network(&index)?;
    let geo = geometry(&index)?;
    let mut seen = BTreeSet::new();
    let mut classes = BTreeMap::new();
    for r in &index.records {
        if r.serialised {
            seen.insert(&r.guid);
            *classes.entry(r.class).or_insert(0usize) += 1;
        }
    }
    let report = json!({"schema":"planta.graph/1","fonte":hash(&b),"indice":graph,"registos":index.records.len(),"registos_reserializados":seen.len(),"classes":classes,"paredes_regeneradas":geo["total"],"vaos_recortados":geo["vaos_recortados"],"cache_nativa":false});
    let out = serde_json::to_vec(&json!({"registos":index.records,"geometria":geo}))?;
    super::super::publish(dir, "graph.json", &out, &report)?;
    Ok(report)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlap() {
        let p = cells(5., 0., 3., &[[2., 2., 2., 0.], [2., 2., 3., 0.]]).unwrap();
        let area: f64 = p.iter().map(|r| (r[1] - r[0]) * (r[3] - r[2])).sum();
        assert_eq!(area, 9.)
    }
    #[test]
    fn invalid() {
        assert!(cells(4., 0., 2., &[[1., 1., 7., 1.]]).is_err());
        assert!(rebuild(&[0; 40]).is_err())
    }
}
pub(crate) fn width(p: &Path, key: &str, old: f64, new: f64, dir: &Path) -> R<Value> {
    let mut b = super::super::limited(p, 64 * 1024 * 1024)?;
    let sha = hash(&b);
    let mut before = scan(&mut b, None)?;
    let graph = network(&before)?;
    let aperture = before
        .records
        .iter()
        .find(|r| r.guid == key)
        .ok_or("GUID ausente")?;
    let [width, _, station, _] = aperture.measures.ok_or("Vão sem dimensões")?;
    if width != old || new == old || !(0.05..50.).contains(&new) {
        return Err("Largura inválida".into());
    }
    let host = before
        .records
        .iter()
        .find(|r| {
            r.class == "wall"
                && r.links
                    .iter()
                    .any(|(rel, to)| matches!(rel.as_str(), DOOR | WINDOW) && to == key)
        })
        .ok_or("Sem suporte")?;
    let [x, y, u, v] = host.axis_m.ok_or("Sem eixo")?;
    if station - new / 2. < 0. || station + new / 2. > (x - u).hypot(y - v) {
        return Err("Fora da parede".into());
    }
    for (rel, to) in &host.links {
        if matches!(rel.as_str(), DOOR | WINDOW) && to != key {
            let [w, _, s, _] = before
                .records
                .iter()
                .find(|r| r.guid == *to)
                .and_then(|r| r.measures)
                .ok_or("Vão vizinho ilegível")?;
            if (station - s).abs() < (new + w) / 2. {
                return Err("Sobreposição horizontal".into());
            }
        }
    }
    let id = host.guid.clone();
    let volume = |idx: &Index| -> R<f64> {
        let geo = geometry(idx)?;
        geo["paredes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["guid"] == id)
            .and_then(|r| r["volume_local_m3"].as_f64())
            .ok_or("Geometria não recuperada".into())
    };
    let prior = volume(&before)?;
    scan(
        &mut b,
        Some(Edit {
            guid: key,
            old: "",
            new: "",
            endpoint: None,
            width: Some(new),
            changed: 0,
        }),
    )?;
    let after = scan(&mut b, None)?;
    let entry = before.records.iter_mut().find(|r| r.guid == key).unwrap();
    entry.measures.as_mut().unwrap()[0] = new;
    entry.data_sha256 = after
        .records
        .iter()
        .find(|r| r.guid == key)
        .ok_or("Vão perdido")?
        .data_sha256
        .clone();
    if after != before || network(&after)? != graph {
        return Err("Alteração colateral".into());
    }
    let post = volume(&after)?;
    if (prior - post) * (new - old) <= 0. {
        return Err("Volume inconsistente".into());
    }
    super::super::pln(&b)?;
    let r = json!({"schema":"planta.opening/1","classe":aperture_class(&after,key),"origem":sha,"saida":hash(&b),"guid":key,"parede":id,"antes_m":old,"depois_m":new,"volume_local_antes":prior,"volume_local_depois":post,"indice":graph,"cache_nativa":false,"abertura_archicad":"nao_testada"});
    super::super::publish(dir, "vao.experimental.pln", &b, &r)?;
    Ok(r)
}
fn aperture_class(idx: &Index, key: &str) -> Option<&'static str> {
    idx.records.iter().find(|r| r.guid == key).map(|r| r.class)
}
