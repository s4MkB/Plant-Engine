//! Revit: scoped, size-neutral edit of an existing Mark (-1001203).
//! Unknown page metadata is preserved, NOT regenerated or certified.
use super::{hash, input, R};
use flate2::bufread::GzDecoder;
use rvt::{
    elements::{parameters::saved_parameters_lossy, saved::saved_elements_lossy},
    stream_layout::{strip_layout_gaps, DATA_LEN, UNIT_LEN},
    RevitFile,
};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Seek, SeekFrom, Write},
    path::Path,
};

fn params(file: &mut RevitFile) -> R<BTreeMap<u32, Value>> {
    let elements: Vec<_> = rvt::walker::iter_elements(file)?.collect();
    let params = saved_parameters_lossy(file, &elements).value;
    let mut map = BTreeMap::new();
    for e in &elements {
        let Some(id) = e.id else { continue };
        let entries = params.entries_for(e);
        if !entries.is_empty() {
            map.insert(id, json!({"class":e.class,"entries":entries}));
        }
    }
    Ok(map)
}
fn utf(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}
fn inflate(b: &[u8]) -> R<Vec<u8>> {
    let mut g = GzDecoder::new(b);
    let mut d = Vec::new();
    g.by_ref().take(1024 * 1024 + 1).read_to_end(&mut d)?;
    if d.len() > 1024 * 1024 || !g.into_inner().is_empty() {
        return Err("Membro RVT inválido".into());
    }
    Ok(d)
}
/// Fill the remaining gzip allocation with a standard, ignored FCOMMENT.
/// No page is added or moved. Re-read both through gzip and the BIM reader.
fn encode(d: &[u8], n: usize) -> R<Vec<u8>> {
    let mut buf = vec![];
    // Keep the closest fit, to minimise the size of any gzip header padding.
    for level in 1..=9 {
        let mut gzip = flate2::GzBuilder::new()
            .operating_system(11)
            .write(Vec::new(), flate2::Compression::new(level));
        gzip.write_all(d)?;
        let candidate = gzip.finish()?;
        if candidate.len() <= n && candidate.len() > buf.len() {
            buf = candidate
        }
        if buf.len() == n {
            break;
        }
    }
    if buf.is_empty() {
        zopfli::compress(
            zopfli::Options {
                iteration_count: std::num::NonZeroU64::new(3).unwrap(),
                ..Default::default()
            },
            zopfli::Format::Gzip,
            d,
            &mut buf,
        )?;
    }
    let gap = n
        .checked_sub(buf.len())
        .ok_or("Membro recomprimido não cabe no espaço existente")?;
    if gap > 0 {
        if buf[3] != 0 || gap > 4096 {
            return Err("Perfil gzip não suportado".into());
        }
        buf[3] = 16;
        let mut pad = vec![b' '; gap];
        pad[gap - 1] = 0;
        buf.splice(10..10, pad);
    }
    if buf.len() != n || inflate(&buf)? != d {
        return Err("Gzip divergente".into());
    }
    Ok(buf)
}
// In two 2024 foundation variants the same 64-bit id brackets a
// descriptor. Both copies, prefix and the target Mark must agree. Never
// use this observation to select another class or to create an identity.
fn foundation_at(d: &[u8], at: usize, id: u32) -> bool {
    let key = (id as u64).to_le_bytes();
    [335usize, 347].into_iter().any(|delta| {
        let Some(i) = at.checked_sub(delta + 62) else {
            return false;
        };
        d.get(i..i + 8) == Some(key.as_slice())
            && d.get(i + 62..i + 70) == Some(key.as_slice())
            && d.get(i + 56..i + 62) == Some(&[0xd3, 2, 1, 0, 0, 0])
    })
}
fn patch(
    raw: &[u8],
    old: &str,
    new: &str,
    wide: bool,
    family_slot: bool,
    foundation: Option<u32>,
) -> R<Option<(Vec<u8>, usize)>> {
    let flat = strip_layout_gaps(raw);
    // A separate 2020 family slot was observed on the two RE612 doors.
    // Only try it for FamilyInstance, with a full parameter comparison after writing.
    let mut key = if family_slot {
        let mut v = vec![1, 0, 0, 0];
        v.extend([0; 8]);
        v.extend(2u32.to_le_bytes());
        v
    } else if wide {
        (-1001203i64).to_le_bytes().to_vec()
    } else {
        (-1001203i32).to_le_bytes().to_vec()
    };
    let prefix = key.len() + 4;
    key.extend((old.encode_utf16().count() as u32).to_le_bytes());
    key.extend(utf(old));
    let mut start = 44;
    let mut result = None;
    let mut budget = 128 * 1024 * 1024usize;
    while flat.get(start..start + 3) == Some(&[31, 139, 8]) {
        let n = (u32::from_le_bytes(flat[start - 16..start - 12].try_into()?) as usize)
            .checked_sub(8)
            .ok_or("Comprimento RVT inválido")?;
        let end = start.checked_add(n).ok_or("Comprimento excessivo")?;
        let mut d = inflate(flat.get(start..end).ok_or("Membro truncado")?)?;
        budget = budget
            .checked_sub(d.len())
            .ok_or("Limite de expansão RVT")?;
        let matches: Vec<_> = d
            .windows(key.len())
            .enumerate()
            .filter(|(_, w)| *w == key)
            .map(|(i, _)| i + prefix)
            .filter(|&at| foundation.is_none_or(|id| foundation_at(&d, at, id)))
            .take(2)
            .collect();
        if !matches.is_empty() {
            if matches.len() != 1 || result.is_some() {
                return Err("Mark ambíguo".into());
            }
            let offset = matches[0];
            d[offset..offset + key.len() - prefix].copy_from_slice(&utf(new));
            let data = encode(&d, n)?;
            let mut edited = raw.to_vec();
            for (pos, byte) in (start..end).zip(data) {
                edited[(pos / DATA_LEN) * UNIT_LEN + pos % DATA_LEN] = byte;
            }
            if inflate(&strip_layout_gaps(&edited)[start..end])? != d {
                return Err("Mapeamento de páginas inválido".into());
            }
            result = Some((edited, start));
        }
        start = end + 32;
        if flat.get(start..start + 3) != Some(&[31, 139, 8])
            && flat.get(end + 220..end + 223) == Some(&[31, 139, 8])
        {
            start = end + 220;
        }
    }
    Ok(result)
}
type Edit<'a> = (u32, &'a str, &'a str, &'a Path);
pub fn run(path: &Path, edit: Option<Edit>) -> R<Value> {
    let original = input(path)?;
    let mut f = RevitFile::open_bytes(original.clone())?;
    let release = f.layout_release()?;
    let mut expected = params(&mut f)?;
    let saved = saved_elements_lossy(&mut f).value;
    let mut r = json!({"schema":"planta.rvt-mark/1","release":release,"sha256":hash(&original),"elementos_lidos":saved.len(),"com_parametros":expected.len(),"abertura_revit":"nao_testada"});
    let Some((id, old, new, dir)) = edit else {
        let mut marks = Vec::new();
        for (id, elem) in &expected {
            for p in elem["entries"].as_array().ok_or("Parâmetros inválidos")? {
                if p["parameter_id"] == -1001203 && p["source_element_id"] == *id {
                    marks.push(json!({"id":id,"classe":elem["class"],"mark":p["value"]}));
                }
            }
        }
        r["marcas"] = json!(marks);
        return Ok(r);
    };
    if !(2019..=2027).contains(&release)
        || f.basic_file_info()?.version != release
        || old == new
        || old.is_empty()
        || old.len() > 100
        || utf(old).len() != utf(new).len()
        || new.trim().is_empty()
        || new.chars().any(char::is_control)
    {
        return Err("Versão ou largura UTF-16 não suportada".into());
    }
    let element = saved
        .iter()
        .find(|e| e.id.as_u32() == Some(id))
        .ok_or("ElementId não encontrado")?;
    if expected.values().any(|v| {
        v["entries"].as_array().is_some_and(|items| {
            items
                .iter()
                .any(|p| p["parameter_id"] == -1001203 && p["value"] == new)
        })
    }) {
        return Err("Mark de destino já encontrado".into());
    }
    let foundation = (release == 2024
        && expected
            .get(&id)
            .is_some_and(|row| row["class"] == "StructuralFoundation")
        && expected.iter().any(|(k, v)| {
            *k != id
                && v["entries"].as_array().is_some_and(|rows| {
                    rows.iter()
                        .any(|p| p["parameter_id"] == -1001203 && p["value"] == old)
                })
        }))
    .then_some(id);
    let row = expected.get_mut(&id).ok_or("Sem parâmetros")?;
    let mut changed = 0;
    for param in row["entries"].as_array_mut().ok_or("Lista ausente")? {
        if param["value"] == old
            && param["parameter_id"] == -1001203
            && param["source_element_id"] == id
        {
            param["value"] = json!(new);
            changed += 1
        }
    }
    if changed != 1 {
        return Err("Mark não identificado univocamente no elemento".into());
    }
    let mut target = None;
    let mut slot = false;
    for family_slot in [false, true] {
        if family_slot
            && (target.is_some() || release != 2020 || element.class_name != "FamilyInstance")
        {
            break;
        }
        for name in f.partition_stream_names() {
            if let Some((data, at)) = patch(
                &f.read_stream(&name)?,
                old,
                new,
                release >= 2024,
                family_slot,
                foundation,
            )? {
                if target.is_some() {
                    return Err("Múltiplas partições candidatas".into());
                }
                target = Some((name, data, at));
                slot = family_slot;
            }
        }
    }
    r["perfil"] = json!(if foundation.is_some() {
        "foundation_dual_id_2024"
    } else if slot {
        "family_slot_2020"
    } else if release >= 2024 {
        "id64"
    } else {
        "id32"
    });
    let (name, data, at) = target.ok_or("Registo Mark fora do perfil")?;
    let mut out = original.clone();
    {
        let mut compound = cfb::CompoundFile::open(Cursor::new(&mut out))?;
        let mut stream = compound.open_stream(&name)?;
        if stream.len() != data.len() as u64 {
            return Err("Tamanho CFB inconsistente".into());
        }
        stream.seek(SeekFrom::Start(0))?;
        stream.write_all(&data)?;
        stream.flush()?;
    }
    f.release_inflated_partitions();
    let mut g = RevitFile::open_bytes(out.clone())?;
    if g.stream_names() != f.stream_names() || g.layout_release()? != release {
        return Err("Directório CFB alterado".into());
    }
    for k in f.stream_names() {
        let bytes = g.read_stream(&k)?;
        if (k == name && bytes != data) || (k != name && bytes != f.read_stream(&k)?) {
            return Err("Stream divergente".into());
        }
    }
    if params(&mut g)? != expected || saved_elements_lossy(&mut g).value != saved {
        return Err("Parâmetros ou identidades divergentes".into());
    }
    r["edicao"] = json!({"id":id,"unique_id":element.unique_id,"classe":element.class_name,"campo":"Mark","antes":old,"depois":new,"stream":name,"inicio_gzip_logico":at});
    r["sha256_saida"] = json!(hash(&out));
    r["bytes_diferentes"] = json!(original.iter().zip(&out).filter(|(a, b)| a != b).count());
    r["streams_inalterados"] = json!(f.stream_names().len() - 1);
    r["identidades_e_parametros_relidos"] = json!(true);
    r["estado"] = json!("edicao_experimental_metadados_de_pagina_nao_validados");
    super::publish(dir, "marca.experimental.rvt", &out, &r)?;
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gzip_fit() {
        let d = [7u8; 1024];
        let gzip = encode(&d, 180).unwrap();
        assert_eq!(inflate(&gzip).unwrap(), d);
        assert!(encode(&d, 10).is_err());
    }
    #[test]
    fn bad_size() {
        let mut b = vec![0; 44];
        b.extend([31, 139, 8]);
        assert!(patch(&b, "A", "B", false, false, None).is_err());
    }
}

