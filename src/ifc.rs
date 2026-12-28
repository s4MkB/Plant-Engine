//! Exportação IFC2x3/IFC4 STEP de geometria e estrutura preliminar. Não constitui certificação MVD.
use crate::comum::div;
use crate::estrutura::{Estrutura, PILAR_H};
use crate::escada::PISO;
use crate::{fechada, segmento, Projecto};

const P: f64 = 0.3; // soco
const H: f64 = 2.8; // pé-direito
const PAR: f64 = 0.15;

use uuid::Uuid;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Esquema { Ifc2x3, Ifc4 }
impl Esquema {
    fn nome(self)->&'static str { match self {Self::Ifc2x3=>"IFC2X3",Self::Ifc4=>"IFC4"} }
    fn atributos(self,classe:&str,extra:&str)->String {
        if self==Self::Ifc4 {return extra.into();}
        match classe {
            "IFCWALL"|"IFCBEAM"|"IFCCOLUMN"|"IFCOPENINGELEMENT"=>String::new(),
            "IFCDOOR"|"IFCWINDOW"=>extra.split(',').take(3).collect::<Vec<_>>().join(","),
            _=>extra.into(),
        }
    }
}
fn guid_ifc(id:Uuid)->String{
    const A:&[u8]=b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
    let mut v=id.as_u128();let mut s=[b'0';22];
    for i in (0..22).rev(){s[i]=A[(v%64) as usize];v/=64;}
    String::from_utf8(s.to_vec()).unwrap()
}
fn namespace(p:&Projecto)->Uuid{
    if let Some(id)=p.id_bim.as_ref().and_then(|s|Uuid::parse_str(s).ok()){return id;}
    // Fallback determinístico, não substitui UUID persistente atribuído pelo utilizador.
    let mut key=format!("{}|{}|{}",p.nome,p.terreno.largura,p.terreno.profundidade);
    for (i,f) in p.pisos_todos().iter().enumerate(){
        for d in &f.divisoes{key.push_str(&format!("|{i}:{}:{:.6}:{:.6}:{:.6}:{:.6}",d.id,d.x,d.y,d.l,d.p));}
    }
    Uuid::new_v5(&Uuid::NAMESPACE_URL,key.as_bytes())
}
struct Step { linhas: Vec<String>, guid: u64, ns:Uuid }
impl Step {
    fn add(&mut self, s: String) -> usize { self.linhas.push(s); self.linhas.len() }
    /// GlobalId de 22 caracteres, determinístico.
    fn guid(&mut self) -> String {
        self.guid += 1;
        guid_ifc(Uuid::new_v5(&self.ns,&self.guid.to_be_bytes()))
    }
    fn ponto(&mut self, c: &[f64]) -> usize { let t: Vec<String> = c.iter().map(|&v| num(v)).collect(); self.add(format!("IFCCARTESIANPOINT(({}))", t.join(","))) }
}
fn num(v: f64) -> String { let s = format!("{v:.4}"); s.trim_end_matches('0').to_string() }
/// Texto STEP: os caracteres fora do ASCII vão em \X2\....\X0\.
fn txt(s: &str) -> String {
    let mut r = String::from("'");
    for ch in s.chars() {
        match ch { '\'' => r.push_str("''"), '\\' => r.push_str("\\\\"), ' '..='~' => r.push(ch),
            _ => { let mut u = [0u16; 2]; r.push_str("\\X2\\"); for c in ch.encode_utf16(&mut u) { r.push_str(&format!("{c:04X}")); } r.push_str("\\X0\\"); } }
    }
    r.push('\'');
    r
}
/// Caixa alinhada com os eixos: x0, x1, y0, y1, z0, z1.
type Cx = [f64; 6];

