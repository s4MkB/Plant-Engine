//! Experimental semantic record fragments, NOT complete proprietary projects.
//! PLN polygon wire layout: publicly documented by Open BIM Suite, fields.rs §7.
//! RVT typed fields: use upstream rvt-rs walker; never insert an unverified record into a project.
use super::{R,input,hash};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::BTreeSet,ffi::OsString,fs,io::Write,path::Path};
use rvt::{RevitFile,formats::{ClassEntry,FieldType},walker::{InstanceField,decode_instance,encode_instance,write_field_by_type}};
const MAX_POINTS:usize=20000;
fn f64at(b:&[u8],i:usize)->R<f64>{Ok(f64::from_le_bytes(b.get(i..i+8).ok_or("f64 truncado")?.try_into()?))}
fn u32at(b:&[u8],i:usize)->R<usize>{Ok(u32::from_le_bytes(b.get(i..i+4).ok_or("u32 truncado")?.try_into()?) as usize)}
fn pu(b:&mut Vec<u8>,n:usize)->R<()>{b.extend(u32::try_from(n)?.to_le_bytes());Ok(())}
fn pf(b:&mut Vec<u8>,n:f64){b.extend(n.to_le_bytes());}
type Pt=[f64;2];
fn valid_point(p:Pt)->bool{p.iter().all(|x|x.is_finite()&&x.abs()<=100000.)}
/// Straight-edged polygon wire fragment. First point slot unused, ring closure repeated.
fn polygon(rings:&[Vec<Pt>])->R<Vec<u8>>{
    if rings.is_empty()||rings.len()>256{return Err("Número de contornos inválido".into());}
    let mut n=0usize;let mut bbox=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];
    for r in rings{
        if r.len()<3||r.iter().any(|&p|!valid_point(p))||r.first()==r.last(){return Err("Contorno aberto de pelo menos três pontos distintos exigido".into());}
        if r.iter().zip(r.iter().cycle().skip(1)).any(|(a,b)|a==b){return Err("Aresta degenerada".into());}
        let a:f64=r.iter().zip(r.iter().cycle().skip(1)).map(|(a,b)|a[0]*b[1]-a[1]*b[0]).sum();
        if a.abs()<1e-10{return Err("Contorno sem área".into());}
        n=n.checked_add(r.len()+1).ok_or("Número de pontos inválido")?;
        if n>MAX_POINTS{return Err("Excesso de pontos".into());}
        for p in r{bbox[0]=bbox[0].min(p[0]);bbox[1]=bbox[1].min(p[1]);bbox[2]=bbox[2].max(p[0]);bbox[3]=bbox[3].max(p[1]);}
    }
    let mut out=Vec::new();for x in bbox{pf(&mut out,x);}
    pu(&mut out,n)?;pu(&mut out,0)?;pu(&mut out,rings.len())?;
    out.extend([0u8;16]);let mut ends=vec![0];
    for r in rings{for p in r.iter().chain(r.first()){pf(&mut out,p[0]);pf(&mut out,p[1]);}ends.push(ends.last().unwrap()+r.len()+1);}
    for e in ends{pu(&mut out,e)?;}Ok(out)
}
fn read_polygon(b:&[u8])->R<Vec<Vec<Pt>>>{
    let n=u32at(b,32)?;let arcs=u32at(b,36)?;let subs=u32at(b,40)?;
    if n>MAX_POINTS||subs==0||subs>256||arcs!=0{return Err("Polígono fora do perfil rectilíneo".into());}
    let end=44+(n+1)*16;
    if b.len()!=end+(subs+1)*4||u32at(b,end)?!=0||u32at(b,end+subs*4)?!=n{return Err("Comprimento/índices inválidos".into());}
    let mut rings=Vec::new();let mut prev=0;
    for i in 1..=subs{
        let k=u32at(b,end+i*4)?;
        if k>n||k<prev+4{return Err("Contorno inválido".into());}
        let mut pts=Vec::new();for j in prev+1..=k{pts.push([f64at(b,44+j*16)?,f64at(b,52+j*16)?]);}
        if pts.first()!=pts.last(){return Err("Contorno não fechado".into());}
        pts.pop();rings.push(pts);prev=k;
    }
    if polygon(&rings)?!=b{return Err("Polígono não canónico".into());}
    Ok(rings)
}
/// Zero-byte packing, observed mode 0x85; output is payload only.
pub(crate) fn mask(b:&[u8])->Vec<u8>{
    let mut o=Vec::new();
    for chunk in b.chunks(8){let at=o.len();o.push(0);for(i,&v)in chunk.iter().enumerate(){if v!=0{o[at]|=1<<i;o.push(v);}}}
    o
}
pub(crate) fn unmask(b:&[u8],n:usize)->R<Vec<u8>>{
    if n>1024*1024{return Err("Payload excessivo".into());}
    let mut o=Vec::with_capacity(n);let mut p=0;
    while o.len()<n{
        let m=*b.get(p).ok_or("Máscara truncada")?;p+=1;
        for i in 0..8{if o.len()==n{if m>>i!=0{return Err("Máscara final inválida".into());}break;}if m&(1<<i)!=0{o.push(*b.get(p).ok_or("Dados truncados")?);p+=1;}else{o.push(0);}}
    }
    if p!=b.len(){return Err("Dados excedentes".into());}Ok(o)
}
fn rect(a:Pt,b:Pt)->R<Vec<Pt>>{
    if !valid_point(a)||!valid_point(b)||a[0]>=b[0]||a[1]>=b[1]{return Err("Rectângulo inválido".into());}
    Ok(vec![a,[b[0],a[1]],b,[a[0],b[1]]])
}
fn wall(a:Pt,b:Pt,w:f64)->R<Vec<Pt>>{
    let d=[b[0]-a[0],b[1]-a[1]];let l=d[0].hypot(d[1]);
    if !valid_point(a)||!valid_point(b)||!w.is_finite()||w<=0.||l<=1e-8{return Err("Eixo/secção inválida".into());}
    let n=[-d[1]/l*w/2.,d[0]/l*w/2.];
    Ok(vec![[a[0]+n[0],a[1]+n[1]],[a[0]-n[0],a[1]-n[1]],[b[0]-n[0],b[1]-n[1]],[b[0]+n[0],b[1]+n[1]]])
}
#[derive(Deserialize)]struct Topo{unidade:String,pisos:Vec<Piso>}
#[derive(Deserialize)]struct Piso{nivel:usize,segmentos:Vec<Segmento>}
#[derive(Deserialize)]struct Segmento{id:String,inicio:Pt,fim:Pt,classificacao:String,aberturas:Vec<Value>,divisoes:Vec<String>}
#[derive(Deserialize)]struct Estrutura{schema:String,pilares:Vec<Pilar>,vigas:Vec<Viga>,lajes:Vec<Laje>}
#[derive(Deserialize)]struct Pilar{id:String,xy_m:Pt,secao_m:Pt,altura_m:f64}
#[derive(Deserialize)]struct Viga{id:String,nivel:usize,pilar_inicio:String,pilar_fim:String,largura_m:f64,altura_m:f64}
#[derive(Deserialize)]struct Laje{id:String,nivel:usize,limites_m:[f64;4],espessura_m:f64}
#[derive(Serialize)]struct Fragmento{id:String,classe:&'static str,nivel:Option<usize>,ficheiro:String,sha256:String,bytes:usize,packed_bytes:usize,propriedades:Value}
fn add(dir:&Path,out:&mut Vec<Fragmento>,id:String,classe:&'static str,nivel:Option<usize>,r:Vec<Pt>,prop:Value)->R<()>{
    if out.len()>=20000{return Err("Excesso de fragmentos".into());}
    let b=polygon(&[r.clone()])?;
    if read_polygon(&b)?!=vec![r]{return Err("Roundtrip geométrico falhou".into());}
    let packed=mask(&b);if unmask(&packed,b.len())?!=b{return Err("Roundtrip máscara falhou".into());}
    let name=format!("record-{:05}.polygon.bin",out.len()+1);
    fs::write(dir.join(&name),&b)?;fs::write(dir.join(format!("{name}.mask")),&packed)?;
    out.push(Fragmento{id,classe,nivel,ficheiro:name,sha256:hash(&b),bytes:b.len(),packed_bytes:packed.len(),propriedades:prop});Ok(())
}
fn fragments(entrega:&Path,dir:&Path)->R<Value>{
    let t:Topo=serde_json::from_slice(&input(&entrega.join("Topologia.json"))?)?;
    let s:Estrutura=serde_json::from_slice(&input(&entrega.join("Estrutura_dados.json"))?)?;
    if t.unidade!="m"||s.schema!="planta.structure-data/1"{return Err("Esquema/unidade de origem incompatível".into());}
    fs::create_dir(dir)?;let mut out=Vec::new();
    for f in t.pisos{for w in f.segmentos{if w.classificacao=="limite_aberto"{continue;}
        add(dir,&mut out,w.id,"wall",Some(f.nivel),wall(w.inicio,w.fim,0.15)?,json!({"espessura_m":0.15,"eixo":[w.inicio,w.fim],"vaos_nao_recortados":w.aberturas,"divisoes":w.divisoes}))?;
    }}
    for p in &s.pilares{
        let [x,y]=p.xy_m;let [a,b]=p.secao_m;
        add(dir,&mut out,p.id.clone(),"column",None,rect([x-a/2.,y-b/2.],[x+a/2.,y+b/2.])?,json!({"altura_total_m":p.altura_m,"secao_m":p.secao_m}))?;
    }
    for v in &s.vigas{
        let a=s.pilares.iter().find(|p|p.id==v.pilar_inicio).ok_or("Pilar inicial inexistente")?;
        let b=s.pilares.iter().find(|p|p.id==v.pilar_fim).ok_or("Pilar final inexistente")?;
        add(dir,&mut out,v.id.clone(),"beam",Some(v.nivel),wall(a.xy_m,b.xy_m,v.largura_m)?,json!({"altura_m":v.altura_m,"largura_m":v.largura_m,"pilares":[&a.id,&b.id]}))?;
    }
    for l in &s.lajes{let [a,b,c,d]=l.limites_m;
        add(dir,&mut out,l.id.clone(),"slab",Some(l.nivel),rect([a,b],[c,d])?,json!({"espessura_m":l.espessura_m}))?;
    }
    let ids:BTreeSet<_>=out.iter().map(|f|(f.classe,&f.id,f.nivel)).collect();if ids.len()!=out.len(){return Err("Identidades duplicadas".into());}
    let r=json!({"schema":"planta.native-fragments/1","unidade":"m","total":out.len(),"fragmentos":out,"estado":"fragmentos_geometricos_experimentais","nota":"Não são objectos PLN completos. Vãos não recortados, sem Z completo, índices e associações nativas ausentes. IDs de origem, não GUID persistentes."});
    fs::write(dir.join("manifest.json"),serde_json::to_vec_pretty(&r)?)?;Ok(r)
}
/// Edit exactly one known f64 in an isolated record using its caller-supplied schema.
/// Reject partial decode, unknown field encodings, inherited schema and length changes.
fn patch_f64(raw:&[u8],class:&ClassEntry,field:&str,old:f64,new:f64)->R<Vec<u8>>{
    if raw.len()>1024*1024||class.fields.len()>256||class.fields.is_empty()||class.was_parent_only||class.parent.is_some()||
        class.declared_field_count.is_some_and(|n|n as usize!=class.fields.len())||!old.is_finite()||!new.is_finite()||old==new{return Err("Perfil de registo não suportado".into());}
    let mut names=BTreeSet::new();if class.fields.iter().any(|f|!names.insert(&f.name)){return Err("Campos duplicados".into());}
    // Limit schema to fixed-size primitives, so no ambiguous variable length/reference serialization.
    for f in &class.fields{if !matches!(&f.field_type,Some(FieldType::Primitive{kind:0x02,size:1}|FieldType::Primitive{kind:0x03,size:2}|FieldType::Primitive{kind:0x04|0x05|0x06,size:4}|FieldType::Primitive{kind:0x07|0x0b,size:8})){return Err("Apenas primitivas de largura comprovada".into());}}
    let mut decoded=decode_instance(raw,0,class);
    if decoded.byte_range!= (0..raw.len())||encode_instance(&decoded,class)!=raw||decoded.fields.iter().any(|(_,v)|matches!(v,InstanceField::Bytes(_))){return Err("Registo original não reproduzido integralmente".into());}
    let i=class.fields.iter().position(|f|f.name==field).ok_or("Campo inexistente")?;
    if !matches!(&class.fields[i].field_type,Some(FieldType::Primitive{kind:0x07,size:8})){return Err("Campo não é f64".into());}
    let mut prefix=Vec::new();for (j,(_,v)) in decoded.fields.iter().take(i).enumerate(){write_field_by_type(v,class.fields[j].field_type.as_ref().unwrap(),&mut prefix);}
    let start=prefix.len();if start+8>raw.len(){return Err("Campo fora do registo".into());}
    match &mut decoded.fields[i].1{InstanceField::Float{value,size:8} if value.to_bits()==old.to_bits()=>*value=new,_=>return Err("Valor anterior não corresponde".into())}
    let out=encode_instance(&decoded,class);let mut expected=raw.to_vec();expected[start..start+8].copy_from_slice(&new.to_le_bytes());
    if out!=expected||encode_instance(&decode_instance(&out,0,class),class)!=out{return Err("Reescrita modificou bytes externos".into());}
    Ok(out)
}
fn save_new(p:&Path,b:&[u8])->R<()>{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(p)?;f.write_all(b)?;f.sync_all()?;Ok(())}
fn scalar_diff(a:&[u8],b:&[u8],old:f64,new:f64)->R<Value>{
    if a.len()!=b.len()||!old.is_finite()||!new.is_finite()||old==new{return Err("Amostras de mesmo tamanho e valores distintos finitos exigidos".into());}
    let mut hits=Vec::new();let mut total=0usize;
    for (kind,x,y) in [("f64-le",old.to_le_bytes().to_vec(),new.to_le_bytes().to_vec()),("f32-le",(old as f32).to_le_bytes().to_vec(),(new as f32).to_le_bytes().to_vec())]{
        if x==y||kind=="f32-le"&&(!(old as f32).is_finite()||!(new as f32).is_finite()){continue;}
        for (i,(aa,bb)) in a.windows(x.len()).zip(b.windows(y.len())).enumerate(){if aa==x&&bb==y{total+=1;if hits.len()<256{hits.push(json!({"encoding":kind,"offset":i}));}}}
    }
    Ok(json!({"schema":"planta.scalar-candidates/1","total":total,"candidates":hits,"nota":"Coincidência binária apenas, não prova campo ou unidade. Sem descompressão ou realinhamento."}))
}
pub(crate) fn cli(a:&[OsString])->R<Value>{
    let cmd=a.first().and_then(|s|s.to_str()).unwrap_or("");
    let p=|i:usize|Path::new(&a[i]);
    let num=|i:usize|->R<f64>{Ok(a[i].to_str().ok_or("Número inválido")?.parse()?)};
    match(cmd,a.len()){
        ("fragments",3)=>fragments(p(1),p(2)),
        ("rvt-schema",3)=>{
            let _=input(p(1))?;let mut f=RevitFile::open(p(1))?;let s=f.schema()?;
            let bytes=serde_json::to_vec_pretty(&s.classes)?;save_new(p(2),&bytes)?;
            Ok(json!({"classes":s.classes.len(),"sha256":hash(&bytes),"estado":"esquema_recuperado_best_effort"}))
        },
        ("rvt-f64",7)=>{
            let raw=input(p(1))?;let class:ClassEntry=serde_json::from_slice(&input(p(2))?)?;
            let out=patch_f64(&raw,&class,a[3].to_str().ok_or("Campo inválido")?,num(4)?,num(5)?)?;
            if p(6).extension().and_then(|s|s.to_str())!=Some("bin"){return Err("Saída apenas .bin, nunca RVT".into());}
            save_new(p(6),&out)?;Ok(json!({"sha256":hash(&out),"bytes":out.len(),"estado":"campo_isolado_reescrito","projeto_rvt":false}))
        },
        ("scalar-diff",5)=>scalar_diff(&input(p(1))?,&input(p(2))?,num(3)?,num(4)?),
        _=>Err("records fragments ENTREGA PASTA | rvt-schema RVT JSON | rvt-f64 REGISTO CLASSE CAMPO ANTIGO NOVO SAIDA.bin | scalar-diff A B ANTIGO NOVO".into())
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn polygon_com_furo(){let rings=vec![rect([0.,0.],[6.,4.]).unwrap(),rect([1.,1.],[2.,2.]).unwrap()];let b=polygon(&rings).unwrap();assert_eq!(read_polygon(&b).unwrap(),rings);assert_eq!(u32at(&b,32).unwrap(),10);}
    #[test]fn truncado_rejeitado(){let mut b=polygon(&[rect([0.,0.],[2.,3.]).unwrap()]).unwrap();b.pop();assert!(read_polygon(&b).is_err());}
    #[test]fn mask_roundtrip(){let b=[0,1,0,0,5,0,7,8,0,9];assert_eq!(unmask(&mask(&b),b.len()).unwrap(),b);assert!(unmask(&[255],8).is_err());}
    #[test]fn viga_obliqua(){let r=wall([0.,0.],[3.,4.],0.3).unwrap();let d=(r[0][0]-r[1][0]).hypot(r[0][1]-r[1][1]);assert!((d-0.3).abs()<1e-12);assert!(polygon(&[r]).is_ok());}
    fn schema()->ClassEntry{serde_json::from_value(json!({"name":"LevelFixture","offset":0,"fields":[{"name":"id","field_type":{"Primitive":{"kind":5,"size":4}}},{"name":"m_elevation","field_type":{"Primitive":{"kind":7,"size":8}}}],"tag":null,"parent":null,"declared_field_count":2,"was_parent_only":false,"ancestor_tag":null})).unwrap()}
    #[test]fn rvt_typed_edit(){let c=schema();let mut b=42u32.to_le_bytes().to_vec();b.extend(10f64.to_le_bytes());let v=patch_f64(&b,&c,"m_elevation",10.,12.).unwrap();assert_eq!(&v[..4],&b[..4]);assert_eq!(&v[4..],&12f64.to_le_bytes());assert!(patch_f64(&b,&c,"m_elevation",9.,12.).is_err());}
    #[test]fn rvt_unknown_tail(){let c=schema();let mut b=42u32.to_le_bytes().to_vec();b.extend(10f64.to_le_bytes());b.push(0);assert!(patch_f64(&b,&c,"m_elevation",10.,12.).is_err());}
    #[test]fn scalar_exact(){let a=10.25f64.to_le_bytes();let b=12.25f64.to_le_bytes();let r=scalar_diff(&a,&b,10.25,12.25).unwrap();assert!(r["candidates"].as_array().unwrap().iter().any(|v|v["encoding"]=="f64-le"&&v["offset"]==0));}
}
