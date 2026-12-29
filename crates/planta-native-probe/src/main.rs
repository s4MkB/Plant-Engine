//! Independent probes and restricted experimental native encoders.
mod placement;
mod cyp;
mod asc;
mod live;
mod rof;
mod marks;
mod escritor;
mod cype;
mod records;
use cadmpeg_codec_pln::PlnCodec;
use cadmpeg_core::decode::InspectOptions;
use cadmpeg_ir::codec::Codec;
use rvt::{RevitFile,ifc::{RvtDocExporter,entities::IfcEntity}};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,io::{self,Cursor,Read},fs::File,path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX:u64=32*1024*1024;
fn input(path:&Path)->R<Vec<u8>>{
    limited(path,MAX)
}
fn limited(path:&Path,limit:u64)->R<Vec<u8>>{
    let f=File::open(path)?;
    let m=f.metadata()?;
    if !m.is_file()||m.len()>limit{return Err("Amostra deve ser ficheiro regular dentro do limite".into());}
    let mut data=Vec::new();
    f.take(limit+1).read_to_end(&mut data)?;
    if data.len() as u64>limit{return Err("Amostra excede limite".into());}
    Ok(data)
}
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn pln(b:&[u8])->R<Value>{
    let report=PlnCodec.inspect(&mut Cursor::new(b),&InspectOptions::default())?;
    Ok(json!({"schema":"planta.pln-probe/1","backend":"cadmpeg-codec-pln 0.7.18","sha256":hash(b),
        "report":report,"estado":"inspeccao_contentor_apenas","nota":"Não descodifica paredes, vigas ou geometria PLN e não escreve PLN."}))
}
fn revit(p:&Path)->R<Value>{
    let b=input(p)?;
    if !b.starts_with(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]){
        return Err("RVT: assinatura CFB ausente".into());
    }
    let sha=hash(&b);
    drop(b);
    let mut file=RevitFile::open(p)?;
    let result=RvtDocExporter.export_with_diagnostics(&mut file)?;
    let mut counts:BTreeMap<String,usize>=BTreeMap::new();
    for entity in &result.model.entities{
        if let IfcEntity::BuildingElement{ifc_type,..}=entity{
            *counts.entry(ifc_type.as_str().to_string()).or_default()+=1;
        }
    }
    // Verificar que a amostra não mudou durante a análise.
    if hash(&input(p)?)!=sha{return Err("RVT alterado durante análise".into());}
    Ok(json!({"schema":"planta.rvt-probe/1","backend":"rvt-rs 1778255ea91bceffb3405e862195b1f26b11435e",
        "sha256":sha,"elementos_recuperados_por_tipo":counts,"diagnostico":result.diagnostics,
        "estado":"leitura_experimental","nota":"Contagens de elementos recuperados, não certificação de totalidade/precisão. Não escreve RVT."}))
}
fn main()->R<()>{
    let args:Vec<_>=std::env::args_os().skip(1).collect();
    let p=|n:usize|Path::new(&args[n]);
    let s=|n:usize|args[n].to_str().ok_or("Argumento não UTF-8");
    let cmd=args.first().and_then(|v|v.to_str()).unwrap_or("");
    let report=match(cmd,args.len()){
        ("cyp-inspect",2)=>Some(cyp::run(p(1),None)?),
        ("cyp-preserve",3)=>Some(cyp::preserve(p(1),p(2))?),
        ("cyp-repack",3)=>Some(cyp::run(p(1),Some(p(2)))?),
        ("pln-add-wall",4)=>Some(rof::insert::add(p(1),p(2),p(3))?),
        ("pln-logical",2)=>Some(rof::insert::logical(p(1))?),
        ("archicad-check",3)=>Some(live::check(p(1),s(2)?.parse()?)?),
        ("cype-detail",4)=>Some(asc::detail(p(1),p(2),p(3))?),
        ("cype-asc-read",3)=>Some(asc::read(p(1),p(2))?),
        ("cype-asc-write",3)=>Some(asc::write(p(1),p(2))?),
        ("pln-index",2)=>Some(rof::run(p(1),None)?),
        ("pln-graph",3)=>Some(rof::graph::run(p(1),p(2))?),
        ("pln-width",6)=>Some(rof::graph::width(p(1),s(2)?,s(3)?.parse()?,s(4)?.parse()?,p(5))?),
        ("pln-compare-ifc",3)=>Some(rof::compare(p(1),p(2))?),
        ("pln-id",6)=>Some(rof::run(p(1),Some((s(2)?,s(3)?,s(4)?,p(5))))?),
        ("pln-wall-end",7)=>Some(rof::endpoint(p(1),s(2)?,s(3)?,[s(4)?.parse()?,s(5)?.parse()?],p(6))?),
        ("rvt-marks",2)=>Some(marks::run(p(1),None)?),
        ("rvt-graph",3)=>Some(marks::graph(p(1),p(2))?),
        ("rvt-mark",6)=>Some(marks::run(p(1),Some((s(2)?.parse()?,s(3)?,s(4)?,p(5))))?),
        _=>None,
    };
    if let Some(v)=report{serde_json::to_writer_pretty(io::stdout().lock(),&v)?;println!();return Ok(())}
    if args.first().is_some_and(|a|a=="records"){
        let r=records::cli(&args[1..])?;
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()==2&&args[0]=="cype-inventory"{
        let r=cype::inventario(Path::new(&args[1]))?;
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()==3&&args[0]=="cype-diff"{
        let r=cype::comparar(Path::new(&args[1]),Path::new(&args[2]))?;
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()==3&&args[0]=="rvt-rebuild"{
        let r=escritor::rvt_rebuild(Path::new(&args[1]),Path::new(&args[2]))?;
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()==2&&args[0]=="rof-fixture"{
        let r=escritor::rof_fixture(Path::new(&args[1]))?;
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()==3&&args[0]=="rvt-compare-ifc"{
        let actual=revit(Path::new(&args[1]))?;
        let reference=escritor::ifc_wall_count(&input(Path::new(&args[2]))?)?;
        let recovered=actual["elementos_recuperados_por_tipo"].as_object().map(|m|m.iter().filter(|(k,_)|k.eq_ignore_ascii_case("IfcWall")||k.eq_ignore_ascii_case("IfcWallStandardCase")).filter_map(|(_,v)|v.as_u64()).sum::<u64>()).unwrap_or(0);
        let r=json!({"reference_walls":reference,"recovered_walls":recovered,"count_match":reference>0&&reference as u64==recovered,"reader":actual,"nota":"Comparação de contagens, não valida geometria nem propriedades."});
        serde_json::to_writer_pretty(io::stdout().lock(),&r)?;println!();return Ok(());
    }
    if args.len()!=2{return Err("uso: planta-native-probe pln|rvt FICHEIRO".into());}
    let p=Path::new(&args[1]);
    let out=match args[0].to_str(){Some("pln")=>pln(&input(p)?)?,Some("rvt")=>revit(p)?,_=>return Err("Formato esperado: pln ou rvt".into())};
    serde_json::to_writer_pretty(io::stdout().lock(),&out)?;println!();Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn falso_pln_rejeitado(){assert!(pln(b"not a native project").is_err());}
    #[test]fn contentor_rof_sintetico(){
        // Fixture de enquadramento, não um documento Archicad gravado pela aplicação.
        // Campos de acordo com o leitor público cadmpeg; sem base de dados de objectos.
        let mut v=vec![0u8;96];v[..8].copy_from_slice(b"ROF FDB ");
        v[8..10].copy_from_slice(&16u16.to_le_bytes());v[10..12].copy_from_slice(&2u16.to_le_bytes());
        v[14]=1;v[15]=1;v[32..34].copy_from_slice(b"BL");
        v[34..38].copy_from_slice(&4u32.to_le_bytes());v[38..40].copy_from_slice(&0xfde8u16.to_le_bytes());
        v[40..43].copy_from_slice(&[1,0xb1,0x80]);v[43..59].fill(0x11);
        v[59..63].copy_from_slice(&20u32.to_le_bytes());v[63..67].copy_from_slice(&0x8236u32.to_le_bytes());
        v[67..83].fill(0x22);
        let r=pln(&v).unwrap();assert_eq!(r["estado"],"inspeccao_contentor_apenas");
        assert!(r["report"]["entries"].as_array().is_some_and(|v|!v.is_empty()));
    }
}

/// Only publish after in-memory verification. Never overwrite a user project.
fn publish(dir:&Path,name:&str,bytes:&[u8],report:&Value)->R<()> {
    use std::{fs,io::Write};
    let receipt=serde_json::to_vec_pretty(report)?;
    fs::create_dir(dir)?;
    let save=|name:&str,data:&[u8]|->R<()> {
        let path=dir.join(name);
        let mut file=fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
        file.write_all(data)?;
        file.sync_all()?;
        if limited(&path,64*1024*1024)?!=data{return Err("Verificação em disco falhou".into())}
        Ok(())
    };
    save("receipt.json",&receipt)?;
    save(name,bytes)
}
