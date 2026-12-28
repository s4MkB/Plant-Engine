//! Geração determinística de habitações térreas rectangulares, sem LLM.
//! Enumera dimensões e repartições de compartimentos por duas alas.
//! A validação legada é uma condição de aceitação, não certificação normativa.
use crate::{Projecto, Terreno, validar_tudo};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub(crate) struct Pedido {
    nome: String,
    terreno: Terreno,
    quartos: usize,
    #[serde(default = "um")] wcs: usize,
    #[serde(default = "cinco")] alternativas: usize,
}
fn um() -> usize { 1 }
fn cinco() -> usize { 5 }
#[derive(Clone)]
struct Espaco { id: String, nome: String, tipo: &'static str, area: f64, min_p: f64 }
fn espacos(p: &Pedido) -> Vec<Espaco> {
    let mut v = vec![Espaco{id:"cozinha".into(),nome:"Cozinha".into(),tipo:"cozinha",area:8.,min_p:2.5}];
    for i in 0..p.quartos { v.push(Espaco{id:format!("q{}",i+1),nome:format!("Quarto {}",i+1),tipo:"quarto",area:12.,min_p:3.}); }
    for i in 0..p.wcs { v.push(Espaco{id:format!("wc{}",i+1),nome:format!("WC {}",i+1),tipo:"wc",area:4.,min_p:1.7}); }
    v
}
fn d(id:&str,nome:&str,tipo:&str,x:f64,y:f64,l:f64,p:f64)->Value { json!({"id":id,"nome":nome,"tipo":tipo,"x":x,"y":y,"l":l,"p":p}) }
fn porta(de:&str,para:&str,lado:&str,pos:f64,largura:f64)->Value { json!({"de":de,"para":para,"lado":lado,"pos":pos,"largura":largura}) }
fn janela(de:&str,lado:&str,pos:f64,largura:f64)->Value { json!({"de":de,"lado":lado,"pos":pos,"largura":largura}) }
fn ceil10(x:f64)->f64 { (x*10.).ceil()/10. }
fn profundidade(e:&Espaco,w:f64)->f64 { ceil10((e.area/(w-0.15)+0.15).max(e.min_p)) }
fn construir(p:&Pedido, es:&[Espaco], mask:usize, le:f64, ld:f64, c:f64, s:f64)->Option<(f64,Value)> {
    let t=&p.terreno;
    let w=le+c+ld;
    if w>t.largura-2.*t.recuo_lado+1e-8 { return None; }
    let mut y=[s,s];
    let mut divs=vec![d("sala","Sala","sala",0.,0.,w,s)];
    let mut portas=vec![porta("sala","fora","frente",0.3,1.),porta("sala","cor","fundo",le+(c-0.9)/2.,0.9)];
    let area_sala=(w-0.15)*(s-0.15);
    let jw=(area_sala/9.6).max(1./1.2);
    // Duas janelas laterais na sala; não interferem com a porta de entrada.
    let j=(jw/2.).max(1./1.2);
    if j+0.4>s { return None; }
    let mut janelas=vec![janela("sala","esq",(s-j)/2.,j),janela("sala","dir",(s-j)/2.,j)];
    let mut soma=0.;
    for (i,e) in es.iter().enumerate() {
        let a=(mask>>i)&1;
        let (x,larg,interno,externo)=if a==0 {(0.,le,"dir","esq")}else{(le+c,ld,"esq","dir")};
        let prof=profundidade(e,larg);
        divs.push(d(&e.id,&e.nome,e.tipo,x,y[a],larg,prof));
        portas.push(porta(&e.id,"cor",interno,(prof-0.9)/2.,0.9));
        let livre=(larg-0.15)*(prof-0.15);
        let jw=if e.tipo=="wc" {0.6} else {(livre/9.6).max(1./1.2)};
        if jw+0.3>prof { return None; }
        janelas.push(janela(&e.id,externo,(prof-jw)/2.,jw));
        y[a]+=prof; soma+=larg*prof;
    }
    let fundo=y[0].max(y[1]);
    if fundo>t.profundidade-t.recuo_frente-t.recuo_fundo+1e-8 { return None; }
    divs.push(d("cor","Circulação","corredor",le,s,c,fundo-s));
    let area=w*s+soma+c*(fundo-s);
    let desequilibrio=(y[0]-y[1]).abs();
    let nota=area+2.*desequilibrio+0.8*c*(fundo-s); // menor é melhor; pesos heurísticos explícitos
    let v=json!({"nome":p.nome,"terreno":{"largura":t.largura,"profundidade":t.profundidade,"recuo_frente":t.recuo_frente,"recuo_lado":t.recuo_lado,"recuo_fundo":t.recuo_fundo},"casa":{"x":(t.largura-w)/2.,"y":t.recuo_frente},"divisoes":divs,"portas":portas,"janelas":janelas});
    let proj:Projecto=serde_json::from_value(v.clone()).ok()?;
    if !validar_tudo(&proj).is_empty() { return None; }
    Some((nota,v))
}
pub(crate) fn gerar(p:&Pedido)->Result<Vec<(f64,Value)>,String> {
    let t=&p.terreno;
    if !(1..=5).contains(&p.quartos)||!(1..=3).contains(&p.wcs)||!(1..=20).contains(&p.alternativas) { return Err("Suportados 1–5 quartos, 1–3 WC e 1–20 alternativas".into()); }
    if [t.largura,t.profundidade,t.recuo_frente,t.recuo_lado,t.recuo_fundo].iter().any(|x| !x.is_finite()||*x<0.)||t.largura<=2.*t.recuo_lado||t.profundidade<=t.recuo_frente+t.recuo_fundo { return Err("Terreno ou recuos inválidos".into()); }
    let es=espacos(p); let mut result=Vec::new();
    for le in [3.2,3.6,4.0,4.4] { for ld in [3.2,3.6,4.0,4.4] { for c in [1.4,1.6] { for s in [3.0,3.4,3.8] {
        for mask in 1..(1usize<<es.len())-1 { if let Some(a)=construir(p,&es,mask,le,ld,c,s) { result.push(a); } }
    }}}}
    result.sort_by(|a,b| a.0.total_cmp(&b.0));
    result.truncate(p.alternativas);
    if result.is_empty() { return Err("Nenhuma solução na família geométrica pesquisada; não demonstra inviabilidade geral".into()); }
    Ok(result)
}
pub(crate) fn executar(entrada:&str,saida:&str)->Result<(),Box<dyn std::error::Error>> {
    let p:Pedido=serde_json::from_str(&std::fs::read_to_string(entrada)?)?;
    let r=gerar(&p)?;
    let path=std::path::Path::new(saida); std::fs::create_dir_all(path)?;
    let mut indice=Vec::new();
    for (i,(nota,v)) in r.iter().enumerate() {
        let nome=format!("alternativa-{:02}.json",i+1);
        std::fs::write(path.join(&nome),serde_json::to_string_pretty(v)?)?;
        indice.push(json!({"ficheiro":nome,"custo_heuristico":nota}));
    }
    std::fs::write(path.join("indice.json"),serde_json::to_string_pretty(&indice)?)?;
    Ok(())
}
#[cfg(test)] mod tests {
    use super::*;
    fn pedido()->Pedido { serde_json::from_value(json!({"nome":"T3","quartos":3,"wcs":2,"alternativas":3,"terreno":{"largura":15.,"profundidade":30.,"recuo_frente":5.,"recuo_lado":1.5,"recuo_fundo":3.}})).unwrap() }
    #[test] fn gera_t3_sem_llm(){ let r=gerar(&pedido()).unwrap(); assert_eq!(r.len(),3); for (_,v) in r { let p:Projecto=serde_json::from_value(v).unwrap(); assert!(validar_tudo(&p).is_empty()); assert_eq!(p.divisoes.iter().filter(|d|d.tipo=="quarto").count(),3); } }
    #[test] fn determinismo(){ assert_eq!(gerar(&pedido()).unwrap(),gerar(&pedido()).unwrap()); }
    #[test] fn lote_insuficiente(){let mut p=pedido();p.terreno.largura=5.;assert!(gerar(&p).is_err());}
    #[test] fn entradas_invalidas(){let mut p=pedido();p.quartos=100;assert!(gerar(&p).is_err());}
}
