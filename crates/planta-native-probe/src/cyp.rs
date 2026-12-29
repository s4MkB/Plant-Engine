//! CYP envelope observed on the public IFC Builder 2025.b corpus.
//! Never interpret embedded names as filesystem paths or change product metadata.
use super::{hash, input, R};
use flate2::{bufread::GzDecoder, Compression, GzBuilder};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    path::Path,
};

const LIMIT: usize = 128 * 1024 * 1024;
#[derive(PartialEq, Debug)]
struct Archive {
    label: String,
    code: u32,
    items: Vec<(String, Vec<u8>)>,
}
fn take<'a>(b: &mut &'a [u8], n: usize) -> R<&'a [u8]> {
    let (prefix, tail) = b.split_at_checked(n).ok_or("CYP truncado")?;
    *b = tail;
    Ok(prefix)
}
fn word(b: &mut &[u8]) -> R<u32> {
    Ok(u32::from_le_bytes(take(b, 4)?.try_into()?))
}
fn string(b: &mut &[u8]) -> R<String> {
    let n = word(b)? as usize;
    if n == 0 || n % 2 != 0 || n > 8192 {
        return Err("Comprimento UTF-16 inválido".into());
    }
    let s = String::from_utf16(
        &take(b, n)?
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect::<Vec<_>>(),
    )?;
    if s.chars().any(char::is_control) {
        return Err("Texto CYP inválido".into());
    }
    Ok(s)
}
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(((s.encode_utf16().count() * 2) as u32).to_le_bytes());
    b.extend(s.encode_utf16().flat_map(u16::to_le_bytes))
}
fn inflate(data: &[u8]) -> R<Vec<u8>> {
    let mut gzip = GzDecoder::new(data);
    let mut b = Vec::new();
    gzip.by_ref().take((LIMIT + 1) as u64).read_to_end(&mut b)?;
    if b.len() > LIMIT || !gzip.into_inner().is_empty() {
        return Err("CYP excessivo ou sufixo inesperado".into());
    }
    Ok(b)
}
impl Archive {
    fn decode(mut b: &[u8]) -> R<Self> {
        if word(&mut b)? != 3 || word(&mut b)? != 1 {
            return Err("Perfil CYP desconhecido".into());
        }
        let label = string(&mut b)?;
        let code = word(&mut b)?;
        let n = word(&mut b)?;
        if !(1..=1024).contains(&n) {
            return Err("Número de entradas CYP inválido".into());
        }
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for _ in 0..n {
            let len = usize::try_from(u64::from_le_bytes(take(&mut b, 8)?.try_into()?))?;
            let name = string(&mut b)?;
            if !seen.insert(name.replace('/', "\\").to_lowercase())
                || name.split(['\\', '/']).any(|x| x == ".." || x == ".")
            {
                return Err("Caminho duplicado ou relativo inseguro".into());
            }
            items.push((name, take(&mut b, len)?.to_vec()));
        }
        if !b.is_empty() {
            return Err("Bytes fora da tabela CYP".into());
        }
        Ok(Self { label, code, items })
    }
    fn serialise(&self) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend(3u32.to_le_bytes());
        b.extend(1u32.to_le_bytes());
        put(&mut b, &self.label);
        b.extend(self.code.to_le_bytes());
        b.extend((self.items.len() as u32).to_le_bytes());
        for (name, v) in &self.items {
            b.extend((v.len() as u64).to_le_bytes());
            put(&mut b, name);
            b.extend(v)
        }
        b
    }
    fn write(&self) -> R<Vec<u8>> {
        let mut gzip = GzBuilder::new()
            .operating_system(11)
            .write(Vec::new(), Compression::best());
        gzip.write_all(&self.serialise())?;
        Ok(gzip.finish()?)
    }
}
pub fn run(p: &Path, dir: Option<&Path>) -> R<Value> {
    let raw = input(p)?;
    let b = inflate(&raw)?;
    let a = Archive::decode(&b)?;
    if a.serialise() != b {
        return Err("Serialização CYP divergente".into());
    }
    let suffix = |ext: &str| {
        a.items
            .iter()
            .filter(|(n, _)| n.to_ascii_lowercase().ends_with(ext))
            .count()
    };
    let mut r = json!({"schema":"planta.cyp/1","sha256":hash(&raw),"perfil":[3,1],"codigo_opaco":a.code,"entradas":a.items.len(),"c3e":suffix(".c3e"),"cbim":suffix(".cbim"),"bytes_internos":b.len(),"sha256_interno":hash(&b),"estado":"envelope_lido","abertura_cype":"nao_testada","cria_obra":false});
    // Never expose absolute paths from third-party samples. Distinguish
    // folder roles and possible companion files without assuming their schema.
    let mut parts = vec![];
    for (name, data) in &a.items {
        let lower = name.replace('\\', "/").to_lowercase();
        let leaf = lower.rsplit('/').next().unwrap_or_default();
        let ext = leaf.rsplit_once('.').map(|p| p.1).unwrap_or("");
        let role = match ext {
            "c3e" => "c3e",
            "c3p" => "c3p",
            "cbim" => "cbim",
            "res" => "res",
            "dat" => "dat",
            _ => "outro",
        };
        let folder = lower.split('/').any(|s| s.ends_with(".dat"));
        parts.push(json!({"nome_sha256":hash(name.as_bytes()),"tipo":role,"pasta_dat":folder,"bytes":data.len(),"sha256":hash(data)}));
    }
    r["membros"] = json!(parts);
    r["obra_estrutural_validada"] = json!(false);
    if let Some(dst) = dir {
        if a.code != 120003
            || suffix(".cbim") != 1
            || suffix(".c3e") != 0
            || !a.items[0].1.starts_with(b"\x02\x01\x0b\0CYPE-2025-b")
        {
            return Err("Reescrita limitada ao perfil IFC Builder ensaiado".into());
        }
        let out = a.write()?;
        if inflate(&out)? != b {
            return Err("CYP divergente ao reabrir".into());
        }
        r["estado"] = json!("envelope_reescrito_sem_alterar_membros");
        r["sha256_saida"] = json!(hash(&out));
        r["igualdade_descomprimida"] = json!(true);
        super::publish(dst, "arquivo.experimental.cyp", &out, &r)?;
    }
    Ok(r)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Archive {
        Archive {
            label: "laboratório".into(),
            code: 0,
            items: vec![
                ("a.dat\\Piso Único".into(), vec![1, 2, 3]),
                ("a".into(), vec![]),
            ],
        }
    }
    #[test]
    fn roundtrip() {
        let a = sample();
        let data = inflate(&a.write().unwrap()).unwrap();
        assert_eq!(Archive::decode(&data).unwrap(), a);
        for n in 0..data.len() {
            assert!(Archive::decode(&data[..n]).is_err())
        }
    }
    #[test]
    fn names() {
        for k in ["../a", "A", "a.dat/PISO ÚNICO"] {
            let mut a = sample();
            a.items.push((k.into(), vec![]));
            assert!(Archive::decode(&a.serialise()).is_err())
        }
    }
    #[test]
    fn integrity() {
        let mut data = sample().write().unwrap();
        data.push(3);
        assert!(inflate(&data).is_err());
        data.pop();
        let i = data.len() - 8;
        data[i] ^= 1;
        assert!(inflate(&data).is_err())
    }
}