struct Modelo { s: Step, ctx: usize, origem: usize, dono: String, eixo: usize, esquema:Esquema, parent:Option<usize>, zref:f64 }
impl Modelo {
    fn forma(&mut self, c: Cx) -> usize {
        let (l, p, h) = (c[1] - c[0], c[3] - c[2], c[5] - c[4]);
        let o2 = self.s.ponto(&[0.0, 0.0]);
        let pos2 = self.s.add(format!("IFCAXIS2PLACEMENT2D(#{o2},$)"));
        let perfil = self.s.add(format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{pos2},{},{})", num(l), num(p)));
        let o = self.s.ponto(&[(c[0] + c[1]) / 2.0, (c[2] + c[3]) / 2.0, c[4]-self.zref]);
        let pos = self.s.add(format!("IFCAXIS2PLACEMENT3D(#{o},$,$)"));
        let solido = self.s.add(format!("IFCEXTRUDEDAREASOLID(#{perfil},#{pos},#{},{})", self.eixo, num(h)));
        let rep = self.s.add(format!("IFCSHAPEREPRESENTATION(#{},'Body','SweptSolid',(#{solido}))", self.ctx));
        self.s.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"))
    }
    /// Elemento com geometria; `extra` são os atributos a seguir a Tag.
    fn elemento(&mut self, classe: &str, nome: &str, c: Cx, extra: &str) -> usize {
        let forma = self.forma(c);
        let parent=self.parent.map(|v|format!("#{v}")).unwrap_or_else(||"$".into());
        let loc = self.s.add(format!("IFCLOCALPLACEMENT({parent},#{})", self.origem));
        let g = self.s.guid();
        let extra=self.esquema.atributos(classe,extra);
        self.s.add(format!("{classe}('{g}',{},{},$,$,#{loc},#{forma},${extra})", self.dono, txt(nome)))
    }
    fn relacao(&mut self, classe: &str, corpo: String) { let g = self.s.guid(); let d = self.dono.clone(); self.s.add(format!("{classe}('{g}',{d},$,$,{corpo})")); }
}
fn refs(v: &[usize]) -> String { v.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",") }

/// Junta intervalos sobrepostos ou encostados.
fn unir(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut r: Vec<(f64, f64)> = Vec::new();
    for (a, b) in v { match r.last_mut() { Some(u) if a <= u.1 + 0.01 => u.1 = u.1.max(b), _ => r.push((a, b)) } }
    r
}

