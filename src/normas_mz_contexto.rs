//! Complementary local context; does not replace a structural design code.
use super::{Check,R,check,pending,report};
use crate::{Projecto,estrutura::Estrutura};
use serde::Deserialize;
use serde_json::Value;
#[derive(Clone,Deserialize,Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contexto{
    pub uso:Option<String>, pub acessibilidade:Option<Access>, pub colectores_publicos:Option<Vec<Collector>>,
    pub electricidade:Option<Grid>, pub local:Option<Local>, pub escola:Option<School>,
}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Access{pub uso_publico:bool, pub rampas:Vec<Ramp>,pub portas:Vec<Door>,pub corredores_m:Vec<f64>,pub estacionamento:Option<Parking>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct Ramp{id:String,largura_m:f64,comprimento_horizontal_m:f64,desnivel_m:f64,patamar_m:f64,largura_patamar_m:f64,corrimao_duplo:Option<bool>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct Door{id:String,exterior:bool,largura_livre_m:f64,soleira_m:Option<f64>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
struct Parking{total:u32,reservados:u32,menor_largura_m:Option<f64>,menor_comprimento_m:Option<f64>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Collector{id:String,tipo:String,dn_mm:f64,diametro_interior_mm:f64,declive_percent:f64,velocidade_ponta_m_s:f64,velocidade_media_inicial_m_s:f64,lamina_ponta_m:f64,retencao_solidos_gorduras:Option<bool>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Grid{rede_nacional:bool,parecer_disponibilidade:Option<String>,alteracao_potencia:bool}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Local{municipio:String,referencia_plano:Option<String>,duat_referencia:Option<String>,recuos_min_m:Option<[f64;3]>,relatorio_geotecnico:Option<String>,sigma_adm_kpa:Option<f64>,fonte_vento:Option<String>,vento_kpa:Option<f64>,fonte_sismo:Option<String>}
#[derive(Clone,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct School{zona_ciclone:u8,zona_sismo:u8,fonte_zoneamento:String,velocidade_referencia_m_s:Option<f64>,aceleracao_referencia_g:Option<f64>,cota_cheia_historica_m:Option<f64>,referencia_cheia:Option<String>}
fn text_ok(x:&Option<String>)->bool{x.as_ref().is_some_and(|s|!s.trim().is_empty())}
fn num(x:f64)->bool{x.is_finite()&&x>=0.}
fn positive(x:f64)->bool{num(x)&&x>0.}
fn boolc(c:&mut Vec<Check>,id:&'static str,source:&'static str,art:&'static str,obj:&str,v:Option<bool>,detail:&str){
    match v{Some(x)=>c.push(check(id,source,art,obj,if x{1.}else{0.},Some(1.),None,"boolean",detail)),None=>c.push(pending(id,source,art,obj,detail))}
}
fn access(a:&Access,c:&mut Vec<Check>)->R<()>{
    if !a.uso_publico{c.push(pending("ACC-ESCOPO","MZ-D53-2008","2","edificio","Uso não público declarado; verificar legislação actual e necessidades de desenho universal. Não aplicar automaticamente regras de espaços públicos."));return Ok(());}
    const S:&str="MZ-D53-2008";
    if a.rampas.len()+a.portas.len()+a.corredores_m.len()>5000{return Err("Excesso de medições".into());}
    for r in &a.rampas{
        if r.id.trim().is_empty()||!positive(r.comprimento_horizontal_m)||![r.largura_m,r.desnivel_m,r.patamar_m,r.largura_patamar_m].iter().all(|x|num(*x)){return Err("Rampa inválida".into());}
        for (id,v,min,max,u) in [
          ("ACC-R-LARG",r.largura_m,Some(1.5),None,"m"),
          ("ACC-R-DECL",100.*r.desnivel_m/r.comprimento_horizontal_m,None,Some(6.),"%"),
          ("ACC-R-LANC",r.comprimento_horizontal_m,None,Some(6.),"m"),
          ("ACC-R-PAT",r.patamar_m,Some(1.5),None,"m"),
          ("ACC-R-PAT-L",r.largura_patamar_m,Some(r.largura_m),None,"m")]{
            c.push(check(id,S,"5(2),7",&r.id,v,min,max,u,"Medição declarada; verificar excepções, patamares junto a portas e compatibilidade com D20/2026."));
        }
        if r.desnivel_m>=0.4{boolc(c,"ACC-R-COR",S,"5(4)",&r.id,r.corrimao_duplo,"Corrimãos duplos em ambos os lados; verificar desnível total, dimensões e prolongamentos.");}
    }
    for d in &a.portas{
        if d.id.trim().is_empty()||!positive(d.largura_livre_m)||d.soleira_m.is_some_and(|v|!num(v)){return Err("Porta inválida".into());}
        c.push(check("ACC-P-LARG",S,if d.exterior{"8(1–2)"}else{"9(1–4)"},&d.id,d.largura_livre_m,Some(if d.exterior{0.9}else{0.8}),None,"m","Vão livre medido; excepções para áreas confinadas e folhas carecem de revisão."));
        if d.exterior{match d.soleira_m{Some(v)=>c.push(check("ACC-P-SOL",S,"8(3)",&d.id,v,None,Some(0.02),"m","Soleira; solução sutada excepcional sujeita a revisão.")),None=>c.push(pending("ACC-P-SOL",S,"8(3)",&d.id,"Medir soleira."))}}
    }
    for(i,v)in a.corredores_m.iter().enumerate(){if !positive(*v){return Err("Corredor inválido".into());}c.push(check("ACC-C-LARG",S,"9(2)",format!("C{}",i+1),*v,Some(1.2),None,"m","Largura livre, sem obstáculos."));}
    if let Some(p)=&a.estacionamento{
        if p.reservados>p.total||p.total==0||[p.menor_largura_m,p.menor_comprimento_m].into_iter().flatten().any(|x|!positive(x)){return Err("Estacionamento inválido".into());}
        let req=match p.total{1..=25=>2,26..=100=>3,101..=500=>4,_=>5};
        c.push(check("ACC-E-N",S,"17(2)","parque",p.reservados as f64,Some(req as f64),None,"lugares","Lugares acessíveis reservados."));
        for(id,v,min)in [("ACC-E-L",p.menor_largura_m,3.3),("ACC-E-C",p.menor_comprimento_m,5.5)]{
            match v{Some(x)=>c.push(check(id,S,"17(4)","parque",x,Some(min),None,"m","Menor dimensão declarada dos lugares reservados.")),None=>c.push(pending(id,S,"17(4)","parque","Medir todos os lugares reservados."))}
        }
    }
    c.push(pending("ACC-INTEGRAL","MZ-D20-2026","articulação","edificio","Confirmar texto consolidado, percurso contínuo, pisos, sanitários, elevadores, sinalização e excepções. Medidas não comprovam acessibilidade integral."));Ok(())
}
fn collectors(a:&[Collector],c:&mut Vec<Check>)->R<()>{
    if a.len()>5000{return Err("Excesso de colectores".into());}
    let s="MZ-D98-2024";
    for x in a{
        if x.id.trim().is_empty()||!positive(x.dn_mm)||!positive(x.diametro_interior_mm)||![x.declive_percent,x.velocidade_ponta_m_s,x.velocidade_media_inicial_m_s,x.lamina_ponta_m].iter().all(|v|num(*v)){return Err("Colector inválido".into());}
        let domestic=match x.tipo.as_str(){"domestico"=>true,"pluvial"|"unitario"=>false,_=>return Err("Tipo de colector público inválido".into())};
        let mut values=vec![("PUB-VMAX","116(2)a",x.velocidade_ponta_m_s,None,Some(if domestic{3.}else{5.}),"m/s"),
            ("PUB-VMIN","116(2)b",x.velocidade_media_inicial_m_s,Some(if domestic{0.6}else{0.9}),None,"m/s"),
            ("PUB-DECL","116(2)e–f",x.declive_percent,Some(0.3),Some(15.),"%"),
            ("PUB-DN","118",x.dn_mm,Some(if domestic&&x.retencao_solidos_gorduras==Some(true){150.}else{200.}),None,"mm")];
        if domestic{values.push(("PUB-LAMINA","116(2)d",x.lamina_ponta_m/(x.diametro_interior_mm/1000.),None,Some(if x.dn_mm<=500.{0.5}else{0.7}),"ratio"));}
        for (id,art,v,min,max,u)in values{
            let mut q=check(id,s,art,&x.id,v,min,max,u,"Critério geral de cópia pública secundária do BR; excepções e cálculo hidráulico a confirmar no original.");
            q.status=if q.status=="criterio_satisfeito"{"estimativa_dentro_criterio"}else{"estimativa_fora_criterio"};c.push(q);
        }
    }
    c.push(pending("PUB-VALID","MZ-D98-2024","116–118","rede","Confrontar original autenticado; verificar cenários de exploração, autolimpeza, materiais, lâmina, ancoragem, ensaios e destino final."));Ok(())
}
fn grid(g:&Grid,uso:Option<&str>,c:&mut Vec<Check>){
    if !g.rede_nacional{return;}
    let rec=uso==Some("habitacao_unifamiliar")&&!g.alteracao_potencia;
    let mut q=pending("ELEC-PARECER","MZ-D31-2026","73(2–8)","ligacao",if rec{"Parecer prévio recomendado para nova residência unifamiliar."}else{"Parecer da concessionária a comprovar para o âmbito aplicável; verificar uso e alteração de potência."});
    if text_ok(&g.parecer_disponibilidade){q.detail.push_str(" Referência declarada, autenticidade e teor não verificados.");}
    else if rec{q.status="fora_da_recomendacao";}
    c.push(q);
}
fn school(s:&School,c:&mut Vec<Check>)->R<()>{
    if !(1..=4).contains(&s.zona_ciclone)||!(1..=3).contains(&s.zona_sismo)||s.fonte_zoneamento.trim().is_empty()||[s.velocidade_referencia_m_s,s.aceleracao_referencia_g].into_iter().flatten().any(|v|!num(v))||s.cota_cheia_historica_m.is_some_and(|v|!v.is_finite()){return Err("Zoneamento escolar inválido".into());}
    let (vmin,vmax)=match s.zona_ciclone{1=>(43.,57.),2=>(31.,43.),3=>(19.,31.),_=>(0.,19.)};
    let (amin,amax)=match s.zona_sismo{1=>(0.163,0.244),2=>(0.040,0.163),_=>(0.,0.040)};
    for(id,art,v,min,max,u)in [("ESC-VENTO","8",s.velocidade_referencia_m_s,vmin,vmax,"m/s"),("ESC-SISMO","9",s.aceleracao_referencia_g,amin,amax,"g")]{
        if let Some(x)=v{let mut q=check(id,"MZ-DM122-2021",art,"escola",x,Some(min),Some(max),u,"Comparação com intervalo de zoneamento declarado; não é verificação de acção de cálculo nem dimensionamento.");q.status=if q.status=="criterio_satisfeito"{"estimativa_dentro_criterio"}else{"estimativa_fora_criterio"};c.push(q);}
        else{c.push(pending(id,"MZ-DM122-2021",art,"escola","Obter parâmetros no mapa e confirmar local."));}
    }
    c.push(pending("ESC-CHEIA","MZ-DM122-2021","10","escola",if s.cota_cheia_historica_m.is_some()&&text_ok(&s.referencia_cheia){"Cota histórica declarada; verificar datum, estudo local, implantação e cotas de segurança."}else{"Obter nível histórico e referência local de cheia."}));Ok(())
}
fn evaluate(m:&Contexto)->R<Vec<Check>>{
    let mut c=Vec::new();
    if let Some(x)=&m.acessibilidade{access(x,&mut c)?;}
    if let Some(x)=&m.colectores_publicos{collectors(x,&mut c)?;}
    if let Some(x)=&m.electricidade{grid(x,m.uso.as_deref(),&mut c);}
    if let Some(x)=&m.escola{if m.uso.as_deref()!=Some("escola"){return Err("Directrizes escolares não são um perfil geral de edificações".into());}school(x,&mut c)?;}
    if let Some(x)=&m.local{
        if x.municipio.trim().is_empty()||x.recuos_min_m.is_some_and(|a|a.iter().any(|x|!num(*x)))||[x.sigma_adm_kpa,x.vento_kpa].into_iter().flatten().any(|v|!positive(v)){return Err("Contexto territorial inválido".into());}
        for(id,source,art,desc,ref_)in [
            ("LOC-PLANO","MZ-TERRITORIO","plano local","Plano e postura municipal",&x.referencia_plano),
            ("LOC-DUAT","MZ-TERRA","cadastro","Título ou referência do direito fundiário",&x.duat_referencia),
            ("LOC-SOLO","MZ-REGEU","48","Relatório geotécnico",&x.relatorio_geotecnico),
            ("LOC-VENTO","PT-RSA","acções","Proveniência do parâmetro de vento",&x.fonte_vento),
            ("LOC-SISMO","EN-EC","EN 1998","Proveniência do parâmetro sísmico",&x.fonte_sismo)]{
                c.push(pending(id,source,art,&x.municipio,&format!("{desc}: {}.",if text_ok(ref_){"referência declarada, não autenticada"}else{"não fornecido"})));
        }
    }Ok(c)
}
pub(super) fn avaliar(m:&Contexto)->R<Value>{Ok(report(evaluate(m)?))}
pub(super) fn integrar(p:&Projecto,e:&Estrutura,c:&mut Vec<Check>)->R<()>{
    let Some(m)=&p.contexto_mz else {c.push(pending("MZ-CONTEXTO","MZ-D8-2022","âmbito","projecto","Contexto local explícito não fornecido. Não presumir dados municipais, geotécnicos ou de rede."));return Ok(());};
    c.extend(evaluate(m)?);
    if let Some(x)=&m.local{
        if let Some(min)=x.recuos_min_m{if text_ok(&x.referencia_plano){
            for(i,v)in [p.terreno.recuo_frente,p.terreno.recuo_lado,p.terreno.recuo_fundo].into_iter().enumerate(){
                c.push(check("LOC-RECUO","MZ-TERRITORIO","plano declarado",["frente","lado","fundo"][i],v,Some(min[i]),None,"m","Comparação do recuo parametrizado com limite declarado; não autentica plano nem mede todas as fachadas."));
            }
        }}
        for (id,source,actual,declared,reference)in [
            ("LOC-SOLO-COER","MZ-REGEU",e.solo,x.sigma_adm_kpa,&x.relatorio_geotecnico),
            ("LOC-VENTO-COER","PT-RSA",e.q_vento,x.vento_kpa,&x.fonte_vento)]{
            if let Some(v)=declared{if text_ok(reference){c.push(check(id,source,"coerência de entrada","estrutura",actual,Some(v),Some(v),"kPa","Verifica igualdade entre parâmetro utilizado no cálculo e valor documentado declarado; não valida adequação nem documento."));}}
        }
    }Ok(())
}
#[cfg(test)]mod tests{
 use super::*;
 use serde_json::json;
 #[test]fn rampa_limite(){let m:Contexto=serde_json::from_value(json!({"acessibilidade":{"uso_publico":true,"rampas":[{"id":"R","largura_m":1.5,"comprimento_horizontal_m":6,"desnivel_m":0.36,"patamar_m":1.5,"largura_patamar_m":1.5}],"portas":[],"corredores_m":[1.2]}})).unwrap();assert_eq!(avaliar(&m).unwrap()["counts"]["fora_do_criterio"],0);}
 #[test]fn rampa_excessiva(){let m:Contexto=serde_json::from_value(json!({"acessibilidade":{"uso_publico":true,"rampas":[{"id":"R","largura_m":1.2,"comprimento_horizontal_m":5,"desnivel_m":0.5,"patamar_m":1.5,"largura_patamar_m":1.5,"corrimao_duplo":false}],"portas":[],"corredores_m":[]}})).unwrap();assert_eq!(avaliar(&m).unwrap()["counts"]["fora_do_criterio"],3);}
 #[test]fn escola_nao_universal(){let m:Contexto=serde_json::from_value(json!({"uso":"habitacao_unifamiliar","escola":{"zona_ciclone":1,"zona_sismo":2,"fonte_zoneamento":"mapa"}})).unwrap();assert!(avaliar(&m).is_err());}
 #[test]fn rede_recomendacao(){let m:Contexto=serde_json::from_value(json!({"uso":"habitacao_unifamiliar","electricidade":{"rede_nacional":true,"alteracao_potencia":false}})).unwrap();assert_eq!(avaliar(&m).unwrap()["counts"]["fora_da_recomendacao"],1);}
 #[test]fn publico_nao_predial(){let m:Contexto=serde_json::from_value(json!({"colectores_publicos":[{"id":"C1","tipo":"domestico","dn_mm":110,"diametro_interior_mm":100,"declive_percent":1,"velocidade_ponta_m_s":1,"velocidade_media_inicial_m_s":0.7,"lamina_ponta_m":0.03}]})).unwrap();let r=avaliar(&m).unwrap();assert!(r["checks"].as_array().unwrap().iter().any(|x|x["id"]=="PUB-DN"&&x["status"]=="estimativa_fora_criterio"));}
}
