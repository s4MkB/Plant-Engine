//! Laboratório independente de formatos, somente leitura e análise de bytes.
//! Não identifica PLN/RVT/CYP por extensão, não altera os originais,
//! não descomprime conteúdo não confiável e não é um escritor proprietário.
use serde::Serialize;
use std::{fs::File,io::{self,Read},path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const MAX_BYTES:u64=128*1024*1024;
const BLOCK:usize=4096;
const MAX_RANGES:usize=128;
#[derive(Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="snake_case")]
enum Familia{Dwg,Cfb,Zip,Step,PlnRof,Desconhecida}
fn familia(b:&[u8])->Familia{
    if b.len()>=6&&matches!(&b[..6],b"AC1009"|b"AC1012"|b"AC1014"|b"AC1015"|b"AC1018"|b"AC1021"|b"AC1024"|b"AC1027"|b"AC1032"){Familia::Dwg}
    else if b.starts_with(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]){Familia::Cfb}
    else if b.starts_with(b"PK\x03\x04")||b.starts_with(b"PK\x05\x06"){Familia::Zip}
    else if b.starts_with(b"ISO-10303-21;"){Familia::Step}
    else if b.starts_with(b"ROF FDB "){Familia::PlnRof}
    else{Familia::Desconhecida}
}
pub(crate) fn ler(p:&Path)->R<Vec<u8>>{
    let f=File::open(p)?;
    let m=f.metadata()?;
    if !m.is_file()||m.len()>MAX_BYTES{return Err("Amostra deve ser ficheiro regular até 128 MiB".into());}
    let mut b=Vec::new();f.take(MAX_BYTES+1).read_to_end(&mut b)?;
    if b.len() as u64>MAX_BYTES{return Err("Amostra excede limite de leitura".into());}
    Ok(b)
}
fn entropia(b:&[u8])->f64{
    if b.is_empty(){return 0.;}
    let mut freq=[0usize;256];for &v in b{freq[v as usize]+=1;}
    freq.iter().filter(|&&n|n>0).map(|&n|{let p=n as f64/b.len() as f64;-p*p.log2()}).sum()
}
#[derive(Serialize)]
struct Inspeccao{schema:&'static str,bytes:usize,familia_aparente:Familia,versao_dwg_cabecalho:Option<String>,entropia_bits_por_byte:f64,blocos:usize,blocos_zero:usize,nota:&'static str}
fn inspeccionar(b:&[u8])->Inspeccao{
    let f=familia(b);
    let v=if f==Familia::Dwg{Some(String::from_utf8_lossy(&b[..6]).into_owned())}else{None};
    Inspeccao{schema:"planta.codec-inspect/1",bytes:b.len(),familia_aparente:f,versao_dwg_cabecalho:v,entropia_bits_por_byte:entropia(b),blocos:b.chunks(BLOCK).count(),blocos_zero:b.chunks(BLOCK).filter(|s|s.iter().all(|&v|v==0)).count(),nota:"Assinatura apenas indicativa; não comprova integridade, semântica ou versão PLN/RVT/CYP."}
}
#[derive(Debug,PartialEq,Eq,Serialize)]
struct Intervalo{inicio:usize,fim_exclusivo:usize}
#[derive(Serialize)]
struct Comparacao{schema:&'static str,bytes_a:usize,bytes_b:usize,prefixo_igual:usize,sufixo_igual_sem_sobreposicao:usize,bytes_diferentes_mesmo_offset:usize,bytes_adicionais:usize,total_intervalos:usize,intervalos:Vec<Intervalo>,intervalos_truncados:bool,nota:&'static str}
fn comparar(a:&[u8],b:&[u8])->Comparacao{
    let n=a.len().min(b.len());
    let prefixo=a.iter().zip(b).take_while(|(x,y)|x==y).count();
    let sufixo=a.iter().rev().zip(b.iter().rev()).take(n-prefixo).take_while(|(x,y)|x==y).count();
    let mut r=Vec::new();let mut total=0;let mut diff=0;let mut i=0;
    while i<n{
        if a[i]==b[i]{i+=1;continue;}
        let inicio=i;
        while i<n&&a[i]!=b[i]{i+=1;}
        diff+=i-inicio;total+=1;
        if r.len()<MAX_RANGES{r.push(Intervalo{inicio,fim_exclusivo:i});}
    }
    Comparacao{schema:"planta.codec-diff/1",bytes_a:a.len(),bytes_b:b.len(),prefixo_igual:prefixo,sufixo_igual_sem_sobreposicao:sufixo,bytes_diferentes_mesmo_offset:diff,bytes_adicionais:a.len().abs_diff(b.len()),total_intervalos:total,intervalos_truncados:total>r.len(),intervalos:r,nota:"Comparação por offset, não alinhamento de registos; compressão e inserções podem deslocar todos os bytes. Não infere significado dos campos."}
}
pub(crate) fn cli(args:&[String])->R<()>{
    match args{
        [cmd,p] if cmd=="container"=>{serde_json::to_writer_pretty(io::stdout().lock(),&crate::codec_container::inventariar(&ler(Path::new(p))?)?)?;println!();Ok(())},
        [cmd,a,b] if cmd=="container-diff"=>{serde_json::to_writer_pretty(io::stdout().lock(),&crate::codec_container::comparar(&ler(Path::new(a))?,&ler(Path::new(b))?)?)?;println!();Ok(())},
        [cmd,p] if cmd=="inspect"=>{serde_json::to_writer_pretty(io::stdout().lock(),&inspeccionar(&ler(Path::new(p))?))?;println!();Ok(())},
        [cmd,a,b] if cmd=="diff"=>{serde_json::to_writer_pretty(io::stdout().lock(),&comparar(&ler(Path::new(a))?,&ler(Path::new(b))?))?;println!();Ok(())},
        _=>Err("uso: planta codec-lab inspect FICHEIRO | planta codec-lab diff AMOSTRA_A AMOSTRA_B | planta codec-lab container FICHEIRO | planta codec-lab container-diff A B".into())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn assinaturas(){
        assert_eq!(familia(b"AC1032xyz"),Familia::Dwg);
        assert_eq!(familia(b"PK\x03\x04"),Familia::Zip);
        assert_eq!(familia(&[0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1]),Familia::Cfb);
        assert_eq!(familia(b"ISO-10303-21;"),Familia::Step);
        assert_eq!(familia(b"PLN"),Familia::Desconhecida);
        assert_eq!(familia(b"ROF FDB "),Familia::PlnRof);
        assert_eq!(familia(&[]),Familia::Desconhecida);
    }
    #[test]fn diferencas_precisas(){
        let d=comparar(b"abcdefghi",b"abXdYfghi");
        assert_eq!((d.prefixo_igual,d.sufixo_igual_sem_sobreposicao,d.bytes_diferentes_mesmo_offset),(2,4,2));
        assert_eq!(d.intervalos,vec![Intervalo{inicio:2,fim_exclusivo:3},Intervalo{inicio:4,fim_exclusivo:5}]);
    }
    #[test]fn tamanho_e_identidade(){
        let d=comparar(b"abc",b"abc");assert_eq!(d.prefixo_igual,3);assert_eq!(d.sufixo_igual_sem_sobreposicao,0);assert_eq!(d.total_intervalos,0);
        let d=comparar(b"abc",b"abcd");assert_eq!(d.bytes_adicionais,1);assert_eq!(d.bytes_diferentes_mesmo_offset,0);
    }
    #[test]fn intervalos_limitados(){
        let a=vec![0;600];let mut b=a.clone();for i in (0..600).step_by(2){b[i]=1;}
        let d=comparar(&a,&b);assert_eq!(d.total_intervalos,300);assert_eq!(d.intervalos.len(),128);assert!(d.intervalos_truncados);
    }
    #[test]fn entropia_limites(){assert_eq!(entropia(&[]),0.);assert_eq!(entropia(&[0;100]),0.);assert!((entropia(&[0,1,2,3])-2.).abs()<1e-12);}
}