pub(crate) fn exportar(p: &Projecto, e: &Estrutura, esquema:Esquema) -> String {
    exportar_perfil(p,e,esquema,false)
}
pub(crate) fn exportar_estrutura(p:&Projecto,e:&Estrutura,esquema:Esquema)->String{
    exportar_perfil(p,e,esquema,true)
}
fn exportar_perfil(p:&Projecto,e:&Estrutura,esquema:Esquema,so_estrutura:bool)->String{
    let ns=if so_estrutura{Uuid::new_v5(&namespace(p),b"estrutura")}else{namespace(p)};
    let mut s=Step{linhas:Vec::new(),guid:0,ns};
    let pessoa = s.add("IFCPERSON($,'-',$,$,$,$,$,$)".into());
    let org = s.add("IFCORGANIZATION($,'planta',$,$,$)".into());
    let po = s.add(format!("IFCPERSONANDORGANIZATION(#{pessoa},#{org},$)"));
    let app = s.add(format!("IFCAPPLICATION(#{org},'1','Motor planta','planta')"));
    let dono = s.add(format!("IFCOWNERHISTORY(#{po},#{app},$,.ADDED.,$,$,$,0)"));
    let comprimento = s.add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)".into());
    let area = s.add("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)".into());
    let volume = s.add("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)".into());
    let angulo = s.add("IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.)".into());
    let unidades = s.add(format!("IFCUNITASSIGNMENT((#{comprimento},#{area},#{volume},#{angulo}))"));
    let zero = s.ponto(&[0.0, 0.0, 0.0]);
    let origem = s.add(format!("IFCAXIS2PLACEMENT3D(#{zero},$,$)"));
    let eixo = s.add("IFCDIRECTION((0.,0.,1.))".into());
    let ctx = s.add(format!("IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#{origem},$)"));
    let g = s.guid();
    let projecto = s.add(format!("IFCPROJECT('{g}',#{dono},{},$,$,$,$,(#{ctx}),#{unidades})", txt(&p.nome)));
    let mut m = Modelo { s, ctx, origem, dono: format!("#{dono}"), eixo, esquema, parent:None, zref:0. };

    let lugar = |m: &mut Modelo, classe: &str, nome: &str, extra: &str, parent:Option<usize>, z:f64| {
        let pt=m.s.ponto(&[0.,0.,z]);
        let pos=m.s.add(format!("IFCAXIS2PLACEMENT3D(#{pt},$,$)"));
        let pai=parent.map(|v|format!("#{v}")).unwrap_or_else(||"$".into());
        let loc=m.s.add(format!("IFCLOCALPLACEMENT({pai},#{pos})"));
        let g=m.s.guid();let d=m.dono.clone();
        let id=m.s.add(format!("{classe}('{g}',{d},{},$,$,#{loc},$,$,.ELEMENT.{extra})",txt(nome)));
        (id,loc)
    };
    let (terreno,loc_site)=lugar(&mut m,"IFCSITE","Terreno",",$,$,$,$,$",None,0.);
    let (edificio,loc_edif)=lugar(&mut m,"IFCBUILDING","Habitação",",$,$,$",Some(loc_site),0.);
    m.relacao("IFCRELAGGREGATES", format!("#{projecto},(#{terreno})"));
    m.relacao("IFCRELAGGREGATES", format!("#{terreno},(#{edificio})"));

    let pisos = p.pisos_todos();
    // cota do topo da laje de cada nível e da face superior das sapatas
    let laje_topo = |k: usize| P + H + 0.2 + PISO * k as f64;
    let base = laje_topo(0) - PILAR_H;

    let (g_fund,loc_fund)=lugar(&mut m,"IFCBUILDINGSTOREY","Fundações",&format!(",{}",num(base)),Some(loc_edif),base);
    m.parent=Some(loc_fund);m.zref=base;
    let mut andares = vec![g_fund];
    let mut fund = Vec::new();
    for (i, q) in e.pilares.iter().enumerate() {
        if q.conj.is_none() {
            let a = q.sapata / 2.0;
            fund.push(m.elemento("IFCFOOTING", &format!("S{}", i + 1), [q.x - a, q.x + a, q.y - a, q.y + a, base - q.hs, base], ",.PAD_FOOTING."));
        }
    }
    for (i, c) in e.conjuntas.iter().enumerate() { fund.push(m.elemento("IFCFOOTING", &format!("SC{}", i + 1), [c.x0, c.x1, c.y0, c.y1, base - c.h, base], ",.STRIP_FOOTING.")); }
    for (i, v) in e.fund.iter().enumerate() {
        let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
        let caixa = [a.x.min(b.x) - 0.1, a.x.max(b.x) + 0.1, a.y.min(b.y) - 0.1, a.y.max(b.y) + 0.1, base, base + v.h];
        fund.push(m.elemento("IFCBEAM", &format!("VF{}", i + 1), caixa, ",.BEAM."));
    }
    if !fund.is_empty() { m.relacao("IFCRELCONTAINEDINSPATIALSTRUCTURE", format!("({}),#{g_fund}", refs(&fund))); }

    for (k, piso) in pisos.iter().enumerate() {
        let zb = P + PISO * k as f64;
        let (andar,loc_andar)=lugar(&mut m,"IFCBUILDINGSTOREY",&crate::nome_piso(k),&format!(",{}",num(zb)),Some(loc_edif),zb);
        m.parent=Some(loc_andar);m.zref=zb;
        andares.push(andar);
        let mut dentro: Vec<usize> = Vec::new();
        let mut espacos=Vec::new();
        if !so_estrutura {
        // paredes: os lados das divisões fechadas, unidos por alinhamento
        let mut linhas: Vec<(bool, f64, Vec<(f64, f64)>)> = Vec::new();
        for d in piso.divisoes.iter().filter(|d| fechada(d)) {
            for (vert, pos, a, b) in [(false, d.y, d.x, d.x + d.l), (false, d.y + d.p, d.x, d.x + d.l), (true, d.x, d.y, d.y + d.p), (true, d.x + d.l, d.y, d.y + d.p)] {
                match linhas.iter_mut().find(|l| l.0 == vert && (l.1 - pos).abs() < 0.01) { Some(l) => l.2.push((a, b)), None => linhas.push((vert, pos, vec![(a, b)])) }
            }
        }
        let mut paredes: Vec<(usize, bool, f64, f64, f64)> = Vec::new();
        for (vert, pos, v) in linhas {
            for (a, b) in unir(v) {
                let (u0, u1, f0, f1) = (a - PAR / 2.0, b + PAR / 2.0, pos - PAR / 2.0, pos + PAR / 2.0);
                let c = if vert { [f0, f1, u0, u1, zb, zb + H] } else { [u0, u1, f0, f1, zb, zb + H] };
                let w = m.elemento("IFCWALL", &format!("Parede {}", paredes.len() + 1), c, ",.STANDARD.");
                paredes.push((w, vert, pos, a, b));
                dentro.push(w);
            }
        }
        // vãos com porta ou janela
        let vaos = piso.janelas.iter().map(|j| (&j.de, &j.lado, j.pos, j.largura, false)).chain(piso.portas.iter().map(|q| (&q.de, &q.lado, q.pos, q.largura, true)));
        for (n, (de, lado, u, larg, porta)) in vaos.enumerate() {
            let o = div(piso, de);
            let Some(sg) = segmento(o, lado, u, larg) else { continue };
            let vert = (sg.0 - sg.2).abs() < 1e-6;
            let (pos, a, b) = if vert { (sg.0, sg.1, sg.3) } else { (sg.1, sg.0, sg.2) };
            let Some(&(parede, ..)) = paredes.iter().find(|w| w.1 == vert && (w.2 - pos).abs() < 0.01 && a >= w.3 - 0.01 && b <= w.4 + 0.01) else { continue };
            let z0 = zb + if porta { 0.0 } else if o.tipo == "wc" { 1.6 } else { 1.0 };
            let z1 = zb + 2.2;
            let caixa = |e: f64| if vert { [pos - e, pos + e, a, b, z0, z1] } else { [a, b, pos - e, pos + e, z0, z1] };
            let nome = format!("{} {}", if porta { "Porta" } else { "Janela" }, n + 1);
            let vao = m.elemento("IFCOPENINGELEMENT", &nome, caixa(PAR / 2.0 + 0.01), ",.OPENING.");
            let folha = if porta { m.elemento("IFCDOOR", &nome, caixa(0.02), &format!(",{},{},.DOOR.,$,$", num(z1 - z0), num(larg))) }
                else { m.elemento("IFCWINDOW", &nome, caixa(0.02), &format!(",{},{},.WINDOW.,$,$", num(z1 - z0), num(larg))) };
            m.relacao("IFCRELVOIDSELEMENT", format!("#{parede},#{vao}"));
            m.relacao("IFCRELFILLSELEMENT", format!("#{vao},#{folha}"));
            dentro.push(folha);
        }
        // compartimentos
        for d in &piso.divisoes {
            let forma = m.forma([d.x + PAR / 2.0, d.x + d.l - PAR / 2.0, d.y + PAR / 2.0, d.y + d.p - PAR / 2.0, zb, zb + H]);
            let loc=m.s.add(format!("IFCLOCALPLACEMENT(#{loc_andar},#{})",m.origem));
            let g = m.s.guid();
            let dn = m.dono.clone();
            let tipo=if esquema==Esquema::Ifc2x3{if fechada(d){".INTERNAL."}else{".EXTERNAL."}}else{".SPACE."};
            espacos.push(m.s.add(format!("IFCSPACE('{g}',{dn},{},$,$,#{loc},#{forma},$,.ELEMENT.,{tipo},$)",txt(&d.nome))));
        }
        }
        // estrutura do nível: laje, vigas e os pilares que o atravessam
        let topo = laje_topo(k);
        for (i, l) in e.lajes.iter().enumerate().filter(|l| l.1.nivel == k) { dentro.push(m.elemento("IFCSLAB", &format!("L{}", i + 1), [l.x0, l.x1, l.y0, l.y1, topo - l.h, topo], ",.FLOOR.")); }
        for (i, v) in e.vigas.iter().enumerate().filter(|v| v.1.nivel == k) {
            let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
            // Largura real da secção calculada, não a antiga largura fixa de 20 cm.
            // Extremos nos eixos dos pilares; a ligação física permanece simplificada.
            let t=v.w/2.;
            let caixa=if (a.x-b.x).abs()<1e-6{
                [a.x-t,a.x+t,a.y.min(b.y),a.y.max(b.y),topo-v.h,topo]
            }else{
                [a.x.min(b.x),a.x.max(b.x),a.y-t,a.y+t,topo-v.h,topo]
            };
            dentro.push(m.elemento("IFCBEAM", &format!("V{}", i + 1), caixa, ",.BEAM."));
        }
        for (i, q) in e.pilares.iter().enumerate() {
            let z0 = if k == 0 { base } else { laje_topo(k - 1) };
            if base + q.altura > z0 + 0.1 { let a = q.lado / 2.0; dentro.push(m.elemento("IFCCOLUMN", &format!("P{}", i + 1), [q.x - a, q.x + a, q.y - a, q.y + a, z0, topo.min(base + q.altura)], ",.COLUMN.")); }
        }
        if !dentro.is_empty(){m.relacao("IFCRELCONTAINEDINSPATIALSTRUCTURE",format!("({}),#{andar}",refs(&dentro)));}
        if !espacos.is_empty() { m.relacao("IFCRELAGGREGATES", format!("#{andar},({})", refs(&espacos))); }
    }
    m.relacao("IFCRELAGGREGATES", format!("#{edificio},({})", refs(&andares)));

    // Não anunciar uma MVD (ReferenceView/CoordinationView) que não foi certificada.
    let data=chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S");
    let mut r=format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('PLANTA geometric exchange; MVD not certified'),'2;1');\nFILE_NAME('projecto.ifc','{data}',('PLANTA'),('PLANTA'),'planta','planta','');\nFILE_SCHEMA(('{}'));\nENDSEC;\nDATA;\n",esquema.nome());
    for (i, l) in m.s.linhas.iter().enumerate() { r.push_str(&format!("#{}={l};\n", i + 1)); }
    r.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    r
}

