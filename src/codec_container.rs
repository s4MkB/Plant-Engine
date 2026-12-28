//! Inventário de contentores abertos CFB/ZIP para investigação de formatos.
//! Somente leitura. Não extrai ficheiros, não interpreta semântica de RVT/CYPE,
//! não tenta descodificar conteúdo protegido e não descomprime ZIP.
use serde::Serialize;
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,io::{Cursor,Read}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_ENTRIES:usize=8192;
const MAX_STREAM:u64=32*1024*1024;
const MAX_TOTAL:u64=128*1024*1024;

fn sha(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn hash_read(r:impl Read,expected:u64)->R<String>{
    if expected>MAX_STREAM{return Err("Conteúdo excede 32 MiB".into());}
    let mut r=r.take(expected+1);let mut h=Sha256::new();let mut n=0u64;let mut buf=[0u8;16384];
    loop{let k=r.read(&mut buf)?;if k==0{break;}n+=k as u64;h.update(&buf[..k]);}
    if n!=expected{return Err("Comprimento do fluxo difere do declarado".into());}
    Ok(format!("{:x}",h.finalize()))
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize)]
struct Item{
    caminho:String,tipo:&'static str,bytes_declarados:u64,bytes_lidos:u64,
    hash_sha256:Option<String>,base_hash:&'static str,
}
#[derive(Debug,Serialize)]
pub(crate) struct Inventario{
    schema:&'static str,contentor:&'static str,sha256_ficheiro:String,bytes:usize,
    itens:Vec<Item>,avisos:Vec<String>,nota:&'static str,
}
fn cfb_items(b:&[u8])->R<(Vec<Item>,Vec<String>)>{
    // Abrir estritamente e sem Write: nenhuma alteração dos bytes.
    let mut c=cfb::CompoundFile::open_strict(Cursor::new(b))?;
    let meta:Vec<_>=c.walk().take(MAX_ENTRIES+1).map(|e|(e.path().to_owned(),e.is_stream(),e.len())).collect();
    if meta.len()>MAX_ENTRIES{return Err("CFB: número máximo de entradas excedido".into());}
    let mut out=Vec::new();let mut avisos=Vec::new();let mut total=0u64;
    for (p,stream,len) in meta{
        let path=p.to_string_lossy().into_owned();
        let (hash,lidos)=if stream&&len<=MAX_STREAM&&len<=MAX_TOTAL-total{
            let r=c.open_stream(&p)?;
            let h=hash_read(r,len)?;total+=len;(Some(h),len)
        }else{
            if stream{avisos.push(format!("Hash omitido por limite: {path}"));}
            (None,0)
        };
        out.push(Item{caminho:path,tipo:if stream{"stream"}else{"storage"},
            bytes_declarados:if stream{len}else{0},bytes_lidos:lidos,hash_sha256:hash,base_hash:if stream{"cfb_stream"}else{"nenhuma"}});
    }
    Ok((out,avisos))
}
fn zip_items(b:&[u8])->R<(Vec<Item>,Vec<String>)>{
    let mut z=zip::ZipArchive::new(Cursor::new(b))?;
    if z.len()>MAX_ENTRIES{return Err("ZIP: número máximo de entradas excedido".into());}
    let mut out=Vec::new();let mut avisos=Vec::new();let mut total=0u64;
    for i in 0..z.len(){
        let f=z.by_index_raw(i)?;
        let nome=f.name().to_string();let dir=f.is_dir();let len=f.size();let compressed=f.compressed_size();
        // Mesmo para ZIP cifrado, nenhum conteúdo é descifrado. Hash dos bytes brutos.
        let (hash,lidos)=if !dir&&compressed<=MAX_STREAM&&compressed<=MAX_TOTAL-total{
            let h=hash_read(f,compressed)?;total+=compressed;(Some(h),compressed)
        }else{
            if !dir{avisos.push(format!("Hash omitido por limite: {nome}"));}
            (None,0)
        };
        out.push(Item{caminho:nome,tipo:if dir{"diretorio"}else{"entrada"},bytes_declarados:len,bytes_lidos:lidos,
            hash_sha256:hash,base_hash:if dir{"nenhuma"}else{"zip_bytes_brutos"}});
    }
    avisos.push("ZIP: os hashes cobrem bytes armazenados/comprimidos; não validam CRC nem conteúdo descomprimido.".into());
    Ok((out,avisos))
}
pub(crate) fn inventariar(b:&[u8])->R<Inventario>{
    let (contentor,mut itens,avisos)=if b.starts_with(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]){
        let (i,a)=cfb_items(b)?;("cfb",i,a)
    }else if b.starts_with(b"PK\x03\x04")||b.starts_with(b"PK\x05\x06"){
        let (i,a)=zip_items(b)?;("zip",i,a)
    }else{return Err("Contentor não suportado por este leitor. PLN ROF e CYPE proprietários ainda requerem descodificador.".into());};
    itens.sort_by(|a,b|a.caminho.cmp(&b.caminho));
    if itens.windows(2).any(|p|p[0].caminho==p[1].caminho){return Err("Contentor: entradas com nomes duplicados".into());}
    Ok(Inventario{schema:"planta.container/1",contentor,sha256_ficheiro:sha(b),bytes:b.len(),itens,avisos,
        nota:"Inventário do contentor, não prova de formato PLN/RVT/CYP, validade BIM ou editabilidade. Não publicar sem revisar nomes de streams."})
}
#[derive(Debug,Serialize)]
struct Mudanca{caminho:String,estado:&'static str,antes:Option<Item>,depois:Option<Item>}
#[derive(Debug,Serialize)]
pub(crate) struct Diferenca{
    schema:&'static str,contentor:&'static str,sha256_a:String,sha256_b:String,
    iguais:usize,nao_comprovados:usize,mudancas:Vec<Mudanca>,nota:&'static str,
}
pub(crate) fn comparar(a:&[u8],b:&[u8])->R<Diferenca>{
    let a=inventariar(a)?;let b=inventariar(b)?;
    if a.contentor!=b.contentor{return Err("Comparar contentores da mesma família".into());}
    let mut mapa:BTreeMap<String,(Option<Item>,Option<Item>)>=BTreeMap::new();
    for i in a.itens{let key=i.caminho.clone();mapa.entry(key).or_default().0=Some(i);}
    for i in b.itens{let key=i.caminho.clone();mapa.entry(key).or_default().1=Some(i);}
    let mut iguais=0;let mut nao=0;let mut mudancas=Vec::new();
    for (caminho,(antes,depois)) in mapa{
        let estado=match (&antes,&depois){
            (None,Some(_))=>"adicionado",(Some(_),None)=>"removido",
            (Some(x),Some(y))=>{
                if x.tipo!=y.tipo||x.bytes_declarados!=y.bytes_declarados||x.bytes_lidos!=y.bytes_lidos{"alterado"}
                else if x.hash_sha256.is_some()&&y.hash_sha256.is_some(){
                    if x.hash_sha256==y.hash_sha256&&x.base_hash==y.base_hash{iguais+=1;continue;}else{"alterado"}
                }else if x.base_hash=="nenhuma"&&y.base_hash=="nenhuma"{iguais+=1;continue;}
                else{nao+=1;"nao_comprovado"}
            },_=>unreachable!()
        };
        mudancas.push(Mudanca{caminho,estado,antes,depois});
    }
    Ok(Diferenca{schema:"planta.container-diff/1",contentor:a.contentor,sha256_a:a.sha256_ficheiro,sha256_b:b.sha256_ficheiro,iguais,nao_comprovados:nao,mudancas,
        nota:"Comparação por nome e hash do conteúdo disponível. Não atribui significado aos campos nem implica equivalência semântica."})
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::io::Write;
    fn cfb_fixture(v:&[u8],extra:bool)->Vec<u8>{
        let mut c=cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        c.create_storage("/Elements").unwrap();
        c.create_stream("/Elements/Wall").unwrap().write_all(v).unwrap();
        c.create_stream("/Metadata").unwrap().write_all(b"fixture-synthetic").unwrap();
        if extra{c.create_stream("/Added").unwrap().write_all(b"x").unwrap();}
        c.flush().unwrap();c.into_inner().into_inner()
    }
    fn zip_fixture(v:&[u8])->Vec<u8>{
        let mut z=zip::ZipWriter::new(Cursor::new(Vec::new()));
        z.start_file("model.bin",zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).unwrap();
        z.write_all(v).unwrap();z.finish().unwrap().into_inner()
    }
    #[test]fn hash_conhecido(){assert_eq!(sha(b"abc"),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");}
    #[test]fn cfb_leitura_real(){
        let b=cfb_fixture(b"wall=3m",false);let r=inventariar(&b).unwrap();
        assert_eq!(r.contentor,"cfb");let item=r.itens.iter().find(|i|i.caminho.ends_with("/Wall")).unwrap();
        assert_eq!(item.bytes_declarados,7);assert_eq!(item.hash_sha256,Some(sha(b"wall=3m")));
    }
    #[test]fn cfb_compara_streams(){
        let a=cfb_fixture(b"wall=3m",false);let b=cfb_fixture(b"wall=4m",true);let r=comparar(&a,&b).unwrap();
        assert_eq!(r.mudancas.len(),2);assert!(r.mudancas.iter().any(|m|m.caminho.ends_with("/Wall")&&m.estado=="alterado"));
        assert!(r.mudancas.iter().any(|m|m.caminho.ends_with("/Added")&&m.estado=="adicionado"));
    }
    #[test]fn zip_real(){
        let a=zip_fixture(b"model=1");let b=zip_fixture(b"model=2");let r=inventariar(&a).unwrap();
        assert_eq!(r.itens[0].hash_sha256,Some(sha(b"model=1")));assert_eq!(comparar(&a,&b).unwrap().mudancas.len(),1);
    }
    #[test]fn truncados_rejeitados(){
        assert!(inventariar(b"PK\x03\x04").is_err());
        assert!(inventariar(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]).is_err());
        assert!(inventariar(b"ROF FDB ").is_err());
    }
    #[test]fn comprimentos_invalidos(){assert!(hash_read(&b"a"[..],2).is_err());assert!(hash_read(&b"abc"[..],2).is_err());assert!(hash_read(&b""[..],MAX_STREAM+1).is_err());}
}
