//! Caderno A3 único: capa, índice, carimbo em todas as folhas e um só PDF.
use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
use svg2pdf::usvg;

/// Área de desenho, em mm, dentro da moldura e à esquerda do carimbo.
pub const AX: f64 = 23.0;
pub const AY: f64 = 13.0;
pub const AW: f64 = 310.0;
pub const AH: f64 = 271.0;

#[derive(serde::Deserialize, Default, Clone)]
#[serde(default)]
pub struct Identificacao { pub dono: String, pub local: String, pub projectista: String, pub calculista: String, pub tecnico: String, pub data: String, pub fase: String }

pub struct Pagina { pub codigo: String, pub titulo: String, pub especialidade: &'static str, pub escala: String, pub corpo: String }

pub fn esc(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// Texto em mm.
pub fn texto(s: &mut String, x: f64, y: f64, t: &str, tam: f64, ancora: &str, forte: bool) {
    let _ = write!(s, r#"<text x="{x:.2}" y="{y:.2}" font-size="{tam}" text-anchor="{ancora}" font-weight="{}">{}</text>"#, if forte { "bold" } else { "normal" }, esc(t));
}
pub fn linha(s: &mut String, x1: f64, y1: f64, x2: f64, y2: f64, l: f64, cor: &str) {
    let _ = write!(s, r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{cor}" stroke-width="{l}"/>"#);
}
pub fn rect(s: &mut String, x: f64, y: f64, w: f64, h: f64, estilo: &str) {
    let _ = write!(s, r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" {estilo}/>"#);
}

/// Data de hoje (UTC) em dd/mm/aaaa.
pub fn hoje() -> String {
    let z = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) as i64 + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{d:02}/{m:02}/{}", yoe + era * 400 + i64::from(m <= 2))
}

/// (largura, altura, atributos restantes, interior) de um SVG gerado pelo motor.
fn abrir(svg: &str) -> (f64, f64, String, &str) {
    let fim = svg.find('>').expect("svg");
    let (cab, resto) = (&svg[..fim], &svg[fim + 1..]);
    let attr = |n: &str| { let i = cab.find(&format!(" {n}=\""))? + n.len() + 3; let j = i + cab[i..].find('"')?; Some(&cab[i..j]) };
    let num = |n: &str| attr(n).and_then(|v| v.parse::<f64>().ok()).expect("dimensão");
    let mut extra = String::new();
    for n in ["font-family", "text-anchor", "fill"] { if let Some(v) = attr(n) { let _ = write!(extra, r#" {n}="{v}""#); } }
    (num("width"), num("height"), extra, resto.strip_suffix("</svg>").unwrap_or(resto))
}
pub fn tamanho(svg: &str) -> (f64, f64) { let a = abrir(svg); (a.0, a.1) }

/// Coloca a janela `vb` (pixéis de origem) no rectângulo (mm), sem deformar, encostada ao topo e centrada.
pub fn encaixar(s: &mut String, svg: &str, vb: (f64, f64, f64, f64), x: f64, y: f64, f: f64, w: f64) {
    let (_, _, extra, dentro) = abrir(svg);
    let (lw, lh) = (vb.2 * f, vb.3 * f);
    let _ = write!(s, r##"<svg x="{:.2}" y="{y:.2}" width="{lw:.2}" height="{lh:.2}" viewBox="{} {} {} {}" fill="#000" text-anchor="start"><g{extra}>{dentro}</g></svg>"##, x + (w - lw) / 2.0, vb.0, vb.1, vb.2, vb.3);
}

/// Menor escala normalizada (1:N) em que `larg`×`alt` pixéis, a `px_m` px por metro, cabem em w×h mm.
pub fn escala(px_m: f64, larg: f64, alt: f64, w: f64, h: f64) -> (f64, u32) {
    for n in [20u32, 25, 50, 75, 100, 125, 150, 200, 250, 500] {
        let f = 1000.0 / (px_m * n as f64);
        if larg * f <= w && alt * f <= h { return (f, n); }
    }
    ((w / larg).min(h / alt), 0)
}

pub struct Carimbo<'a> { pub projecto: &'a str, pub id: &'a Identificacao }

fn folha_completa(c: &Carimbo, p: &Pagina, n: usize, total: usize) -> String {
    let mut s = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1190.551" height="841.89" viewBox="0 0 420 297" font-family="DejaVu Sans, sans-serif" fill="#000"><rect width="420" height="297" fill="#fff"/>"##);
    s.push_str(&p.corpo);
    let preto = r##"fill="none" stroke="#000" stroke-width="0.35""##;
    rect(&mut s, 20.0, 10.0, 390.0, 277.0, r##"fill="none" stroke="#000" stroke-width="0.7""##);
    let (x, w) = (336.0, 74.0);
    linha(&mut s, x, 10.0, x, 287.0, 0.7, "#000");
    let m = x + w / 2.0;
    let mut y = 10.0;
    let mut bloco = |s: &mut String, h: f64| { let t = y; y += h; linha(s, x, y, x + w, y, 0.35, "#000"); t };
    let campo = |s: &mut String, t: f64, rotulo: &str, valor: &str| {
        texto(s, x + 2.0, t + 3.2, rotulo, 2.0, "start", false);
        if valor.is_empty() { linha(s, x + 4.0, t + 8.0, x + w - 4.0, t + 8.0, 0.2, "#888"); }
        else { texto(s, x + 4.0, t + 7.6, valor, if valor.chars().count() > 36 { 2.3 } else { 3.0 }, "start", true); }
    };
    let t = bloco(&mut s, 14.0);
    texto(&mut s, m, t + 6.0, "Imprimir em A3, sem ajustar à página", 2.6, "middle", true);
    texto(&mut s, m, t + 11.0, "Cotas em metros · prevalecem sobre a medição", 2.3, "middle", false);
    let t = bloco(&mut s, 34.0);
    texto(&mut s, x + 2.0, t + 4.0, "Revisões", 2.6, "start", true);
    for i in 0..5 { linha(&mut s, x, t + 6.0 + 5.5 * i as f64, x + w, t + 6.0 + 5.5 * i as f64, 0.15, "#888"); }
    for (cx, v) in [(x + 2.0, "Rev."), (x + 12.0, "Data"), (x + 32.0, "Assunto")] { texto(&mut s, cx, t + 9.8, v, 2.2, "start", false); }
    let data = if c.id.data.is_empty() { hoje() } else { c.id.data.clone() };
    for (cx, v) in [(x + 2.0, "0"), (x + 12.0, data.as_str()), (x + 32.0, "Emissão inicial")] { texto(&mut s, cx, t + 15.3, v, 2.2, "start", false); }
    let t = bloco(&mut s, 30.0);
    campo(&mut s, t, "Projecto", c.projecto);
    campo(&mut s, t + 10.0, "Local", &c.id.local);
    campo(&mut s, t + 20.0, "Dono da obra", &c.id.dono);
    let t = bloco(&mut s, 45.0);
    campo(&mut s, t, "Projectou", &c.id.projectista);
    campo(&mut s, t + 11.0, "Calculou", &c.id.calculista);
    campo(&mut s, t + 22.0, "Técnico responsável (nome e n.º de inscrição)", &c.id.tecnico);
    texto(&mut s, x + 2.0, t + 37.0, "Assinatura", 2.0, "start", false);
    linha(&mut s, x + 18.0, t + 41.0, x + w - 4.0, t + 41.0, 0.2, "#888");
    let t = bloco(&mut s, 24.0);
    texto(&mut s, x + 2.0, t + 3.2, "Fase", 2.0, "start", false);
    texto(&mut s, m, t + 11.0, if c.id.fase.is_empty() { "ESTUDO PRÉVIO" } else { &c.id.fase }, 5.0, "middle", true);
    texto(&mut s, m, t + 16.5, "Não serve para construir sem revisão", 2.4, "middle", false);
    texto(&mut s, m, t + 20.0, "e assinatura de técnico inscrito", 2.4, "middle", false);
    let t = bloco(&mut s, 24.0);
    texto(&mut s, x + 2.0, t + 3.2, "Desenho", 2.0, "start", false);
    let partes = quebrar(&p.titulo, 28);
    for (i, l) in partes.iter().take(3).enumerate() { texto(&mut s, x + 4.0, t + 9.5 + 5.0 * i as f64, l, 3.8, "start", true); }
    let t = bloco(&mut s, 12.0);
    campo(&mut s, t, "Especialidade", p.especialidade);
    let t = bloco(&mut s, 12.0);
    campo(&mut s, t, "Escala", &p.escala);
    linha(&mut s, m, t, m, t + 12.0, 0.35, "#000");
    texto(&mut s, m + 2.0, t + 3.2, "Data", 2.0, "start", false);
    texto(&mut s, m + 2.0, t + 7.6, &data, 3.0, "start", true);
    let restante = 287.0 - y;
    texto(&mut s, x + 2.0, y + 3.2, "Folha", 2.0, "start", false);
    texto(&mut s, m, y + restante / 2.0 + 3.0, &p.codigo, 9.0, "middle", true);
    texto(&mut s, m, y + restante - 6.0, &format!("{n} de {total}"), 3.2, "middle", false);
    rect(&mut s, x, 10.0, w, 277.0, preto);
    s.push_str("</svg>");
    s
}

/// Parte um texto em linhas de no máximo `n` caracteres.
pub fn quebrar(t: &str, n: usize) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in t.split_whitespace() {
        match v.last_mut() {
            Some(l) if l.chars().count() + 1 + p.chars().count() <= n => { l.push(' '); l.push_str(p); }
            _ => v.push(p.to_string()),
        }
    }
    v
}

/// Grava um PDF A3 com uma página por folha.
pub fn gravar(fontes: &Arc<usvg::fontdb::Database>, caminho: &Path, c: &Carimbo, paginas: &[&Pagina]) -> crate::saida::R {
    let mut op = usvg::Options::default();
    op.fontdb = fontes.clone();
    let mut alloc = Ref::new(1);
    let catalogo = alloc.bump();
    let arvore_id = alloc.bump();
    let (w, h) = (1190.551f32, 841.89f32);
    let mut pdf = Pdf::new();
    let mut ids = Vec::new();
    for (i, p) in paginas.iter().enumerate() {
        let svg = folha_completa(c, p, i + 1, paginas.len());
        let arvore = usvg::Tree::from_str(&svg, &op)?;
        let (chunk, xref) = svg2pdf::to_chunk(&arvore, svg2pdf::ConversionOptions::default()).map_err(|e| format!("pdf: {e}"))?;
        let mut mapa = std::collections::HashMap::new();
        let chunk = chunk.renumber(|old| *mapa.entry(old).or_insert_with(|| alloc.bump()));
        let xref = mapa[&xref];
        let (pagina, conteudo) = (alloc.bump(), alloc.bump());
        ids.push(pagina);
        let nome = Name(b"S");
        let mut pg = pdf.page(pagina);
        pg.media_box(Rect::new(0.0, 0.0, w, h)).parent(arvore_id).contents(conteudo);
        pg.resources().x_objects().pair(nome, xref);
        pg.finish();
        let mut ct = Content::new();
        ct.save_state().transform([w, 0.0, 0.0, h, 0.0, 0.0]).x_object(nome).restore_state();
        pdf.stream(conteudo, &ct.finish());
        pdf.extend(&chunk);
    }
    pdf.catalog(catalogo).pages(arvore_id);
    pdf.pages(arvore_id).count(ids.len() as i32).kids(ids.iter().copied());
    std::fs::write(caminho, pdf.finish())?;
    Ok(())
}
