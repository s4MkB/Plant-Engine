//! Size-preserving ROF reader/writer. Layout observations from Open BIM Suite,
//! revision 038e17e (container, packing, fields), independently encoded here.
//! GUIDs below are in file order, not display order.
use super::{hash, input, records, R};
mod fit;
pub(crate) mod graph;
pub(crate) mod insert;
use quicklz::{compress, decompress, CompressionLevel::Lvl1};
use serde::Serialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, io::Cursor, path::Path};

const GROUP: u128 = 0x79a8a99645b44af3983833c33a061b06;
const MIB: usize = 1 << 20;
fn class(x: u128) -> Option<&'static str> {
    Some(match x {
        0x8245654faf33524eabfcc35d46765ec4 => "wall",
        0x75125c944879d44187449d22d72ca486 => "slab",
        0x256b04bcd6271a46a6e56fa0e8594a95 => "storey",
        0xa2ca396b1e60744c9955f90ee308af98 => "elevation",
        0x85ebe813335aa347a4d41e05296aec7e => "column",
        0x85d2c2a57c5a684a95549eda9d4556ca => "beam",
        0x21764c9de9512345a3baf2121777bcbe => "roof",
        0xa061f1934e4cf74da1004fd0e8c4f1e1 => "window",
        0x8976f0d8fa9cbe4faeb40a60b8e667ee => "door",
        0x2e33d03ae2ef1a4992a65b14bfdd7229 => "zone",
        0x157f0ffab429054980fac6769109847b => "stair",
        0x551919c4c687b64fb0745f094fe9f6a6 => "rectangular_section",
        0x3929c1d605d9e040aa57f7c8d687dc7b => "round_section",
        0x9ac5e679eea35f41bb0e20f2930f9405 => "view",
        0xc3ceefdbbf1b6748b8b3c4f7c859df61 => "object",
        0x3cafac32b8269345926cf81a205550ba => "layout",
        0x7b3c36e60e94eb4daf958b3b39e86bd2 => "morph",
        _ => return None,
    })
}
fn bytes<const N: usize>(b: &[u8], i: usize) -> R<[u8; N]> {
    Ok(b.get(i..i.checked_add(N).ok_or("Offset excessivo")?)
        .ok_or("ROF truncado")?
        .try_into()?)
}
fn u32at(b: &[u8], i: usize) -> R<usize> {
    Ok(u32::from_le_bytes(bytes(b, i)?) as usize)
}
fn guid(b: &[u8], i: usize) -> R<u128> {
    Ok(u128::from_be_bytes(bytes(b, i)?))
}
fn chunk(b: &[u8], max: usize) -> R<Vec<u8>> {
    let wide = *b.first().ok_or("QuickLZ vazio")? & 2 != 0;
    let (packed, size) = if wide {
        (u32at(b, 1)?, u32at(b, 5)?)
    } else {
        let h = bytes::<3>(b, 0)?;
        (h[1] as usize, h[2] as usize)
    };
    if packed != b.len() || size == 0 || size > max || size > 8 * MIB {
        return Err("Limite QuickLZ".into());
    }
    let out = decompress(&mut Cursor::new(b), size as u32)?;
    if out.len() != size {
        return Err("QuickLZ incompleto".into());
    }
    Ok(out)
}
#[derive(Default, Serialize, Debug, PartialEq)]
struct Index {
    groups: usize,
    blocks: usize,
    unread: usize,
    classes: BTreeMap<&'static str, usize>,
    records: Vec<Entry>,
    #[serde(skip)]
    expanded: usize,
    #[serde(skip)]
    digests: Option<Vec<[u8; 32]>>,
    #[serde(skip)]
    capture: BTreeMap<String, Vec<u8>>,
    #[serde(skip)]
    seen_guids: std::collections::BTreeSet<u128>,
}
#[derive(Serialize, Debug, PartialEq)]
struct Entry {
    measures: Option<[f64; 4]>,
    serialised: bool,
    guid: String,
    class: &'static str,
    encoding: u8,
    id: Option<String>,
    axis_m: Option<[f64; 4]>,
    links: Vec<(String, String)>,
    links_complete: bool,
    data_sha256: String,
    relations_sha256: String,
}
struct Edit<'a> {
    guid: &'a str,
    old: &'a str,
    new: &'a str,
    width: Option<f64>,
    endpoint: Option<[f64; 2]>,
    changed: usize,
}
fn text(b: &[u8], i: usize) -> Option<(String, usize)> {
    let n = u32at(b, i).ok()?;
    if !(1..=128).contains(&n) {
        return None;
    }
    let end = i + 4 + n * 2;
    let s = String::from_utf16(
        &b.get(i + 4..end)?
            .chunks_exact(2)
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect::<Vec<_>>(),
    )
    .ok()?;
    if s.chars().any(char::is_control) {
        return None;
    }
    Some((s, i + 4))
}
fn fields(class: &str, b: &[u8]) -> Option<(String, usize, Option<[f64; 4]>)> {
    if matches!(class, "storey" | "view") {
        let (s, p) = text(b, if class == "storey" { 10 } else { 31 })?;
        return Some((s, p, None));
    }
    if !matches!(class, "wall" | "beam") {
        return None;
    }
    for i in 40..b.len().min(65536) {
        if b[i - 2..i] != [1, 0] {
            continue;
        }
        let Some((id, p)) = text(b, i) else { continue };
        let q = p + id.encode_utf16().count() * 2;
        let pos = if class == "wall" {
            if q + 169 > b.len()
                || !(0..6)
                    .all(|k| matches!(i32::from_le_bytes(bytes(b,q+32+4*k).unwrap()),-8..=-1|1..=8))
            {
                continue;
            }
            q
        } else {
            if q + 49 > b.len() || b[q] > 16 {
                continue;
            }
            q + 17
        };
        let axis: [f64; 4] =
            std::array::from_fn(|k| f64::from_le_bytes(bytes(b, pos + 8 * k).unwrap()));
        if axis
            .iter()
            .all(|x| *x == 0. || (1e-9..1e5).contains(&x.abs()))
            && (axis[0] - axis[2]).hypot(axis[1] - axis[3]) > 1e-6
        {
            return Some((id, p, Some(axis)));
        }
    }
    None
}
fn links(b: &[u8]) -> (Vec<(String, String)>, bool) {
    let mut list = vec![];
    let mut i = 2;
    while let Some(&op) = b.get(i) {
        if op == 0 {
            return (list, true);
        }
        let Ok(rel) = guid(b, i + 1) else { break };
        i += 17;
        let count = match op {
            17 | 18 => 1,
            1 | 2 => {
                let Ok(n) = u32at(b, i) else { break };
                i += 4;
                n
            }
            _ => break,
        };
        if count > 2048 - list.len() || i + count * 16 > b.len() {
            break;
        }
        for _ in 0..count {
            list.push((
                format!("{rel:032x}"),
                format!("{:032x}", guid(b, i).unwrap()),
            ));
            i += 16;
        }
    }
    (list, i == b.len())
}
fn payload(block: &[u8], idx: &mut Index) -> R<(Vec<u8>, usize, usize)> {
    let wide = block[9] >> 4 == 11 || block[9] & 15 >= 7;
    let (n, h) = if wide {
        (u32at(block, 27)?, 31)
    } else {
        (u16::from_le_bytes(bytes(block, 27)?) as usize, 29)
    };
    let mode = block[10];
    let pos = h + if mode == 0x84 { 4 } else { 8 };
    let src = block.get(pos..pos + n).ok_or("BL incompleto")?;
    let len = if mode == 0x84 { n } else { u32at(block, h)? };
    if len > MIB {
        return Err("Registo grande".into());
    }
    idx.expanded += len;
    if idx.expanded > 256 * MIB {
        return Err("Limite de registos".into());
    }
    let data = match mode {
        0x84 => src.to_vec(),
        0x85 => records::unmask(src, len)?,
        _ => {
            let mut out = Vec::new();
            let mut p = 0;
            while p < n {
                let l = if src[p] & 2 != 0 {
                    u32at(src, p + 1)?
                } else {
                    *src.get(p + 1).ok_or("QuickLZ truncado")? as usize
                };
                out.extend(chunk(
                    src.get(p..p + l).ok_or("QuickLZ inválido")?,
                    len - out.len(),
                )?);
                p += l;
            }
            if out.len() != len {
                return Err("Payload incompleto".into());
            }
            out
        }
    };
    Ok((data, pos, n))
}
fn record(block: &mut [u8], idx: &mut Index, edit: &mut Option<Edit>) -> R<()> {
    if block[6..8] == [0xdc, 0xff] || !matches!(block[10], 0x84..=0x86) {
        return Ok(());
    }
    let Ok((mut data, pos, n)) = payload(block, idx) else {
        idx.unread += 1;
        return Ok(());
    };
    if data.len() < 43 {
        return Ok(());
    }
    let Some(kind) = class(guid(&data, 0)?) else {
        return Ok(());
    };
    let end = 39 + u32at(&data, 35)?;
    if end + 4 > data.len() || end + 4 + u32at(&data, end)? != data.len() {
        idx.unread += 1;
        return Ok(());
    }
    if idx.records.len() >= 30000 {
        return Err("Limite de objectos PLN".into());
    }
    let key = format!("{:032x}", guid(block, 11)?);
    let field = fields(kind, &data[39..end]);
    if let Some(e) = edit.as_mut().filter(|e| e.guid == key) {
        if let Some(width) = e.width {
            if !matches!(kind, "window" | "door") || e.changed != 0 {
                return Err("Vão inválido".into());
            }
            let (at, _) = graph::aperture(&data[39..end]).ok_or("Vão ilegível")?;
            data[39 + at..47 + at].copy_from_slice(&width.to_le_bytes());
        } else {
            let (old, p, _) = field.as_ref().ok_or("Sem campo ID editável")?;
            if old != e.old || e.changed != 0 {
                return Err("Valor anterior errado ou GUID repetido".into());
            }
            if let Some([x, y]) = e.endpoint {
                if kind != "wall" || field.as_ref().unwrap().2.is_none() {
                    return Err("Sem eixo de parede".into());
                }
                let pos = 39 + p + 2 * old.encode_utf16().count() + 16;
                data[pos..pos + 8].copy_from_slice(&x.to_le_bytes());
                data[pos + 8..pos + 16].copy_from_slice(&y.to_le_bytes());
            } else {
                let new: Vec<u8> = e.new.encode_utf16().flat_map(u16::to_le_bytes).collect();
                if new.len() != old.encode_utf16().count() * 2 {
                    return Err("Manter largura UTF-16".into());
                }
                data[39 + p..39 + p + new.len()].copy_from_slice(&new);
            }
        }
        data = graph::rebuild(&data)?;
        let packed = match block[10] {
            0x84 => data.clone(),
            0x85 => records::mask(&data),
            _ => compress(&data, Lvl1),
        };
        if packed.len() != n {
            return Err("Edição altera a largura do bloco BL".into());
        }
        block[pos..pos + n].copy_from_slice(&packed);
        e.changed += 1;
    }
    let (id, axis) = fields(kind, &data[39..end]).map_or((None, None), |(s, _, a)| (Some(s), a));
    let rel = &data[end + 4..];
    let (links, links_complete) = links(rel);
    *idx.classes.entry(kind).or_default() += 1;
    idx.records.push(Entry {
        measures: graph::section(kind, &data[39..end]),
        serialised: graph::rebuild(&data).is_ok(),
        guid: key,
        class: kind,
        encoding: block[10],
        id,
        axis_m: axis,
        links,
        links_complete,
        data_sha256: hash(&data),
        relations_sha256: hash(rel),
    });
    Ok(())
}
fn walk(b: &mut [u8], idx: &mut Index, edit: &mut Option<Edit>, nested: bool) -> R<()> {
    let mut p = 0;
    while p < b.len() {
        let tag = guid(b, p)?;
        if tag == 0 {
            p += 16;
            continue;
        }
        if &b[p..p + 2] == b"BL" {
            let n = u32at(b, p + 2)?.checked_mul(16).ok_or("BL inválido")?;
            if n == 0 || n > b.len() - p || idx.blocks >= 500000 {
                return Err("BL fora dos limites".into());
            }
            idx.blocks += 1;
            if let Some(ref mut hashes) = idx.digests {
                use sha2::{Digest, Sha256};
                hashes.push(Sha256::digest(&b[p..p + n]).into());
            }
            if n >= 32 && !idx.capture.is_empty() {
                let key = guid(b, p + 11)?;
                idx.seen_guids.insert(key);
                if let Some(dst) = idx.capture.get_mut(&format!("{key:032x}")) {
                    if !dst.is_empty() {
                        return Err("GUID BL duplicado".into());
                    }
                    *dst = b[p..p + n].to_vec();
                }
            }
            record(&mut b[p..p + n], idx, edit)?;
            p += n;
        } else if tag == GROUP && !nested {
            idx.groups += 1;
            let size = usize::try_from(u64::from_le_bytes(bytes(b, p + 16)?))?;
            let count = u64::from_le_bytes(bytes(b, p + 24)?);
            if size > 64 * MIB || count > 512 || count == 0 || idx.expanded + size > 256 * MIB {
                return Err("Grupo excessivo".into());
            }
            idx.expanded += size;
            let mut q = p + 32;
            let mut decoded = Vec::with_capacity(size);
            let mut spans = vec![];
            for _ in 0..count {
                let n = u32at(b, q)?;
                q += 4;
                let raw = b.get(q..q + n).ok_or("Grupo truncado")?;
                let start = decoded.len();
                decoded.extend(chunk(raw, size - start)?);
                spans.push((q..q + n, start..decoded.len()));
                q += n;
            }
            if decoded.len() != size {
                return Err("Comprimento de grupo divergente".into());
            }
            let pad = u16::from_le_bytes(bytes(b, q)?) as usize;
            let end = q + 2 + pad;
            if end > b.len() {
                return Err("Alinhamento inválido".into());
            }
            let before = edit.as_ref().map(|_| decoded.clone());
            walk(&mut decoded, idx, edit, true)?;
            if let Some(orig) = before.filter(|o| o != &decoded) {
                let mut out = vec![];
                for (packed, plain) in spans {
                    let data = &decoded[plain.clone()];
                    let v = if orig[plain] == *data {
                        b[packed].to_vec()
                    } else {
                        literals(&b[packed.clone()], data).unwrap_or_else(|| {
                            let v = compress(data, Lvl1);
                            fit::fit(&v, data, packed.len()).unwrap_or(v)
                        })
                    };
                    out.extend((v.len() as u32).to_le_bytes());
                    out.extend(v)
                }
                let fill = (end - p - 34)
                    .checked_sub(out.len())
                    .ok_or("O grupo recomprimido não cabe")?;
                if fill > 15 {
                    return Err("Alinhamento de grupo não observado".into());
                }
                out.extend((fill as u16).to_le_bytes());
                out.resize(out.len() + fill, 0);
                b[p + 32..end].copy_from_slice(&out);
            }
            p = end;
        } else {
            return Err(format!("Item ROF desconhecido em {p}").into());
        }
    }
    Ok(())
}
fn scan(b: &mut [u8], mut edit: Option<Edit>) -> R<Index> {
    if !b.starts_with(b"ROF FDB \x10\0\x02\0") || b.len() < 48 {
        return Err("Perfil ROF inválido".into());
    }
    let mut idx = Index::default();
    walk(&mut b[32..], &mut idx, &mut edit, false)?;
    if idx.blocks == 0 || edit.is_some_and(|e| e.changed != 1) {
        return Err("BL ou GUID não encontrado".into());
    }
    Ok(idx)
}
pub fn run(path: &Path, edit: Option<(&str, &str, &str, &Path)>) -> R<Value> {
    let mut b = super::limited(path, 64 * 1024 * 1024)?;
    let before = hash(&b);
    let original = scan(&mut b, None)?;
    let mut r = json!({"schema":"planta.rof-index/1","sha256":before,"abertura_archicad":"nao_testada","classes":original.classes,"grupos":original.groups,"blocos":original.blocks,"payloads_nao_lidos":original.unread});
    let Some((key, old, new, dir)) = edit else {
        r["registos"] = json!(original.records);
        return Ok(r);
    };
    if new.trim().is_empty()
        || new.chars().any(char::is_control)
        || new == old
        || original
            .records
            .iter()
            .any(|e| e.id.as_deref() == Some(new))
    {
        return Err("Novo ID inválido ou existente".into());
    }
    let expected = scan(
        &mut b,
        Some(Edit {
            guid: key,
            old,
            new,
            width: None,
            endpoint: None,
            changed: 0,
        }),
    )?;
    let check = scan(&mut b, None)?;
    if expected != check
        || !check
            .records
            .iter()
            .any(|e| e.guid == key && e.id.as_deref() == Some(new))
    {
        return Err("Releitura de ID falhou".into());
    }
    super::pln(&b)?;
    r["edicao"] = json!({"guid":key,"antes":old,"depois":new});
    r["sha256_saida"] = json!(hash(&b));
    r["estado"] = json!("campo_reescrito_sem_validacao_de_indices_externos");
    super::publish(dir, "id.experimental.pln", &b, &r)?;
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated() {
        let mut b = b"ROF FDB \x10\0\x02\0".to_vec();
        b.resize(32, 0);
        b.extend(GROUP.to_be_bytes());
        assert!(scan(&mut b, None).is_err())
    }
    #[test]
    fn links_one() {
        let mut b = vec![0, 0, 17];
        b.extend([4; 32]);
        b.push(0);
        let (v, c) = links(&b);
        assert!(c);
        assert_eq!(v.len(), 1);
        assert!(!links(&b[..30]).1)
    }
    #[test]
    fn qlz() {
        let b = vec![1; 5000];
        let compressed = compress(&b, Lvl1);
        assert_eq!(chunk(&compressed, 5000).unwrap(), b);
        assert!(chunk(&compressed, 4000).is_err())
    }
}
/// Restricted STEP reader for the single-line IFCBEAM records exported by
/// Archicad. Match Tag (GUID) first, then compare names separately.
pub fn compare(path: &Path, ifc: &Path) -> R<Value> {
    let mut b = super::limited(path, 64 * 1024 * 1024)?;
    let idx = scan(&mut b, None)?;
    let reference = input(ifc)?;
    let step = std::str::from_utf8(&reference)?;
    if !step.contains("ISO-10303-21;") || !step.contains("END-ISO-10303-21;") {
        return Err("IFC incompleto".into());
    }
    let step_data = super::placement::Step::parse(step)?;
    let mut positions = BTreeMap::new();
    let mut beams = BTreeMap::new();
    for line in step.lines() {
        let Some((id, rhs)) = line.trim().split_once('=') else {
            continue;
        };
        if !id.starts_with('#') || !rhs.trim_start().starts_with("IFCBEAM(") {
            continue;
        }
        let parts: Vec<_> = rhs.split('\'').collect();
        let tag = parts
            .get(parts.len().saturating_sub(2))
            .ok_or("Sem Tag")?
            .replace('-', "");
        if tag.len() != 32 {
            return Err("Tag IFCBEAM fora do perfil GUID".into());
        }
        let mut g = u128::from_str_radix(&tag, 16)?.to_be_bytes();
        g[..4].reverse();
        g[4..6].reverse();
        g[6..8].reverse();
        let key = format!("{:032x}", u128::from_be_bytes(g));
        positions.insert(key.clone(), step_data.beam(rhs.trim()));
        if beams
            .insert(key, *parts.get(3).ok_or("Sem nome de viga")?)
            .is_some()
        {
            return Err("GUID repetido no IFC".into());
        }
    }
    if beams.is_empty() {
        return Err("Sem vigas de referência".into());
    }
    let mut names = 0;
    let mut matches = 0;
    let mut axes = 0;
    let (mut compared, mut start, mut dir, mut combined) = (0, 0, 0, 0);
    let mut seen = std::collections::BTreeSet::new();
    for rec in idx.records.iter().filter(|r| r.class == "beam") {
        if !seen.insert(&rec.guid) {
            return Err("GUID repetido no PLN".into());
        }
        if let Some(name) = beams.get(&rec.guid) {
            matches += 1;
            if let (Some([x, y, u, v]), Some(Some([a, b, c, d]))) =
                (rec.axis_m, positions.get(&rec.guid).copied())
            {
                compared += 1;
                let at_origin = (x - a).hypot(y - b) <= 0.001;
                let aligned = ((u - x) * c + (v - y) * d).abs() / (u - x).hypot(v - y) <= 1e-5;
                start += usize::from(at_origin);
                dir += usize::from(aligned);
                combined += usize::from(at_origin && aligned);
            }
            names += usize::from(rec.id.as_deref() == Some(*name));
            axes += usize::from(rec.axis_m.is_some())
        }
    }
    Ok(
        json!({"schema":"planta.pln-ifc/1","pln_sha256":hash(&b),"ifc_sha256":hash(&reference),"vigas_pln":seen.len(),"vigas_ifc":beams.len(),"guid_comum":matches,"nome_e_guid":names,"com_eixo_pln_e_guid":axes,"factor_m":step_data.scale,"posicoes_comparadas":compared,"inicio_xy_1mm":start,"direccao_xy":dir,"inicio_e_direccao":combined,"solidos_comparados":false}),
    )
}

