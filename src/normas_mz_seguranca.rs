
use super::{Check,R,check,pending,report};
use serde::Deserialize;
use serde_json::Value;
const FIRE:&str="MZ-D23-2024";
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Fire {
    height_m:f64, dead_end:bool, width_m:f64, clearance_m:f64,
    radius_m:Option<f64>, straight:bool, slope_percent:f64,
    capacity_kn:Option<f64>, front_axle_kn:Option<f64>, rear_axle_kn:Option<f64>,
    distance_exit_m:Option<f64>, urban_exception_document:Option<String>,
    risk_category:Option<u8>, risk_d:Option<bool>, reverse_m:Option<f64>,
    #[serde(default)] signs:Vec<Sign>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sign {
    id:String, scope:String, projecting:bool, height_m:Option<f64>,
    spacing_m:Option<f64>, justified_large_space:Option<String>,
}
fn val(c:&mut Vec<Check>,id:&'static str,article:&'static str,obj:&str,v:Option<f64>,min:Option<f64>,max:Option<f64>,unit:&'static str,detail:&str){
    match v{Some(x)=>c.push(check(id,FIRE,article,obj,x,min,max,unit,detail)),None=>c.push(pending(id,FIRE,article,obj,detail))}
}
fn valid(x:f64)->bool{x.is_finite()&&x>=0.}
pub(super) fn incendio(m:&Fire)->R<Value>{
    if m.height_m<=0.||m.width_m<=0.||m.clearance_m<=0.||![m.height_m,m.width_m,m.clearance_m,m.slope_percent].iter().all(|x|valid(*x))||m.risk_category.is_some_and(|x|!(1..=4).contains(&x))||m.signs.len()>2000{return Err("Dados de acesso ou categoria inválidos".into());}
    if [m.radius_m,m.capacity_kn,m.front_axle_kn,m.rear_axle_kn,m.distance_exit_m,m.reverse_m].into_iter().flatten().any(|x|!valid(x)){return Err("Medições negativas ou inválidas".into());}
    let mut c=Vec::new();
    let high=m.height_m>9.;
    let article=if high{"21(1)"}else{"20(3)"};
    let width=if high{if m.dead_end{10.}else{6.}}else{3.5};
    val(&mut c,"INC-LARG",article,"via",Some(m.width_m),Some(width),None,"m","Largura útil; não largura nominal.");
    val(&mut c,"INC-ALT",article,"via",Some(m.clearance_m),Some(if high{5.}else{4.}),None,"m","Altura livre.");
    if !m.straight{val(&mut c,"INC-RAIO",article,"via",m.radius_m,Some(if high{13.}else{11.}),None,"m","Raio ao eixo, nas curvas.");}
    val(&mut c,"INC-DECL",article,"via",Some(m.slope_percent),None,Some(if high{10.}else{15.}),"%","Declive máximo em valor absoluto.");
    for (id,v,min) in [("INC-CARGA",m.capacity_kn,if high{260.}else{130.}),("INC-EIXO-F",m.front_axle_kn,if high{90.}else{40.}),("INC-EIXO-R",m.rear_axle_kn,if high{170.}else{90.})]{
        val(&mut c,id,article,"via",v,Some(min),None,"kN","Capacidade declarada; exigir cálculo do pavimento/estrutura.");
    }
    if !high{
        let documented=m.urban_exception_document.as_ref().is_some_and(|s|!s.trim().is_empty());
        let max=if documented{50.}else{30.};
        val(&mut c,"INC-DIST","20(1–2)","saida",m.distance_exit_m,None,Some(max),"m","Distância a saída integrante da evacuação; excepção urbana carece de validação.");
        if documented{c.push(pending("INC-EXCEP",FIRE,"20(2)","via","Confirmar fundamentação documental da excepção de 50 m."));}
        if m.dead_end && m.width_m<7. && !(m.risk_category==Some(1)&&m.risk_d==Some(false)){
            if m.reverse_m.is_some_and(|x|x<=30.){c.push(pending("INC-IMP",FIRE,"20(4)","via","Confirmar rotunda/entroncamento e manobra declarada."));}
            else if m.risk_category.is_none()||m.risk_d.is_none()||m.reverse_m.is_none(){c.push(pending("INC-IMP",FIRE,"20(4)","via","Confirmar categoria, risco D ou alternativa de inversão."));}
            else{c.push(check("INC-IMP",FIRE,"20(4)","via",m.width_m,Some(7.),None,"m","Via em impasse sem alternativa declarada válida."));}
        }
    }else{
        if m.dead_end{val(&mut c,"INC-REV","21(2)","via",m.reverse_m,None,Some(20.),"m","Marcha atrás para inversão.");}
        c.push(pending("INC-OPER",FIRE,"21(3–4)","via","Faixa de operação, punçoamento, obstáculos, acesso a fachadas e excepções requerem projecto."));
    }
    let mut ids=std::collections::BTreeSet::new();
    for s in &m.signs{
        if s.id.trim().is_empty()||!ids.insert(&s.id)||[s.height_m,s.spacing_m].into_iter().flatten().any(|x|!valid(x)){return Err("Sinalização inválida".into());}
        match s.scope.as_str(){
            "interior_fogo"=>continue,
            "comum_ut1" if m.risk_category==Some(1)=>continue,
            "comum_ut1" if m.risk_category.is_none()=>{c.push(pending("INC-SINAL-ESCOPO",FIRE,"114(4)",&s.id,"Confirmar categoria de risco antes de aplicar sinalização."));continue;},
            "comum_ut1"|"via_evacuacao"|"permanencia"=>{},
            _=>return Err("Âmbito de sinalização desconhecido".into())
        }
        if s.projecting{
            if s.justified_large_space.as_ref().is_some_and(|x|!x.trim().is_empty()){
                c.push(pending("INC-SINAL-EXCEP",FIRE,"116(2)",&s.id,"Confirmar justificação em espaço amplo."));
            }else{val(&mut c,"INC-SINAL-ALT","116(2)",&s.id,s.height_m,Some(2.1),Some(3.),"m","Placa saliente; verificar instalação real.");}
        }
        val(&mut c,"INC-SINAL-DIST","117(4)",&s.id,s.spacing_m,Some(6.),Some(30.),"m","Distância entre placas, sem dispensar visibilidade e mudanças de direcção.");
    }
    c.push(pending("INC-ESCOPO",FIRE,"2(3),7,12","edificio","Interior de cada fogo: condições das instalações técnicas. Confirmar utilização, categoria e locais de risco; não excluir zonas comuns e exteriores."));
    c.push(pending("INC-RESTO",FIRE,"19,22–113,114–120","edificio","Fachadas, resistência ao fogo, evacuação, água, iluminação e pictogramas requerem verificações próprias."));
    Ok(report(c))
}
pub(super) fn checklist_electrica(c:&mut Vec<Check>){
    for(id,art,desc)in [
      ("ELEC-TERRA","22(3)a–b","Inspeccionar eléctrodos e ligações de protecção; registar resistência de contacto medida."),
      ("ELEC-LIG","22(3)c","Inspeccionar qualidade das ligações de aparelhagem."),
      ("ELEC-ENSAIOS","22(3)d","Registar verificação e ensaios de protecção de pessoas, sobreintensidades e sobretensões quando existam."),
      ("ELEC-OBRA","22(4)","Verificar traçado, quadros, tubagens, cabos e condutores em obra."),
      ("ELEC-FINAL","23(1–4)","Inspecção final, medições, ficha de execução Anexo V e pedido de vistoria."),
      ("ELEC-TERMO","24","Termo de responsabilidade reconhecido por notário quando exigido pelo diploma.")
    ]{c.push(pending(id,"MZ-D51-2013",art,"instalacao",desc));}
}
#[cfg(test)]
mod tests{
 use super::*;
 fn base()->Fire{serde_json::from_value(serde_json::json!({"height_m":9.,"dead_end":false,"width_m":3.5,"clearance_m":4.,"straight":true,"slope_percent":15.,"capacity_kn":130.,"front_axle_kn":40.,"rear_axle_kn":90.,"distance_exit_m":30.})).unwrap()}
 #[test]fn limite_nove(){assert_eq!(incendio(&base()).unwrap()["counts"]["fora_do_criterio"],0);}
 #[test]fn superior_nove(){let mut m=base();m.height_m=9.01;assert_eq!(incendio(&m).unwrap()["counts"]["fora_do_criterio"],6);}
 #[test]fn excepcao_urbana(){let mut m=base();m.distance_exit_m=Some(40.);assert_eq!(incendio(&m).unwrap()["counts"]["fora_do_criterio"],1);m.urban_exception_document=Some("referência declarada".into());assert_eq!(incendio(&m).unwrap()["counts"]["fora_do_criterio"],0);}
 #[test]fn sinais_escopo(){let mut m=base();m.signs.push(Sign{id:"S1".into(),scope:"interior_fogo".into(),projecting:true,height_m:Some(1.),spacing_m:Some(40.),justified_large_space:None});assert_eq!(incendio(&m).unwrap()["counts"]["fora_do_criterio"],0);m.signs[0].scope="via_evacuacao".into();assert_eq!(incendio(&m).unwrap()["counts"]["fora_do_criterio"],2);}
}
