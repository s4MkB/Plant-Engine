//! Interoperabilidade 2D em Rust: DXF R12, R2000, R2013 e R2018.
//! Entidades LINE e TEXT, layers ASCII, coordenadas reais em milímetros, sem proxies.
//! O desenho é um underlay geométrico; IFC é o formato BIM semântico.
use crate::{Projecto,topologia,estrutura::Estrutura};
use dxf::{Drawing,Point};
use dxf::enums::{AcadVersion,DrawingUnits,Units};
use dxf::entities::{Entity,EntityType,Line,Text};
use dxf::tables::Layer;
use serde_json::json;
use std::path::Path;
type R<T>=Result<T,Box<dyn std::error::Error>>;
const VERSOES:[(&str,AcadVersion);4]=[("R12",AcadVersion::R12),("2000",AcadVersion::R2000),("2013",AcadVersion::R2013),("2018",AcadVersion::R2018)];
const LAYERS:[&str;12]=["A-WALL","A-DOOR","A-WIND","A-ROOM","A-SITE","A-OPEN","S-COLS","S-BEAM","S-SLAB","S-FOOT","A-NOTE","S-AXIS"];
fn pt(p:[f64;2])->Point{Point::new(p[0]*1000.,p[1]*1000.,0.)}
fn linha(d:&mut Drawing,layer:&str,a:[f64;2],b:[f64;2]){
    if a==b{return;}
    let mut e=Entity::new(EntityType::Line(Line{p1:pt(a),p2:pt(b),..Default::default()}));
    e.common.layer=layer.into();d.add_entity(e);
}
fn caixa(d:&mut Drawing,layer:&str,x0:f64,y0:f64,x1:f64,y1:f64){
    let p=[[x0,y0],[x1,y0],[x1,y1],[x0,y1]];
    for i in 0..4{linha(d,layer,p[i],p[(i+1)%4]);}
}
fn ascii(s:&str)->String{
    s.chars().map(|c|match c{
        'á'|'à'|'â'|'ã'|'ä'=>'a','Á'|'À'|'Â'|'Ã'|'Ä'=>'A','é'|'ê'|'è'|'ë'=>'e','É'|'Ê'|'È'|'Ë'=>'E',
        'í'|'ì'|'î'|'ï'=>'i','Í'|'Ì'|'Î'|'Ï'=>'I','ó'|'ô'|'õ'|'ò'|'ö'=>'o','Ó'|'Ô'|'Õ'|'Ò'|'Ö'=>'O',
        'ú'|'ù'|'û'|'ü'=>'u','Ú'|'Ù'|'Û'|'Ü'=>'U','ç'=>'c','Ç'=>'C',
        c if c.is_ascii_graphic()||c==' '=>c,_=>' ',
    }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}
fn texto(d:&mut Drawing,layer:&str,p:[f64;2],t:&str,h:f64){
    let value=ascii(t);if value.is_empty(){return;}
    let mut e=Entity::new(EntityType::Text(Text{location:pt(p),text_height:h*1000.,value,..Default::default()}));
    e.common.layer=layer.into();d.add_entity(e);
}
fn base(version:AcadVersion)->Drawing{
    let mut d=Drawing::new();d.header.version=version;
    d.header.drawing_units=DrawingUnits::Metric;
    d.header.default_drawing_units=Units::Millimeters;
    d.header.drawing_code_page="ANSI_1252".into();
    for name in LAYERS{let mut l=Layer::default();l.name=name.into();d.add_layer(l);}
    d
}
fn arquitectura(p:&Projecto,version:AcadVersion)->R<Drawing>{
    let mut d=base(version);
    for w in topologia::piso(p)?.segmentos {
        let a=w.inicio;let b=w.fim;
        if w.classificacao=="limite_aberto"{linha(&mut d,"A-OPEN",a,b);continue;}
        let l=w.comprimento_m;
        if l<=0. {continue;}
        let u=[(b[0]-a[0])/l,(b[1]-a[1])/l];let n=[-u[1]*0.075,u[0]*0.075];
        let at=|t:f64,side:f64|[a[0]+u[0]*t+side*n[0],a[1]+u[1]*t+side*n[1]];
        let face=|d:&mut Drawing,lo:f64,hi:f64|{
            if hi>lo {for s in [-1.,1.]{linha(d,"A-WALL",at(lo,s),at(hi,s));}}
        };
        let mut end=0.;
        for v in &w.aberturas{
            let lo=v.de.clamp(0.,l);let hi=v.ate.clamp(lo,l);
            if lo>end {face(&mut d,end,lo);}
            let layer=if v.tipo=="porta"{"A-DOOR"}else{"A-WIND"};
            linha(&mut d,layer,at(lo,0.),at(hi,0.));
            linha(&mut d,layer,at(lo,-1.),at(lo,1.));
            linha(&mut d,layer,at(hi,-1.),at(hi,1.));
            end=end.max(hi);
        }
        face(&mut d,end,l);
    }
    for r in &p.divisoes{
        texto(&mut d,"A-ROOM",[r.x+0.2,r.y+r.p/2.],&r.nome,0.16);
        texto(&mut d,"A-NOTE",[r.x+0.2,r.y+r.p/2.-0.25],&format!("{:.2} m2",(r.l-0.15)*(r.p-0.15)),0.12);
    }
    // Mesmo referencial local que o IFC, sem aplicar espelho ou rotação.
    caixa(&mut d,"A-SITE",-p.casa.x,-p.casa.y,p.terreno.largura-p.casa.x,p.terreno.profundidade-p.casa.y);
    Ok(d)
}
fn estrutura(e:&Estrutura,k:usize,version:AcadVersion,fundacao:bool)->Drawing{
    let mut d=base(version);
    for (i,c) in e.pilares.iter().enumerate(){
        let a=if fundacao{if c.conj.is_some(){continue;}c.sapata/2.}else{
            if k>0 && c.altura<=crate::escada::PISO*k as f64{continue;}c.lado/2.};
        caixa(&mut d,if fundacao{"S-FOOT"}else{"S-COLS"},c.x-a,c.y-a,c.x+a,c.y+a);
        texto(&mut d,"A-NOTE",[c.x+a,c.y+a],&format!("{}{}",if fundacao{"S"}else{"P"},i+1),0.13);
    }
    if fundacao{
        for c in &e.conjuntas{caixa(&mut d,"S-FOOT",c.x0,c.y0,c.x1,c.y1);}
        for v in &e.fund{
            let a=&e.pilares[v.a];let b=&e.pilares[v.b];linha(&mut d,"S-BEAM",[a.x,a.y],[b.x,b.y]);
        }
    }else{
        for v in e.vigas.iter().filter(|v|v.nivel==k){
            let a=&e.pilares[v.a];let b=&e.pilares[v.b];
            let t=v.w/2.;
            if (a.x-b.x).abs()<1e-6 {
                caixa(&mut d,"S-BEAM",a.x-t,a.y.min(b.y),a.x+t,a.y.max(b.y));
            }else{
                caixa(&mut d,"S-BEAM",a.x.min(b.x),a.y-t,a.x.max(b.x),a.y+t);
            }
            linha(&mut d,"S-AXIS",[a.x,a.y],[b.x,b.y]);
        }
        for l in e.lajes.iter().filter(|l|l.nivel==k){caixa(&mut d,"S-SLAB",l.x0,l.y0,l.x1,l.y1);}
    }
    d
}
fn gravar(d:&Drawing,path:&Path)->R<serde_json::Value>{
    d.save_file(path)?;
    let bytes=std::fs::read(path)?;
    if !bytes.is_ascii(){return Err(format!("DXF fora de ASCII: {}",path.display()).into());}
    let lido=Drawing::load_file(path)?;
    if lido.header.version!=d.header.version||lido.entities().count()!=d.entities().count(){return Err(format!("DXF round-trip falhou: {}",path.display()).into());}
    if d.header.version>=AcadVersion::R2000&&lido.header.default_drawing_units!=Units::Millimeters{return Err("DXF: INSUNITS não preservado".into());}
    // Conferência de entidades e geometria, incluindo escala; comparação tolerante ao arredondamento.
    for (a,b) in d.entities().zip(lido.entities()){
        if a.common.layer!=b.common.layer{return Err("DXF: layer não preservado".into());}
        match (&a.specific,&b.specific){
            (EntityType::Line(x),EntityType::Line(y))=>{
                for (a,b) in [(x.p1.x,y.p1.x),(x.p1.y,y.p1.y),(x.p2.x,y.p2.x),(x.p2.y,y.p2.y)]{
                    if !a.is_finite()||!b.is_finite()||(a-b).abs()>0.001{return Err("DXF: coordenada/escala não preservada".into());}
                }
            },
            (EntityType::Text(x),EntityType::Text(y)) if x.value==y.value=>{},
            _=>return Err("DXF: tipo/texto não preservado".into()),
        }
    }
    Ok(json!({"ficheiro":path.file_name().unwrap_or_default().to_string_lossy(),"acadver":d.header.version.to_string(),"entidades":d.entities().count(),"bytes":bytes.len(),"unidade_geometrica":"mm","roundtrip_dxf_rs":true,"importacao_software_proprietario":"nao_testada"}))
}
pub(crate) fn exportar(p:&Projecto,e:&Estrutura,dir:&Path)->R<()>{
    std::fs::create_dir_all(dir)?;
    let mut files=Vec::new();
    for (nome,v) in VERSOES {
        for (k,f) in p.pisos_todos().iter().enumerate(){
            files.push(gravar(&arquitectura(f,v)?,&dir.join(format!("ARQ_N{k:02}_DXF_{nome}.dxf")))?);
            files.push(gravar(&estrutura(e,k,v,false),&dir.join(format!("EST_N{k:02}_DXF_{nome}.dxf")))?);
        }
        files.push(gravar(&estrutura(e,0,v,true),&dir.join(format!("FUND_DXF_{nome}.dxf")))?);
    }
    #[cfg(feature="dwg")]
    {
        let mut binarios=Vec::new();
        for f in &files {
            let code=f["acadver"].as_str().ok_or("DXF: falta versão")?;
            if code=="AC1009"{continue;}
            let nome=f["ficheiro"].as_str().ok_or("DXF: falta nome")?;
            let src=dir.join(nome);
            let dst=src.with_extension("dwg");
            binarios.push(crate::dwg::converter_planta(&src,&dst,code)?);
        }
        files.extend(binarios);
    }
    std::fs::write(dir.join("interoperabilidade.json"),serde_json::to_string_pretty(&json!({"versao":"0.3","referencial":"origem local da casa, X/Y iguais ao IFC; DXF mm, IFC m","nota_R12":"sem INSUNITS; definir 1 unidade=1 mm no importador","validacao":"releitura por dxf-rs; não certificação de importação comercial","ficheiros":files}))?)?;
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn ascii_legacy(){assert_eq!(ascii("Fundações\nRés-do-chão"),"Fundacoes Res-do-chao");}
    #[test] fn dxf_perfis_roundtrip(){
        let p:Projecto=serde_json::from_str(include_str!("../exemplos/t3.json")).unwrap();
        let dir=std::env::temp_dir().join(format!("planta-dxf-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        for (nome,v) in VERSOES{
            let d=arquitectura(&p,v).unwrap();assert!(d.entities().count()>10);
            let path=dir.join(format!("{nome}.dxf"));let r=gravar(&d,&path).unwrap();assert_eq!(r["roundtrip_dxf_rs"],true);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn mm_reais(){let p=pt([2.5,0.125]);assert_eq!(p.x,2500.);assert_eq!(p.y,125.);}
}
