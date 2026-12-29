//! Experimental addition restricted to the observed short BL and direct
//! storey vector. All existing file offsets stay fixed. No application claim.
use super::*;
use serde::Deserialize;
const FLOOR: &str = "0312b67984ae884da9c620ead705e0bc";
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wall {
    source_sha256: String,
    prototype: String,
    storey: String,
    id: String,
    axis_m: [f64; 4],
    thickness_m: f64,
    height_m: f64,
    base_m: f64,
}
fn identity(w: &Wall) -> R<[u8; 16]> {
    let s = hash(&serde_json::to_vec(&(
        "planta.wall/1",
        &w.source_sha256,
        &w.storey,
        &w.id,
    ))?);
    let mut b = u128::from_str_radix(&s[..32], 16)?.to_be_bytes();
    b[7] = b[7] & 15 | 128;
    b[8] = b[8] & 63 | 128;
    Ok(b)
}
fn build(block: &[u8], w: &Wall, key: [u8; 16]) -> R<Vec<u8>> {
    let (d, pos, n) = payload(block, &mut Index::default())?;
    if pos != 37 || block[10] != 0x85 || block[pos + n..].iter().any(|&v| v != 0) {
        return Err("BL de protótipo fora do perfil".into());
    }
    graph::rebuild(&d)?;
    let end = 39 + u32at(&d, 35)?;
    let (id, p, _) = fields("wall", &d[39..end]).ok_or("ID ausente")?;
    let q = 39 + p + id.encode_utf16().count() * 2;
    let mut data = d[..39 + p - 4].to_vec();
    data.extend((w.id.encode_utf16().count() as u32).to_le_bytes());
    data.extend(w.id.encode_utf16().flat_map(u16::to_le_bytes));
    let start = data.len();
    data.extend(&d[q..]);
    for (off, v) in [
        (0, w.axis_m[0]),
        (8, w.axis_m[1]),
        (16, w.axis_m[2]),
        (24, w.axis_m[3]),
        (77, w.thickness_m),
        (85, w.thickness_m),
        (153, w.height_m),
        (161, w.base_m),
    ] {
        data[start + off..start + off + 8].copy_from_slice(&v.to_le_bytes())
    }
    data[35..39].copy_from_slice(&u32::try_from(start + end - q - 39)?.to_le_bytes());
    graph::rebuild(&data)?;
    let packed = records::mask(&data);
    if packed.len() + pos > block.len() {
        return Err("Capacidade do BL excedida".into());
    }
    let mut b = block.to_vec();
    b[11..27].copy_from_slice(&key);
    b[27..29].copy_from_slice(&u16::try_from(packed.len())?.to_le_bytes());
    b[29..33].copy_from_slice(&(data.len() as u32).to_le_bytes());
    b[pos..].fill(0);
    b[pos..pos + packed.len()].copy_from_slice(&packed);
    if payload(&b, &mut Index::default())?.0 != data {
        return Err("BL divergente".into());
    }
    Ok(b)
}
fn extend_floor(block: &mut [u8], key: [u8; 16]) -> R<()> {
    let (mut d, pos, n) = payload(block, &mut Index::default())?;
    if pos != 33 || block[10] != 0x84 || pos + n + 16 > block.len() {
        return Err("Piso sem margem ou comprimido".into());
    }
    graph::rebuild(&d)?;
    let a = 39 + u32at(&d, 35)?;
    let mut p = a + 6;
    let mut at = None;
    while p < d.len() && d[p] != 0 {
        let op = d[p];
        let rel = guid(&d, p + 1)?;
        p += 17;
        match op {
            17 | 18 => p += 16,
            1 | 2 => {
                let count = u32at(&d, p)?;
                if rel == u128::from_str_radix(FLOOR, 16)? {
                    if op != 1 || count >= 2048 || at.is_some() {
                        return Err("Vetor de piso ambíguo".into());
                    }
                    at = Some((p, count));
                }
                p += 4 + count * 16
            }
            _ => return Err("Associação desconhecida".into()),
        }
    }
    let (i, k) = at.ok_or("Sem lista de piso")?;
    d[i..i + 4].copy_from_slice(&((k + 1) as u32).to_le_bytes());
    let size = u32at(&d, a)? + 16;
    d[a..a + 4].copy_from_slice(&(size as u32).to_le_bytes());
    let ins = i + 4 + 16 * k;
    d.splice(ins..ins, key);
    graph::rebuild(&d)?;
    block[27..29].copy_from_slice(&u16::try_from(d.len())?.to_le_bytes());
    block[pos..pos + d.len()].copy_from_slice(&d);
    Ok(())
}
pub(crate) fn add(p: &Path, spec: &Path, out: &Path) -> R<Value> {
    let w: Wall = serde_json::from_slice(&super::super::limited(spec, 16384)?)?;
    let mut b = super::super::limited(p, 63 * MIB as u64)?;
    if hash(&b) != w.source_sha256 || !b.starts_with(b"ROF FDB \x10\0\x02\0") || b.len() < 48 {
        return Err("Origem incompatível".into());
    }
    let [x, y, u, v] = w.axis_m;
    if w.id.trim().is_empty()
        || w.id.len() > 64
        || !w.id.is_ascii()
        || w.id.chars().any(char::is_control)
        || w.axis_m.iter().any(|n| n.abs() >= 1e5)
        || (x - u).hypot(y - v) < 0.01
        || !(0.01..=5.).contains(&w.thickness_m)
        || !(0.01..=100.).contains(&w.height_m)
        || w.base_m.abs() > 100.
    {
        return Err("Parâmetros inválidos".into());
    }
    let mut before = Index::default();
    for id in [&w.prototype, &w.storey] {
        before.capture.insert(id.clone(), vec![]);
    }
    walk(&mut b[32..], &mut before, &mut None, false)?;
    let old = graph::network(&before)?;
    let key = identity(&w)?;
    let id = format!("{:032x}", u128::from_be_bytes(key));
    if before.seen_guids.contains(&u128::from_be_bytes(key))
        || before
            .records
            .iter()
            .any(|r| r.id.as_ref() == Some(&w.id) || r.links.iter().any(|(_, to)| to == &id))
    {
        return Err("Identidade ocupada".into());
    }
    let proto = before
        .records
        .iter()
        .find(|r| r.guid == w.prototype && r.class == "wall")
        .ok_or("Protótipo ausente")?;
    if proto.links.len() != 6
        || !proto
            .links
            .iter()
            .any(|(rel, to)| rel == FLOOR && to == &w.storey)
        || proto.links.iter().any(|(rel, _)| {
            matches!(
                rel.as_str(),
                "02fe6b1f0cd6ae409ac8c3953ce12814"
                    | "e67943c5d0af9a4b9887af5baeeccf84"
                    | "47cc487b6772fd4c91339214ea18fb99"
            )
        })
    {
        return Err("Exige parede simples no piso indicado".into());
    }
    let wall = build(&before.capture[&w.prototype], &w, key)?;
    let floor = &before.capture[&w.storey];
    if floor.len() < 33 {
        return Err("Piso ausente".into());
    }
    let mut hits = (32..=b.len().saturating_sub(floor.len()))
        .step_by(16)
        .filter(|&i| b[i..].starts_with(floor));
    let at = hits.next().ok_or("Piso fora do perfil directo")?;
    if hits.next().is_some() {
        return Err("Bloco duplicado".into());
    }
    let len = b.len();
    extend_floor(&mut b[at..at + floor.len()], key)?;
    b.extend(wall);
    let after = scan(&mut b, None)?;
    let new = graph::network(&after)?;
    if after.blocks != before.blocks + 1
        || after.unread != before.unread
        || after.records.len() != before.records.len() + 1
    {
        return Err("Inventário divergente".into());
    }
    for (a, z) in before.records.iter().zip(&after.records) {
        if a.guid == w.storey {
            let mut links = z.links.clone();
            links.retain(|(_, to)| to != &id);
            if a.class != "storey"
                || a.guid != z.guid
                || a.links != links
                || !z.links_complete
                || !z.links.iter().any(|(r, t)| r == FLOOR && t == &id)
                || !a.links.iter().any(|(r, t)| r == FLOOR && t == &w.prototype)
            {
                return Err("Associação inversa inválida".into());
            }
        } else if a != z {
            return Err("Alteração colateral".into());
        }
    }
    let item = after.records.last().ok_or("Parede ausente")?;
    if item.guid != id
        || item.class != "wall"
        || item.links != proto.links
        || item.id.as_ref() != Some(&w.id)
        || item.axis_m != Some(w.axis_m)
        || item.measures != Some([w.thickness_m, w.thickness_m, w.height_m, w.base_m])
    {
        return Err("Parede divergente".into());
    }
    let geo = graph::geometry(&after)?;
    let solid = geo["paredes"]
        .as_array()
        .and_then(|v| v.iter().find(|r| r["guid"] == id))
        .ok_or("Sem geometria")?;
    super::super::pln(&b)?;
    let report = json!({"schema":"planta.wall-insert/1","fonte":w.source_sha256,"saida":hash(&b),"offset_piso":at,"offset_parede":len,"guid":id,"id":w.id,"registos":after.records.len(),"antes":old,"depois":new,"geometria_local":solid,"abertura_archicad":"nao_testada","campos_opacos":"herdados","cache_nativa":false});
    super::super::publish(out, "parede.experimental.pln", &b, &report)?;
    Ok(report)
}
pub(crate) fn logical(p: &Path) -> R<Value> {
    let mut b = super::super::limited(p, 64 * MIB as u64)?;
    if !b.starts_with(b"ROF FDB \x10\0\x02\0") || b.len() < 48 {
        return Err("Perfil inválido".into());
    }
    let mut idx = Index {
        digests: Some(Vec::new()),
        ..Default::default()
    };
    walk(&mut b[32..], &mut idx, &mut None, false)?;
    if idx.blocks == 0 {
        return Err("Sem BL".into());
    }
    Ok(
        json!({"ficheiro":hash(&b),"blocos":idx.blocks,"sha256_sequencia_bl":hash(&idx.digests.as_ref().unwrap().concat()),"registos":idx.records.len(),"sha256_registos":hash(&serde_json::to_vec(&idx.records)?),"indice":graph::network(&idx)?}),
    )
}