/// Index native identifiers and incoming references. Resolution is limited
/// to records recovered by rvt-rs. Keep class names and release separate.
pub fn graph(path: &Path, dir: &Path) -> R<Value> {
    let raw = input(path)?;
    let source = hash(&raw);
    let mut file = RevitFile::open_bytes(raw)?;
    let version = file.basic_file_info()?.version;
    let layout = file.layout_release()?;
    let decoded = saved_elements_lossy(&mut file);
    let elements = decoded.value;
    if elements.is_empty() {
        return Err("Sem elementos recuperados".into());
    }
    let mut by_guid = BTreeMap::new();
    let mut by_id = BTreeMap::new();
    let mut incoming = BTreeMap::<i64, Vec<(&str, i64)>>::new();
    let mut classes = BTreeMap::new();
    let mut counts = BTreeMap::new();
    let mut unresolved = 0;
    for (i, e) in elements.iter().enumerate() {
        if e.unique_id.is_empty()
            || by_guid.insert(&e.unique_id, e.id.get()).is_some()
            || by_id.insert(e.id.get(), i).is_some()
        {
            return Err("Identidade RVT ausente ou repetida".into());
        }
        *classes.entry(&e.class_name).or_insert(0usize) += 1;
    }
    for e in &elements {
        for (name, target) in [
            ("level", e.level_id),
            ("view", e.owner_view_id),
            ("family", e.family_id),
            ("owner", e.owner_id),
            ("created", e.created_phase_id),
            ("demolished", e.demolished_phase_id),
            ("option", e.design_option_id),
        ] {
            if let Some(t) = target {
                if !by_id.contains_key(&t.get()) {
                    unresolved += 1
                }
                *counts.entry(name).or_insert(0usize) += 1;
                incoming
                    .entry(t.get())
                    .or_default()
                    .push((name, e.id.get()))
            }
        }
    }
    let report = json!({"schema":"planta.rvt-graph/1","versao":version,"layout":layout,"fonte":source,"identidades":elements.len(),"classes":classes.len(),"referencias":counts,"nao_resolvidas":unresolved,"avisos":decoded.diagnostics.warnings.len(),"sha256_identidades":hash(&serde_json::to_vec(&by_guid)?),"sha256_relacoes":hash(&serde_json::to_vec(&incoming)?)});
    let b = serde_json::to_vec(
        &json!({"classes":classes,"registos":elements,"entradas":incoming,"indice":by_id,"unique_id":by_guid}),
    )?;
    super::publish(dir, "graph.json", &b, &report)?;
    Ok(report)
}

#[cfg(test)]
#[test]
fn dual_identity_must_agree() {
    for delta in [335, 347] {
        let mut d = vec![0u8; 512];
        d[..8].copy_from_slice(&512321u64.to_le_bytes());
        d[56..62].copy_from_slice(&[0xd3, 2, 1, 0, 0, 0]);
        d[62..70].copy_from_slice(&512321u64.to_le_bytes());
        assert!(foundation_at(&d, delta + 62, 512321));
        assert!(!foundation_at(&d, delta + 62, 512319));
        d[62] ^= 1;
        assert!(!foundation_at(&d, delta + 62, 512321));
    }
}
