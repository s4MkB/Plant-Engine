//! Contrato de conversão nativa: todo o código PLANTA é Rust.
//! Não reimplementa nem simula serializadores proprietários.
//! Os conversores oficiais são externos e opcionais; a sua execução é explícita.
use crate::{Projecto,estrutura::Estrutura,ifc};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},process::Command};
type R<T>=Result<T,Box<dyn std::error::Error>>;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub(crate) enum Alvo{Archicad,Revit,RevitArq,Cypecad,Autocad}
impl Alvo{
    fn parse(s:&str)->R<Self>{
        Ok(match s{"archicad"=>Self::Archicad,"revit"=>Self::Revit,"revit-arq"=>Self::RevitArq,"cypecad"=>Self::Cypecad,"autocad"=>Self::Autocad,_=>return Err("Alvo: archicad | revit | revit-arq | cypecad | autocad".into())})
    }
    pub(crate) fn ficheiro(self)->&'static str{
        match self{Self::Archicad=>"Projecto.pln",Self::Revit|Self::RevitArq=>"Projecto.rvt",Self::Cypecad=>"Obra.cyp",Self::Autocad=>"Planta.dwg"}
    }
    fn estrutural(self)->bool{matches!(self,Self::Revit|Self::Cypecad)}
    fn instrucoes(self)->&'static str{
        match self{
            Self::Archicad=>"Abrir modelo IFC2x3 no Archicad da versão seleccionada, configurar tradutor, conferir elementos, guardar como PLN.",
            Self::Revit|Self::RevitArq=>"Abrir (não apenas vincular) IFC no Revit da versão seleccionada, conferir categorias/famílias, reconstruir elementos analíticos que faltarem e guardar RVT.",
            Self::Cypecad=>"Criar obra na versão seleccionada por Introdução automática IFC; importar pisos/pilares/lajes admitidos, completar vigas, cargas, apoios e cálculo, guardar e comprimir a obra completa em CYP. Não renomear IFC para C3E/CYP.",
            Self::Autocad=>"Abrir DXF 2000 em milímetros, conferir layers e dimensões, guardar como DWG na versão de destino."
        }
    }
}
pub(crate) fn versao_valida(a:Alvo,v:&str)->bool{
    if v.is_empty()||v.len()>16||!v.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'.'||c==b'-'){return false;}
    match a{Alvo::Archicad=>v.parse::<u16>().is_ok_and(|x|(17..=99).contains(&x)),Alvo::Revit|Alvo::RevitArq|Alvo::Autocad=>v.parse::<u16>().is_ok_and(|x|(2000..=2100).contains(&x)),Alvo::Cypecad=>v.split('.').next().and_then(|x|x.parse::<u16>().ok()).is_some_and(|x|(2000..=2100).contains(&x))}
}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Trabalho{schema:String,alvo:Alvo,versao_destino:String,entrada:String,saida_esperada:String,estado:String,instrucoes:String}
impl Trabalho{
    fn novo(a:Alvo,v:&str)->R<Self>{
        if !versao_valida(a,v){return Err("Versão de destino inválida".into());}
        let entrada=if a==Alvo::Autocad{"entrada/CAD/ARQ_N00_DXF_2000.dxf"}else{"entrada/Modelo.ifc"};
        Ok(Self{schema:"planta.native-job/1".into(),alvo:a,versao_destino:v.into(),entrada:entrada.into(),saida_esperada:format!("saida/{}",a.ficheiro()),estado:"aguarda_conversor_oficial".into(),instrucoes:a.instrucoes().into()})
    }
    fn ler(dir:&Path)->R<Self>{
        let t:Self=serde_json::from_slice(&fs::read(dir.join("job.json"))?)?;
        let n=Self::novo(t.alvo,&t.versao_destino)?;
        if t.schema!=n.schema||t.entrada!=n.entrada||t.saida_esperada!=n.saida_esperada{return Err("Manifesto incompatível".into());}
        Ok(t)
    }
}
fn copiar(origem:&Path,dest:&Path)->R<()>{
    if !fs::metadata(origem)?.is_file(){return Err("Entrada não é ficheiro regular".into());}
    fs::copy(origem,dest)?;Ok(())
}
pub(crate) fn preparar(origem:&Path,alvo:Alvo,v:&str,dir:&Path)->R<()>{
    let t=Trabalho::novo(alvo,v)?;
    // Pasta exclusiva: nunca substituir entregas ou trabalhos anteriores.
    let f=if alvo.estrutural(){"Estrutura_IFC2X3.ifc"}else{"Modelo_IFC2X3.ifc"};
    if alvo!=Alvo::Autocad&&!origem.join(f).is_file(){return Err(format!("Falta {f}; gerar a entrega v0.3 primeiro").into());}
    fs::create_dir(dir)?;
    fs::create_dir(dir.join("entrada"))?;
    fs::create_dir(dir.join("saida"))?;
    if alvo!=Alvo::Autocad{
        copiar(&origem.join(f),&dir.join("entrada/Modelo.ifc"))?;
        let f4=if alvo.estrutural(){"Estrutura_IFC4.ifc"}else{"Modelo_IFC4.ifc"};
        copiar(&origem.join(f4),&dir.join("entrada/Modelo_IFC4.ifc"))?;
    }
    let dc=dir.join("entrada/CAD");fs::create_dir(&dc)?;
    for item in fs::read_dir(origem.join("CAD"))?{
        let item=item?;let nome=item.file_name();let nome=nome.to_string_lossy();
        if nome.ends_with("_DXF_2000.dxf")&&(if alvo.estrutural(){nome.starts_with("EST_")||nome.starts_with("FUND_")}else{nome.starts_with("ARQ_")}){
            copiar(&item.path(),&dc.join(item.file_name()))?;
        }
    }
    if alvo.estrutural(){
        for f in ["Estrutura_dados.json","Quantidades.csv","Mapa de armaduras.csv"]{
            copiar(&origem.join(f),&dir.join("entrada").join(f))?;
        }
    }
    if !dir.join(&t.entrada).is_file(){return Err("Entrada de conversão não foi produzida".into());}
    fs::write(dir.join("job.json"),serde_json::to_vec_pretty(&t)?)?;
    fs::write(dir.join("LEIA.txt"),format!("PLANTA Engine | destino {:?} {}\n{}\n\nSaída esperada: {}\nNão existe ficheiro nativo nesta fase. A saída deve ser criada no software oficial.\n",alvo,v,t.instrucoes,t.saida_esperada))?;
    Ok(())
}
fn registar(dir:&Path,t:&Trabalho)->R<()>{
    let f=dir.join(&t.saida_esperada);let meta=fs::symlink_metadata(&f)?;
    if !meta.is_file()||meta.len()==0{return Err("Saída nativa ausente, vazia ou não regular".into());}
    // Apenas existência; não afirma validar formato proprietário, versão ou editabilidade.
    let r=json!({"schema":"planta.native-receipt/1","alvo":t.alvo,"versao_solicitada":t.versao_destino,"ficheiro":t.saida_esperada,"bytes":meta.len(),"estado":"ficheiro_externo_recebido_nao_validado","validacao":"Reabrir no software e conferir versão, elementos e dimensões."});
    fs::write(dir.join("recibo.json"),serde_json::to_vec_pretty(&r)?)?;Ok(())
}
pub(crate) fn cli(args:&[String])->R<()>{
    match args{
        [cmd,origem,alvo,versao,dir] if cmd=="preparar"=>{
            preparar(Path::new(origem),Alvo::parse(alvo)?,versao,Path::new(dir))?;
            println!("Trabalho preparado; requer conversor oficial.");Ok(())
        },
        [cmd,dir] if cmd=="registar"=>{
            let d=Path::new(dir);let t=Trabalho::ler(d)?;registar(d,&t)?;
            println!("Ficheiro externo registado, ainda não validado no software.");Ok(())
        },
        [cmd,dir,exe] if cmd=="executar"=>{
            let d=PathBuf::from(dir).canonicalize()?;let t=Trabalho::ler(&d)?;
            if d.join(&t.saida_esperada).exists(){return Err("A saída já existe; utilizar um trabalho novo".into());}
            // Só executar um adaptador explicitamente escolhido pelo operador.
            let exe=PathBuf::from(exe).canonicalize()?;
            let status=Command::new(exe).arg("--job").arg(d.join("job.json")).current_dir(&d).status()?;
            if !status.success(){return Err(format!("Conversor externo terminou com {status}").into());}
            registar(&d,&t)
        },
        _=>Err("uso: planta nativo preparar ENTREGA ALVO VERSAO PASTA | planta nativo registar PASTA | planta nativo executar PASTA ADAPTADOR".into())
    }
}
pub(crate) fn exportar_estrutura(p:&Projecto,e:&Estrutura,pasta:&Path)->R<()>{
    for (schema,nome) in [(ifc::Esquema::Ifc2x3,"Estrutura_IFC2X3.ifc"),(ifc::Esquema::Ifc4,"Estrutura_IFC4.ifc")]{
        let s=ifc::exportar_estrutura(p,e,schema);ifc::validar_step(&s,schema)?;
        fs::write(pasta.join(nome),s)?;
    }
    let pilares:Vec<Value>=e.pilares.iter().enumerate().map(|(i,c)|json!({"id":format!("P{}",i+1),"xy_m":[c.x,c.y],"altura_m":c.altura,"secao_m":[c.lado,c.lado],"N_serv_kN":c.n_serv,"Nsd_kN":c.nsd,"Msd_kNm":c.msd,"barras":c.barras,"sapata_m":c.sapata,"altura_sapata_m":c.hs,"fundacao_conjunta_indice":c.conj})).collect();
    let vigas:Vec<Value>=e.vigas.iter().enumerate().map(|(i,b)|json!({"id":format!("V{}",i+1),"nivel":b.nivel,"pilar_inicio":format!("P{}",b.a+1),"pilar_fim":format!("P{}",b.b+1),"vao_m":b.vao,"largura_m":b.w,"altura_m":b.h,"Msd_kNm":b.msd,"Vsd_kN":b.vsd,"armadura_inferior":b.inf,"armadura_superior":b.sup})).collect();
    let lajes:Vec<Value>=e.lajes.iter().enumerate().map(|(i,l)|json!({"id":format!("L{}",i+1),"nivel":l.nivel,"limites_m":[l.x0,l.y0,l.x1,l.y1],"espessura_m":l.h,"g_kN_m2":l.g,"q_kN_m2":l.q,"qsd_kN_m2":l.qsd,"armadura":l.esp})).collect();
    let conjuntas:Vec<Value>=e.conjuntas.iter().enumerate().map(|(i,c)|json!({"id":format!("SC{}",i+1),"pilares":c.pilares.iter().map(|i|format!("P{}",i+1)).collect::<Vec<_>>(),"limites_m":[c.x0,c.y0,c.x1,c.y1],"altura_m":c.h})).collect();
    let fund:Vec<Value>=e.fund.iter().enumerate().map(|(i,v)|json!({"id":format!("VF{}",i+1),"pilar_inicio":format!("P{}",v.a+1),"pilar_fim":format!("P{}",v.b+1),"vao_m":v.vao,"altura_m":v.h,"armadura_numero":v.n,"armadura_diametro_mm":v.fi})).collect();
    let data=json!({"schema":"planta.structure-data/1","projecto":p.nome,"id_bim":p.id_bim,"unidades":{"comprimento":"m","forca":"kN","momento":"kNm"},"estado":"predimensionamento_nao_certificado","norma":e.norma.nome,"betao":e.norma.betao,"aco":e.norma.aco,"tensao_solo_kPa":e.solo,"sobrecarga_kN_m2":e.sobrecarga,"niveis":e.niveis,"alturas_niveis_m":e.h_niveis,"pilares":pilares,"vigas":vigas,"lajes":lajes,"sapatas_conjuntas":conjuntas,"vigas_fundacao":fund,"alertas":e.alertas,"nota":"Dados físicos e resultados preliminares; não é modelo analítico FEM, faltam condições de apoio, combinações completas, conectividade e validação independente."});
    fs::write(pasta.join("Estrutura_dados.json"),serde_json::to_vec_pretty(&data)?)?;
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn alvos_e_versoes(){
        let a=Trabalho::novo(Alvo::Archicad,"20").unwrap();assert_eq!(a.saida_esperada,"saida/Projecto.pln");
        assert_eq!(Trabalho::novo(Alvo::Revit,"2024").unwrap().saida_esperada,"saida/Projecto.rvt");
        assert_eq!(Trabalho::novo(Alvo::Cypecad,"2024.f").unwrap().saida_esperada,"saida/Obra.cyp");
        assert!(Trabalho::novo(Alvo::Archicad,"../../28").is_err());
        assert!(Trabalho::novo(Alvo::Revit,"28").is_err());
    }
    #[test]fn nao_gera_nativo_falso(){
        let d=std::env::temp_dir().join(format!("planta-native-missing-{}",std::process::id()));
        assert!(preparar(&d,Alvo::Archicad,"20",&d.join("job")).is_err());
        assert!(!d.join("job/saida/Projecto.pln").exists());
    }
}
