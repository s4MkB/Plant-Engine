//! Experimental read-only probes. No proprietary writer, no Revit/Archicad SDK.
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
    let f=File::open(path)?;
    let m=f.metadata()?;
    if !m.is_file()||m.len()>MAX{return Err("Amostra deve ser ficheiro regular até 32 MiB".into());}
    let mut data=Vec::new();
    f.take(MAX+1).read_to_end(&mut data)?;
    if data.len() as u64>MAX{return Err("Amostra excede limite".into());}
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
