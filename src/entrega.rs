//! Single complete exchange delivery, NOT a native PLN/RVT/CYP writer.
//! All production outputs come from the same input and one engine invocation.
use crate::{Projecto,nativos::{self,Alvo}};
use sha2::{Digest,Sha256};
use serde::Serialize;
use std::{fs,io::Read,path::{Path,PathBuf}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
#[derive(Serialize)]
struct Ficheiro{caminho:String,bytes:u64,sha256:String}
#[derive(Serialize)]
struct Destino{programa:&'static str,versao:String,entrada:String,saida_nativa_esperada:String,estado:&'static str}
fn digest(path:&Path)->R<Ficheiro>{
    let meta=fs::symlink_metadata(path)?;
    if !meta.is_file()||meta.len()==0{return Err(format!("Ficheiro inválido: {}",path.display()).into());}
    let mut f=fs::File::open(path)?;let mut h=Sha256::new();let mut b=[0u8;65536];let mut size=0u64;
    loop{let n=f.read(&mut b)?;if n==0{break;}h.update(&b[..n]);size+=n as u64;}
    if size!=meta.len(){return Err("Ficheiro alterado durante verificação".into());}
    Ok(Ficheiro{caminho:String::new(),bytes:size,sha256:format!("{:x}",h.finalize())})
}
fn inventory(root:&Path,dir:&Path,out:&mut Vec<Ficheiro>)->R<()>{
    for e in fs::read_dir(dir)?{
        let e=e?;let ft=e.file_type()?;
        if ft.is_dir(){inventory(root,&e.path(),out)?;}
        else if ft.is_file(){
            let path=e.path();let mut f=digest(&path)?;
            f.caminho=path.strip_prefix(root)?.components().map(|s|s.as_os_str().to_str().ok_or("Nome não UTF-8")).collect::<Result<Vec<_>,_>>()?.join("/");
            out.push(f);
        }else{return Err("Entrega contém link ou ficheiro não regular".into());}
    }
    Ok(())
}
fn check_required(dir:&Path,levels:usize)->R<()>{
    for name in ["Modelo_IFC2X3.ifc","Modelo_IFC4.ifc","Estrutura_IFC2X3.ifc","Estrutura_IFC4.ifc","Estrutura_dados.json","Modelo_analitico.json","Analise_espacial.json","Coordenacao.json","Quantidades_geometricas.csv","Normas_MZ.json","Normas_MZ.csv","Catalogo_normativo_MZ.json","Topologia.json","Casa 3D.glb","Perspectiva.png","Quantidades.csv","Mapa de armaduras.csv","Planta baixa.pdf","Planta electrica.pdf","Planta hidraulica.pdf"]{digest(&dir.join(name))?;}
    let cad=dir.join("CAD");
    digest(&cad.join("interoperabilidade.json"))?;
    for k in 0..levels{
        for kind in ["ARQ","EST"]{for v in ["R12","2000","2013","2018"]{
            digest(&cad.join(format!("{kind}_N{k:02}_DXF_{v}.dxf")))?;
        }}
    }
    for v in ["R12","2000","2013","2018"]{digest(&cad.join(format!("FUND_DXF_{v}.dxf")))?;}
    #[cfg(feature="dwg")]
    for v in ["2000","2013","2018"]{
        for k in 0..levels{for kind in ["ARQ","EST"]{digest(&cad.join(format!("{kind}_N{k:02}_DXF_{v}.dwg")))?;}}
        digest(&cad.join(format!("FUND_DXF_{v}.dwg")))?;
    }
    Ok(())
}
fn versoes(a:&str,r:&str,c:&str)->R<Vec<(&'static str,Alvo,String)>>{
    let v:Vec<(&'static str,Alvo,String)>=vec![("Archicad",Alvo::Archicad,a.into()),("Revit_Arquitectura",Alvo::RevitArq,r.into()),("Revit_Estrutura",Alvo::Revit,r.into()),("CYPECAD",Alvo::Cypecad,c.into())];
    for (nome,alvo,versao) in &v{if !nativos::versao_valida(*alvo,versao){return Err(format!("Versão inválida: {nome}").into());}}
    Ok(v)
}
fn executar(entrada:&Path,root:&Path,targets:Vec<(&'static str,Alvo,String)>)->R<()>{
    // Fail before any filesystem write if full native creation was requested elsewhere.
    let raw=fs::read(entrada)?;let p:Projecto=serde_json::from_slice(&raw)?;
    let errs=crate::validar_tudo(&p);if !errs.is_empty(){return Err(errs.join("\n").into());}
    let origem=entrada.parent().unwrap_or(Path::new("."));
    // Exclusive destination. An existing delivery is never modified.
    fs::create_dir(root)?;
    let result=(||->R<()>{
        fs::write(root.join("Projecto.json"),&raw)?;
        let principal=root.join("Projecto");
        crate::gerar(&p,origem,&principal)?;
        check_required(&principal,p.pisos_todos().len())?;
        let jobs=root.join("Conversao_nativa");fs::create_dir(&jobs)?;
        let mut destinos=Vec::new();
        for (nome,alvo,versao) in targets{
            let dir=jobs.join(nome);nativos::preparar(&principal,alvo,&versao,&dir)?;
            let saida=format!("Conversao_nativa/{nome}/saida/{}",alvo.ficheiro());
            if root.join(&saida).exists(){return Err("Saída nativa inesperada".into());}
            destinos.push(Destino{programa:nome,versao,entrada:format!("Conversao_nativa/{nome}/entrada/Modelo.ifc"),saida_nativa_esperada:saida,estado:"conversor_oficial_necessario"});
        }
        fs::write(root.join("LEIA.txt"),"PLANTA Engine — entrega única de intercâmbio.\nProjecto/ contém desenhos, cálculos preliminares, IFC e CAD.\nConversao_nativa/ contém trabalhos de importação e instruções; NÃO contém PLN, RVT ou CYP novos.\nA validação interna não certifica o projecto para construção nem a abertura no software comercial.\nO manifest.json regista os hashes da entrega inicial (antes de qualquer conversão).\n")?;
        let mut files=Vec::new();inventory(root,root,&mut files)?;files.sort_by(|a,b|a.caminho.cmp(&b.caminho));
        let manifest=serde_json::json!({"schema":"planta.delivery/1","estado":"intercambio_gerado","projeto_nativo_independente":false,"dwg":cfg!(feature="dwg"),"projecto":p.nome,"pisos":p.pisos_todos().len(),"destinos":destinos,"ficheiros":files,"limite":"Verificações internas; sem certificação normativa, de abertura externa ou de resultados de engenharia."});
        fs::write(root.join("manifest.json"),serde_json::to_vec_pretty(&manifest)?)?;Ok(())
    })();
    if let Err(e)=result{
        // Do not recursively delete a failed delivery: preserve diagnostics; no manifest means incomplete.
        let _=fs::write(root.join("FALHA.txt"),e.to_string());
        return Err(e);
    }
    Ok(())
}
fn verify(root:&Path)->R<()>{
    let m:serde_json::Value=serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    if m["schema"]!="planta.delivery/1"||m["estado"]!="intercambio_gerado"||root.join("FALHA.txt").exists(){return Err("Entrega incompleta".into());}
    let files=m["ficheiros"].as_array().ok_or("Manifesto sem inventário")?;
    if files.is_empty(){return Err("Inventário vazio".into());}
    let mut seen=std::collections::BTreeSet::new();
    for f in files{
        let n=f["caminho"].as_str().ok_or("Caminho inválido")?;
        let p=PathBuf::from(n);
        if !p.components().all(|c|matches!(c,std::path::Component::Normal(_)))||!seen.insert(n){return Err("Caminho inválido ou repetido".into());}
        let mut cur=root.to_path_buf();
        for c in p.components(){cur.push(c);if fs::symlink_metadata(&cur)?.file_type().is_symlink(){return Err("Link não permitido".into());}}
        let actual=digest(&root.join(p))?;
        if f["sha256"].as_str()!=Some(actual.sha256.as_str())||f["bytes"].as_u64()!=Some(actual.bytes){return Err(format!("Ficheiro alterado: {n}").into());}
    }
    // New files added by a real conversion do not invalidate original file hashes.
    println!("Entrega de intercâmbio: {} ficheiros originais verificados. Não valida PLN/RVT/CYP.",files.len());Ok(())
}
pub(crate) fn cli(a:&[String])->R<()>{
    match a{
        [cmd,dir] if cmd=="verificar"=>verify(Path::new(dir)),
        [input,output,ac,rv,cy]=>{
            let v=versoes(ac,rv,cy)?;executar(Path::new(input),Path::new(output),v)?;
            println!("Entrega de intercâmbio gerada. Ficheiros PLN/RVT/CYP requerem conversão oficial.");Ok(())
        },
        _=>Err("uso: planta entregar PROJECTO.json PASTA_NOVA ARCHICAD_VERSAO REVIT_VERSAO CYPE_VERSAO | planta entregar verificar PASTA".into())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn valida_destinos(){assert_eq!(versoes("20","2024","2024.f").unwrap().len(),4);assert!(versoes("20","../../2024","2024.f").is_err());}
    #[test]fn verificacao_hash(){
        let d=std::env::temp_dir().join(format!("planta-entrega-hash-{}",std::process::id()));fs::create_dir(&d).unwrap();
        fs::write(d.join("a.txt"),b"abc").unwrap();let mut v=digest(&d.join("a.txt")).unwrap();v.caminho="a.txt".into();
        fs::write(d.join("manifest.json"),serde_json::to_vec(&serde_json::json!({"schema":"planta.delivery/1","estado":"intercambio_gerado","ficheiros":[v]})).unwrap()).unwrap();
        assert!(verify(&d).is_ok());fs::write(d.join("a.txt"),b"abd").unwrap();assert!(verify(&d).is_err());fs::remove_dir_all(d).unwrap();
    }
    #[test]fn rejeita_entrada_invalida_sem_pasta(){let d=std::env::temp_dir().join(format!("planta-entrega-invalid-{}",std::process::id()));assert!(executar(&d.join("missing.json"),&d,versoes("20","2024","2024.f").unwrap()).is_err());assert!(!d.exists());}
}
