//! Estudo bioclimático: posição do sol, fachadas, sombreamento, ventilação cruzada e lençol freático.
//! Geometria solar exacta; vento e lençol são dados do local (ou hipóteses, sempre assinaladas).
use crate::caderno::{texto, Pagina, AH, AW, AX, AY};
use crate::localizacao::Sitio;
use crate::memoria::{n, Texto};
use crate::{Divisao, Projecto};
use serde::Deserialize;

#[derive(Deserialize, Clone, Default)]
pub struct Clima {
    #[serde(default)] pub latitude: Option<f64>,
    /// azimute para onde olha a fachada da frente (0 = norte, 90 = nascente)
    #[serde(default)] pub azimute_frente: Option<f64>,
    /// de onde sopra o vento na época quente (0 = norte, 90 = este)
    #[serde(default)] pub vento_verao: Option<f64>,
    /// profundidade do nível da água medida em poço ou sondagem (m)
    #[serde(default)] pub lencol_m: Option<f64>,
}

/// Altura e azimute do sol (graus) à hora solar `h`, para a declinação `dec`.
pub fn sol(lat: f64, dec: f64, h: f64) -> (f64, f64) {
    let (f, d, a) = (lat.to_radians(), dec.to_radians(), ((h - 12.0) * 15.0).to_radians());
    let alt = (f.sin() * d.sin() + f.cos() * d.cos() * a.cos()).asin();
    let az = (-d.cos() * a.sin()).atan2(f.cos() * d.sin() - f.sin() * d.cos() * a.cos());
    (alt.to_degrees(), (az.to_degrees() + 360.0) % 360.0)
}
fn cos_dif(a: f64, b: f64) -> f64 { (a - b).to_radians().cos() }
/// Horas de sol directo numa fachada virada a `az`: (manhã, tarde).
pub fn horas_de_sol(lat: f64, dec: f64, az: f64) -> (f64, f64) {
    let mut r = (0.0, 0.0);
    for i in 0..96 {
        let h = i as f64 * 0.25 + 0.125;
        let (alt, a) = sol(lat, dec, h);
        if alt > 0.0 && cos_dif(a, az) > 0.0 { if h < 12.0 { r.0 += 0.25 } else { r.1 += 0.25 } }
    }
    r
}
pub fn rumo(az: f64) -> &'static str { ["N", "NE", "E", "SE", "S", "SO", "O", "NO"][(((az % 360.0) + 382.5) / 45.0) as usize % 8] }

