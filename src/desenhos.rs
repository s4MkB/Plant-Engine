//! Folhas do caderno: capa, índice, implantação, planta cotada, mapa de vãos e montagem.
use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;
use base64::Engine;
use svg2pdf::usvg;
use crate::caderno::{self, encaixar, escala, linha, rect, tamanho, texto, Carimbo, Pagina, AH, AW, AX, AY};
use crate::comum::envolvente;
use crate::estrutura::Estrutura;
use crate::localizacao::{self, Sitio};
use crate::render::Imagem;
use crate::{escada, fechada, memoria, nome_piso, segmento, Divisao, Projecto, PAREDE};
use crate::escada::PISO;

pub struct Fontes<'a> { pub electricas: &'a [String], pub hidraulicas: &'a [String], pub estruturais: &'a [(String, String)],
    pub pormenores: &'a str, pub escada: &'a [(&'static str, String)], pub quadros: &'a [Vec<crate::electrica::Circuito>], pub loicas: &'a [Vec<crate::comum::Loica>], pub fachadas: &'a str, pub vista: &'a Imagem, pub sitio: Option<&'a Sitio> }

fn n2(v: f64) -> String { format!("{v:.2}").replace('.', ",") }
fn div<'a>(p: &'a Projecto, id: &str) -> &'a Divisao { p.divisoes.iter().find(|d| d.id == id).expect("divisão") }
fn pagina(codigo: &str, titulo: &str, especialidade: &'static str, escala: String, corpo: String) -> Pagina {
    Pagina { codigo: codigo.into(), titulo: titulo.into(), especialidade, escala, corpo }
}
fn rotulo_escala(n: u32) -> String { if n == 0 { "sem escala".into() } else { format!("1:{n}") } }

