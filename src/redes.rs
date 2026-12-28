//! Explicit-input calculation tools. Not a code-compliant AC/MEP design system.
use serde::Deserialize;
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet,VecDeque},fs,io::Write,path::Path};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn finite(x:f64)->bool{x.is_finite()}
fn pos(x:f64)->bool{x.is_finite()&&x>0.}
fn nonneg(x:f64)->bool{x.is_finite()&&x>=0.}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Electrical{nodes:Vec<ENode>,resistors:Vec<Resistor>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct ENode{id:String,voltage_v:Option<f64>,#[serde(default)]injection_a:f64}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Resistor{id:String,a:usize,b:usize,resistance_ohm:f64}
fn ids<'a>(s:impl Iterator<Item=&'a str>)->bool{let mut seen=BTreeSet::new();s.into_iter().all(|v|!v.is_empty()&&seen.insert(v))}
fn linear(mut k:Vec<Vec<f64>>,mut b:Vec<f64>)->R<Vec<f64>>{
    let n=b.len();let scale:Vec<_>=(0..n).map(|i|k[i][i].sqrt()).collect();
    if scale.iter().any(|v|!pos(*v)){return Err("Rede singular".into());}
    for i in 0..n{b[i]/=scale[i];for j in 0..n{k[i][j]/=scale[i]*scale[j];}}
    for i in 0..n{for j in 0..=i{
        let x=k[i][j]-(0..j).map(|h|k[i][h]*k[j][h]).sum::<f64>();
        if i==j{if !finite(x)||x<=1e-12{return Err("Rede sem referência ou mal condicionada".into());}k[i][j]=x.sqrt();}else{k[i][j]=x/k[j][j];}
    }}
    for i in 0..n{b[i]=(b[i]-(0..i).map(|j|k[i][j]*b[j]).sum::<f64>())/k[i][i];}
    for i in (0..n).rev(){b[i]=(b[i]-(i+1..n).map(|j|k[j][i]*b[j]).sum::<f64>())/k[i][i];}
    for i in 0..n{b[i]/=scale[i];}Ok(b)
}
fn electric(m:&Electrical)->R<Value>{
    let n=m.nodes.len();
    if n==0||n>256||m.resistors.len()>4096||!ids(m.nodes.iter().map(|x|x.id.as_str()))||!ids(m.resistors.iter().map(|x|x.id.as_str())){return Err("Rede eléctrica inválida".into());}
    if m.nodes.iter().any(|x|!finite(x.injection_a)||x.voltage_v.is_some_and(|v|!finite(v)))||m.resistors.iter().any(|x|x.a>=n||x.b>=n||x.a==x.b||!pos(x.resistance_ohm)){return Err("Nó/resistência inválido".into());}
    let mut k=vec![vec![0.;n];n];
    for r in &m.resistors{let g=1./r.resistance_ohm;k[r.a][r.a]+=g;k[r.b][r.b]+=g;k[r.a][r.b]-=g;k[r.b][r.a]-=g;}
    let free:Vec<_>=(0..n).filter(|&i|m.nodes[i].voltage_v.is_none()).collect();
    let mut v:Vec<_>=m.nodes.iter().map(|x|x.voltage_v.unwrap_or(0.)).collect();
    let a=free.iter().map(|&i|free.iter().map(|&j|k[i][j]).collect()).collect();
    let b=free.iter().map(|&i|m.nodes[i].injection_a-(0..n).filter(|&j|m.nodes[j].voltage_v.is_some()).map(|j|k[i][j]*v[j]).sum::<f64>()).collect();
    for (i,x) in free.iter().zip(linear(a,b)?){v[*i]=x;}
    let mut residual=0f64;let mut total_in=0.;let mut dissipated=0.;let mut rows=Vec::new();let mut sources=Vec::new();
    for (i,x) in m.nodes.iter().enumerate(){let net=(0..n).map(|j|k[i][j]*v[j]).sum::<f64>();let ext=net-x.injection_a;
        if x.voltage_v.is_none(){residual=residual.max(ext.abs());}
        let source=if x.voltage_v.is_some(){ext}else{0.};total_in+=v[i]*(x.injection_a+source);
        sources.push(json!({"id":x.id,"voltage_v":v[i],"source_current_a":source,"specified_injection_a":x.injection_a}));
    }
    for r in &m.resistors{let current=(v[r.a]-v[r.b])/r.resistance_ohm;let p=current*current*r.resistance_ohm;dissipated+=p;rows.push(json!({"id":r.id,"current_a":current,"drop_v":v[r.a]-v[r.b],"power_w":p}));}
    if !finite(dissipated)||!finite(total_in)||v.iter().any(|x|!finite(*x))||residual>1e-7*(1.+rows.iter().filter_map(|x|x["current_a"].as_f64()).map(f64::abs).sum::<f64>())||(total_in-dissipated).abs()>1e-7*(1.+dissipated.abs()){return Err("Equilíbrio eléctrico não verificado".into());}
    Ok(json!({"schema":"planta.dc-result/1","nodes":sources,"resistors":rows,"max_kcl_residual_a":residual,"dissipated_w":dissipated,"power_balance_error_w":total_in-dissipated,"limits":"DC resistivo linear; sem AC, reactância, curto-circuito, protecções, terra ou certificação de instalações."}))
}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Water{nodes:Vec<WNode>,pipes:Vec<Pipe>,source:usize,source_head_m:f64,kinematic_viscosity_m2_s:f64,density_kg_m3:f64}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct WNode{id:String,elevation_m:f64,demand_m3_s:f64,min_pressure_head_m:Option<f64>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Pipe{id:String,a:usize,b:usize,length_m:f64,diameter_m:f64,roughness_m:f64,minor_k:f64}
fn loss(p:&Pipe,q:f64,nu:f64)->(f64,f64,f64){
    let area=std::f64::consts::PI*p.diameter_m.powi(2)/4.;let v=q/area;
    let re=v.abs()*p.diameter_m/nu;
    if re==0.{return(0.,0.,0.);}
    let lam=64./re;
    let turb=|r:f64|0.25/(p.roughness_m/(3.7*p.diameter_m)+5.74/r.powf(0.9)).log10().powi(2);
    let f=if re<=2000.{lam}else if re>=4000.{turb(re)}else{let t=(re-2000.)/2000.;(1.-t)*lam+t*turb(re)};
    ((f*p.length_m/p.diameter_m+p.minor_k)*v*v/(2.*9.80665),v,re)
}
fn water(m:&Water)->R<Value>{
    let n=m.nodes.len();
    if n==0||n>2048||m.source>=n||m.pipes.len()!=n-1||!finite(m.source_head_m)||!pos(m.kinematic_viscosity_m2_s)||!pos(m.density_kg_m3)||!ids(m.nodes.iter().map(|x|x.id.as_str()))||!ids(m.pipes.iter().map(|x|x.id.as_str())){return Err("Requer uma árvore hidráulica de fonte única".into());}
    if m.nodes.iter().any(|x|!finite(x.elevation_m)||!nonneg(x.demand_m3_s)||x.min_pressure_head_m.is_some_and(|v|!nonneg(v)))||m.pipes.iter().any(|x|x.a>=n||x.b>=n||x.a==x.b||!pos(x.length_m)||!pos(x.diameter_m)||!nonneg(x.roughness_m)||x.roughness_m>=x.diameter_m||!nonneg(x.minor_k)){return Err("Parâmetros hidráulicos inválidos".into());}
    let mut adj=vec![Vec::new();n];
    for (i,p) in m.pipes.iter().enumerate(){adj[p.a].push((p.b,i));adj[p.b].push((p.a,i));}
    let mut parent=vec![None;n];parent[m.source]=Some((m.source,usize::MAX));
    let mut queue=VecDeque::from([m.source]);let mut order=Vec::new();
    while let Some(i)=queue.pop_front(){order.push(i);for &(j,e) in &adj[i]{if parent[j].is_none(){parent[j]=Some((i,e));queue.push_back(j);}}}
    if order.len()!=n{return Err("Rede desconectada ou cíclica".into());}
    let mut flow:Vec<_>=m.nodes.iter().map(|x|x.demand_m3_s).collect();
    for &i in order.iter().rev(){if i!=m.source{flow[parent[i].unwrap().0]+=flow[i];}}
    let mut head=vec![0.;n];head[m.source]=m.source_head_m;let mut pipes=Vec::new();
    for &i in order.iter().skip(1){let (pa,e)=parent[i].unwrap();let p=&m.pipes[e];let(h,v,re)=loss(p,flow[i],m.kinematic_viscosity_m2_s);head[i]=head[pa]-h;pipes.push(json!({"id":p.id,"from":m.nodes[pa].id,"to":m.nodes[i].id,"flow_m3_s":flow[i],"velocity_m_s":v,"reynolds":re,"head_loss_m":h}));}
    if head.iter().chain(flow.iter()).any(|x|!finite(*x)){return Err("Resultado hidráulico não finito".into());}
    let mut nodes=Vec::new();let mut warnings=0;
    for (i,x) in m.nodes.iter().enumerate(){let pressure=head[i]-x.elevation_m;let fail=pressure<0.||x.min_pressure_head_m.is_some_and(|min|pressure<min);if fail{warnings+=1;}nodes.push(json!({"id":x.id,"head_m":head[i],"pressure_head_m":pressure,"pressure_kpa":pressure*m.density_kg_m3*9.80665/1000.,"demand_m3_s":x.demand_m3_s,"insufficient_pressure":fail}));}
    Ok(json!({"schema":"planta.water-tree/1","nodes":nodes,"pipes":pipes,"source_flow_m3_s":flow[m.source],"mass_balance_error_m3_s":flow[m.source]-m.nodes.iter().map(|x|x.demand_m3_s).sum::<f64>(),"pressure_warnings":warnings,"limits":"Rede em árvore, caudais impostos, regime permanente, água incompressível, Darcy-Weisbach; transição interpolada. Sem bombas, anéis, PDD, transientes ou esgoto."}))
}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Prices{currency:String,items:Vec<Price>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Price{category:String,unit:String,unit_price:f64}
fn budget(csv:&str,p:&Prices)->R<Value>{
    if p.currency.trim().is_empty()||p.items.iter().any(|x|!nonneg(x.unit_price))||!ids(p.items.iter().map(|x|x.category.as_str())){return Err("Lista de preços inválida".into());}
    let prices:BTreeMap<_,_>=p.items.iter().map(|x|(x.category.as_str(),x)).collect();
    let mut total=0.;let mut missing=0usize;let mut rows=Vec::new();
    let mut lines=csv.lines();
    if lines.next()!=Some("nivel;categoria;quantidade;unidade;criterio"){return Err("Cabeçalho de quantidades incompatível".into());}
    for line in lines{let f:Vec<_>=line.split(';').collect();if f.len()!=5{return Err("Linha inválida".into());}let q:f64=f[2].parse()?;if !nonneg(q){return Err("Quantidade inválida".into());}
        let cost=if let Some(price)=prices.get(f[1]){if price.unit!=f[3]{return Err(format!("Unidade incompatível: {}",f[1]).into());}let v=q*price.unit_price;if !finite(v){return Err("Custo excessivo".into());}total+=v;Some(v)}else{missing+=1;None};
        rows.push(json!({"level":f[0],"category":f[1],"quantity":q,"unit":f[3],"amount":cost}));
    }
    if rows.is_empty()||!finite(total){return Err("Mapa vazio ou total inválido".into());}
    Ok(json!({"schema":"planta.geometric-budget/1","currency":p.currency,"rows":rows,"priced_subtotal":total,"unpriced_rows":missing,"all_input_rows_priced":missing==0,"limits":"Orçamento parcial dos indicadores geométricos fornecidos, não custo integral de obra. Sem preços presumidos, impostos ou desperdícios."}))
}
fn read<T:serde::de::DeserializeOwned>(p:&str)->R<T>{let b=fs::read(p)?;if b.len()>8*1024*1024{return Err("Entrada excede 8 MiB".into());}Ok(serde_json::from_slice(&b)?)}
pub(crate) fn cli(a:&[String])->R<()>{
    let (r,p)=match a{
        [cmd,i,o] if cmd=="electricidade"=>(electric(&read(i)?)?,o),
        [cmd,i,o] if cmd=="agua"=>(water(&read(i)?)?,o),
        [cmd,i,o] if cmd=="agua-mz"=>{let mut r=water(&read(i)?)?;r["verificacao_mz"]=crate::normas_mz::agua_resultado(&r)?;(r,o)},
        [cmd,c,p,o] if cmd=="orcamento"=>(budget(&fs::read_to_string(c)?,&read(p)?)?,o),
        _=>return Err("uso: planta engenharia electricidade|agua|agua-mz MODELO.json RESULTADO.json | planta engenharia orcamento QUANTIDADES.csv PRECOS.json RESULTADO.json".into())
    };
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(Path::new(p))?;f.write_all(&serde_json::to_vec_pretty(&r)?)?;Ok(())
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn divisor(){let m:Electrical=serde_json::from_value(json!({"nodes":[{"id":"a","voltage_v":12},{"id":"b","voltage_v":null},{"id":"c","voltage_v":0}],"resistors":[{"id":"r1","a":0,"b":1,"resistance_ohm":2},{"id":"r2","a":1,"b":2,"resistance_ohm":4}]})).unwrap();let r=electric(&m).unwrap();assert!((r["nodes"][1]["voltage_v"].as_f64().unwrap()-8.).abs()<1e-10);assert!((r["dissipated_w"].as_f64().unwrap()-24.).abs()<1e-10);}
    #[test]fn floating(){let m:Electrical=serde_json::from_value(json!({"nodes":[{"id":"a","voltage_v":null},{"id":"b","voltage_v":null}],"resistors":[{"id":"r","a":0,"b":1,"resistance_ohm":2}]})).unwrap();assert!(electric(&m).is_err());}
    fn tree()->Water{serde_json::from_value(json!({"nodes":[{"id":"src","elevation_m":0,"demand_m3_s":0},{"id":"a","elevation_m":1,"demand_m3_s":0.0002},{"id":"b","elevation_m":2,"demand_m3_s":0.0003}],"pipes":[{"id":"1","a":0,"b":1,"length_m":10,"diameter_m":0.05,"roughness_m":0.00001,"minor_k":0},{"id":"2","a":1,"b":2,"length_m":10,"diameter_m":0.05,"roughness_m":0.00001,"minor_k":0}],"source":0,"source_head_m":20,"kinematic_viscosity_m2_s":0.000001,"density_kg_m3":998})).unwrap()}
    #[test]fn conservation(){let r=water(&tree()).unwrap();assert!((r["source_flow_m3_s"].as_f64().unwrap()-0.0005).abs()<1e-12);assert!(r["pipes"][0]["head_loss_m"].as_f64().unwrap()>0.);assert_eq!(r["pressure_warnings"],0);}
    #[test]fn laminar(){let p=&tree().pipes[0];let q=1e-6;let(h,_,re)=loss(p,q,1e-6);assert!(re<2000.);let expected=128.*1e-6*p.length_m*q/(std::f64::consts::PI*9.80665*p.diameter_m.powi(4));assert!((h-expected).abs()<1e-12);}
    #[test]fn missing_price(){let p=Prices{currency:"MZN".into(),items:vec![Price{category:"x".into(),unit:"m".into(),unit_price:2.}]};let r=budget("nivel;categoria;quantidade;unidade;criterio\n0;x;3;m;a\n0;y;1;m;b\n",&p).unwrap();assert_eq!(r["priced_subtotal"],6.);assert_eq!(r["unpriced_rows"],1);assert_eq!(r["all_input_rows_priced"],false);}
}