pub struct Vento { pub az: f64, pub origem: &'static str }
pub struct Estudo { pub lat: f64, pub frente: f64, pub frente_conhecida: bool, pub vento: Vento, pub lencol: Option<f64>, pub lat_conhecida: bool }

pub fn preparar(c: &Clima, sitio: Option<&Sitio>) -> Estudo {
    // azimute da fachada da frente: o indicado, ou o que resulta dos cantos do terreno
    let do_sitio = sitio.map(|s| { let (nx, ny) = s.norte; let (vx, vy) = (0.0, -1.0); ((vx * ny - vy * nx).atan2(vx * nx + vy * ny).to_degrees() + 360.0) % 360.0 });
    let lat_sitio = sitio.map(|s| s.dados.cantos[0][0]);
    let lat = c.latitude.or(lat_sitio).unwrap_or(-25.97);
    let vento = match c.vento_verao {
        Some(az) => Vento { az, origem: "indicado no projecto" },
        None if (lat + 25.97).abs() < 1.5 => Vento { az: 90.0, origem: "Maputo, Outubro a Março (weatherspark.com)" },
        None => Vento { az: 90.0, origem: "HIPÓTESE (este): confirmar o vento dominante no local" },
    };
    Estudo { lat, frente: c.azimute_frente.or(do_sitio).unwrap_or(180.0), frente_conhecida: c.azimute_frente.is_some() || do_sitio.is_some(), vento, lencol: c.lencol_m, lat_conhecida: c.latitude.is_some() || lat_sitio.is_some() }
}
impl Estudo {
    /// Azimute de uma fachada do projecto; `espelho` troca esquerda e direita.
    pub fn azimute(&self, lado: &str, espelho: bool) -> f64 {
        let r = match lado { "frente" => 0.0, "fundo" => 180.0, "esq" => if espelho { -90.0 } else { 90.0 }, _ => if espelho { 90.0 } else { -90.0 } };
        (self.frente + r + 360.0) % 360.0
    }
}

pub struct Compartimento { pub nome: String, pub tipo: String, pub rumos: Vec<&'static str>, pub cruzada: bool, pub apanha_vento: bool, pub sol_tarde: f64, pub nota: f64, pub util_m2: f64 }

/// Avalia os compartimentos habitáveis, tal como estão ou espelhados.
pub fn avaliar(p: &Projecto, e: &Estudo, espelho: bool) -> Vec<Compartimento> {
    let mut r = Vec::new();
    for q in p.pisos_todos() {
        for d in q.divisoes.iter().filter(|d: &&Divisao| ["sala", "quarto", "suite", "cozinha", "escritorio"].contains(&d.tipo.as_str())) {
            let mut azs: Vec<(f64, f64)> = q.janelas.iter().filter(|j| j.de == d.id).map(|j| (e.azimute(&j.lado, espelho), j.largura)).collect();
            azs.extend(q.portas.iter().filter(|x| x.de == d.id && x.para == "fora").map(|x| (e.azimute(&x.lado, espelho), x.largura)));
            let cruzada = azs.iter().any(|a| azs.iter().any(|b| cos_dif(a.0, b.0) < 0.5));
            let apanha_vento = azs.iter().any(|a| cos_dif(a.0, e.vento.az) > 0.5);
            // sol de verão à tarde, por metro de vão
            let larg: f64 = azs.iter().map(|a| a.1).sum::<f64>().max(1e-9);
            let sol_tarde = azs.iter().map(|a| horas_de_sol(e.lat, -23.44 * -e.lat.signum(), a.0).1 * a.1).sum::<f64>() / larg;
            let dorme = d.tipo == "quarto" || d.tipo == "suite";
            let nota = if azs.is_empty() { -5.0 } else { (if cruzada { 3.0 } else { 0.0 }) + (if apanha_vento { 3.0 } else { 0.0 }) - sol_tarde * if dorme { 0.8 } else { 0.4 } };
            let util_m2: f64 = q.janelas.iter().filter(|j| j.de == d.id).map(|j| j.largura * 1.2 * crate::biblioteca::tipo(false, &j.tipo, &p.estilo, true, false).util).sum::<f64>()
                + q.portas.iter().filter(|x| x.de == d.id && x.para == "fora").map(|x| x.largura * 2.2 * crate::biblioteca::tipo(true, &x.tipo, &p.estilo, true, false).util).sum::<f64>();
            r.push(Compartimento { util_m2, nome: d.nome.clone(), tipo: d.tipo.clone(), rumos: azs.iter().map(|a| rumo(a.0)).collect(), cruzada, apanha_vento, sol_tarde, nota });
        }
    }
    r
}

/// Saliência (m) de uma pala para sombrear `altura` metros de vão no dia e hora dados; None se o sol não bate.
pub fn pala(lat: f64, dec: f64, h: f64, az_fachada: f64, altura: f64) -> Option<f64> {
    let (alt, az) = sol(lat, dec, h);
    let c = cos_dif(az, az_fachada);
    (alt > 0.0 && c > 0.05).then(|| altura * c / alt.to_radians().tan())
}

pub fn folhas(p: &Projecto, e: &Estudo) -> Vec<Pagina> {
    let verao = -23.44 * -e.lat.signum();
    let mut x = Texto::novo();
    x.titulo("1. Dados do local");
    x.p(&format!("Latitude {}{}. Fachada da frente virada a {} ({}°){}. Vento da época quente de {}: {}.", n(e.lat, 2), if e.lat_conhecida { "" } else { " (HIPÓTESE: Maputo)" }, rumo(e.frente), n(e.frente, 0), if e.frente_conhecida { "" } else { " — HIPÓTESE: indique os cantos do terreno ou \"azimute_frente\"; sem o norte este estudo não vale" }, rumo(e.vento.az), e.vento.origem));
    x.titulo("2. Percurso do sol");
    let mut l = Vec::new();
    for (nome, dec) in [("Verão", verao), ("Equinócio", 0.0), ("Inverno", -verao)] {
        for h in [9.0, 12.0, 15.0] { let (alt, az) = sol(e.lat, dec, h); l.push(vec![nome.to_string(), format!("{h:.0} h"), format!("{}°", n(alt, 0)), format!("{}° {}", n(az, 0), rumo(az))]); }
    }
    x.tabela(&[1.2, 0.6, 0.8, 1.0], &["Época", "Hora solar", "Altura", "Azimute"], &l);
    x.titulo("3. Fachadas e sombreamento");
    let mut l = Vec::new();
    for (lado, nome) in [("frente", "Frente"), ("fundo", "Fundo"), ("esq", "Esquerda"), ("dir", "Direita")] {
        let az = e.azimute(lado, false);
        let (v, i) = (horas_de_sol(e.lat, verao, az), horas_de_sol(e.lat, -verao, az));
        // hora de referência: a de maior exposição entre o meio-dia e o meio da tarde (ou manhã)
        let pl = [9.0, 12.0, 15.0].iter().filter_map(|&h| pala(e.lat, verao, h, az, 1.2)).fold(0.0, f64::max);
        let conselho = if v.0 + v.1 < 1.0 { "pouco sol".to_string() } else if pl > 1.2 { "sol baixo: ripado vertical ou árvore".to_string() } else { format!("pala de {} m", n(pl.max(0.3), 2)) };
        l.push(vec![nome.to_string(), rumo(az).to_string(), format!("{} + {}", n(v.0, 1), n(v.1, 1)), format!("{} + {}", n(i.0, 1), n(i.1, 1)), conselho]);
    }
    x.tabela(&[0.9, 0.5, 1.1, 1.1, 2.0], &["Fachada", "Rumo", "Verão m+t h", "Inverno m+t", "Janela de 1,2 m"], &l);
    x.titulo("4. Ventilação e calor por compartimento");
    let c = avaliar(p, e, false);
    let sn = |v: bool| if v { "sim" } else { "não" }.to_string();
    let l: Vec<Vec<String>> = c.iter().map(|c| vec![c.nome.clone(), c.rumos.join(" "), sn(c.cruzada), sn(c.apanha_vento), n(c.sol_tarde, 1), n(c.util_m2, 2)]).collect();
    x.tabela(&[1.6, 0.8, 0.7, 0.6, 0.9, 0.8], &["Compartimento", "Vãos", "Cruzada", "Vento", "Sol tarde h", "Abre m²"], &l);
    for c in c.iter().filter(|c| !c.cruzada && c.tipo != "escritorio") { x.p(&format!("· {}: sem ventilação cruzada; abrir um segundo vão noutra parede ou bandeira sobre a porta.", c.nome)); }
    let (a, b): (f64, f64) = (c.iter().map(|c| c.nota).sum(), avaliar(p, e, true).iter().map(|c| c.nota).sum());
    x.p(&if b > a + 1.0 { format!("A planta espelhada (trocar esquerda com direita) comporta-se melhor: {} pontos contra {}.", n(b, 1), n(a, 1)) } else { format!("Espelhar a planta não traz melhoria relevante ({} contra {} pontos).", n(b, 1), n(a, 1)) });
    x.titulo("5. Lençol freático e solo");
    match e.lencol {
        None => x.p("Nível da água desconhecido. Medir antes de decidir: poço de observação ou poços vizinhos, no fim da época das chuvas. Os mapas regionais (British Geological Survey, grelha de 5 km) só servem de primeira indicação."),
        Some(z) => {
            x.f(&format!("Nível da água medido a {} m", n(z, 1)));
            x.p(if z < 2.0 { "Lençol muito alto: sem poços absorventes; fossa estanque e valas rasas ou leito elevado; impermeabilizar fundações e pavimento; capacidade resistente do solo saturado a confirmar por sondagem." }
                else if z < 4.5 { "Lençol pouco profundo: poço absorvente só com pelo menos 1,5 m entre o fundo e a água; preferir valas. Conferir a distância à captação de água." }
                else { "Profundidade compatível com poço absorvente, mantendo 1,5 m entre o fundo e a água e a distância legal às captações." });
        }
    }
    let mut paginas = vec![diagrama(p, e)];
    paginas.extend(x.paginas("CL", "Estudo de sol, ventos e solo", "Arquitectura"));
    paginas
}

/// Implantação com o norte para cima, percurso do sol e vento.
fn diagrama(p: &Projecto, e: &Estudo) -> Pagina {
    let (cx, cy, r) = (AX + AW / 2.0, AY + AH / 2.0, 105.0);
    let polar = |az: f64, d: f64| (cx + d * az.to_radians().sin(), cy - d * az.to_radians().cos());
    let mut s = format!(r##"<circle cx="{cx}" cy="{cy}" r="{r}" fill="none" stroke="#999" stroke-width="0.3"/>"##);
    for (az, l) in [(0.0, "N"), (90.0, "E"), (180.0, "S"), (270.0, "O")] { let (x, y) = polar(az, r + 7.0); texto(&mut s, x, y + 2.0, l, 6.0, "middle", true); }
    // contorno dos compartimentos do rés-do-chão, rodado para o norte
    let d = &p.pisos_todos()[0].divisoes;
    let (x0, x1, y0, y1) = d.iter().fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |a, d| (a.0.min(d.x), a.1.max(d.x + d.l), a.2.min(d.y), a.3.max(d.y + d.p)));
    let k = 70.0 / (x1 - x0).max(y1 - y0);
    s += &format!(r#"<g transform="translate({cx} {cy}) rotate({:.1})">"#, e.frente - 180.0);
    for q in d { s += &format!(r##"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#eee" stroke="#000" stroke-width="0.4"/>"##, (q.x - (x0 + x1) / 2.0) * k, -(q.y + q.p - (y0 + y1) / 2.0) * k, q.l * k, q.p * k); }
    // a frente fica em baixo antes de rodar
    texto(&mut s, 0.0, (y1 - y0) * k / 2.0 + 7.0, "FRENTE", 4.0, "middle", true);
    s += "</g>";
    // percurso do sol: quanto mais alto, mais perto do centro
    let verao = -23.44 * -e.lat.signum();
    for (dec, cor, nome) in [(verao, "#d1495b", "Sol no verão"), (-verao, "#2a6f97", "Sol no inverno")] {
        let pts: Vec<String> = (0..=96).filter_map(|i| { let (alt, az) = sol(e.lat, dec, i as f64 * 0.25); (alt >= 0.0).then(|| { let (x, y) = polar(az, r * (90.0 - alt) / 90.0); format!("{x:.2},{y:.2}") }) }).collect();
        s += &format!(r#"<polyline points="{}" fill="none" stroke="{cor}" stroke-width="1"/>"#, pts.join(" "));
        for h in [8.0, 12.0, 16.0] { let (alt, az) = sol(e.lat, dec, h); if alt > 0.0 { let (x, y) = polar(az, r * (90.0 - alt) / 90.0); s += &format!(r#"<circle cx="{x:.2}" cy="{y:.2}" r="1.8" fill="{cor}"/>"#); texto(&mut s, x, y - 3.0, &format!("{h:.0}h"), 3.5, "middle", false); } }
        texto(&mut s, AX + 8.0, AY + if dec == verao { 12.0 } else { 19.0 }, &format!("● {nome}"), 4.0, "start", true);
        s = s.replacen(&format!(r#"font-weight="bold">● {nome}"#), &format!(r#"font-weight="bold" fill="{cor}">● {nome}"#), 1);
    }
    let ((ax, ay), (bx, by)) = (polar(e.vento.az, r - 2.0), polar(e.vento.az, r - 28.0));
    let ((c1, c2), (d1, d2)) = (polar(e.vento.az + 3.0, r - 21.0), polar(e.vento.az - 3.0, r - 21.0));
    s += &format!(r##"<path d="M{ax:.1},{ay:.1} L{bx:.1},{by:.1} M{c1:.1},{c2:.1} L{bx:.1},{by:.1} L{d1:.1},{d2:.1}" fill="none" stroke="#2a9d5c" stroke-width="1.8"/>"##);
    texto(&mut s, AX + 8.0, AY + 26.0, &format!("→ Vento da época quente: de {}", rumo(e.vento.az)), 4.0, "start", true);
    if !e.frente_conhecida { texto(&mut s, cx, AY + AH - 6.0, "NORTE NÃO CONFIRMADO — diagrama apenas ilustrativo", 4.5, "middle", true); }
    Pagina { codigo: "CL-00".into(), titulo: "Sol e vento sobre a implantação".into(), especialidade: "Arquitectura", escala: "sem escala".into(), corpo: s }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn sol_em_maputo() {
        // ao meio-dia de Junho o sol está a norte, com altura 90 - (25,97 + 23,44)
        let (alt, az) = sol(-25.97, 23.44, 12.0);
        assert!((alt - 40.6).abs() < 0.2 && (az < 0.5 || az > 359.5), "{alt} {az}");
        // de manhã está a nascente
        assert!(sol(-25.97, 0.0, 8.0).1 < 90.0 + 1.0);
        // no inverno a fachada sul não apanha sol; a norte apanha o dia todo
        assert_eq!(horas_de_sol(-25.97, 23.44, 180.0), (0.0, 0.0));
        assert!(horas_de_sol(-25.97, 23.44, 0.0).0 > 4.5);
        assert_eq!(rumo(350.0), "N");
    }
}
