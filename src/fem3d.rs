//! Linear elastic 3D Euler-Bernoulli frame, 6 DOF/node, kN/m/rad.
//! Separate from the legacy RC design; no code-compliance assertion.
#[path="saf.rs"]
mod saf;
use crate::estrutura::{Estrutura,BETAO};
use serde::{Serialize,Deserialize};
use std::{fs,path::Path,collections::BTreeSet};
type R<T>=Result<T,Box<dyn std::error::Error>>;
type V=[f64;3];type D=[f64;6];type M=[[f64;12];12];
const MAX_NODES:usize=120;
fn dot(a:V,b:V)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn norm(a:V)->f64{dot(a,a).sqrt()}
fn unit(a:V)->R<V>{let l=norm(a);if !l.is_finite()||l<1e-9{return Err("Vector degenerado".into());}Ok(a.map(|x|x/l))}
#[derive(Clone,Serialize,Deserialize)]pub(crate) struct Node{id:String,xyz:V,fixed:[bool;6]}
#[derive(Clone,Serialize,Deserialize)]struct Member{id:String,i:usize,j:usize,e:f64,g:f64,a:f64,iy:f64,iz:f64,jt:f64,#[serde(default)]q_global:V,#[serde(default)]local_y:Option<V>}
#[derive(Clone,Serialize,Deserialize)]struct Load{node:usize,force:D}
#[derive(Clone,Serialize,Deserialize)]struct Model{schema:String,nodes:Vec<Node>,members:Vec<Member>,#[serde(default)]loads:Vec<Load>,#[serde(default)]notes:Vec<String>}
#[derive(Serialize)]struct ElementResult{id:String,local_end_actions:[f64;12]}
#[derive(Serialize)]struct Solution{schema:&'static str,displacements:Vec<D>,reactions:Vec<D>,members:Vec<ElementResult>,max_free_residual:f64,resultant_force_error:V,resultant_moment_error:V,relative_equilibrium_error:f64}
fn axes(a:V,b:V,ref_y:Option<V>)->R<(f64,[V;3])>{
    let dx=sub(b,a);let l=norm(dx);let x=unit(dx)?;
    let r=ref_y.unwrap_or(if x[2].abs()>0.95{[0.,1.,0.]}else{[0.,0.,1.]});
    // Reference is the approximate local y; project perpendicular to x.
    let y=unit(sub(r,x.map(|v|v*dot(r,x))))?;let z=cross(x,y);Ok((l,[x,y,z]))
}
fn local(m:&Member,l:f64)->M{
    let mut k=[[0.;12];12];
    for (i,j,s) in [(0,6,m.e*m.a/l),(3,9,m.g*m.jt/l)]{k[i][i]+=s;k[j][j]+=s;k[i][j]-=s;k[j][i]-=s;}
    for (ids,ei,sign) in [([1,5,7,11],m.e*m.iz,1.),([2,4,8,10],m.e*m.iy,-1.)]{
        let a=12.*ei/l.powi(3);let b=sign*6.*ei/l.powi(2);let c=4.*ei/l;let d=2.*ei/l;
        let h=[[a,b,-a,b],[b,c,-b,d],[-a,-b,a,-b],[b,d,-b,c]];
        for i in 0..4{for j in 0..4{k[ids[i]][ids[j]]+=h[i][j];}}
    }k
}
fn transform(r:[V;3])->M{let mut t=[[0.;12];12];for b in [0,3,6,9]{for i in 0..3{for j in 0..3{t[b+i][b+j]=r[i][j];}}}t}
fn equivalent(q:V,r:[V;3],l:f64)->[f64;12]{
    let [x,y,z]=r.map(|a|dot(a,q));let h=l/2.;let m=l*l/12.;
    [x*h,y*h,z*h,0.,-z*m,y*m,x*h,y*h,z*h,0.,z*m,-y*m]
}
fn multiply(k:&M,v:&[f64;12])->[f64;12]{std::array::from_fn(|i|(0..12).map(|j|k[i][j]*v[j]).sum())}
fn valid(model:&Model)->R<()>{
    if model.schema!="planta.frame3d/1"||model.nodes.is_empty()||model.nodes.len()>MAX_NODES||model.members.is_empty()||model.members.len()>2000||model.loads.len()>10000{return Err("Modelo vazio ou fora dos limites".into());}
    let mut ids=BTreeSet::new();
    for n in &model.nodes{if n.id.is_empty()||!ids.insert(&n.id)||n.xyz.iter().any(|x|!x.is_finite()||x.abs()>1e5){return Err("Nó inválido ou repetido".into());}}
    ids.clear();let mut edges=BTreeSet::new();
    for m in &model.members{if m.id.is_empty()||!ids.insert(&m.id)||m.i>=model.nodes.len()||m.j>=model.nodes.len()||m.i==m.j||!edges.insert((m.i.min(m.j),m.i.max(m.j)))||[m.e,m.g,m.a,m.iy,m.iz,m.jt].iter().any(|x|!x.is_finite()||*x<=0.)||m.q_global.iter().any(|x|!x.is_finite()){return Err("Barra inválida/repetida".into());}axes(model.nodes[m.i].xyz,model.nodes[m.j].xyz,m.local_y)?;}
    if model.loads.iter().any(|l|l.node>=model.nodes.len()||l.force.iter().any(|x|!x.is_finite())){return Err("Carga inválida".into());}
    Ok(())
}
fn solve(model:&Model)->R<Solution>{
    valid(model)?;let n=model.nodes.len()*6;let mut k=vec![vec![0.;n];n];let mut f=vec![0.;n];let mut cache=Vec::new();
    for l in &model.loads{for d in 0..6{f[l.node*6+d]+=l.force[d];}}
    for m in &model.members{
        let(l,r)=axes(model.nodes[m.i].xyz,model.nodes[m.j].xyz,m.local_y)?;let t=transform(r);let kl=local(m,l);let fl=equivalent(m.q_global,r,l);
        let ix:[usize;12]=std::array::from_fn(|d|if d<6{6*m.i+d}else{6*m.j+d-6});
        let kt:M=std::array::from_fn(|i|std::array::from_fn(|j|(0..12).map(|a|kl[i][a]*t[a][j]).sum()));
        for i in 0..12{f[ix[i]]+=(0..12).map(|a|t[a][i]*fl[a]).sum::<f64>();for j in 0..12{k[ix[i]][ix[j]]+=(0..12).map(|a|t[a][i]*kt[a][j]).sum::<f64>();}}
        cache.push((ix,t,kl,fl));
    }
    let free:Vec<usize>=(0..n).filter(|&i|!model.nodes[i/6].fixed[i%6]).collect();
    // Diagonal scaling removes translation/rotation magnitude disparities.
    let scales:Vec<f64>=free.iter().map(|&i|k[i][i].sqrt()).collect();
    if scales.iter().any(|x|!x.is_finite()||*x<=0.){return Err("Mecanismo: rigidez diagonal inválida".into());}
    let nf=free.len();let mut a=vec![vec![0.;nf];nf];let mut b=vec![0.;nf];
    for i in 0..nf{b[i]=f[free[i]]/scales[i];for j in 0..nf{a[i][j]=k[free[i]][free[j]]/(scales[i]*scales[j]);}}
    // Cholesky on symmetric positive definite reduced stiffness; reject mechanisms.
    for i in 0..nf{for j in 0..=i{
        let v=a[i][j]-(0..j).map(|h|a[i][h]*a[j][h]).sum::<f64>();
        if i==j{if !v.is_finite()||v<=1e-12{return Err("Mecanismo ou sistema mal condicionado".into());}a[i][j]=v.sqrt();}
        else{a[i][j]=v/a[j][j];}
    }}
    for i in 0..nf{b[i]=(b[i]-(0..i).map(|j|a[i][j]*b[j]).sum::<f64>())/a[i][i];}
    for i in (0..nf).rev(){b[i]=(b[i]-(i+1..nf).map(|j|a[j][i]*b[j]).sum::<f64>())/a[i][i];}
    let mut u=vec![0.;n];for i in 0..nf{u[free[i]]=b[i]/scales[i];}
    let residual:Vec<f64>=(0..n).map(|i|(0..n).map(|j|k[i][j]*u[j]).sum::<f64>()-f[i]).collect();
    let maxfree=free.iter().map(|&i|residual[i].abs()).fold(0.,f64::max);
    let mut force=[0.;3];let mut moment=[0.;3];let mut scale=1.;let mut moment_scale=1.;
    let mut reactions=Vec::new();
    for (i,node) in model.nodes.iter().enumerate(){
        let react:D=std::array::from_fn(|j|if node.fixed[j]{residual[i*6+j]}else{0.});reactions.push(react);
        let ff:V=std::array::from_fn(|j|f[i*6+j]+react[j]);let mm=cross(node.xyz,ff);
        for j in 0..3{force[j]+=ff[j];moment[j]+=mm[j]+f[i*6+j+3]+react[j+3];}
        scale+=norm([f[i*6],f[i*6+1],f[i*6+2]])+norm([react[0],react[1],react[2]]);
        moment_scale+=norm(node.xyz)*(norm([f[i*6],f[i*6+1],f[i*6+2]])+norm([react[0],react[1],react[2]]))+norm([f[i*6+3],f[i*6+4],f[i*6+5]])+norm([react[3],react[4],react[5]]);
    }
    let rel=(norm(force)/scale).max(norm(moment)/moment_scale).max(maxfree/(scale+moment_scale));
    if !rel.is_finite()||rel>1e-7||u.iter().any(|v|!v.is_finite()){return Err(format!("Equilíbrio não verificado: {rel}").into());}
    let members=cache.iter().zip(&model.members).map(|((ix,t,kl,fl),m)|{
        let ul=multiply(t,&ix.map(|d|u[d]));let s=multiply(kl,&ul);ElementResult{id:m.id.clone(),local_end_actions:std::array::from_fn(|i|s[i]-fl[i])}
    }).collect();
    Ok(Solution{schema:"planta.frame3d-result/1",displacements:u.chunks_exact(6).map(|v|v.try_into().unwrap()).collect(),reactions,members,max_free_residual:maxfree,resultant_force_error:force,resultant_moment_error:moment,relative_equilibrium_error:rel})
}
fn rectangular(id:String,i:usize,j:usize,b:f64,h:f64,e:f64,q:V,local_y:V)->Member{
    let a=b.max(h);let c=b.min(h);let ratio=c/a;
    let jt=a*c.powi(3)*(1./3.-0.21*ratio*(1.-ratio.powi(4)/12.));
    // local y horizontal width b, local z height h
    Member{id,i,j,e,g:e/2.4,a:b*h,iy:b*h.powi(3)/12.,iz:h*b.powi(3)/12.,jt,q_global:q,local_y:Some(local_y)}
}
fn from_engine(e:&Estrutura)->R<Model>{
    let mut model=Model{schema:"planta.frame3d/1".into(),nodes:Vec::new(),members:Vec::new(),loads:Vec::new(),notes:vec![
        "Modelo de diagnóstico linear com secções brutas e apoios encastrados assumidos; origem Z no apoio analítico.".into(),
        "Peso próprio distribuído de vigas e pilares apenas. Exclui lajes, paredes, escadas, fundações, sobrecargas, vento e sismo; não usar para dimensionar.".into(),
        "Sem ligações excêntricas, diafragma, fendilhação, placas/cascas, P-Delta ou análise dinâmica.".into()]};
    let mut index=Vec::new();let z:Vec<f64>=std::iter::once(0.).chain(e.accoes.iter().map(|a|a.0)).collect();
    for (i,p) in e.pilares.iter().enumerate(){
        let mut ns=Vec::new();
        for (k,&h) in z.iter().enumerate().take_while(|(_,h)|**h<=p.altura+1e-5){
            ns.push(model.nodes.len());model.nodes.push(Node{id:format!("P{}-N{k}",i+1),xyz:[p.x,p.y,h],fixed:[k==0;6]});
        }
        if ns.len()<2||(p.altura-model.nodes[*ns.last().unwrap()].xyz[2]).abs()>1e-5{return Err(format!("Cotas de pilar incompatíveis: P{}",i+1).into());}
        for (k,pair) in ns.windows(2).enumerate(){model.members.push(rectangular(format!("P{}-B{k}",i+1),pair[0],pair[1],p.lado,p.lado,e.norma.ecm,[0.,0.,-BETAO*p.lado*p.lado],[0.,1.,0.]));}
        index.push(ns);
    }
    for (i,b) in e.vigas.iter().enumerate(){
        let a=*index.get(b.a).and_then(|v|v.get(b.nivel+1)).ok_or("Nó inicial da viga ausente")?;
        let c=*index.get(b.b).and_then(|v|v.get(b.nivel+1)).ok_or("Nó final da viga ausente")?;
        let d=unit(sub(model.nodes[c].xyz,model.nodes[a].xyz))?;
        model.members.push(rectangular(format!("V{}",i+1),a,c,b.w,b.h,e.norma.ecm,[0.,0.,-BETAO*b.w*b.h],cross([0.,0.,1.],d)));
    }Ok(model)
}
pub(crate) fn exportar(e:&Estrutura,dir:&Path)->R<()>{
    let (model,report)=match from_engine(e){
        Ok(m)=>{let report=match solve(&m){Ok(s)=>serde_json::json!({"estado":"diagnostico_peso_proprio_barras","resultado":s,"limitacoes":m.notes}),Err(err)=>serde_json::json!({"estado":"nao_resolvido","motivo":err.to_string(),"limitacoes":m.notes})};(serde_json::to_value(m)?,report)}
        Err(err)=>(serde_json::json!({"schema":"planta.frame3d/1","estado":"nao_construido","motivo":err.to_string()}),serde_json::json!({"estado":"nao_resolvido","motivo":err.to_string()}))
    };
    if e.norma.familia==crate::normas::Familia::Eurocodigo {
        let status=(||->R<()>{let m:Model=serde_json::from_value(model.clone())?;saf::write_saf(&m,"C25/30","EC-Standard-EN",&dir.join("Modelo_SAF_2.2.xlsx"))?;Ok(())})();
        let receipt=match status{Ok(())=>serde_json::json!({"estado":"perfil_barras_saf_2.2_gerado","validacao":"OOXML interno; importação externa não testada; apenas peso próprio de barras"}),Err(err)=>serde_json::json!({"estado":"nao_gerado","motivo":err.to_string()})};
        fs::write(dir.join("SAF_estado.json"),serde_json::to_vec_pretty(&receipt)?)?;
    }
    fs::write(dir.join("Modelo_analitico.json"),serde_json::to_vec_pretty(&model)?)?;
    fs::write(dir.join("Analise_espacial.json"),serde_json::to_vec_pretty(&report)?)?;Ok(())
}
pub(crate) fn cli(a:&[String])->R<()>{
    if let [cmd,input,output,grade,code]=a { if cmd=="saf" { let m:Model=serde_json::from_slice(&fs::read(input)?)?; return saf::write_saf(&m,grade,code,Path::new(output)); }}
    if let [input,output]=a{let model:Model=serde_json::from_slice(&fs::read(input)?)?;let r=solve(&model)?;let mut file=fs::OpenOptions::new().write(true).create_new(true).open(output)?;serde_json::to_writer_pretty(&mut file,&r)?;Ok(())}
    else{Err("uso: planta fem3d MODELO.json RESULTADO.json".into())}
}
#[cfg(test)]mod tests{
    use super::*;
    pub(super) fn model(q:V,force:D)->Model{
        Model{schema:"planta.frame3d/1".into(),nodes:vec![Node{id:"A".into(),xyz:[0.,0.,0.],fixed:[true;6]},Node{id:"B".into(),xyz:[2.,0.,0.],fixed:[false;6]}],
            members:vec![rectangular("V".into(),0,1,0.2,0.4,30e6,q,[0.,1.,0.])],loads:vec![Load{node:1,force}],notes:vec![]}
    }
    fn near(a:f64,b:f64){assert!((a-b).abs()<1e-8*b.abs().max(1.),"{a} != {b}");}
    #[test]fn cantilever_vertical(){let m=model([0.;3],[0.,0.,-10.,0.,0.,0.]);let s=solve(&m).unwrap();let b=&m.members[0];near(s.displacements[1][2],-10.*8./(3.*b.e*b.iy));near(s.reactions[0][2],10.);near(s.reactions[0][4],-20.);}
    #[test]fn cantilever_horizontal(){let m=model([0.;3],[0.,10.,0.,0.,0.,0.]);let s=solve(&m).unwrap();let b=&m.members[0];near(s.displacements[1][1],10.*8./(3.*b.e*b.iz));near(s.reactions[0][5],-20.);}
    #[test]fn axial_torsion(){let m=model([0.;3],[8.,0.,0.,5.,0.,0.]);let s=solve(&m).unwrap();let b=&m.members[0];near(s.displacements[1][0],16./(b.e*b.a));near(s.displacements[1][3],10./(b.g*b.jt));}
    #[test]fn distributed(){let m=model([0.,0.,-4.],[0.;6]);let s=solve(&m).unwrap();let b=&m.members[0];near(s.displacements[1][2],-4.*16./(8.*b.e*b.iy));near(s.reactions[0][2],8.);}
    #[test]fn rigid_rotation(){let mut m=model([0.;3],[0.,0.,-10.,0.,0.,0.]);m.nodes[1].xyz=[0.,2.,0.];m.members[0].local_y=Some([-1.,0.,0.]);let s=solve(&m).unwrap();near(s.displacements[1][2],-80./(3.*m.members[0].e*m.members[0].iy));}
    #[test]fn mechanism_rejected(){let mut m=model([0.;3],[0.;6]);m.nodes[0].fixed=[false;6];assert!(solve(&m).is_err());}
    #[test]fn invalid_index(){let mut m=model([0.;3],[0.;6]);m.members[0].j=10;assert!(solve(&m).is_err());}
}
