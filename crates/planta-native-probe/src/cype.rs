//! Read-only inventory for a CYPECAD work directory supplied by its owner.
//! No assumption that CYP is ZIP; no fabricated native writer.
use super::{R,input,hash};
use serde::Serialize;
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
const MAX_FILES:usize=128;
const MAX_TOTAL:u64=128*1024*1024;
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
struct Item{nome:String,bytes:u64,sha256:String}
#[derive(Debug,Serialize)]
pub(crate) struct Inventario{schema:&'static str,ficheiros:Vec<Item>,total_bytes:u64,estado:&'static str}
pub(crate) fn inventario(dir:&Path)->R<Inventario>{
    if !fs::symlink_metadata(dir)?.is_dir(){return Err("Indicar pasta regular de uma obra autorizada".into());}
    let mut files=Vec::new();let mut total=0u64;
    for entry in fs::read_dir(dir)?{
        let entry=entry?;let ft=entry.file_type()?;
        if !ft.is_file(){return Err("A pasta de ensaio deve conter apenas ficheiros regulares, sem links/subpastas".into());}
        if files.len()>=MAX_FILES{return Err("Limite de 128 ficheiros".into());}
        let name=entry.file_name().into_string().map_err(|_|"Nome não UTF-8")?;
        let size=entry.metadata()?.len();
        if size>MAX_TOTAL-total{return Err("Limite de 128 MiB por obra".into());}
        let data=input(&entry.path())?;
        if data.len() as u64!=size{return Err("Ficheiro mudou durante leitura".into());}
        total+=size;
        files.push(Item{nome:name,bytes:size,sha256:hash(&data)});
    }
    if files.is_empty(){return Err("Pasta de obra vazia".into());}
    files.sort_by(|a,b|a.nome.cmp(&b.nome));
    Ok(Inventario{schema:"planta.cype-work-inventory/1",ficheiros:files,total_bytes:total,estado:"inventario_sem_descodificacao_c3e"})
}
#[derive(Debug,Serialize)]
struct Alteracao{nome:String,estado:&'static str,antes:Option<Item>,depois:Option<Item>}
#[derive(Debug,Serialize)]
pub(crate) struct Comparacao{schema:&'static str,iguais:usize,alteracoes:Vec<Alteracao>,nota:&'static str}
pub(crate) fn comparar(a:&Path,b:&Path)->R<Comparacao>{
    let a:BTreeMap<_,_>=inventario(a)?.ficheiros.into_iter().map(|i|(i.nome.clone(),i)).collect();
    let b:BTreeMap<_,_>=inventario(b)?.ficheiros.into_iter().map(|i|(i.nome.clone(),i)).collect();
    let keys:BTreeSet<_>=a.keys().chain(b.keys()).cloned().collect();
    let mut iguais=0;let mut alteracoes=Vec::new();
    for k in keys{
        let x=a.get(&k);let y=b.get(&k);
        let estado=match(x,y){(Some(x),Some(y)) if x==y=>{iguais+=1;continue;},(Some(_),Some(_))=>"alterado",(None,Some(_))=>"adicionado",(Some(_),None)=>"removido",_=>unreachable!()};
        alteracoes.push(Alteracao{nome:k,estado,antes:x.cloned(),depois:y.cloned()});
    }
    Ok(Comparacao{schema:"planta.cype-work-diff/1",iguais,alteracoes,nota:"Comparar gravações com nomes iguais e alteração controlada; não determina o significado binário de C3E ou CYP."})
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn obras_multificheiro(){
        let root=std::env::temp_dir().join(format!("planta-cype-test-{}",std::process::id()));
        fs::create_dir(&root).unwrap();let a=root.join("a");let b=root.join("b");fs::create_dir(&a).unwrap();fs::create_dir(&b).unwrap();
        // Synthetic generic files, never CYPECAD documents.
        fs::write(a.join("model.bin"),b"a").unwrap();fs::write(b.join("model.bin"),b"b").unwrap();
        fs::write(a.join("common.bin"),b"same").unwrap();fs::write(b.join("common.bin"),b"same").unwrap();
        fs::write(b.join("extra.bin"),b"x").unwrap();
        let r=comparar(&a,&b).unwrap();assert_eq!(r.iguais,1);assert_eq!(r.alteracoes.len(),2);
        fs::remove_dir_all(root).unwrap();
    }
}