/// Trace QuickLZ level-1 tokens in a previously decoded chunk. A literal can
/// feed a later dictionary reference. Only accept if *every* expanded byte
/// equals the intended block stream; otherwise try a full recompression.
fn literals(original: &[u8], plain: &[u8]) -> Option<Vec<u8>> {
    let flags = *original.first()?;
    if (flags >> 2) & 3 != 1 {
        return None;
    }
    let mut pos = if flags & 2 == 0 { 3 } else { 9 };
    let mut out = original.to_vec();
    if flags & 1 == 0 {
        if out.len() != pos + plain.len() {
            return None;
        }
        out[pos..].copy_from_slice(plain);
    } else {
        let mut bit = 1u32;
        let mut i = 0;
        while i < plain.len() {
            if bit == 1 {
                bit = u32::from_le_bytes(bytes(original, pos).ok()?);
                pos += 4;
            }
            if bit & 1 == 0 {
                *out.get_mut(pos)? = plain[i];
                pos += 1;
                i += 1;
            } else {
                let code = original.get(pos)? & 15;
                pos += 2;
                let len = if code == 0 {
                    pos += 1;
                    *original.get(pos - 1)? as usize
                } else {
                    code as usize + 2
                };
                if len < 3 {
                    return None;
                }
                i += len;
            }
            bit >>= 1;
        }
    }
    (chunk(&out, plain.len()).ok()?.as_slice() == plain).then_some(out)
}

