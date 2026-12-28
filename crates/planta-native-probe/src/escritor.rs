//! Experimental encoders: preserve what is known, refuse unsupported semantics.
//! No claim of opening reconstituted files in commercial programs.
use super::{R,input,hash,pln};
use serde_json::{json,Value};
use std::{fs,io::Write,path::Path};
use rvt::RevitFile;

pub(crate) fn rvt_rebuild(src:&Path,dir:&Path)->R<Value>{
    let original=input(src)?;
    let source_hash=hash(&original);
    // New directory only, never modify or replace original.
    let mut a=RevitFile::open(src)?;
    let mut names=a.stream_names();names.sort();
    if names.is_empty(){return Err("RVT sem streams".into());}
    fs::create_dir(dir)?;
    let dst=dir.join("reconstructed.experimental.rvt");
    let result=(||->R<Value>{
        rvt::writer::copy_file(src,&dst)?;
        let mut b=RevitFile::open(&dst)?;
        let mut bn=b.stream_names();bn.sort();
        if bn!=names{return Err("Lista de streams mudou".into());}
        for n in &names{
            if a.read_stream(n)?!=b.read_stream(n)?{return Err(format!("Stream alterado: {n}").into());}
        }
        if hash(&input(src)?)!=source_hash{return Err("Origem alterada".into());}
        let out_hash=hash(&input(&dst)?);
        Ok(json!({"schema":"planta.rvt-rebuild/1","ficheiro":"reconstructed.experimental.rvt","streams_preservados":names.len(),
            "sha256_origem":source_hash,"sha256_saida":out_hash,"bytes_identicos":source_hash==out_hash,
            "estado":"contentor_reconstruido_sem_edicao_semantica","abertura_revit":"nao_testada",
            "nota":"Recria o CFB e preserva conteúdo dos streams; metadados de storage/layout e editabilidade não certificados."}))
    })();
    match result{Ok(r)=>{fs::write(dir.join("receipt.json"),serde_json::to_vec_pretty(&r)?)?;Ok(r)},Err(e)=>{let _=fs::remove_file(dst);Err(e)}}
}
// Framing of observed modern ROF FDB blocks, not object-database serialization.
// Public reference: cadmpeg-codec-pln, commit 5b5bbcf2ee02f82b4c6863ee82e824d760bb3073.
const ALIGN:usize=16;
fn bloco(kind:u16,payload:&[u8])->R<Vec<u8>>{
    if payload.len()>1024*1024{return Err("BL payload excede 1 MiB".into());}
    let len=(11+payload.len()).div_ceil(ALIGN)*ALIGN;
    let mut b=vec![0;len];
    b[..2].copy_from_slice(b"BL");b[2..6].copy_from_slice(&u32::try_from(len/ALIGN)?.to_le_bytes());
    b[6..8].copy_from_slice(&kind.to_le_bytes());b[8..11].copy_from_slice(&[1,0xb1,0x80]);
    b[11..11+payload.len()].copy_from_slice(payload);Ok(b)
}
fn rof_sintetico()->R<Vec<u8>>{
    let mut v=vec![0;32];v[..8].copy_from_slice(b"ROF FDB ");
    v[8..10].copy_from_slice(&16u16.to_le_bytes());v[10..12].copy_from_slice(&2u16.to_le_bytes());v[14]=1;v[15]=1;
    let mut root=vec![0;53];root[..16].fill(0x11);
    root[16..20].copy_from_slice(&20u32.to_le_bytes());root[20..24].copy_from_slice(&0x8236u32.to_le_bytes());root[24..40].fill(0x22);
    v.extend(bloco(0xfde8,&root)?);
    // Opaque fixture bytes for testing lengths only; NOT a wall or a BIM record.
    v.extend(bloco(0x0099,b"PLANTA opaque test record")?);Ok(v)
}
fn bl_roundtrip(v:&[u8])->R<Vec<u8>>{
    if v.len()<32||&v[..8]!=b"ROF FDB "||v[8..10]!=16u16.to_le_bytes(){return Err("ROF/BL fora do perfil experimental".into());}
    let mut out=v[..32].to_vec();let mut pos=32;let mut count=0;
    while pos<v.len(){
        if count>=8192{return Err("Demasiados blocos".into());}
        let h=v.get(pos..pos+11).ok_or("BL truncado")?;
        if &h[..2]!=b"BL"||h[8..11]!=[1,0xb1,0x80]{return Err("BL desconhecido: não reescrever".into());}
        let n=u32::from_le_bytes(h[2..6].try_into()?) as usize;
        let size=n.checked_mul(16).ok_or("BL overflow")?;
        if size<16{return Err("BL tamanho inválido".into());}
        let b=v.get(pos..pos.checked_add(size).ok_or("BL overflow")?).ok_or("BL truncado")?;
        let kind=u16::from_le_bytes(h[6..8].try_into()?);
        out.extend(bloco(kind,&b[11..])?);
        pos+=size;count+=1;
    }
    if count==0{return Err("Sem blocos BL".into());}
    Ok(out)
}
pub(crate) fn rof_fixture(dir:&Path)->R<Value>{
    let v=rof_sintetico()?;
    let out=bl_roundtrip(&v)?;
    if out!=v{return Err("ROF não reproduzido".into());}
    let report=pln(&out)?;
    fs::create_dir(dir)?;
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(dir.join("rof-bl.synthetic.bin"))?;
    f.write_all(&out)?;f.sync_all()?;
    let r=json!({"schema":"planta.rof-writer/1","ficheiro":"rof-bl.synthetic.bin","sha256":hash(&out),"roundtrip_byte_exact":true,
        "reader_report":report,"estado":"fixture_de_contentor_sem_elementos_bim","abertura_archicad":"nao_testada"});
    fs::write(dir.join("receipt.json"),serde_json::to_vec_pretty(&r)?)?;Ok(r)
}
/// Count only STEP entity declarations, tolerate spaces around '=' and '('.
/// This corpus uses one declaration per line. Not a general STEP parser.
pub(crate) fn ifc_wall_count(bytes:&[u8])->R<usize>{
    let text=std::str::from_utf8(bytes)?;
    if !text.contains("ISO-10303-21;"){return Err("Não é STEP".into());}
    let mut n=0;
    for line in text.lines(){
        let l=line.trim_start();
        if !l.starts_with('#'){continue;}
        let Some((id,rhs))=l.split_once('=')else{continue;};
        if !id[1..].trim().bytes().all(|x|x.is_ascii_digit()){continue;}
        let Some((class,_))=rhs.split_once('(')else{continue;};
        if matches!(class.trim().to_ascii_uppercase().as_str(),"IFCWALL"|"IFCWALLSTANDARDCASE"){n+=1;}
    }
    Ok(n)
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn rof_blocos_roundtrip(){let b=rof_sintetico().unwrap();assert_eq!(b,bl_roundtrip(&b).unwrap());assert!(pln(&b).is_ok());}
    #[test]fn rof_truncamento(){let mut b=rof_sintetico().unwrap();b.pop();assert!(bl_roundtrip(&b).is_err());}
    #[test]fn rof_tamanho_zero(){let mut b=rof_sintetico().unwrap();b[34..38].fill(0);assert!(bl_roundtrip(&b).is_err());}
    #[test]fn ifc_count_spaces(){assert_eq!(ifc_wall_count(b"ISO-10303-21;\n#1= IFCWALL ('x');\n#2 = IFCWALLSTANDARDCASE('x');\n#3=IFCWALLTYPE('x');").unwrap(),2);}
}
