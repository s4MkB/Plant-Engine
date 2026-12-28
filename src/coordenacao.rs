//! Geometric takeoff and candidate opening/column clashes, same local XY as IFC.
use crate::{Projecto,estrutura::{Estrutura,PILAR_H},topologia,fechada,PAREDE};
use serde_json::json;
use std::{fs,path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn overlap(a:f64,b:f64,c:f64,d:f64)->f64{(b.min(d)-a.max(c)).max(0.)}
fn intersects(a:[f64;4],b:[f64;4])->bool{overlap(a[0],a[2],b[0],b[2])>1e-6&&overlap(a[1],a[3],b[1],b[3])>1e-6}
pub(crate) fn exportar(p:&Projecto,e:&Estrutura,dir:&Path)->R<()>{
    let mut issues=Vec::new();let mut rows=String::from("nivel;categoria;quantidade;unidade;criterio\n");
    for (k,f) in p.pisos_todos().iter().enumerate(){
        let t=topologia::piso(f)?;
        let mut axis=0.;let mut openings=0.;let mut interior=0.;
        for w in t.segmentos.iter().filter(|w|w.classificacao!="limite_aberto"){
            axis+=w.comprimento_m;
            let vert=(w.inicio[0]-w.fim[0]).abs()<1e-6;
            for v in &w.aberturas{
                // Openings can be split into fragments by topology; count their length, not number.
                openings+=v.ate-v.de;
                let a=if vert{[w.inicio[0]-PAREDE/2.,w.inicio[1]+v.de,w.inicio[0]+PAREDE/2.,w.inicio[1]+v.ate]}else{[w.inicio[0]+v.de,w.inicio[1]-PAREDE/2.,w.inicio[0]+v.ate,w.inicio[1]+PAREDE/2.]};
                for (i,c) in e.pilares.iter().enumerate(){
                    if c.altura+1e-6<PILAR_H+crate::escada::PISO*k as f64{continue;}
                    let h=c.lado/2.;let b=[c.x-h,c.y-h,c.x+h,c.y+h];
                    if intersects(a,b){issues.push(json!({"tipo":"vao_pilar","nivel":k,"vao":v.id,"parede":w.id,"pilar":format!("P{}",i+1),"estado":"interferencia_xy_a_rever","limites_vao":a,"limites_pilar":b}));}
                }
            }
        }
        for d in f.divisoes.iter().filter(|d|fechada(d)){interior+=(d.l-PAREDE).max(0.)*(d.p-PAREDE).max(0.);}
        for (name,value,unit,note) in [("eixo_paredes",axis,"m","segmentos unicos"),("largura_vaos",openings,"m","soma de intervalos; verificar sobreposicoes"),("area_util_geometrica",interior,"m2","dimensoes livres rectangulares")]{rows.push_str(&format!("{k};{name};{value:.6};{unit};{note}\n"));}
    }
    fs::write(dir.join("Quantidades_geometricas.csv"),rows)?;
    fs::write(dir.join("Coordenacao.json"),serde_json::to_vec_pretty(&json!({"schema":"planta.coordination/1","estado":"verificacao_parcial","interferencias":issues,"limite":"Interseccao XY positiva de vaos e pilares no piso; nao verifica MEP, alturas reais de cada vao ou todas as colisoes BIM."}))?)?;Ok(())
}
#[cfg(test)]mod tests{use super::*;
#[test]fn touching_not_clash(){assert!(!intersects([0.,0.,1.,1.],[1.,0.,2.,1.]));assert!(intersects([0.,0.,1.,1.],[0.5,0.5,2.,2.]));}
}
