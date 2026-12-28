//! Mozambique normative evidence layer. Never grants approval or professional sign-off.
//! Rule IDs point to a dated source inventory; values from third-party standards are not
//! presented as Moçambican law. Missing evidence stays pending.
use crate::{Projecto,PAREDE,estrutura::Estrutura,electrica::Circuito,normas::Familia};
use serde::{Serialize,Deserialize};
use serde_json::{json,Value};
use std::{fs,path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const CATALOG:&str=include_str!("../normas/mz/catalogo.json");
const EPS:f64=1e-8;
#[path="normas_mz_seguranca.rs"]mod seguranca;
#[path="normas_mz_contexto.rs"]mod contexto;
pub(crate) use contexto::Contexto;
#[derive(Serialize,Clone,Debug)]struct Check{
    id:&'static str,source:&'static str,article:&'static str,object:String,status:&'static str,
    observed:Option<f64>,minimum:Option<f64>,maximum:Option<f64>,unit:&'static str,detail:String,
}
fn check(id:&'static str,source:&'static str,article:&'static str,obj:impl Into<String>,obs:f64,min:Option<f64>,max:Option<f64>,unit:&'static str,detail:&str)->Check{
    let status=if !obs.is_finite(){"dados_invalidos"}else if min.is_some_and(|v|obs<v-EPS)||max.is_some_and(|v|obs>v+EPS){"fora_do_criterio"}else{"criterio_satisfeito"};
    Check{id,source,article,object:obj.into(),status,observed:obs.is_finite().then_some(obs),minimum:min,maximum:max,unit,detail:detail.into()}
}
fn pending(id:&'static str,source:&'static str,article:&'static str,obj:impl Into<String>,detail:&str)->Check{
    Check{id,source,article,object:obj.into(),status:"revisao_necessaria",observed:None,minimum:None,maximum:None,unit:"",detail:detail.into()}
}
fn report(checks:Vec<Check>)->Value{
    let recommendations=checks.iter().filter(|c|c.status=="fora_da_recomendacao").count();
    let estimates=checks.iter().filter(|c|c.status.starts_with("estimativa_")).count();
    let failed=checks.iter().filter(|c|matches!(c.status,"fora_do_criterio"|"dados_invalidos")).count();
    let pending=checks.iter().filter(|c|c.status=="revisao_necessaria").count();
    let passed=checks.iter().filter(|c|c.status=="criterio_satisfeito").count();
    json!({"schema":"planta.mz.checks/1","jurisdicao":"MZ","data_catalogo":"2026-12-28","estado":"estudo_previo_nao_certificado","aprovacao_legal":false,"counts":{"fora_do_criterio":failed,"revisao_necessaria":pending,"criterio_satisfeito":passed,"fora_da_recomendacao":recommendations,"estimativas":estimates},"checks":checks})
}
fn arquitectura(p:&Projecto,c:&mut Vec<Check>){
    let floors=p.pisos_todos();
    let mut rooms=Vec::new();
    for (k,f) in floors.iter().enumerate(){for d in &f.divisoes{
        let name=format!("N{k}/{}",d.id);let l=d.l-PAREDE;let h=d.p-PAREDE;let a=l*h;
        if matches!(d.tipo.as_str(),"quarto"|"sala"|"suite"|"escritorio"){
            rooms.push(a);c.push(check("ARQ-27","MZ-REGEU","27",name.clone(),a,Some(9.),None,"m2","Regra corrente conservadora; excepções de 7,5 m2 exigem análise específica."));
            c.push(check("ARQ-29","MZ-REGEU","29",name.clone(),l.min(h),Some(2.),None,"m","Rectângulo livre; círculo inscrito."));
        }
        if d.tipo=="cozinha"{c.push(check("ARQ-28","MZ-REGEU","28",name.clone(),a,Some(6.),None,"m2","Regra corrente; excepção condicionada de 4 m2 não automatizada."));}
        if d.tipo=="corredor"{c.push(check("ARQ-30","MZ-REGEU","30",name.clone(),l.min(h),Some(1.2),None,"m","Regra corrente."));}
        if matches!(d.tipo.as_str(),"quarto"|"sala"|"suite"|"escritorio"|"cozinha"|"wc"){
            // Legacy model stores nominal width; no actual useful opening area/height or airflow.
            let nominal:f64=f.janelas.iter().filter(|j|j.de==d.id).map(|j|j.largura*1.2).sum();
            if d.tipo=="wc"{c.push(pending("ARQ-31-WC","MZ-REGEU","31 §2",name.clone(),"Verificar área útil de vãos ou excepção de ventilação permanente justificada; não inferir ventilação pela largura nominal."));}
            else{
                c.push(check("ARQ-31-PROXY","MZ-REGEU","31",name.clone(),nominal,Some(a/8.),None,"m2","Estimativa largura nominal × altura de 1,20 m; não mede área útil do vão."));
                for (i,j) in f.janelas.iter().enumerate().filter(|(_,j)|j.de==d.id){c.push(check("ARQ-31-VAO-PROXY","MZ-REGEU","31",format!("{name}/J{}",i+1),j.largura*1.2,Some(1.),None,"m2","Área nominal aproximada; confirmação geométrica necessária."));}
            }
        }
    }}
    if !rooms.is_empty(){let n=rooms.iter().filter(|&&a|a>=12.-EPS).count();c.push(check("ARQ-27-FOGO","MZ-REGEU","27","fogo",n as f64,Some(if rooms.len()>=5{2.}else{1.}),None,"compartimentos","Contagem da tipologia residencial suportada."));}
    for (id,article,detail) in [
        ("ARQ-25","25","Pé-direito livre a confirmar sob vigas e tectos; altura nominal do motor não é medição."),
        ("ARQ-22","22–24","Distâncias entre fachadas e limites, vizinhos e condicionantes do plano municipal."),
        ("ARQ-32","31–34","Distância a vãos, ventilação transversal e evacuação de fumos/gases."),
        ("ARQ-44","44","Verificar redes mosquiteiras e eventuais dispensas sanitárias."),
        ("ARQ-48","46–49","Estudo geotécnico e condições de fundação."),
        ("ARQ-58","50–59","Materiais, impermeabilização, isolamento, cobertura e pluviais.")
    ]{c.push(pending(id,"MZ-REGEU",article,"edificio",detail));}
}
fn estrutura(p:&Projecto,e:&Estrutura,c:&mut Vec<Check>){
    let rsa=e.norma.familia==Familia::RsaRebap;
    if rsa{
        for(i,l)in e.lajes.iter().enumerate(){let max=(1.5*l.h).min(0.35);
            for (dir,(_,s)) in [("X",l.esp.0),("Y",l.esp.1)]{
                c.push(check("EST-105-1","PT-REBAP","105.1",format!("L{}/{}",i+1,dir),s,None,Some(max),"m","Armadura inferior: espaçamento <= min(1,5h; 0,35). Não verifica 105.2 nem armadura superior."));
            }
        }
        for(i,x)in e.pilares.iter().enumerate(){
            let req:f64=match e.ambiente{1=>0.02,2=>0.03,3=>0.04,_=>0.04};
            // One conservative check for non-laminar B25 with ordinary steel. Environment mapping remains provisional.
            c.push(check("EST-78-2","PT-REBAP","78.2",format!("P{}",i+1),e.recobrimento,Some(req.max(x.barras.1 as f64/1000.)),None,"m","B25, armaduras ordinárias; classe de agressividade presumida e sem confirmação de tolerâncias."));
        }
        c.push(pending("EST-RSA-9","PT-RSA","9","estrutura","Verificar S_d <= R_d para todos estados, combinações e elementos. Solver legado e modelo espacial parcial não demonstram satisfação global."));
    }else{
        c.push(pending("EST-EC-NA","EN-EC","EN 1990/1991/1992","estrutura","Família internacional preservada; Anexo Nacional/condições locais não confirmados. Não misturar verificações REBAP."));
    }
    c.push(pending("EST-MZ-APLIC","PT-RSA","âmbito","estrutura","RSA/REBAP de origem portuguesa; utilização local documentada, sem adopção legal geral confirmada. A família deve ser aceite para o projecto."));
    let soil=if p.estrutura.sigma_adm_kpa.is_some(){"Tensão admissível fornecida, sem prova de sondagem."}else{"Tensão admissível presumida."};
    c.push(pending("EST-SOLO","MZ-REGEU","48","estrutura",soil));
    c.push(pending("EST-ACCOES","PT-RSA","acções","estrutura","Confirmar vento, ciclones, sismo, cheias, exposição, uso e cargas locais; não importar mapas de Portugal."));
}
fn electrica(q:&[Vec<Circuito>],c:&mut Vec<Check>){
    for (k,f) in q.iter().enumerate(){for x in f{
        let name=format!("N{k}/{}",x.id);
        if x.ib.is_finite()&&x.iz.is_finite()&&x.ib>=0.&&x.iz>0.&&x.disj>0{
            c.push(check("ELEC-COORD-TEC","PT-RTIEBT","critério técnico Ib <= In <= Iz",name,x.disj as f64,Some(x.ib),Some(x.iz),"A","Correntes do perfil legado, factores de instalação a confirmar; não comprova norma nacional."));
        }else{c.push(pending("ELEC-COORD-TEC","PT-RTIEBT","critério técnico",name,"Dimensionamento ou capacidade do condutor incompleta."));}
    }}
    c.extend([
        pending("ELEC-LIC","MZ-D60-2021","âmbito e licenciamento","instalacao","Categoria, projecto, inspecção e licenças a determinar pela entidade competente."),
        pending("ELEC-RESP","MZ-D51-2013","competências","instalacao","Responsável habilitado para classe/potência da instalação; sem autenticação automática."),
        pending("ELEC-EDM","MZ-DM184-2014","interface de rede","instalacao","Obter dados reais: tensão, fases, esquema de ligação à terra, impedância, Icc, protecção e requisitos EDM."),
        pending("ELEC-BT","MZ-D67-2011","âmbito","instalacao","Rede de distribuição BT não é instalação interior; não usar como substituto de regras prediais."),
        pending("ELEC-SIMB","MZ-NM39","edição a confirmar","desenhos","Símbolos do motor são gráficos de estudo, não biblioteca NM verificada.")
    ]);
}
pub(crate) fn exportar(p:&Projecto,e:&Estrutura,q:&[Vec<Circuito>],dir:&Path)->R<()>{
    let mut c=Vec::new();arquitectura(p,&mut c);estrutura(p,e,&mut c);electrica(q,&mut c);
    for (id,source,article,detail) in [
        ("HID-PRESSAO","MZ-D15-2004","13,20,23","Obter pressão mínima/máxima real e caudais de cálculo; usar engenharia agua-mz. A memória predial legado é estimativa."),
        ("HID-DRENAGEM","MZ-D15-2004","90,110,154–155","Separar pluviais e domésticas, verificar ramais; usar normas-mz saneamento para dados explícitos."),
        ("HID-DOC","MZ-D15-2004","248–251,256","Memória, cálculos, plantas/cortes, estimativa, escala e carimbo, assinatura/declaração; verificar peça por peça."),
        ("HID-PUBLICA","MZ-D98-2024","âmbito","Redes públicas: critérios preliminares D98/2024 em contexto_mz; cópia secundária a confirmar; não aplicar tabelas revogadas."),
        ("INCENDIO","MZ-D23-2024","âmbito","Usar normas-mz incendio para dados exteriores e de sinalização explícitos. Classificação, evacuação, compartimentação, instalações técnicas e parecer ainda exigem projecto específico."),
        ("ACESSIBILIDADE","MZ-L10-2024","âmbito","Lei 10/2024 e Decreto 20/2026; aplicar critérios D53/2008 com confirmação de compatibilidade e âmbito. Usar contexto_mz para medidas explícitas."),
        ("URBANISMO","MZ-TERRITORIO","plano local","DUAT, cadastro, alinhamento, licença, uso do solo, índices e recuos municipais confirmados por autoridade."),
        ("RISCOS","MZ-DM122-2021","âmbito escolar","Verificar riscos locais de ciclones, inundações e sismos; directrizes escolares só quando aplicáveis."),
        ("ORD-RESP","MZ-ORD08-2023","3–4","Validação e assinatura por engenheiro credenciado para cada acto. Software não substitui responsável."),
        ("NM-PROJ","MZ-NM352-353","edição a confirmar","Fases, peças e actividades técnicas; obter texto integral oficial."),
        ("NM-MAN","MZ-NM231","edição a confirmar","Manual de operação, uso e manutenção; pendente."),
        ("NM-SIMB","MZ-NM66-67","edição a confirmar","Símbolos de incêndio e segurança; não reproduzir tabelas protegidas sem licença.")
    ]{c.push(pending(id,source,article,"projecto",detail));}
    for (field,v) in [("proprietario",&p.identificacao.dono),("local",&p.identificacao.local),("projectista",&p.identificacao.projectista),("calculista",&p.identificacao.calculista),("tecnico",&p.identificacao.tecnico)]{
        if v.trim().is_empty(){c.push(pending("DOC-CAMPO","MZ-D15-2004","250(3)",field,"Campo de identificação não preenchido."));}
    }
    seguranca::checklist_electrica(&mut c);
    contexto::integrar(p,e,&mut c)?;
    for x in &mut c { if x.id.contains("PROXY") { x.status=if x.status=="criterio_satisfeito"{"estimativa_dentro_criterio"}else{"estimativa_fora_criterio"}; } }
    let mut csv="regra;fonte;artigo;objecto;estado;valor;min;max;unidade;observacao\n".to_string();
    let esc=|s:&str|format!("\"{}\"",s.replace('"',"\"\"").replace(['\r','\n']," "));
    let num=|v:Option<f64>|v.map(|x|format!("{x:.8}")).unwrap_or_default();
    for x in &c{csv.push_str(&[esc(x.id),esc(x.source),esc(x.article),esc(&x.object),esc(x.status),num(x.observed),num(x.minimum),num(x.maximum),esc(x.unit),esc(&x.detail)].join(";"));csv.push('\n');}
    fs::write(dir.join("Normas_MZ.csv"),csv)?;
    fs::write(dir.join("Normas_MZ.json"),serde_json::to_vec_pretty(&report(c))?)?;
    fs::write(dir.join("Catalogo_normativo_MZ.json"),CATALOG)?;Ok(())
}
pub(crate) fn agua_resultado(r:&Value)->R<Value>{
    let mut c=Vec::new();
    for n in r["nodes"].as_array().ok_or("Resultado sem nós")?{
        let demand=n["demand_m3_s"].as_f64().ok_or("Caudal ausente")?;
        if demand>0.{
            let p=n["pressure_kpa"].as_f64().ok_or("Pressão ausente")?;
            let id=n["id"].as_str().ok_or("ID ausente")?;
            c.push(check("HID-13-OBR","MZ-D15-2004","13(2)",id,p,Some(50.),Some(600.),"kPa","Nó consumidor com caudal imposto; cenário calculado."));
            let mut rec=check("HID-13-REC","MZ-D15-2004","13(2)",id,p,Some(150.),Some(300.),"kPa","Faixa recomendada de conforto e durabilidade, não obrigatória.");
            if rec.status=="fora_do_criterio"{rec.status="fora_da_recomendacao";}c.push(rec);
        }
    }
    for p in r["pipes"].as_array().ok_or("Resultado sem tubagens")?{
        let q=p["flow_m3_s"].as_f64().ok_or("Caudal ausente")?;
        if q>0.{c.push(check("HID-23-V","MZ-D15-2004","23(1)b",p["id"].as_str().ok_or("ID ausente")?,p["velocity_m_s"].as_f64().ok_or("Velocidade ausente")?,Some(0.5),Some(2.),"m/s","Caudal de cálculo imposto; apenas rede predial ramificada."));}
    }
    c.push(pending("HID-20","MZ-D15-2004","20","rede","Entidade gestora deve fornecer pressões mínima e máxima; um cenário não verifica extremos, caudais simultâneos ou dispositivos específicos."));
    Ok(report(c))
}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Drainage{separated_before_connection:Option<bool>,pipes:Vec<DrainPipe>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct DrainPipe{id:String,kind:String,nominal_mm:f64,horizontal_length_m:f64,invert_drop_m:f64}
fn drainage(m:&Drainage)->R<Value>{
    if m.pipes.is_empty()||m.pipes.len()>2000{return Err("Número de ramais inválido".into());}
    let mut c=Vec::new();
    match m.separated_before_connection{Some(v)=>c.push(check("SAN-90","MZ-D15-2004","90(1)","rede",if v{1.}else{0.},Some(1.),Some(1.),"boolean","Separação declarada pelo utilizador, não verificada pelo motor.")),None=>c.push(pending("SAN-90","MZ-D15-2004","90(1)","rede","Separação não declarada."))}
    let mut ids=std::collections::BTreeSet::new();
    for p in &m.pipes{
        if p.id.is_empty()||!ids.insert(&p.id)||!p.nominal_mm.is_finite()||p.nominal_mm<=0.||!p.horizontal_length_m.is_finite()||p.horizontal_length_m<=0.||!p.invert_drop_m.is_finite(){return Err("Ramais inválidos".into());}
        let s=1000.*p.invert_drop_m/p.horizontal_length_m;
        match p.kind.as_str(){
            "descarga_domestica"=>c.push(check("SAN-110-D","MZ-D15-2004","110(1)b",&p.id,s,Some(10.),Some(40.),"mm/m","Ramal de descarga doméstica.")),
            "descarga_pluvial"=>c.push(check("SAN-110-P","MZ-D15-2004","110(5)b",&p.id,s,Some(10.),None,"mm/m","Ramal de descarga pluvial.")),
            "ligacao_domestica"|"ligacao_pluvial"=>{
                c.push(check("SAN-154","MZ-D15-2004","154(a)",&p.id,s,Some(10.),None,"mm/m","Ramal de ligação à rede pública; 20–40 mm/m aconselhável."));
                c.push(check("SAN-155","MZ-D15-2004","155",&p.id,p.nominal_mm,Some(125.),None,"mm","DN nominal, não diâmetro interior."));
            },_=>return Err("Tipo de ramal não suportado; distinguir descarga de ligação".into())
        }
    }
    c.push(pending("SAN-CAP","MZ-D15-2004","110,154","rede","Dimensionamento por caudal e secção de escoamento, fechos hídricos, ventilação, câmaras e materiais ainda não verificados."));
    Ok(report(c))
}
pub(crate) fn cli(a:&[String])->R<()>{
    match a{
        [cmd] if cmd=="catalogo"=>{println!("{CATALOG}");Ok(())},
        [cmd,input,output] if cmd=="saneamento"=>{let m:Drainage=serde_json::from_slice(&fs::read(input)?)?;let v=drainage(&m)?;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(output)?;serde_json::to_writer_pretty(&mut f,&v)?;Ok(())},
        [cmd,input,output] if cmd=="contexto"=>{let m:Contexto=serde_json::from_slice(&fs::read(input)?)?;let v=contexto::avaliar(&m)?;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(output)?;serde_json::to_writer_pretty(&mut f,&v)?;Ok(())},
        [cmd,input,output] if cmd=="incendio"=>{let m=serde_json::from_slice(&fs::read(input)?)?;let v=seguranca::incendio(&m)?;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(output)?;serde_json::to_writer_pretty(&mut f,&v)?;Ok(())},
        _=>Err("uso: planta normas-mz catalogo | planta normas-mz saneamento MODELO.json RESULTADO.json | planta normas-mz incendio|contexto MODELO.json RESULTADO.json".into())
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn limites_inclusivos(){for v in [50.,600.]{assert_eq!(check("x","s","13","a",v,Some(50.),Some(600.),"kPa","").status,"criterio_satisfeito");}assert_eq!(check("x","s","13","a",49.,Some(50.),Some(600.),"kPa","").status,"fora_do_criterio");}
    #[test]fn regra_recomendada_nao_obrigatoria(){let v=json!({"nodes":[{"id":"a","demand_m3_s":0.001,"pressure_kpa":100.}],"pipes":[{"id":"p","flow_m3_s":0.001,"velocity_m_s":1.}]});let r=agua_resultado(&v).unwrap();assert_eq!(r["counts"]["fora_do_criterio"],0);assert!(r["checks"].as_array().unwrap().iter().any(|x|x["status"]=="fora_da_recomendacao"));}
    #[test]fn pressao_excessiva(){let r=agua_resultado(&json!({"nodes":[{"id":"a","demand_m3_s":0.001,"pressure_kpa":601.}],"pipes":[]})).unwrap();assert_eq!(r["counts"]["fora_do_criterio"],1);}
    #[test]fn ligacao_dn125(){let m:Drainage=serde_json::from_value(json!({"separated_before_connection":true,"pipes":[{"id":"R1","kind":"ligacao_domestica","nominal_mm":110,"horizontal_length_m":10,"invert_drop_m":0.2}]})).unwrap();let r=drainage(&m).unwrap();assert_eq!(r["counts"]["fora_do_criterio"],1);assert_eq!(r["aprovacao_legal"],false);}
    #[test]fn descarga_distinta(){let m:Drainage=serde_json::from_value(json!({"separated_before_connection":true,"pipes":[{"id":"D1","kind":"descarga_domestica","nominal_mm":50,"horizontal_length_m":2,"invert_drop_m":0.08}]})).unwrap();assert_eq!(drainage(&m).unwrap()["counts"]["fora_do_criterio"],0);}
    #[test]fn catalogo_ids(){let v:Value=serde_json::from_str(CATALOG).unwrap();let mut s=std::collections::BTreeSet::new();for x in v["sources"].as_array().unwrap(){assert!(s.insert(x["id"].as_str().unwrap()));assert!(x["url"].as_str().unwrap().starts_with("https://"));}assert!(s.contains("MZ-D98-2024"));assert!(s.contains("MZ-D15-2004"));}
}