/// Inspecção estrutural do subconjunto STEP emitido. Não é validação EXPRESS completa.
/// Verifica aridade dos tipos que mudam entre IFC2x3/IFC4, ASCII, refs e IDs globais.
pub(crate) fn validar_step(s:&str,esquema:Esquema)->Result<(),String>{
    use std::collections::BTreeSet;
    if !s.is_ascii()||!s.starts_with("ISO-10303-21;")||!s.ends_with("END-ISO-10303-21;\n")||
        !s.contains(&format!("FILE_SCHEMA(('{}'));",esquema.nome())){return Err("STEP: cabeçalho/codificação inválidos".into());}
    let mut ids=BTreeSet::new();let mut refs=Vec::new();let mut gids=BTreeSet::new();
    for line in s.lines().filter(|l|l.starts_with('#')){
        let (n,ent)=line.split_once('=').ok_or("STEP: falta =")?;
        let id=n[1..].parse::<usize>().map_err(|_|"STEP: id inválido")?;
        if id==0||!ids.insert(id){return Err("STEP: id repetido".into());}
        let (tipo,params)=ent.split_once('(').ok_or("STEP: entidade inválida")?;
        let params=params.strip_suffix(");").ok_or("STEP: fim de entidade inválido")?;
        let mut count=1;let mut depth=0i32;let mut quote=false;let bytes=params.as_bytes();let mut i=0;
        while i<bytes.len(){
            match bytes[i]{
                b'\''=>{if quote&&bytes.get(i+1)==Some(&b'\''){i+=2;continue;}quote=!quote;}
                b'(' if !quote=>depth+=1,
                b')' if !quote=>{depth-=1;if depth<0{return Err("STEP: parêntese inválido".into());}},
                b',' if !quote&&depth==0=>count+=1,
                b'#' if !quote=>{let a=i+1;let mut b=a;while bytes.get(b).is_some_and(|v|v.is_ascii_digit()){b+=1;}
                    refs.push(params[a..b].parse::<usize>().map_err(|_|"STEP: referência inválida")?);i=b;continue;}
                _=>{}
            }i+=1;
        }
        if quote||depth!=0{return Err("STEP: expressão incompleta".into());}
        let expected=match tipo{
            "IFCWALL"|"IFCBEAM"|"IFCCOLUMN"|"IFCOPENINGELEMENT"=>Some(if esquema==Esquema::Ifc2x3{8}else{9}),
            "IFCDOOR"|"IFCWINDOW"=>Some(if esquema==Esquema::Ifc2x3{10}else{13}),
            "IFCSPACE"=>Some(11),
            "IFCFOOTING"|"IFCSLAB"=>Some(9),
            "IFCPROJECT"=>Some(9),
            "IFCSITE"=>Some(14),
            "IFCBUILDING"=>Some(12),
            "IFCBUILDINGSTOREY"=>Some(10),
            "IFCRELAGGREGATES"|"IFCRELCONTAINEDINSPATIALSTRUCTURE"|"IFCRELVOIDSELEMENT"|"IFCRELFILLSELEMENT"=>Some(6),
            _=>None
        };
        if expected.is_some_and(|v|v!=count){return Err(format!("STEP: {tipo} tem {count} atributos, esperados {:?}",expected));}
        if expected.is_some(){
            let g=params.strip_prefix('\'').and_then(|p|p.split_once('\'')).map(|v|v.0).ok_or("STEP: falta GlobalId")?;
            if g.len()!=22||!matches!(g.as_bytes()[0],b'0'..=b'3')||!g.bytes().all(|v|v.is_ascii_alphanumeric()||v==b'_'||v==b'$')||!gids.insert(g.to_string()){return Err("STEP: GlobalId inválido/repetido".into());}
        }
    }
    if ids.is_empty()||refs.iter().any(|r|!ids.contains(r)){return Err("STEP: referência inexistente".into());}
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn esquema_e_guid(){
        let p:Projecto=serde_json::from_str(include_str!("../exemplos/t3.json")).unwrap();
        let e=crate::estrutura::calcular(&p);
        for k in [Esquema::Ifc2x3,Esquema::Ifc4] {
            let s=exportar(&p,&e,k);validar_step(&s,k).unwrap();
            assert!(s.contains("IFCWALL("));assert!(s.contains("IFCDOOR("));assert!(s.contains("IFCSPACE("));
            assert!(!s.contains("ReferenceView_V1.2"));
        }
        let mut outro=p.clone();outro.nome.push_str(" outro");
        assert_ne!(namespace(&p),namespace(&outro));
    }
    #[test] fn perfil_estrutural_sem_arquitectura(){
        let p:Projecto=serde_json::from_str(include_str!("../exemplos/t3.json")).unwrap();
        let e=crate::estrutura::calcular(&p);
        for k in [Esquema::Ifc2x3,Esquema::Ifc4]{
            let s=exportar_estrutura(&p,&e,k);
            validar_step(&s,k).unwrap();
            for t in ["IFCCOLUMN(","IFCBEAM(","IFCSLAB(","IFCFOOTING("]{assert!(s.contains(t),"{t}");}
            for t in ["IFCWALL(","IFCDOOR(","IFCWINDOW(","IFCSPACE("]{assert!(!s.contains(t),"{t}");}
        }
    }
    #[test] fn caracteres_step(){assert_eq!(txt("João"),"'Jo\\X2\\00E3\\X0\\o'");assert_eq!(txt("D'Água"),"'D''\\X2\\00C1\\X0\\gua'");}
    #[test] fn guid_22(){assert_eq!(guid_ifc(Uuid::nil()),"0000000000000000000000");assert_eq!(guid_ifc(Uuid::from_u128(u128::MAX)),"3$$$$$$$$$$$$$$$$$$$$$");}
    #[test] fn referencias_invalidas(){
        let s="ISO-10303-21;\nFILE_SCHEMA(('IFC4'));\n#1=IFCAXIS2PLACEMENT3D(#2,$,$);\nEND-ISO-10303-21;\n";
        assert!(validar_step(s,Esquema::Ifc4).is_err());
    }
}