/// Experimental, change just the XY endpoint in the wall record. A free
/// endpoint here means no other decoded wall endpoint within one millimetre.
/// This does not prove the absence of constraints or derived representations.
pub fn endpoint(path: &Path, key: &str, id: &str, xy: [f64; 2], dir: &Path) -> R<Value> {
    let mut b = super::limited(path, 64 * MIB as u64)?;
    let src = hash(&b);
    let mut original = scan(&mut b, None)?;
    let wall = original
        .records
        .iter()
        .find(|r| r.guid == key && r.class == "wall")
        .ok_or("Parede ausente")?;
    let [x, y] = xy;
    let [a, c, u, v] = wall.axis_m.ok_or("Eixo ilegível")?;
    if !wall.links_complete
        || wall.links.iter().any(|(k, _)| {
            matches!(
                k.as_str(),
                "e67943c5d0af9a4b9887af5baeeccf84" | "02fe6b1f0cd6ae409ac8c3953ce12814"
            )
        })
    {
        return Err("Parede com vãos ou associações incompletas".into());
    }
    if !xy.iter().all(|z| z.is_finite() && z.abs() < 1e5)
        || (x - a).hypot(y - c) < 0.001
        || (x - u).hypot(y - v) < 1e-6
    {
        return Err("Extremo inválido ou inalterado".into());
    }
    for other in original
        .records
        .iter()
        .filter(|r| r.class == "wall" && r.guid != key)
    {
        let [x1, y1, x2, y2] = other.axis_m.ok_or("Eixo vizinho ilegível")?;
        for (px, py) in [(x1, y1), (x2, y2)] {
            if (px - u).hypot(py - v) < 0.001 || (px - x).hypot(py - y) < 0.001 {
                return Err("Extremo partilhado".into());
            }
        }
    }
    scan(
        &mut b,
        Some(Edit {
            guid: key,
            old: id,
            new: id,
            width: None,
            endpoint: Some(xy),
            changed: 0,
        }),
    )?;
    let reread = scan(&mut b, None)?;
    let result = reread
        .records
        .iter()
        .find(|r| r.guid == key)
        .ok_or("Perdeu identidade")?;
    let previous = original.records.iter_mut().find(|r| r.guid == key).unwrap();
    previous.axis_m = Some([a, c, x, y]);
    previous.data_sha256.clone_from(&result.data_sha256);
    if original != reread {
        return Err("Registos ou associações divergentes".into());
    }
    super::pln(&b)?;
    let r = json!({"schema":"planta.pln-axis/1","guid":key,"id":id,"antes_m":[a,c,u,v],"depois_m":result.axis_m,"comprimento_antes_m":(a-u).hypot(c-v),"comprimento_depois_m":(a-x).hypot(c-y),"sha256":src,"sha256_saida":hash(&b),"registos_conferidos":reread.records.len(),"estado":"eixo_xy_experimental_sem_regenerar_dependencias","abertura_archicad":"nao_testada"});
    super::publish(dir, "eixo.experimental.pln", &b, &r)?;
    Ok(r)
}
