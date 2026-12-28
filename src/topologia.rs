//! Grafo de eixos de paredes em Rust; segmentação nas intersecções em T.
//! Coordenadas locais de cada piso em metros; chave inteira com passo 1 micrómetro.
//! Não atribui espessura, material ou função resistente; é uma base de topologia CAD/BIM.
use crate::{Divisao, Projecto, fechada, segmento};
use serde::Serialize;
use std::collections::BTreeMap;

const SCALE:f64=1_000_000.;
fn q(x:f64)->Result<i64,String>{
    if x.is_finite()&&x.abs()<=100_000. {Ok((x*SCALE).round() as i64)}
    else {Err("Coordenada inválida para topologia".into())}
}
fn m(x:i64)->f64{x as f64/SCALE}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
struct Eixo{vertical:bool,fixo:i64}
impl Eixo {
    fn ponto(self,a:i64)->[f64;2]{if self.vertical {[m(self.fixo),m(a)]}else{[m(a),m(self.fixo)]}}
}
struct Aresta{lo:i64,hi:i64,dono:usize}
struct Abertura{eixo:Eixo,lo:i64,hi:i64,dono:usize,id:String,tipo:&'static str}
#[derive(Serialize)]
pub(crate) struct VaoTrecho{pub id:String,pub tipo:&'static str,pub de:f64,pub ate:f64}
#[derive(Serialize)]
pub(crate) struct Parede{
    pub id:String,pub inicio:[f64;2],pub fim:[f64;2],pub comprimento_m:f64,
    pub divisoes:Vec<String>,pub classificacao:&'static str,pub aberturas:Vec<VaoTrecho>,
}
#[derive(Serialize)]
pub(crate) struct Piso{pub nivel:usize,pub segmentos:Vec<Parede>,pub avisos:Vec<String>}
#[derive(Serialize)]
struct Modelo{versao:&'static str,unidade:&'static str,pisos:Vec<Piso>}
fn abrir(d:&Divisao,dono:usize,lado:&str,pos:f64,larg:f64,id:String,tipo:&'static str)->Result<Abertura,String>{
    let s=segmento(d,lado,pos,larg).ok_or_else(||format!("Vão {id} inválido"))?;
    let (x0,y0,x1,y1)=(q(s.0)?,q(s.1)?,q(s.2)?,q(s.3)?);
    let (eixo,lo,hi)=if x0==x1{(Eixo{vertical:true,fixo:x0},y0.min(y1),y0.max(y1))}
        else if y0==y1{(Eixo{vertical:false,fixo:y0},x0.min(x1),x0.max(x1))}
        else{return Err(format!("Vão {id} não ortogonal"))};
    if hi<=lo{return Err(format!("Vão {id} de comprimento nulo"));}
    Ok(Abertura{eixo,lo,hi,dono,id,tipo})
}
pub(crate) fn piso(p:&Projecto)->Result<Piso,String>{
    let mut grupos:BTreeMap<Eixo,Vec<Aresta>>=BTreeMap::new();
    for (i,d) in p.divisoes.iter().enumerate(){
        let (x0,y0,x1,y1)=(q(d.x)?,q(d.y)?,q(d.x+d.l)?,q(d.y+d.p)?);
        if x1<=x0||y1<=y0{return Err(format!("Divisão {} degenerada",d.id));}
        for (eixo,lo,hi) in [
            (Eixo{vertical:false,fixo:y0},x0,x1),(Eixo{vertical:false,fixo:y1},x0,x1),
            (Eixo{vertical:true,fixo:x0},y0,y1),(Eixo{vertical:true,fixo:x1},y0,y1)
        ] {grupos.entry(eixo).or_default().push(Aresta{lo,hi,dono:i});}
    }
    let mut aberturas=Vec::new();
    let achar=|id:&str|p.divisoes.iter().position(|d|d.id==id).ok_or_else(||format!("Divisão {id} inexistente"));
    for (i,a) in p.portas.iter().enumerate(){
        let dono=achar(&a.de)?;
        aberturas.push(abrir(&p.divisoes[dono],dono,&a.lado,a.pos,a.largura,format!("P{:03}",i+1),"porta")?);
    }
    for (i,a) in p.janelas.iter().enumerate(){
        let dono=achar(&a.de)?;
        aberturas.push(abrir(&p.divisoes[dono],dono,&a.lado,a.pos,a.largura,format!("J{:03}",i+1),"janela")?);
    }
    let mut cobertura=vec![0i64;aberturas.len()];
    let mut segmentos=Vec::new();let mut avisos=Vec::new();
    for (eixo,edges) in grupos {
        let mut pontos:Vec<_>=edges.iter().flat_map(|e|[e.lo,e.hi]).collect();
        pontos.sort_unstable();pontos.dedup();
        for intervalo in pontos.windows(2) {
            let (a,b)=(intervalo[0],intervalo[1]);
            let mut donos:Vec<_>=edges.iter().filter(|e|e.lo<=a&&e.hi>=b).map(|e|e.dono).collect();
            donos.sort_unstable();donos.dedup();
            if donos.is_empty(){continue;}
            let id=format!("N{:02}-W{:04}",p.nivel,segmentos.len()+1);
            let fechados=donos.iter().filter(|&&i|fechada(&p.divisoes[i])).count();
            let classificacao=match fechados{0=>"limite_aberto",1=>"fachada",_=>"interior"};
            if donos.len()>2{avisos.push(format!("{id}: mais de duas divisões incidentes"));}
            let mut vaos=Vec::new();
            for (j,v) in aberturas.iter().enumerate(){
                if v.eixo!=eixo||!donos.contains(&v.dono){continue;}
                let (lo,hi)=(a.max(v.lo),b.min(v.hi));
                if hi<=lo{continue;}
                cobertura[j]+=hi-lo;
                vaos.push(VaoTrecho{id:v.id.clone(),tipo:v.tipo,de:m(lo-a),ate:m(hi-a)});
            }
            vaos.sort_by(|a,b|a.de.total_cmp(&b.de).then(a.ate.total_cmp(&b.ate)).then(a.id.cmp(&b.id)));
            for i in 0..vaos.len(){
                for j in i+1..vaos.len(){
                    if vaos[j].de>=vaos[i].ate{break;}
                    avisos.push(format!("{id}: sobreposição de vãos {} e {}",vaos[i].id,vaos[j].id));
                }
            }
            let mut nomes:Vec<_>=donos.iter().map(|&i|p.divisoes[i].id.clone()).collect();nomes.sort();
            segmentos.push(Parede{id,inicio:eixo.ponto(a),fim:eixo.ponto(b),comprimento_m:m(b-a),
                divisoes:nomes,classificacao,aberturas:vaos});
        }
    }
    for (i,a) in aberturas.iter().enumerate(){
        if cobertura[i]!=a.hi-a.lo{avisos.push(format!("{}: cobertura topológica incompleta",a.id));}
    }
    Ok(Piso{nivel:p.nivel,segmentos,avisos})
}
pub(crate) fn exportar(p:&Projecto)->Result<String,Box<dyn std::error::Error>>{
    let pisos=p.pisos_todos().iter().map(piso).collect::<Result<Vec<_>,_>>()?;
    Ok(serde_json::to_string_pretty(&Modelo{versao:"0.2",unidade:"m",pisos})?)
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json,Value};
    fn d(id:&str,x:f64,y:f64,l:f64,p:f64)->Value{json!({"id":id,"nome":id,"tipo":"sala","x":x,"y":y,"l":l,"p":p})}
    fn projecto(ds:Vec<Value>,portas:Vec<Value>)->Projecto{
        serde_json::from_value(json!({"nome":"teste topologia","terreno":{"largura":20.,"profundidade":20.,"recuo_frente":0.,"recuo_lado":0.,"recuo_fundo":0.},"casa":{"x":0.,"y":0.},"divisoes":ds,"portas":portas,"janelas":[]})).unwrap()
    }
    #[test] fn parede_partilhada_unica(){
        let p=projecto(vec![d("a",0.,0.,4.,4.),d("b",4.,0.,4.,4.)],vec![]);
        let r=piso(&p).unwrap();
        let internas:Vec<_>=r.segmentos.iter().filter(|s|s.classificacao=="interior").collect();
        assert_eq!(internas.len(),1);assert_eq!(internas[0].comprimento_m,4.);
        let total:f64=r.segmentos.iter().map(|s|s.comprimento_m).sum();
        assert_eq!(total,28.);
    }
    #[test] fn divisao_em_t(){
        let p=projecto(vec![d("a",0.,0.,4.,6.),d("b",4.,0.,4.,3.),d("c",4.,3.,4.,3.)],vec![]);
        let r=piso(&p).unwrap();
        let segmentos:Vec<_>=r.segmentos.iter().filter(|s|s.inicio[0]==4.&&s.fim[0]==4.).collect();
        assert_eq!(segmentos.len(),2);
        assert!(segmentos.iter().all(|s|s.divisoes.len()==2&&s.comprimento_m==3.));
    }
    #[test] fn vao_distribuido_e_sem_duplicacao(){
        let p=projecto(vec![d("a",0.,0.,4.,6.),d("b",4.,0.,4.,3.),d("c",4.,3.,4.,3.)],
            vec![json!({"de":"a","para":"fora","lado":"dir","pos":2.5,"largura":1.})]);
        let r=piso(&p).unwrap();
        let partes:Vec<_>=r.segmentos.iter().flat_map(|s|&s.aberturas).collect();
        assert_eq!(partes.len(),2);assert_eq!(partes.iter().map(|v|v.ate-v.de).sum::<f64>(),1.);
        assert!(r.avisos.is_empty());
    }
    #[test] fn sobreposicao_de_vaos_detectada(){
        let p=projecto(vec![d("a",0.,0.,4.,4.)],vec![
            json!({"de":"a","para":"fora","lado":"frente","pos":0.5,"largura":1.}),
            json!({"de":"a","para":"fora","lado":"frente","pos":1.,"largura":1.})]);
        let r=piso(&p).unwrap();assert!(r.avisos.iter().any(|a|a.contains("sobreposição")));
    }
    #[test] fn exportacao_deterministica(){
        let p=projecto(vec![d("a",0.,0.,4.,4.),d("b",4.,0.,4.,4.)],vec![]);
        assert_eq!(exportar(&p).unwrap(),exportar(&p).unwrap());
    }
}
