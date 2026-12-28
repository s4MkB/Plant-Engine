//! Implantação em polígonos (metros, coordenadas locais), utilizando GeoRust.
//! A envolvente edificável é fornecida pelo projectista: não calcula recuos legais oblíquos.
use crate::{Divisao, Projecto, Terreno};
use geo::{Area, BoundingRect, Coord, LineString, Polygon, Rect, Relate, Validation};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AreaEdificavel {
    exterior: Vec<[f64;2]>,
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    exclusoes: Vec<Vec<[f64;2]>>,
}
pub(crate) struct Envelope { poligono: Polygon<f64>, bounds: Rect<f64> }
fn anel(v:&[[f64;2]],t:&Terreno)->Result<LineString<f64>,String> {
    if v.len()<3 || v.len()>256 {return Err("Cada anel deve ter 3–256 vértices".into());}
    if v.iter().any(|c| !c[0].is_finite() || !c[1].is_finite() || c[0]<0. || c[1]<0. || c[0]>t.largura || c[1]>t.profundidade) {
        return Err("Vértice fora dos limites locais do terreno".into());
    }
    Ok(LineString::new(v.iter().map(|c|Coord{x:c[0],y:c[1]}).collect()))
}
impl Envelope {
    pub(crate) fn do_terreno(t:&Terreno)->Result<Option<Self>,String> {
        let vals=[t.largura,t.profundidade,t.recuo_frente,t.recuo_lado,t.recuo_fundo];
        if vals.iter().any(|a| !a.is_finite() || *a<0. || *a>100_000.) ||
            t.largura<=2.*t.recuo_lado || t.profundidade<=t.recuo_frente+t.recuo_fundo {
            return Err("Terreno ou recuos inválidos".into());
        }
        let Some(a)=&t.area_edificavel else{return Ok(None)};
        if a.exclusoes.len()>16 {return Err("Máximo de 16 exclusões".into());}
        let exteriores=anel(&a.exterior,t)?;
        let interiores=a.exclusoes.iter().map(|r|anel(r,t)).collect::<Result<Vec<_>,_>>()?;
        let poligono=Polygon::new(exteriores,interiores);
        if !poligono.is_valid() || poligono.unsigned_area()<=1e-6 {
            return Err("Área edificável inválida (anel cruzado, exclusão inválida ou área nula)".into());
        }
        let bounds=poligono.bounding_rect().ok_or("Área edificável vazia")?;
        Ok(Some(Self{poligono,bounds}))
    }
    fn cobre(&self,d:&Divisao,x:f64,y:f64)->bool {
        let (x0,y0)=(x+d.x,y+d.y);
        let (x1,y1)=(x0+d.l,y0+d.p);
        if ![x0,y0,x1,y1].iter().all(|v|v.is_finite())||x1<=x0||y1<=y0{return false;}
        if x0<self.bounds.min().x || y0<self.bounds.min().y || x1>self.bounds.max().x || y1>self.bounds.max().y {return false;}
        let r=Rect::new(Coord{x:x0,y:y0},Coord{x:x1,y:y1}).to_polygon();
        self.poligono.relate(&r).is_covers()
    }
}
pub(crate) fn validar_projecto(p:&Projecto)->Vec<String> {
    let envelope=match Envelope::do_terreno(&p.terreno) {Ok(e)=>e,Err(e)=>return vec![e]};
    let Some(env)=envelope else{return Vec::new()};
    let mut erros=Vec::new();
    for (k,piso) in p.pisos_todos().iter().enumerate(){
        for d in &piso.divisoes {
            if !env.cobre(d,p.casa.x,p.casa.y){erros.push(format!("{}: {} fora da área edificável ou dentro de exclusão",crate::nome_piso(k),d.nome));}
        }
    }
    erros
}
/// Pesquisa determinística limitada: pontos extremos, centro e quartis.
/// Cada compartimento é testado pelo polígono real, incluindo concavidades e exclusões.
/// Não afirma encontrar toda implantação geometricamente possível.
pub(crate) fn posicionar(t:&Terreno,envelope:Option<&Envelope>,ds:&[Divisao],w:f64,h:f64)->Option<(f64,f64)> {
    let Some(env)=envelope else{return Some(((t.largura-w)/2.,t.recuo_frente))};
    let xmin=t.recuo_lado.max(env.bounds.min().x);
    let xmax=(t.largura-t.recuo_lado).min(env.bounds.max().x)-w;
    let ymin=t.recuo_frente.max(env.bounds.min().y);
    let ymax=(t.profundidade-t.recuo_fundo).min(env.bounds.max().y)-h;
    if xmax<xmin || ymax<ymin {return None;}
    for fy in [0.,0.25,0.5,0.75,1.] {
        for fx in [0.5,0.,0.25,0.75,1.] {
            let (x,y)=(xmin+(xmax-xmin)*fx,ymin+(ymax-ymin)*fy);
            if ds.iter().all(|d|env.cobre(d,x,y)){return Some((x,y));}
        }
    }
    None
}
/// SVG com regra par-ímpar: as exclusões são vazios, não áreas edificáveis.
pub(crate) fn desenhar_envelope(t:&Terreno,s:&mut String,px:impl Fn(f64)->f64,py:impl Fn(f64)->f64,espessura:f64){
    use std::fmt::Write;
    let Some(a)=&t.area_edificavel else{return};
    let mut path=String::new();
    for anel in std::iter::once(&a.exterior).chain(a.exclusoes.iter()) {
        for (i,c) in anel.iter().enumerate(){
            let _=write!(path,"{} {:.4} {:.4} ",if i==0 {"M"}else{"L"},px(c[0]),py(c[1]));
        }
        path.push_str("Z ");
    }
    let _=write!(s,r##"<path d="{path}" fill="#cdebd8" fill-rule="evenodd" stroke="#26734d" stroke-width="{espessura}" stroke-linejoin="round"/>"##);
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn terreno(a:serde_json::Value)->Terreno {
        serde_json::from_value(json!({"largura":20.,"profundidade":20.,"recuo_frente":0.,"recuo_lado":0.,"recuo_fundo":0.,"area_edificavel":a})).unwrap()
    }
    fn d(x:f64,y:f64,l:f64,p:f64)->Divisao{
        serde_json::from_value(json!({"id":"d","nome":"D","tipo":"sala","x":x,"y":y,"l":l,"p":p})).unwrap()
    }
    #[test] fn concavidade_real(){
        let t=terreno(json!({"exterior":[[0.,0.],[10.,0.],[10.,10.],[6.,10.],[6.,4.],[4.,4.],[4.,10.],[0.,10.]]}));
        let e=Envelope::do_terreno(&t).unwrap().unwrap();
        assert!(e.cobre(&d(0.,0.,3.,10.),0.,0.));
        assert!(!e.cobre(&d(2.,2.,6.,6.),0.,0.)); // cantos internos, entalhe atravessa interior
    }
    #[test] fn exclusao_interna(){
        let t=terreno(json!({"exterior":[[0.,0.],[10.,0.],[10.,10.],[0.,10.]],"exclusoes":[[[4.,4.],[6.,4.],[6.,6.],[4.,6.]]]}));
        let e=Envelope::do_terreno(&t).unwrap().unwrap();
        assert!(!e.cobre(&d(2.,2.,6.,6.),0.,0.));
        assert!(e.cobre(&d(0.,0.,4.,10.),0.,0.));
    }
    #[test] fn auto_interseccao_rejeitada(){
        let t=terreno(json!({"exterior":[[0.,0.],[10.,10.],[0.,10.],[10.,0.]]}));
        assert!(Envelope::do_terreno(&t).is_err());
    }
    #[test] fn limite_inclusivo(){
        let t=terreno(json!({"exterior":[[0.,0.],[10.,0.],[10.,10.],[0.,10.]]}));
        let e=Envelope::do_terreno(&t).unwrap().unwrap();
        assert!(e.cobre(&d(0.,0.,10.,10.),0.,0.));
        assert!(!e.cobre(&d(0.,0.,10.01,10.),0.,0.));
    }
    #[test] fn implantacao_deslocada(){
        let t=terreno(json!({"exterior":[[10.,10.],[18.,10.],[18.,18.],[10.,18.]]}));
        let e=Envelope::do_terreno(&t).unwrap().unwrap();
        let (x,y)=posicionar(&t,Some(&e),&[d(0.,0.,6.,6.)],6.,6.).unwrap();
        assert!(x>=10.&&y>=10.);
    }
    #[test] fn poligono_obliquo(){
        let t=terreno(json!({"exterior":[[0.,0.],[10.,0.],[10.,5.],[0.,10.]]}));
        let e=Envelope::do_terreno(&t).unwrap().unwrap();
        assert!(e.cobre(&d(0.,0.,4.,4.),0.,0.));
        assert!(!e.cobre(&d(5.,0.,4.,8.),0.,0.));
    }
}
