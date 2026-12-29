//! CYPECAD ASCII exchange profile based on the three public CYPE examples.
//! Retain signed endpoints and source axes, with no SI or sign conversion.
use super::{hash, input, publish, R};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};
const NAMES: [&str; 3] = ["NUDOS.asc", "BARRAS.asc", "REAC.asc"];
#[derive(Deserialize, Serialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
struct Model {
    nodes: Vec<(u32, [f64; 3], String)>,
    bars: Vec<(u32, i32, i32, String, String, [f64; 19])>,
    reactions: Vec<(u32, u32, [f64; 6])>,
}
fn load(dir: &Path) -> R<[Vec<u8>; 3]> {
    Ok([
        input(&dir.join(NAMES[0]))?,
        input(&dir.join(NAMES[1]))?,
        input(&dir.join(NAMES[2]))?,
    ])
}
fn values<const N: usize>(row: &[&str]) -> R<[f64; N]> {
    let mut v = [0.; N];
    if row.len() != N {
        return Err("Número de campos inválido".into());
    }
    for (i, s) in row.iter().enumerate() {
        v[i] = s.trim().parse()?
    }
    Ok(v)
}
fn decode(data: &[Vec<u8>; 3]) -> R<Model> {
    let mut m = Model {
        nodes: vec![],
        bars: vec![],
        reactions: vec![],
    };
    let mut flags = BTreeMap::new();
    for (i, b) in data.iter().enumerate() {
        for (j, line) in std::str::from_utf8(b)?.lines().enumerate() {
            if j >= 100000 || line.len() > 1024 {
                return Err("Limite ASC".into());
            }
            let a: Vec<_> = line.split(',').collect();
            let id = a[0].parse::<u32>()?;
            match (i, a.len()) {
                (0, 5) => {
                    m.nodes.push((id, values(&a[1..4])?, a[4].into()));
                    flags.insert(id, a[4]);
                }
                (1, 25) if a[1].is_empty() => m.bars.push((
                    id,
                    a[2].parse()?,
                    a[3].parse()?,
                    a[4].into(),
                    a[5].into(),
                    values(&a[6..])?,
                )),
                (2, 9) if flags.get(&id) == Some(&a[1]) => {
                    m.reactions.push((id, a[2].parse()?, values(&a[3..])?))
                }
                _ => {
                    return Err(
                        format!("Perfil incompatível em {} linha {}", NAMES[i], j + 1).into(),
                    )
                }
            }
        }
    }
    Ok(m)
}
fn encode(m: &Model) -> R<([Vec<u8>; 3], Value)> {
    let mut nodes = BTreeMap::new();
    let mut bars = BTreeSet::new();
    let mut cases = BTreeSet::new();
    let mut rows = BTreeSet::new();
    let mut supports = BTreeSet::new();
    let mut connected = BTreeSet::new();
    let (mut n, mut b, mut r) = (String::new(), String::new(), String::new());
    let valid = |v: f64| v.is_finite() && v.abs() < 1e10;
    for (id, p, f) in &m.nodes {
        if *id == 0
            || nodes.insert(*id, f).is_some()
            || !matches!(f.as_str(), "______" | "xyzxyz" | "xyz___")
            || !p.iter().copied().all(valid)
        {
            return Err("Nó inválido".into());
        }
        if f != "______" {
            supports.insert(*id);
        }
        write!(n, "{id},{:.1},{:.1},{:.1},{f}\r\n", p[0], p[1], p[2])?;
    }
    for (id, i, j, k, s, v) in &m.bars {
        let (a, z) = (i.unsigned_abs(), j.unsigned_abs());
        if *id == 0
            || !bars.insert(id)
            || a == z
            || !nodes.contains_key(&a)
            || !nodes.contains_key(&z)
            || !v.iter().copied().all(valid)
            || !matches!(
                k.as_str(),
                "PHC" | "RHSC" | "2UP" | "IPE" | "UPN" | "HOR" | "PHR" | "HEB"
            )
            || s.is_empty()
            || s.len() > 40
            || !s
                .bytes()
                .all(|x| x.is_ascii_digit() || x == b'x' || x == b'.')
        {
            return Err("Barra ou secção inválida".into());
        }
        connected.extend([a, z]);
        write!(b, "{id},,{i},{j},{k},{s}")?;
        for (t, x) in v.iter().enumerate() {
            let d = match t {
                2 => 2,
                5..=16 => 1,
                _ => 0,
            };
            write!(b, ",{x:.d$}")?
        }
        b.push_str("\r\n");
    }
    for (id, h, v) in &m.reactions {
        if !supports.contains(id)
            || !connected.contains(id)
            || !rows.insert((*id, *h))
            || !v.iter().copied().all(valid)
        {
            return Err("Reacção inválida ou duplicada".into());
        }
        cases.insert(*h);
        write!(r, "{id},{},{h}, ", nodes[id])?;
        for (t, x) in v.iter().enumerate() {
            if t > 0 {
                r.push(',')
            }
            write!(r, "{x:.3}")?
        }
        r.push_str("\r\n")
    }
    if rows.is_empty() || cases.len().checked_mul(supports.len()) != Some(rows.len()) {
        return Err("Matriz apoio/hipótese incompleta".into());
    }
    let data = [n.into_bytes(), b.into_bytes(), r.into_bytes()];
    if decode(&data)? != *m {
        return Err("Precisão incompatível com o perfil ASC".into());
    }
    let report = json!({"schema":"planta.cype-asc/1","nos":nodes.len(),"barras":bars.len(),"apoios":supports.len(),"hipoteses":cases,"reaccoes":rows.len(),"ficheiros":NAMES,"sha256":data.each_ref().map(|v|hash(v)),"unidades":"convencao da origem, sem conversao","abertura_cypecad":"nao_testada"});
    Ok((data, report))
}
pub fn read(dir: &Path, dst: &Path) -> R<Value> {
    let raw = load(dir)?;
    let m = decode(&raw)?;
    let (data, mut report) = encode(&m)?;
    report["igualdade_binaria"] = json!(data == raw);
    report["sha256_origem"] = json!(raw.each_ref().map(|v| hash(v)));
    publish(dst, "modelo.json", &serde_json::to_vec_pretty(&m)?, &report)?;
    Ok(report)
}
pub fn write(src: &Path, dst: &Path) -> R<Value> {
    use std::io::Write;
    let m: Model = serde_json::from_slice(&input(src)?)?;
    let (data, r) = encode(&m)?;
    std::fs::create_dir(dst)?;
    for (name, b) in NAMES.into_iter().zip(&data) {
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(dst.join(name))?;
        file.write_all(b)?;
        file.sync_all()?;
    }
    if load(dst)? != data {
        return Err("Releitura ASC divergente".into());
    }
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(dst.join("receipt.json"))?;
    f.write_all(&serde_json::to_vec_pretty(&r)?)?;
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consistency() {
        let mut m = Model {
            nodes: vec![
                (1, [0.; 3], "xyzxyz".into()),
                (2, [0., 10., 0.], "______".into()),
            ],
            bars: vec![(1, 1, -2, "HOR".into(), "30x30".into(), [0.; 19])],
            reactions: vec![(1, 0, [0.; 6])],
        };
        assert!(encode(&m).is_ok());
        m.reactions[0].2[1] = 0.0001;
        assert!(encode(&m).is_err());
        m.reactions[0].2[1] = 0.;
        m.bars[0].2 = 3;
        assert!(encode(&m).is_err());
        m.bars[0].2 = 2;
        m.reactions.push((1, 0, [1.; 6]));
        assert!(encode(&m).is_err());
    }
}