/// Preserve every member of an existing profile 3/1, even if it is opaque.
/// The inputs are never extracted, edited, or labelled as calculated work.
pub fn preserve(src: &Path, out: &Path) -> R<Value> {
    let raw = input(src)?;
    let b = inflate(&raw)?;
    let a = Archive::decode(&b)?;
    let mut roles = BTreeSet::new();
    let mut count = BTreeSet::new();
    for (name, bytes) in &a.items {
        let path = name.to_lowercase().replace('\\', "/");
        let mut parts = path.rsplit('/');
        let leaf = parts.next().unwrap_or_default();
        if leaf.is_empty() {
            return Err("Nome vazio".into());
        }
        for parent in parts {
            for role in ["dat", "res"] {
                if parent == role || parent.ends_with(&format!(".{role}")) {
                    roles.insert(role);
                }
            }
        }
        for ext in ["c3e", "c3p", "dat", "res", "cbim"] {
            if leaf.ends_with(&format!(".{ext}")) {
                count.insert((ext, hash(name.as_bytes()), bytes.len(), hash(bytes)));
            }
        }
    }
    let buf = a.write()?;
    let restored = inflate(&buf)?;
    if restored != b || Archive::decode(&restored)? != a {
        return Err("Diferença interna CYP".into());
    }
    let report = json!({"schema":"planta.cyp-preserve/1","origem":hash(&raw),"saida":hash(&buf),"perfil":[3,1],"membros":a.items.len(),"pastas":roles,"ficheiros_seleccionados":count,"igualdade_descomprimida":true,"cria_obra":false,"recalcula":false,"abertura":"nao_testada"});
    super::publish(out, "preservado.experimental.cyp", &buf, &report)?;
    Ok(report)
}
