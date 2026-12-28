//! Geração determinística de habitações térreas rectangulares, sem LLM.
//! Enumera dimensões e repartições de compartimentos por duas alas.
//! A validação legada é uma condição de aceitação, não certificação normativa.
use crate::{Projecto, Terreno, validar_tudo, site};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub(crate) struct Pedido {
    nome: String,
    terreno: Terreno,
    quartos: usize,
    #[serde(default = "um")] wcs: usize,
    #[serde(default = "cinco")] alternativas: usize,
    #[serde(default)] programa: Programa,
}
/// Requisitos do cliente; valores de referência experimentais, não normas legais.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Programa {
    area_quarto_min: f64,
    area_wc_min: f64,
    area_cozinha_min: f64,
    area_sala_min: f64,
    largura_corredor_livre_min: f64,
    area_bruta_max: Option<f64>,
}
impl Default for Programa {
    fn default() -> Self {
        Self { area_quarto_min: 12., area_wc_min: 4., area_cozinha_min: 8.,
            area_sala_min: 12., largura_corredor_livre_min: 1.25, area_bruta_max: None }
    }
}
impl Programa {
    fn validar(&self) -> Result<(), String> {
        for (nome, valor, min, max) in [
            ("quarto", self.area_quarto_min, 9., 100.),
            ("WC", self.area_wc_min, 1., 40.),
            ("cozinha", self.area_cozinha_min, 6., 100.),
            ("sala", self.area_sala_min, 9., 200.),
            ("corredor", self.largura_corredor_livre_min, 1.2, 5.),
        ] {
            if !valor.is_finite() || valor < min || valor > max {
                return Err(format!("Requisito de {nome} fora dos limites do modelo [{min}, {max}]"));
            }
        }
        if self.area_bruta_max.is_some_and(|a| !a.is_finite() || a <= 0.) {
            return Err("area_bruta_max deve ser positiva e finita".into());
        }
        Ok(())
    }
}
fn um() -> usize { 1 }
fn cinco() -> usize { 5 }
#[derive(Clone)]
struct Espaco { id: String, nome: String, tipo: &'static str, area: f64, min_p: f64 }
fn espacos(p: &Pedido) -> Vec<Espaco> {
    let mut v = vec![Espaco{id:"cozinha".into(),nome:"Cozinha".into(),tipo:"cozinha",area:p.programa.area_cozinha_min,min_p:2.5}];
    for i in 0..p.quartos { v.push(Espaco{id:format!("q{}",i+1),nome:format!("Quarto {}",i+1),tipo:"quarto",area:p.programa.area_quarto_min,min_p:3.}); }
    for i in 0..p.wcs { v.push(Espaco{id:format!("wc{}",i+1),nome:format!("WC {}",i+1),tipo:"wc",area:p.programa.area_wc_min,min_p:1.7}); }
    v
}
fn d(id:&str,nome:&str,tipo:&str,x:f64,y:f64,l:f64,p:f64)->Value { json!({"id":id,"nome":nome,"tipo":tipo,"x":x,"y":y,"l":l,"p":p}) }
fn porta(de:&str,para:&str,lado:&str,pos:f64,largura:f64)->Value { json!({"de":de,"para":para,"lado":lado,"pos":pos,"largura":largura}) }
fn janela(de:&str,lado:&str,pos:f64,largura:f64)->Value { json!({"de":de,"lado":lado,"pos":pos,"largura":largura}) }
fn ceil10(x:f64)->f64 { (x*10.).ceil()/10. }
fn profundidade(e:&Espaco,w:f64)->f64 { ceil10((e.area/(w-0.15)+0.15).max(e.min_p)) }
fn construir(p:&Pedido, envelope:Option<&site::Envelope>, es:&[Espaco], mask:usize, le:f64, ld:f64, c:f64, s:f64)->Option<(f64,Value)> {
    let t=&p.terreno;
    let w=le+c+ld;
    if w>t.largura-2.*t.recuo_lado+1e-8 { return None; }
    let mut y=[s,s];
    let mut divs=vec![d("sala","Sala","sala",0.,0.,w,s)];
    let mut portas=vec![porta("sala","fora","frente",0.3,1.),porta("sala","cor","fundo",le+(c-0.9)/2.,0.9)];
    let area_sala=(w-0.15)*(s-0.15);
    if area_sala+1e-8<p.programa.area_sala_min || c-0.15+1e-8<p.programa.largura_corredor_livre_min { return None; }
    let jw=(area_sala/9.6).max(1./1.2);
    // Duas janelas laterais na sala; não interferem com a porta de entrada.
    let j=(jw/2.).max(1./1.2);
    if j+0.4>s { return None; }
    let mut janelas=vec![janela("sala","esq",(s-j)/2.,j),janela("sala","dir",(s-j)/2.,j)];
    let mut soma=0.;
    let mut acesso_cozinha=0.;
    let mut acesso_wc=f64::INFINITY;
    for (i,e) in es.iter().enumerate() {
        let a=(mask>>i)&1;
        let (x,larg,interno,externo)=if a==0 {(0.,le,"dir","esq")}else{(le+c,ld,"esq","dir")};
        let prof=profundidade(e,larg);
        let percurso=y[a]-s+prof/2.;
        if e.tipo=="cozinha" { acesso_cozinha=percurso; }
        if e.tipo=="wc" { acesso_wc=acesso_wc.min(percurso); }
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
    if p.programa.area_bruta_max.is_some_and(|a| area>a+1e-8) { return None; }
    let desequilibrio=(y[0]-y[1]).abs();
    let nota=area+2.*desequilibrio+0.8*c*(fundo-s)+0.5*acesso_cozinha+0.5*acesso_wc;
    let geometria:Vec<crate::Divisao>=serde_json::from_value(json!(divs)).ok()?;
    let (x,y)=site::posicionar(t,envelope,&geometria,w,fundo)?;
    let v=json!({"nome":p.nome,"terreno":t,"casa":{"x":x,"y":y},"divisoes":divs,"portas":portas,"janelas":janelas});
    let proj:Projecto=serde_json::from_value(v.clone()).ok()?;
    if !validar_tudo(&proj).is_empty() { return None; }
    Some((nota,v))
}
pub(crate) fn gerar(p:&Pedido)->Result<Vec<(f64,Value)>,String> {
    let t=&p.terreno;
    if !(1..=5).contains(&p.quartos)||!(1..=3).contains(&p.wcs)||!(1..=20).contains(&p.alternativas) { return Err("Suportados 1–5 quartos, 1–3 WC e 1–20 alternativas".into()); }
    if [t.largura,t.profundidade,t.recuo_frente,t.recuo_lado,t.recuo_fundo].iter().any(|x| !x.is_finite()||*x<0.)||t.largura<=2.*t.recuo_lado||t.profundidade<=t.recuo_frente+t.recuo_fundo { return Err("Terreno ou recuos inválidos".into()); }
    p.programa.validar()?;
    let envelope=site::Envelope::do_terreno(t)?;
    let es=espacos(p);
    // Duas ordens funcionais, para não fixar todos os WC no fundo.
    let mut social=es.clone();
    social.sort_by_key(|e| match e.tipo {"cozinha"=>0,"wc"=>1,_=>2});
    let mut result:Vec<(f64,Value)>=Vec::new();
    let cmin=ceil10((p.programa.largura_corredor_livre_min+0.15).max(1.4));
    for ordem in [&es,&social] {
        for le in [3.2,3.6,4.0,4.4] { for ld in [3.2,3.6,4.0,4.4] { for c in [cmin,cmin+0.2] { for s in [3.0,3.4,3.8] {
            for mask in 1..(1usize<<ordem.len())-1 {
                if let Some(a)=construir(p,envelope.as_ref(),ordem,mask,le,ld,c,s) {
                    if result.len()==p.alternativas && a.0>result.last().unwrap().0 { continue; }
                    if result.iter().any(|(_,v)| assinatura(v)==assinatura(&a.1)) { continue; }
                    result.push(a);
                    result.sort_by(|a,b| a.0.total_cmp(&b.0));
                    result.truncate(p.alternativas);
                }
            }
        }}}}
    }
    if result.is_empty() { return Err("Nenhuma solução na família geométrica pesquisada; não demonstra inviabilidade geral".into()); }
    Ok(result)
}
/// Assinatura geométrica independente da ordem da lista.
fn assinatura(v:&Value)->String {
    let mut ds=v["divisoes"].as_array().cloned().unwrap_or_default();
    ds.sort_by(|a,b| a["id"].as_str().cmp(&b["id"].as_str()));
    format!("{}:{}",v["casa"],Value::Array(ds))
}
fn metricas(v:&Value)->Value {
    let ds:Vec<crate::Divisao>=serde_json::from_value(v["divisoes"].clone()).unwrap_or_default();
    let area:f64=ds.iter().map(|d|d.l*d.p).sum();
    let corredor:f64=ds.iter().filter(|d|d.tipo=="corredor").map(|d|d.l*d.p).sum();
    json!({"area_bruta_eixos_m2":area,"area_circulacao_eixos_m2":corredor,
        "fraccao_circulacao":if area>0. {corredor/area}else{0.}})
}
pub(crate) fn executar(entrada:&str,saida:&str)->Result<(),Box<dyn std::error::Error>> {
    let p:Pedido=serde_json::from_str(&std::fs::read_to_string(entrada)?)?;
    let r=gerar(&p)?;
    let path=std::path::Path::new(saida); std::fs::create_dir_all(path)?;
    let mut indice=Vec::new();
    for (i,(nota,v)) in r.iter().enumerate() {
        let nome=format!("alternativa-{:02}.json",i+1);
        std::fs::write(path.join(&nome),serde_json::to_string_pretty(v)?)?;
        indice.push(json!({"ficheiro":nome,"custo_heuristico":nota,"metricas":metricas(v)}));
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
    #[test] fn areas_do_cliente_sao_obrigatorias(){
        let mut p=pedido();p.programa.area_quarto_min=14.;p.programa.area_wc_min=5.;
        let r=gerar(&p).unwrap();
        for (_,v) in r {
            let q:Projecto=serde_json::from_value(v).unwrap();
            for d in q.divisoes {
                let a=(d.l-0.15)*(d.p-0.15);
                if d.tipo=="quarto" {assert!(a>=14.-1e-8);}
                if d.tipo=="wc" {assert!(a>=5.-1e-8);}
            }
        }
    }
    #[test] fn limite_de_area_rejeita(){let mut p=pedido();p.programa.area_bruta_max=Some(10.);assert!(gerar(&p).is_err());}
    #[test] fn alternativas_distintas(){
        let r=gerar(&pedido()).unwrap();
        let ids:std::collections::HashSet<_>=r.iter().map(|(_,v)|assinatura(v)).collect();
        assert_eq!(ids.len(),r.len());
    }
    #[test] fn terreno_irregular_integrado(){
        let mut p=pedido();
        p.terreno.area_edificavel=Some(serde_json::from_value(json!({"exterior":[[1.5,5.],[13.5,5.],[13.5,23.],[7.,23.],[7.,27.],[1.5,27.]]})).unwrap());
        let r=gerar(&p).unwrap();
        for (_,v) in r {let q:Projecto=serde_json::from_value(v).unwrap();assert!(site::validar_projecto(&q).is_empty());assert!(q.terreno.area_edificavel.is_some());}
    }
    #[test] fn terreno_poligonal_impossivel(){
        let mut p=pedido();
        p.terreno.area_edificavel=Some(serde_json::from_value(json!({"exterior":[[1.5,5.],[3.,5.],[3.,10.],[1.5,10.]]})).unwrap());
        assert!(gerar(&p).is_err());
    }
}