/// Local analysis supplement. Combinations use caller-provided coefficients.
/// Polyline lengths are centreline lengths, without bend allowances.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Detail {
    combinations: BTreeMap<String, Vec<(u32, f64)>>,
    rebar: Vec<Bar>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Bar {
    mark: String,
    member: u32,
    diameter_mm: u32,
    path_mm: Vec<[f64; 3]>,
}
pub fn detail(src: &Path, spec: &Path, dst: &Path) -> R<Value> {
    let m: Model = serde_json::from_slice(&input(src)?)?;
    let (_, profile) = encode(&m)?;
    let d: Detail = serde_json::from_slice(&super::limited(spec, 1 << 20)?)?;
    let reactions: BTreeMap<_, _> = m
        .reactions
        .iter()
        .map(|(id, h, r)| ((*id, *h), r))
        .collect();
    let supports: BTreeSet<_> = m.reactions.iter().map(|a| a.0).collect();
    let members: BTreeSet<_> = m.bars.iter().map(|a| a.0).collect();
    let mut tags = BTreeSet::new();
    let mut lengths = vec![];
    let mut sums = vec![];
    if d.combinations.len().saturating_mul(supports.len()) > 100000 || d.combinations.is_empty() {
        return Err("Limite de combinações".into());
    }
    for (name, terms) in &d.combinations {
        let mut seen = BTreeSet::new();
        if name.trim().is_empty()
            || name.len() > 80
            || terms.is_empty()
            || terms.len() > 64
            || terms
                .iter()
                .any(|(h, c)| !seen.insert(*h) || c.abs() > 100.)
        {
            return Err("Combinação inválida".into());
        }
        for id in &supports {
            let mut sum = [0.; 6];
            for (case, factor) in terms {
                let row = reactions.get(&(*id, *case)).ok_or("Hipótese inexistente")?;
                for i in 0..6 {
                    sum[i] += factor * row[i];
                }
            }
            sums.push(json!({"combinacao":name,"no":id,"componentes":sum}));
        }
    }
    for b in &d.rebar {
        if !members.contains(&b.member)
            || !tags.insert(&b.mark)
            || b.mark.trim().is_empty()
            || !(1..=100).contains(&b.diameter_mm)
            || b.path_mm.len() < 2
        {
            return Err("Armadura inválida ou sem suporte".into());
        }
        let mut total = 0.;
        for p in b.path_mm.windows(2) {
            let l = (p[1][0] - p[0][0])
                .hypot(p[1][1] - p[0][1])
                .hypot(p[1][2] - p[0][2]);
            if !(0.001..1e7).contains(&l) {
                return Err("Segmento inválido".into());
            }
            total += l
        }
        lengths.push(json!({"varao":b,"comprimento_eixo_mm":total}));
    }
    let r = json!({"schema":"planta.structural/1","perfil":profile,"combinacoes":d.combinations.len(),"varoes":lengths.len(),"calculo_normativo":false,"gravacao_c3e":false});
    let output = json!({"combinacoes":d.combinations,"reaccoes":sums,"armaduras":lengths});
    publish(
        dst,
        "detalhe.json",
        &serde_json::to_vec_pretty(&output)?,
        &r,
    )?;
    Ok(r)
}
