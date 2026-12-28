//! DWG binário opcional: acadrust (MPL-2.0), sem aplicações externas.
//! Conversão controlada APENAS dos DXF LINE/TEXT produzidos pelo PLANTA.
//! Não converte projectos PLN/RVT nem promete conversão arbitrária de desenhos AEC.
use acadrust::{DxfReader,DxfWriter,DwgReader,DwgWriter};
use dxf::{Drawing,entities::EntityType};
use serde_json::json;
use std::path::Path;
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn q(x:f64)->R<i64>{if !x.is_finite()||x.abs()>1e10{return Err("DWG: coordenada não finita ou excessiva".into());}Ok((x*100.).round() as i64)}
fn signatures(d:&Drawing)->R<Vec<String>>{
    let mut v=Vec::new();
    for e in d.entities(){
        let l=&e.common.layer;
        match &e.specific {
            EntityType::Line(a)=>{
                let mut ends=[(q(a.p1.x)?,q(a.p1.y)?,q(a.p1.z)?),(q(a.p2.x)?,q(a.p2.y)?,q(a.p2.z)?)];
                ends.sort_unstable();v.push(format!("LINE|{l}|{ends:?}"));
            },
            EntityType::Text(a)=>v.push(format!("TEXT|{l}|{}|{}|{}|{}|{}",q(a.location.x)?,q(a.location.y)?,q(a.location.z)?,q(a.text_height)?,a.value)),
            _=>return Err("DWG: conversor PLANTA aceita apenas LINE/TEXT".into()),
        }
    }
    v.sort();Ok(v)
}
/// O cabeçalho DWG, as unidades e as assinaturas geométricas são testados após
/// reabrir o binário e passá-lo novamente por DXF, usando duas bibliotecas Rust.
pub(crate) fn converter_planta(src:&Path,dst:&Path,code:&str)->R<serde_json::Value>{
    if !matches!(code,"AC1015"|"AC1027"|"AC1032"){return Err("Perfil DWG não autorizado".into());}
    let orig=Drawing::load_file(src)?;
    let expected=signatures(&orig)?;
    let doc=DxfReader::from_file(src)?.read()?;
    let tmp=dst.with_extension("part.dwg");
    let check=dst.with_extension("check.dxf");
    let result=(||->R<usize>{
        DwgWriter::write_to_file(&tmp,&doc)?;
        let bytes=std::fs::read(&tmp)?;
        if !bytes.starts_with(code.as_bytes()){return Err("DWG: versão binária inesperada".into());}
        let mut reader=DwgReader::from_file(&tmp)?;
        let decoded=reader.read()?;
        DxfWriter::new(&decoded).write_to_file(&check)?;
        let out=Drawing::load_file(&check)?;
        if signatures(&out)?!=expected{return Err("DWG: perda de entidades, layers, texto ou geometria".into());}
        if orig.header.default_drawing_units!=out.header.default_drawing_units{return Err("DWG: unidade perdida".into());}
        if dst.exists(){std::fs::remove_file(dst)?;}
        std::fs::rename(&tmp,dst)?;
        Ok(bytes.len())
    })();
    let _=std::fs::remove_file(&tmp);let _=std::fs::remove_file(&check);
    let bytes=result?;
    Ok(json!({"ficheiro":dst.file_name().unwrap_or_default().to_string_lossy(),"acadver":code,"formato":"DWG binario","entidades":expected.len(),"bytes":bytes,"unidade_geometrica":"mm","roundtrip_duas_bibliotecas":true,"importacao_software_proprietario":"nao_testada"}))
}