/// Um vão do projecto: segmento, largura, altura, porta, exterior e código no mapa.
struct Vao { nivel: usize, seg: (f64, f64, f64, f64), larg: f64, alt: f64, peitoril: f64, porta: bool, ext: bool, cod: String, div: String, para: String, tipo: &'static crate::biblioteca::Tipo }

/// Vãos de todos os pisos, com códigos comuns.
fn vaos(projecto: &Projecto) -> Vec<Vao> {
    let mut v: Vec<Vao> = Vec::new();
    for p in &projecto.pisos_todos() {
    for q in &p.portas {
        let seg = segmento(div(p, &q.de), &q.lado, q.pos, q.largura).unwrap();
        v.push(Vao { nivel: p.nivel, seg, larg: q.largura, alt: 2.20, peitoril: 0.0, porta: true, ext: q.para == "fora", cod: String::new(), div: q.de.clone(), para: q.para.clone(), tipo: crate::biblioteca::tipo(true, &q.tipo, &projecto.estilo, q.para == "fora", false) });
    }
    for j in &p.janelas {
        let d = div(p, &j.de);
        let seg = segmento(d, &j.lado, j.pos, j.largura).unwrap();
        // mesmas alturas do modelo 3D
        let na_varanda = p.divisoes.iter().any(|a| a.tipo == "varanda" && j.lado == "frente" && seg.0 >= a.x && seg.2 <= a.x + a.l && (a.y + a.p - seg.1).abs() < 1e-6);
        let peitoril = if d.tipo == "wc" { 1.6 } else if na_varanda { 0.9 } else { 1.0 };
        v.push(Vao { nivel: p.nivel, seg, larg: j.largura, alt: 2.2 - peitoril, peitoril, porta: false, ext: true, cod: String::new(), div: j.de.clone(), para: "fora".into(), tipo: crate::biblioteca::tipo(false, &j.tipo, &projecto.estilo, true, d.tipo == "wc") });
    }
    }
    // mesmo tipo = mesma largura, altura e situação
    for porta in [true, false] {
        let chave = |a: &Vao| (a.larg, a.alt, a.ext, a.tipo.id);
        let mut tipos: Vec<(f64, f64, bool, &str)> = v.iter().filter(|a| a.porta == porta).map(chave).collect();
        tipos.sort_by(|a, b| b.2.cmp(&a.2).then(b.0.total_cmp(&a.0)).then(b.1.total_cmp(&a.1)).then(a.3.cmp(b.3)));
        tipos.dedup();
        for a in v.iter_mut().filter(|a| a.porta == porta) {
            let i = tipos.iter().position(|t| *t == chave(a)).unwrap();
            a.cod = format!("{}{}", if porta { "P" } else { "J" }, i + 1);
        }
    }
    v
}

/// Transformação metros → mm (y para cima).
struct Vista { f: f64, ox: f64, oy: f64 }
impl Vista {
    fn nova(area: (f64, f64, f64, f64), margem: f64) -> (Vista, u32) {
        let (w, h) = (area.2 - area.0, area.3 - area.1);
        let n = [20u32, 25, 50, 75, 100, 125, 150, 200, 250, 500, 1000].into_iter()
            .find(|&n| w * 1000.0 / n as f64 + 2.0 * margem <= AW && h * 1000.0 / n as f64 + 2.0 * margem <= AH).unwrap_or(1000);
        let f = 1000.0 / n as f64;
        (Vista { f, ox: AX + (AW - w * f) / 2.0 - area.0 * f, oy: AY + (AH - h * f) / 2.0 + area.3 * f }, n)
    }
    fn x(&self, v: f64) -> f64 { self.ox + v * self.f }
    fn y(&self, v: f64) -> f64 { self.oy - v * self.f }
    fn linha(&self, s: &mut String, a: (f64, f64), b: (f64, f64), l: f64, cor: &str) { linha(s, self.x(a.0), self.y(a.1), self.x(b.0), self.y(b.1), l, cor); }
    fn caixa(&self, s: &mut String, x: f64, y: f64, l: f64, p: f64, estilo: &str) { rect(s, self.x(x), self.y(y + p), l * self.f, p * self.f, estilo); }
}

/// Cadeia de cotas horizontal (`em` = y em mm) ou vertical (`em` = x em mm).
fn cotas(s: &mut String, v: &Vista, pts: &[f64], vert: bool, em: f64) {
    if pts.len() < 2 { return; }
    let pos = |a: f64| if vert { v.y(a) } else { v.x(a) };
    let (a, b) = (pos(pts[0]), pos(pts[pts.len() - 1]));
    if vert { linha(s, em, a, em, b, 0.18, "#000"); } else { linha(s, a, em, b, em, 0.18, "#000"); }
    for &q in pts { let c = pos(q); if vert { linha(s, em - 1.0, c + 1.0, em + 1.0, c - 1.0, 0.35, "#000"); } else { linha(s, c - 1.0, em + 1.0, c + 1.0, em - 1.0, 0.35, "#000"); } }
    for w in pts.windows(2) {
        let m = (pos(w[0]) + pos(w[1])) / 2.0;
        let t = n2(w[1] - w[0]);
        if vert { let _ = write!(s, r#"<text transform="translate({:.2},{m:.2}) rotate(-90)" font-size="2.6" text-anchor="middle">{t}</text>"#, em - 1.0); }
        else { texto(s, m, em - 1.0, &t, 2.6, "middle", false); }
    }
}

fn unicos(mut v: Vec<f64>) -> Vec<f64> { v.sort_by(f64::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < 0.05); v }

/// Planta de arquitectura com eixos (os dos pilares), cotas, áreas, níveis e códigos dos vãos.
fn planta(projecto: &Projecto, e: &Estrutura, k: usize) -> Pagina {
    let p = &projecto.piso(k);
    let (x0, y0, x1, y1) = envolvente(projecto);
    let ymin = projecto.todas_divisoes().fold(y0, |a, d| a.min(d.y));
    let (v, escala) = Vista::nova((x0, ymin, x1, y1), 32.0);
    let mut s = String::new();
    let xs = unicos(e.pilares.iter().map(|q| q.x).collect());
    let ys = unicos(e.pilares.iter().map(|q| q.y).collect());
    let bolha = |s: &mut String, x: f64, y: f64, t: &str| { let _ = write!(s, r##"<circle cx="{x:.2}" cy="{y:.2}" r="3.2" fill="#fff" stroke="#c00" stroke-width="0.3"/>"##); texto(s, x, y + 1.1, t, 3.0, "middle", true); };
    let (topo, fundo, esq, dir) = (v.y(y1) - 22.0, v.y(ymin) + 22.0, v.x(x0) - 22.0, v.x(x1) + 22.0);
    for (i, &x) in xs.iter().enumerate() {
        linha(&mut s, v.x(x), topo + 3.0, v.x(x), fundo - 3.0, 0.1, "#e59a9a");
        let t = ((b'A' + (i % 26) as u8) as char).to_string();
        bolha(&mut s, v.x(x), topo, &t); bolha(&mut s, v.x(x), fundo, &t);
    }
    for (i, &y) in ys.iter().enumerate() {
        linha(&mut s, esq + 3.0, v.y(y), dir - 3.0, v.y(y), 0.1, "#e59a9a");
        bolha(&mut s, esq, v.y(y), &(i + 1).to_string()); bolha(&mut s, dir, v.y(y), &(i + 1).to_string());
    }
    cotas(&mut s, &v, &xs, false, v.y(y1) - 13.0);
    cotas(&mut s, &v, &[xs[0], xs[xs.len() - 1]], false, v.y(y1) - 7.0);
    cotas(&mut s, &v, &ys, true, v.x(x0) - 13.0);
    cotas(&mut s, &v, &[ys[0], ys[ys.len() - 1]], true, v.x(x0) - 7.0);
    let (ca, cb) = crate::cortes::posicoes(projecto);
    for (nome, a, b) in [("A", (v.x(ca), topo + 9.0), (v.x(ca), fundo - 9.0)), ("B", (esq + 9.0, v.y(cb)), (dir - 9.0, v.y(cb)))] {
        let _ = write!(s, r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#1b5e20" stroke-width="0.35" stroke-dasharray="6 1.5 1 1.5"/>"##, a.0, a.1, b.0, b.1);
        for q in [a, b] { let _ = write!(s, r##"<circle cx="{:.2}" cy="{:.2}" r="2.6" fill="#1b5e20"/>"##, q.0, q.1); let _ = write!(s, r##"<text x="{:.2}" y="{:.2}" font-size="3" fill="#fff" text-anchor="middle" font-weight="bold">{nome}</text>"##, q.0, q.1 + 1.0); }
    }
    let esp = PAREDE * v.f;
    for d in &p.divisoes {
        if fechada(d) { v.caixa(&mut s, d.x, d.y, d.l, d.p, &format!(r##"fill="none" stroke="#111" stroke-width="{esp:.2}" stroke-linejoin="miter""##)); }
        else { v.caixa(&mut s, d.x, d.y, d.l, d.p, r##"fill="none" stroke="#444" stroke-width="0.25" stroke-dasharray="2 1""##); }
    }
    for d in p.divisoes.iter().filter(|d| d.tipo == "escada") { escada_planta(&mut s, &v, d, k + 1 < projecto.n_pisos(), k > 0); }
    for a in vaos(projecto).into_iter().filter(|a| a.nivel == k) {
        let g = a.seg;
        let horiz = (g.1 - g.3).abs() < 1e-6;
        v.linha(&mut s, (g.0, g.1), (g.2, g.3), esp + 0.3, "#fff");
        // lado para onde a porta abre ou onde se escreve o código
        let alvo = if a.porta && a.para != "fora" { div(p, &a.para) } else { div(p, &a.div) };
        let sinal = if horiz { if alvo.y + alvo.p / 2.0 > g.1 { 1.0 } else { -1.0 } } else if alvo.x + alvo.l / 2.0 > g.0 { 1.0 } else { -1.0 };
        let (nx, ny) = if horiz { (0.0, sinal) } else { (sinal, 0.0) };
        use crate::biblioteca::Abre;
        if a.porta && a.tipo.abre == Abre::Correr {
            // duas folhas desencontradas
            let m = ((g.0 + g.2) / 2.0, (g.1 + g.3) / 2.0);
            v.linha(&mut s, (g.0 + nx * 0.03, g.1 + ny * 0.03), (m.0 + nx * 0.03, m.1 + ny * 0.03), 0.5, "#000");
            v.linha(&mut s, (m.0 - nx * 0.03, m.1 - ny * 0.03), (g.2 - nx * 0.03, g.3 - ny * 0.03), 0.5, "#000");
        } else if a.porta && a.tipo.abre == Abre::Fole {
            let n = 6;
            for i in 0..n { let q = |i: usize| { let f = i as f64 / n as f64; let o = if i % 2 == 1 { 0.18 } else { 0.0 }; (g.0 + (g.2 - g.0) * f + nx * o, g.1 + (g.3 - g.1) * f + ny * o) }; v.linha(&mut s, q(i), q(i + 1), 0.35, "#000"); }
        } else if a.porta {
            let ponta = (g.0 + nx * a.larg, g.1 + ny * a.larg);
            v.linha(&mut s, (g.0, g.1), ponta, 0.5, "#000");
            let cruzado = (ponta.0 - g.0) * (g.3 - g.1) - (ponta.1 - g.1) * (g.2 - g.0);
            let r = a.larg * v.f;
            let _ = write!(s, r##"<path d="M{:.2},{:.2} A{r:.2},{r:.2} 0 0 {} {:.2},{:.2}" fill="none" stroke="#000" stroke-width="0.18"/>"##, v.x(ponta.0), v.y(ponta.1), if cruzado > 0.0 { 1 } else { 0 }, v.x(g.2), v.y(g.3));
        } else {
            for k in [-0.5, 0.0, 0.5] { v.linha(&mut s, (g.0 + nx * k * PAREDE, g.1 + ny * k * PAREDE), (g.2 + nx * k * PAREDE, g.3 + ny * k * PAREDE), 0.18, "#000"); }
        }
        let fora = if a.porta { 0.0 } else { 1.0 };
        let (mx, my) = ((g.0 + g.2) / 2.0, (g.1 + g.3) / 2.0);
        let dist = if a.porta { 0.28 } else { 0.32 };
        let (tx, ty) = (v.x(mx + nx * dist * (1.0 - 2.0 * fora)), v.y(my + ny * dist * (1.0 - 2.0 * fora)));
        let _ = write!(s, r##"<rect x="{:.2}" y="{:.2}" width="7" height="3.6" rx="1.8" fill="#fff" stroke="#1565c0" stroke-width="0.2"/>"##, tx - 3.5, ty - 1.8);
        texto(&mut s, tx, ty + 1.0, &a.cod, 2.5, "middle", true);
    }
    for d in &p.divisoes {
        let (cx, cy) = (v.x(d.x + d.l / 2.0), v.y(d.y + d.p / 2.0));
        let a = if fechada(d) { (d.l - PAREDE) * (d.p - PAREDE) } else { d.l * d.p };
        let nivel = format!("+{}", n2(if fechada(d) { 0.30 } else { 0.28 } + PISO * k as f64));
        if d.tipo == "escada" {
            texto(&mut s, cx, v.y(d.y) - 2.0, &format!("ESCADA · {nivel}"), 2.6, "middle", true);
        } else if d.l < 1.6 {
            let _ = write!(s, r#"<text transform="translate({:.2},{cy:.2}) rotate(-90)" font-size="3" text-anchor="middle" font-weight="bold">{} · {} m² · {nivel}</text>"#, cx + 1.0, d.nome.to_uppercase(), n2(a));
        } else {
            texto(&mut s, cx, cy - 2.0, &d.nome.to_uppercase(), 3.1, "middle", true);
            texto(&mut s, cx, cy + 2.2, &format!("A = {} m²", n2(a)), 2.7, "middle", false);
            texto(&mut s, cx, cy + 6.0, &format!("▽ {nivel}"), 2.4, "middle", false);
        }
    }
    let nota = "Eixos pelos centros dos pilares. Paredes de 15 cm centradas nas linhas das divisões. Áreas livres entre paredes. Nível ±0,00: terreno junto à casa. Vãos: ver mapa.";
    let linhas = caderno::quebrar(nota, 28);
    for (i, l) in linhas.iter().enumerate() { texto(&mut s, AX + 3.0, AY + AH - 3.6 * (linhas.len() - i) as f64, l, 2.3, "start", false); }
    let titulo = if projecto.n_pisos() == 1 { "Planta cotada".to_string() } else { format!("Planta cotada · {}", nome_piso(k)) };
    pagina("A-02", &titulo, "Arquitectura", rotulo_escala(escala), s)
}

/// Degraus, sentido de subida e legenda da escada.
fn escada_planta(s: &mut String, v: &Vista, d: &Divisao, sobe: bool, desce: bool) {
    let Ok(e) = escada::dimensionar(d) else { return };
    let degraus = e.degraus();
    for &(u0, u1, v0, v1, _) in &degraus {
        let (a, b) = (e.xy(u0, v0), e.xy(u1, v1));
        v.caixa(s, a.0.min(b.0), a.1.min(b.1), (b.0 - a.0).abs(), (b.1 - a.1).abs(), r##"fill="none" stroke="#000" stroke-width="0.18""##);
    }
    let (primeiro, ultimo) = (degraus[0], degraus[degraus.len() - 1]);
    let meio = (e.largura / 2.0, (primeiro.3 + ultimo.3 - e.largura) / 2.0 + 0.0);
    let pat = degraus[degraus.len() / 2];
    let um = (pat.0 + pat.1) / 2.0;
    let pts = [e.xy(primeiro.0, meio.0), e.xy(um, meio.0), e.xy(um, ultimo.2 + e.largura / 2.0), e.xy(ultimo.0, ultimo.2 + e.largura / 2.0)];
    for w in pts.windows(2) { v.linha(s, w[0], w[1], 0.3, "#c00"); }
    let q = pts[0];
    let _ = write!(s, r##"<circle cx="{:.2}" cy="{:.2}" r="0.9" fill="#c00"/>"##, v.x(q.0), v.y(q.1));
    let fim = pts[3];
    let dir = if e.ao_longo_y { (0.0, -1.0) } else { (-1.0, 0.0) };
    for lado in [-1.0, 1.0] { v.linha(s, fim, (fim.0 - dir.0 * 0.18 + dir.1 * lado * 0.1, fim.1 - dir.1 * 0.18 + dir.0 * lado * 0.1), 0.3, "#c00"); }
    let c = e.xy(um, (e.largura + ultimo.2) / 2.0 + 0.0);
    texto(s, v.x(c.0), v.y(c.1) + 1.0, &format!("{}{}{} esp. {} × {}", if sobe { "SOBE" } else { "" }, if sobe && desce { "/" } else { "" }, if desce { "DESCE" } else { "" }, n2(e.espelho), n2(e.cobertor)), 2.0, "middle", false);
}

fn implantacao(p: &Projecto, sitio: Option<&Sitio>) -> Pagina {
    let t = &p.terreno;
    let (x0, y0, x1, y1) = envolvente(p);
    let ymin = p.divisoes.iter().fold(y0, |a, d| a.min(d.y));
    let (cx, cy) = (p.casa.x, p.casa.y);
    let (v, escala) = Vista::nova((0.0, 0.0, t.largura, t.profundidade), 14.0);
    let mut s = String::new();
    v.caixa(&mut s, 0.0, 0.0, t.largura, t.profundidade, r##"fill="#f3f7ee" stroke="#000" stroke-width="0.6""##);
    v.caixa(&mut s, t.recuo_lado, t.recuo_frente, t.largura - 2.0 * t.recuo_lado, t.profundidade - t.recuo_frente - t.recuo_fundo, r##"fill="none" stroke="#888" stroke-width="0.25" stroke-dasharray="2 1.5""##);
    crate::site::desenhar_envelope(t,&mut s,|x|v.x(x),|y|v.y(y),0.5);
    for d in p.todas_divisoes() { v.caixa(&mut s, cx + d.x, cy + d.y, d.l, d.p, if fechada(d) { r##"fill="#c9c9c9" stroke="#c9c9c9" stroke-width="0.3""## } else { r##"fill="#e6e6e6" stroke="#666" stroke-width="0.25""## }); }
    texto(&mut s, v.x(cx + (x0 + x1) / 2.0), v.y(cy + (y0 + y1) / 2.0), "HABITAÇÃO", 3.6, "middle", true);
    texto(&mut s, v.x(cx + (x0 + x1) / 2.0), v.y(cy + (y0 + y1) / 2.0) + 5.0, "▽ +0,30", 2.8, "middle", false);
    cotas(&mut s, &v, &[0.0, t.largura], false, v.y(t.profundidade) - 6.0);
    cotas(&mut s, &v, &unicos(vec![0.0, cx + x0, cx + x1, t.largura]), false, v.y(cy + y1) - 4.0);
    cotas(&mut s, &v, &[0.0, t.profundidade], true, v.x(0.0) - 6.0);
    cotas(&mut s, &v, &unicos(vec![0.0, cy + ymin, cy + y1, t.profundidade]), true, v.x(t.largura) + 8.0);
    texto(&mut s, v.x(t.largura / 2.0), v.y(0.0) + 8.0, "RUA", 4.5, "middle", true);
    // ocupação conta o rés-do-chão; a construção soma todos os pisos
    let fech: f64 = p.divisoes.iter().filter(|d| fechada(d)).map(|d| d.l * d.p).sum();
    let var: f64 = p.divisoes.iter().filter(|d| !fechada(d)).map(|d| d.l * d.p).sum();
    let construida: f64 = p.todas_divisoes().filter(|d| fechada(d)).map(|d| d.l * d.p).sum();
    let lote = t.largura * t.profundidade;
    let mut y = AY + 14.0;
    texto(&mut s, AX + 4.0, y, "Quadro de áreas", 3.6, "start", true);
    for (a, b) in [("Terreno", format!("{} m²", n2(lote))), ("Implantação", format!("{} m²", n2(fech))), ("Construção (pisos)", format!("{} m²", n2(construida))), ("Varandas", format!("{} m²", n2(var))), ("Ocupação", format!("{} %", n2((fech + var) / lote * 100.0)))] {
        y += 6.0; texto(&mut s, AX + 4.0, y, a, 3.0, "start", false); texto(&mut s, AX + 56.0, y, &b, 3.0, "end", false);
    }
    y += 10.0;
    if t.area_edificavel.is_some() {
        texto(&mut s, AX + 4.0, y, "Verde: área edificável.", 2.7, "start", false); y += 4.5;
        texto(&mut s, AX + 4.0, y, "Vazios: exclusões.", 2.7, "start", false); y += 4.5;
    }
    if let Some(q) = sitio { localizacao::seta_norte(&mut s, AX + AW - 20.0, AY + 22.0, q.norte); }
    for l in [if sitio.is_some() { "Norte: ver seta." } else { "Norte: por indicar." }, "Limites e cotas do terreno: por", "levantar no local."] { texto(&mut s, AX + 4.0, y, l, 2.7, "start", false); y += 4.5; }
    pagina("A-01", "Implantação", "Arquitectura", rotulo_escala(escala), s)
}

fn mapa_vaos(p: &Projecto) -> Pagina {
    let mut s = String::new();
    let todos = vaos(p);
    let mut y = AY + 10.0;
    for (porta, titulo) in [(true, "Portas"), (false, "Janelas")] {
        texto(&mut s, AX + 4.0, y, titulo, 4.5, "start", true);
        y += 5.0;
        let mut cods: Vec<&Vao> = todos.iter().filter(|a| a.porta == porta).collect();
        cods.sort_by_key(|a| a.cod[1..].parse::<u32>().unwrap_or(0));
        cods.dedup_by(|a, b| a.cod == b.cod);
        let larg_col = (AW - 8.0) / cods.len().max(7) as f64;
        const K: f64 = 16.0; // 1:62,5 no esquema
        for (i, a) in cods.iter().enumerate() {
            let x = AX + 4.0 + larg_col * i as f64;
            let meio = x + larg_col / 2.0;
            rect(&mut s, x, y, larg_col, 80.0, r##"fill="none" stroke="#000" stroke-width="0.25""##);
            texto(&mut s, meio, y + 6.0, &a.cod, 4.5, "middle", true);
            let (w, h) = (a.larg * K, a.alt * K);
            let base = y + 48.0;
            crate::biblioteca::alcado(&mut s, a.tipo, meio - w / 2.0, base, w, h);
            let qt = todos.iter().filter(|b| b.cod == a.cod).count();
            let pisos = p.pisos_todos();
            let onde: Vec<String> = todos.iter().filter(|b| b.cod == a.cod).map(|b| div(&pisos[b.nivel], &b.div).nome.clone()).collect();
            let mut linhas = vec![a.tipo.nome.to_string(), format!("{} × {} m", n2(a.larg), n2(a.alt)), format!("Quantidade: {qt}"),
                if porta { if a.ext { "Exterior".into() } else { "Interior".into() } } else { format!("Peitoril {} m", n2(a.peitoril)) }];
            let mut sitios = onde.clone(); sitios.sort(); sitios.dedup();
            linhas.extend(caderno::quebrar(&sitios.join(", "), (larg_col / 1.35) as usize));
            for (j, l) in linhas.iter().take(8).enumerate() { texto(&mut s, meio, base + 6.0 + 3.8 * j as f64, l, 2.4, "middle", j == 0); }
        }
        y += 92.0;
    }
    texto(&mut s, AX + 4.0, y, "Portas: madeira; a exterior maciça com fechadura de segurança. Janelas: alumínio e vidro, com rede mosquiteira.", 3.0, "start", false);
    texto(&mut s, AX + 4.0, y + 5.0, "Materiais propostos, a confirmar. Medir os vãos em obra antes de encomendar.", 3.0, "start", false);
    pagina("A-03", "Mapa de vãos", "Arquitectura", "sem escala".into(), s)
}

/// Desenho gerado pelo motor, à escala; a legenda (depois de `<!--corte:y-->`) fica ao lado.
fn folha_motor(codigo: &str, titulo: &str, esp: &'static str, svg: &str, px_m: f64) -> Pagina {
    let (w, h) = tamanho(svg);
    let corte = svg.split("<!--corte:").nth(1).and_then(|r| r.split("-->").next()).and_then(|v| v.parse::<f64>().ok());
    let mut s = String::new();
    let n = if let Some(c) = corte {
        let larg_leg = 132.0;
        let (f, n) = escala(px_m, w, c, AW - larg_leg - 4.0, AH - 4.0);
        encaixar(&mut s, svg, (0.0, 0.0, w, c), AX, AY + 2.0, f, AW - larg_leg - 4.0);
        let lw = w.min(960.0) - 40.0;
        let fl = (larg_leg / lw).min((AH - 30.0) / (h - c));
        encaixar(&mut s, svg, (40.0, c, lw, h - c), AX + AW - larg_leg - 2.0, AY + 20.0, fl, larg_leg);
        n
    } else {
        let (f, n) = escala(px_m, w, h, AW - 4.0, AH - 4.0);
        encaixar(&mut s, svg, (0.0, 0.0, w, h), AX + 2.0, AY + 2.0, f, AW - 4.0);
        n
    };
    pagina(codigo, titulo, esp, rotulo_escala(n), s)
}

/// Pormenores em duas colunas por folha, cortando só entre desenhos.
fn folhas_pormenores(svg: &str) -> Vec<Pagina> {
    let (w, h) = tamanho(svg);
    let mut cortes: Vec<f64> = svg.split("<!--cortes:").nth(1).and_then(|r| r.split("-->").next()).map(|l| l.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
    cortes.push(h);
    let col = (AW - 8.0) / 2.0;
    let f = col / w;
    let alt = (AH - 4.0) / f;
    let mut fatias: Vec<(f64, f64)> = Vec::new();
    let mut ini = 0.0;
    while ini < h - 1.0 {
        let fim = cortes.iter().copied().filter(|&c| c > ini + 1.0 && c <= ini + alt).fold(f64::NAN, f64::max);
        let fim = if fim.is_nan() { (ini + alt).min(h) } else { fim };
        fatias.push((ini, fim));
        ini = fim;
    }
    let total = fatias.len().div_ceil(2);
    fatias.chunks(2).enumerate().map(|(i, par)| {
        let mut s = String::new();
        for (j, &(a, b)) in par.iter().enumerate() { encaixar(&mut s, svg, (0.0, a, w, b - a), AX + 2.0 + j as f64 * (col + 4.0), AY + 2.0, f, col); }
        linha(&mut s, AX + AW / 2.0, AY + 4.0, AX + AW / 2.0, AY + AH - 4.0, 0.15, "#aaa");
        pagina(&format!("S-{:02}", 3 + i), &if total > 1 { format!("Pormenores de armaduras ({}/{total})", i + 1) } else { "Pormenores de armaduras".into() }, "Estabilidade", "sem escala".into(), s)
    }).collect()
}

fn imagem(s: &mut String, img: &Imagem, x: f64, y: f64, w: f64) -> Result<f64, Box<dyn std::error::Error>> {
    let h = w * img.h as f64 / img.w as f64;
    let b64 = base64::engine::general_purpose::STANDARD.encode(img.png()?);
    write!(s, r#"<image x="{x}" y="{y}" width="{w}" height="{h}" href="data:image/png;base64,{b64}"/>"#)?;
    Ok(h)
}

/// Gera o caderno e as duas memórias em PDF; devolve os campos do carimbo por preencher.
pub fn montar(fontes: &Arc<usvg::fontdb::Database>, pasta: &Path, p: &Projecto, e: &Estrutura, f: &Fontes) -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
    let id = &p.identificacao;
    let mut capa = String::new();
    texto(&mut capa, AX + AW / 2.0, AY + 20.0, &p.nome.to_uppercase(), 13.0, "middle", true);
    let quartos = p.todas_divisoes().filter(|d| d.tipo == "quarto").count();
    texto(&mut capa, AX + AW / 2.0, AY + 30.0, &format!("Habitação unifamiliar T{quartos} · arquitectura, estabilidade e instalações"), 4.5, "middle", false);
    let h = imagem(&mut capa, f.vista, AX + 15.0, AY + 40.0, AW - 30.0)?;
    texto(&mut capa, AX + AW / 2.0, AY + 40.0 + h + 12.0, if id.local.is_empty() { "Local: por indicar" } else { &id.local }, 5.0, "middle", true);
    texto(&mut capa, AX + AW / 2.0, AY + 40.0 + h + 20.0, "Imagem ilustrativa do modelo 3D. Os acabamentos podem variar.", 3.0, "middle", false);

    let mut md = memoria::descritiva(p, e, f.sitio);
    md.push(memoria::termo(p));
    if let Some(q) = f.sitio { md.extend(localizacao::folhas(q)); }
    let mc = memoria::calculo(p, e);

    let mut vista = String::new();
    imagem(&mut vista, f.vista, AX + 3.0, AY + 30.0, AW - 6.0)?;

    // fachadas: quatro vistas de 1600×800 px, duas por folha
    let k = crate::render::escala_fachada(p);
    let alcados: Vec<Pagina> = (0..2).map(|i| {
        let (fe, n) = escala(k, 1600.0, 1600.0, AW - 4.0, AH - 4.0);
        let mut s = String::new();
        encaixar(&mut s, f.fachadas, (0.0, 1600.0 * i as f64, 1600.0, 1596.0), AX + 2.0, AY + 2.0, fe, AW - 4.0);
        pagina(&format!("A-0{}", 4 + i), if i == 0 { "Alçados: principal e direito" } else { "Alçados: posterior e esquerdo" }, "Arquitectura", rotulo_escala(n), s)
    }).collect();

    let mut corpo: Vec<Pagina> = md;
    let nn = p.n_pisos();
    let andar = |k: usize| if nn == 1 { String::new() } else { format!(" · {}", nome_piso(k)) };
    corpo.push(implantacao(p, f.sitio));
    for k in 0..nn { corpo.push(planta(p, e, k)); }
    corpo.push(mapa_vaos(p));
    corpo.extend(crate::cortes::folhas(p, e));
    corpo.extend(alcados);
    corpo.push(pagina("A-06", "Vista 3D", "Arquitectura", "sem escala".into(), vista));
    for (k, x) in f.hidraulicas.iter().enumerate() { corpo.push(folha_motor("H-01", &format!("Águas e esgotos{}", andar(k)), "Hidráulica", x, 75.0)); }
    for (k, x) in f.electricas.iter().enumerate() { corpo.push(folha_motor("E-01", &format!("Planta eléctrica{}", andar(k)), "Electricidade", x, 100.0)); }
    let (fund, planos) = f.estruturais.split_last().expect("plantas estruturais");
    corpo.push(folha_motor("S-01", "Planta de fundações", "Estabilidade", &fund.1, 100.0));
    for (k, x) in planos.iter().enumerate() {
        let t = if nn == 1 { "Planta estrutural".to_string() } else if k + 1 == nn { "Estrutura · laje de cobertura".to_string() } else { format!("Estrutura · tecto do {}", nome_piso(k)) };
        corpo.push(folha_motor("S-02", &t, "Estabilidade", &x.1, 100.0));
    }
    corpo.extend(folhas_pormenores(f.pormenores));
    for (i, ((_, s), (t, k))) in f.escada.iter().zip([("Escada: 1.º lanço", crate::escada_desenho::K), ("Escada: 2.º lanço", crate::escada_desenho::K), ("Escada: planta, cortes e vigas", 230.0), ("Escada: mapa de ferros", 0.0)]).enumerate() {
        let mut pg = folha_motor(["S-09", "S-10", "S-11", "S-12"][i], t, "Estabilidade", s, if k > 0.0 { k } else { 100.0 });
        if k == 0.0 { pg.escala = "sem escala".into(); }
        corpo.push(pg);
    }
    corpo.extend(mc);
    corpo.extend(crate::instalacoes::electrica(p, f.quadros));
    corpo.extend(crate::instalacoes::hidraulica(p, f.loicas));
    corpo.extend(crate::biblioteca::folhas(&p.estilo));
    corpo.extend(crate::clima::folhas(p, &crate::clima::preparar(&p.clima, f.sitio)));
    corpo.extend(crate::analise::folhas(p, e, f.sitio));

    // numeração seguida por especialidade
    let mut conta = std::collections::HashMap::new();
    for q in corpo.iter_mut() {
        let prefixo = q.codigo.split('-').next().unwrap_or("").to_string();
        if ["A", "H", "E", "S"].contains(&prefixo.as_str()) {
            let n = conta.entry(prefixo.clone()).or_insert(0);
            *n += 1;
            q.codigo = format!("{prefixo}-{:02}", *n);
        }
    }
    // índice: capa (1) e índice (2) antecedem o resto
    let mut ind = String::new();
    texto(&mut ind, AX + 6.0, AY + 12.0, "Índice", 7.0, "start", true);
    let mut y = AY + 24.0;
    let cab = |s: &mut String, y: f64, x: f64| { for (dx, t) in [(0.0, "Folha"), (16.0, "Código"), (36.0, "Título"), (132.0, "Escala")] { texto(s, x + dx, y, t, 3.0, "start", true); } linha(s, x, y + 2.0, x + 148.0, y + 2.0, 0.3, "#000"); };
    let mut x = AX + 6.0;
    cab(&mut ind, y, x);
    y += 7.0;
    let mut todas: Vec<(String, String, String)> = vec![("C-01".into(), "Capa".into(), "-".into()), ("C-02".into(), "Índice".into(), "-".into())];
    todas.extend(corpo.iter().map(|q| (q.codigo.clone(), q.titulo.clone(), q.escala.replace("sem escala", "-"))));
    for (i, (c, t, es)) in todas.iter().enumerate() {
        if y > AY + AH - 6.0 { x += 156.0; y = AY + 24.0; cab(&mut ind, y, x); y += 7.0; }
        texto(&mut ind, x, y, &(i + 1).to_string(), 2.8, "start", false);
        texto(&mut ind, x + 16.0, y, c, 2.8, "start", true);
        texto(&mut ind, x + 36.0, y, t, 2.8, "start", false);
        texto(&mut ind, x + 132.0, y, es, 2.8, "start", false);
        linha(&mut ind, x, y + 1.8, x + 148.0, y + 1.8, 0.1, "#bbb");
        y += 6.4;
    }

    let capa = pagina("C-01", "Capa", "Geral", "sem escala".into(), capa);
    let indice = pagina("C-02", "Índice", "Geral", "sem escala".into(), ind);
    let todas: Vec<&Pagina> = [&capa, &indice].into_iter().chain(&corpo).collect();
    let c = Carimbo { projecto: &p.nome, id };
    caderno::gravar(fontes, &pasta.join(format!("Caderno {}.pdf", p.nome)), &c, &todas)?;
    for (prefixo, nome) in [("MD-", "Memoria descritiva"), ("MC-", "Memoria de calculo"), ("ME-", "Memoria de calculo electrica"), ("MH-", "Memoria de calculo hidraulica"), ("CL-", "Estudo de sol e ventos"), ("AC-", "Analise critica")] {
        let so: Vec<&Pagina> = corpo.iter().filter(|q| q.codigo.starts_with(prefixo)).collect();
        caderno::gravar(fontes, &pasta.join(format!("{nome}.pdf")), &c, &so)?;
    }
    let so: Vec<&Pagina> = corpo.iter().filter(|q| q.titulo.starts_with("Corte ")).collect();
    caderno::gravar(fontes, &pasta.join("Cortes.pdf"), &c, &so)?;
    let mut falta = Vec::new();
    for (v, n) in [(&id.local, "local"), (&id.dono, "dono da obra"), (&id.projectista, "projectista"), (&id.calculista, "calculista"), (&id.tecnico, "técnico responsável")] {
        if v.is_empty() { falta.push(n); }
    }
    Ok(falta)
}
