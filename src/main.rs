//! planta: gera ou lê projectos JSON, valida regras e desenha em SVG.
mod comum;
mod geometria_v2;
mod layout;
mod site;
mod topologia;
mod cad;
#[cfg(feature = "dwg")]
mod dwg;
mod codec_lab;
mod codec_container;
mod nativos;
mod entrega;
mod fem3d;
mod coordenacao;
mod redes;
mod normas_mz;
mod electrica;
mod hidraulica;
mod casa3d;
mod estrutura;
mod normas;
mod verif;
mod armaduras;
mod sapatas;
mod instalacoes;
mod analise;
mod archlang;
mod portico;
mod ifc;
mod opcoes;
mod clima;
mod biblioteca;
mod inspiracao;
mod cortes;
mod secundarios;
mod escada_desenho;
mod escada_estrutura;
mod render;
mod saida;
mod caderno;
mod memoria;
mod desenhos;
mod localizacao;
mod escada;
use serde::Deserialize;
use std::fmt::Write;

#[derive(Deserialize, Clone)]
struct Projecto {
    nome: String,
    terreno: Terreno,
    casa: Ponto,
    divisoes: Vec<Divisao>,
    portas: Vec<Porta>,
    janelas: Vec<Vao>,
    #[serde(default)]
    estrutura: estrutura::Opcoes,
    #[serde(default)]
    identificacao: caderno::Identificacao,
    #[serde(default)]
    localizacao: Option<localizacao::Localizacao>,
    #[serde(default)]
    contexto_mz: Option<normas_mz::Contexto>,
    #[serde(default)]
    clima: clima::Clima,
    #[serde(default)]
    estilo: String,
    /// Persistent project UUID (optional, recommended for BIM revisions).
    #[serde(default)]
    id_bim: Option<String>,
    /// pisos acima do rés-do-chão
    #[serde(default)]
    pisos: Vec<Piso>,
    #[serde(skip)]
    nivel: usize,
}
#[derive(Deserialize, Clone)]
struct Piso { divisoes: Vec<Divisao>, portas: Vec<Porta>, janelas: Vec<Vao> }

impl Projecto {
    fn n_pisos(&self) -> usize { 1 + self.pisos.len() }
    /// O piso `k` visto como um projecto de um só piso (`nivel` guarda qual é).
    fn piso(&self, k: usize) -> Projecto {
        let mut q = self.clone();
        if k > 0 { let a = q.pisos[k - 1].clone(); q.divisoes = a.divisoes; q.portas = a.portas; q.janelas = a.janelas; }
        q.pisos = Vec::new();
        q.nivel = k;
        q
    }
    fn pisos_todos(&self) -> Vec<Projecto> { (0..self.n_pisos()).map(|k| self.piso(k)).collect() }
    fn todas_divisoes(&self) -> impl Iterator<Item = &Divisao> { self.divisoes.iter().chain(self.pisos.iter().flat_map(|a| &a.divisoes)) }
}
fn nome_piso(k: usize) -> String { if k == 0 { "rés-do-chão".into() } else { format!("{k}.º andar") } }
#[derive(Deserialize, Clone, serde::Serialize)]
pub struct Terreno {
    largura: f64, profundidade: f64, recuo_frente: f64, recuo_lado: f64, recuo_fundo: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    area_edificavel: Option<site::AreaEdificavel>,
}
#[derive(Deserialize, Clone)]
struct Ponto { x: f64, y: f64 }
#[derive(Deserialize, Clone)]
struct Divisao { id: String, nome: String, tipo: String, x: f64, y: f64, l: f64, p: f64 }
/// lado: "frente" (y menor), "fundo", "esq", "dir" da divisão `de`
#[derive(Deserialize, Clone)]
struct Vao { de: String, lado: String, pos: f64, largura: f64, #[serde(default)] tipo: Option<String> }
#[derive(Deserialize, Clone)]
struct Porta { de: String, para: String, lado: String, pos: f64, largura: f64, #[serde(default)] tipo: Option<String> }

const E: f64 = 1e-6;
const PAREDE: f64 = 0.15;

/// Extremos do vão em coordenadas da casa; None se não couber na parede.
fn segmento(d: &Divisao, lado: &str, pos: f64, larg: f64) -> Option<(f64, f64, f64, f64)> {
    let comp = if lado == "esq" || lado == "dir" { d.p } else { d.l };
    if pos < -E || larg <= 0.0 || pos + larg > comp + E { return None; }
    Some(match lado {
        "frente" => (d.x + pos, d.y, d.x + pos + larg, d.y),
        "fundo" => (d.x + pos, d.y + d.p, d.x + pos + larg, d.y + d.p),
        "esq" => (d.x, d.y + pos, d.x, d.y + pos + larg),
        "dir" => (d.x + d.l, d.y + pos, d.x + d.l, d.y + pos + larg),
        _ => return None,
    })
}
/// O segmento está sobre o contorno da divisão?
fn no_contorno(d: &Divisao, s: (f64, f64, f64, f64)) -> bool {
    let (x1, y1, x2, y2) = s;
    let dentro_x = x1 >= d.x - E && x2 <= d.x + d.l + E;
    let dentro_y = y1 >= d.y - E && y2 <= d.y + d.p + E;
    if (y1 - y2).abs() < E { dentro_x && ((y1 - d.y).abs() < E || (y1 - d.y - d.p).abs() < E) }
    else { dentro_y && ((x1 - d.x).abs() < E || (x1 - d.x - d.l).abs() < E) }
}
fn fechada(d: &Divisao) -> bool { d.tipo != "varanda" }
/// Parede exterior: nenhuma outra divisão fechada toca no vão.
fn exterior(p: &Projecto, i: usize, s: (f64, f64, f64, f64)) -> bool {
    let (x1, y1, x2, y2) = s;
    !p.divisoes.iter().enumerate().any(|(j, d)| {
        if j == i || !fechada(d) { return false; }
        if (y1 - y2).abs() < E {
            ((y1 - d.y).abs() < E || (y1 - d.y - d.p).abs() < E) && x1.max(d.x) < x2.min(d.x + d.l) - E
        } else {
            ((x1 - d.x).abs() < E || (x1 - d.x - d.l).abs() < E) && y1.max(d.y) < y2.min(d.y + d.p) - E
        }
    })
}

/// Valida cada piso e as regras que ligam os pisos entre si.
fn validar_tudo(p: &Projecto) -> Vec<String> {
    let pisos = p.pisos_todos();
    let mut e = site::validar_projecto(p);
    if p.id_bim.as_ref().is_some_and(|s|uuid::Uuid::parse_str(s).is_err()) { e.push("id_bim deve ser um UUID válido".into()); }
    if !p.estilo.is_empty() && !biblioteca::ESTILOS.iter().any(|x| x.id == p.estilo) { e.push(format!("estilo \"{}\" não existe na biblioteca", p.estilo)); }
    for q in &pisos {
        for (porta, t) in q.portas.iter().map(|v| (true, &v.tipo)).chain(q.janelas.iter().map(|v| (false, &v.tipo))) {
            if let Some(t) = t { if !biblioteca::existe(porta, t) { e.push(format!("tipo de {} \"{t}\" não existe na biblioteca", if porta { "porta" } else { "janela" })); } }
        }
    }
    for (k, q) in pisos.iter().enumerate() {
        e.extend(validar(q).into_iter().map(|m| if pisos.len() > 1 { format!("{}: {m}", nome_piso(k)) } else { m }));
    }
    // REGEU 27: compartimentos de 12 m², contados no fogo inteiro
    let comp: Vec<f64> = p.todas_divisoes().filter(|d| d.tipo == "quarto" || d.tipo == "sala").map(|d| (d.l - PAREDE) * (d.p - PAREDE)).collect();
    let precisa = if comp.len() >= 5 { 2 } else { 1 };
    if comp.iter().filter(|&&a| a >= 12.0 - E).count() < precisa { e.push(format!("faltam {precisa} compartimento(s) com 12 m² ou mais (REGEU 27)")); }
    if pisos.len() > 3 { e.push("o motor só calcula até rés-do-chão e 2 andares".into()); }
    if pisos.len() == 1 { return e; }
    let escadas: Vec<Vec<&Divisao>> = pisos.iter().map(|q| q.divisoes.iter().filter(|d| d.tipo == "escada").collect()).collect();
    if escadas.iter().any(|v| v.len() != 1) { e.push("cada piso tem de ter exactamente uma divisão do tipo \"escada\"".into()); return e; }
    let a = escadas[0][0];
    if escadas.iter().any(|v| (v[0].x - a.x).abs() > E || (v[0].y - a.y).abs() > E || (v[0].l - a.l).abs() > E || (v[0].p - a.p).abs() > E) { e.push("a escada tem de estar na mesma posição e com as mesmas medidas em todos os pisos".into()); }
    if let Err(m) = escada::dimensionar(a) { e.push(m); }
    for k in 1..pisos.len() {
        for d in &pisos[k].divisoes {
            // Cobertura geométrica em planta, não comprovação de apoio estrutural.
            match geometria_v2::area_sem_cobertura(d, &pisos[k - 1].divisoes) {
                Some(a) if a <= 1e-6 => {},
                Some(a) => e.push(format!("{}: {} tem {a:.6} m² sem cobertura no piso inferior (fora do modelo simplificado)", nome_piso(k), d.nome)),
                None => e.push(format!("{}: geometria inválida para verificar cobertura de {}", nome_piso(k), d.nome)),
            }
        }
    }
    e
}

fn validar(p: &Projecto) -> Vec<String> {
    let mut e = Vec::new();
    let t = &p.terreno;
    let achar = |id: &str| p.divisoes.iter().position(|d| d.id == id);
    for (i, d) in p.divisoes.iter().enumerate() {
        if d.l <= 0.0 || d.p <= 0.0 { e.push(format!("{}: medidas inválidas", d.nome)); continue; }
        if achar(&d.id) != Some(i) { e.push(format!("{}: id repetido", d.nome)); }
        let (x, y) = (p.casa.x + d.x, p.casa.y + d.y);
        if x < t.recuo_lado - E || x + d.l > t.largura - t.recuo_lado + E
            || y < t.recuo_frente - E || y + d.p > t.profundidade - t.recuo_fundo + E {
            e.push(format!("{}: fora dos recuos do terreno", d.nome));
        }
        for o in &p.divisoes[i + 1..] {
            if d.x < o.x + o.l - E && o.x < d.x + d.l - E && d.y < o.y + o.p - E && o.y < d.y + d.p - E {
                e.push(format!("{} sobrepõe {}", d.nome, o.nome));
            }
        }
        // REGEU de Moçambique (DL 1976, 1960), lido em cópia não oficial. Medidas livres = eixos - parede.
        let (l, pr) = (d.l - PAREDE, d.p - PAREDE);
        let (a, menor) = (l * pr, l.min(pr));
        match d.tipo.as_str() {
            "quarto" | "sala" => {
                if a < 9.0 - E { e.push(format!("{}: área livre {a:.2} m², mínimo 9 m² (REGEU 27)", d.nome)); }
                if menor < 2.0 - E { e.push(format!("{}: não inscreve um círculo de 2,00 m (REGEU 29)", d.nome)); }
            }
            "cozinha" => if a < 6.0 - E { e.push(format!("{}: área livre {a:.2} m², mínimo 6 m² (REGEU 28)", d.nome)); },
            "corredor" => if menor < 1.20 - E { e.push(format!("{}: largura livre {menor:.2} m, mínimo 1,20 m (REGEU 30)", d.nome)); },
            _ => {}
        }
        if ["quarto", "sala", "cozinha"].contains(&d.tipo.as_str()) {
            // REGEU 31: vãos >= 1/8 da área e >= 1 m² cada. Altura de janela 1,20 m.
            let vaos: Vec<f64> = p.janelas.iter().filter(|j| j.de == d.id).map(|j| j.largura * 1.20).collect();
            let (total, min) = (vaos.iter().sum::<f64>(), a / 8.0);
            if total < min - E { e.push(format!("{}: vãos com {total:.2} m², mínimo {min:.2} m² (REGEU 31)", d.nome)); }
            if vaos.iter().any(|&v| v < 1.0 - E) { e.push(format!("{}: há um vão com menos de 1 m² (REGEU 31)", d.nome)); }
        }
        if ["quarto", "sala", "cozinha", "wc"].contains(&d.tipo.as_str()) {
            let tem = p.janelas.iter().any(|j| j.de == d.id
                && segmento(d, &j.lado, j.pos, j.largura).is_some_and(|s| exterior(p, i, s)));
            if !tem { e.push(format!("{}: sem janela para o exterior", d.nome)); }
        }
    }
    for j in &p.janelas {
        match achar(&j.de) {
            Some(i) if segmento(&p.divisoes[i], &j.lado, j.pos, j.largura).is_some_and(|s| exterior(p, i, s)) => {}
            _ => e.push(format!("janela inválida em '{}' ({})", j.de, j.lado)),
        }
    }
    let mut ligacoes = Vec::new();
    for q in &p.portas {
        let Some(i) = achar(&q.de) else { e.push(format!("porta: divisão '{}' não existe", q.de)); continue };
        let Some(s) = segmento(&p.divisoes[i], &q.lado, q.pos, q.largura) else {
            e.push(format!("porta não cabe na parede de {}", p.divisoes[i].nome)); continue };
        if q.largura < 0.7 - E { e.push(format!("porta estreita em {}", p.divisoes[i].nome)); }
        if q.para == "fora" {
            if !exterior(p, i, s) { e.push(format!("porta para fora em parede interior: {}", q.de)); }
            else if p.nivel > 0 {
                let (mx, my) = ((s.0 + s.2) / 2.0, (s.1 + s.3) / 2.0);
                if !p.divisoes.iter().any(|v| v.tipo == "varanda" && mx >= v.x - E && mx <= v.x + v.l + E && my >= v.y - E && my <= v.y + v.p + E) { e.push(format!("porta para o vazio em {}: falta a varanda", q.de)); }
                else if let Some(v) = p.divisoes.iter().position(|v| v.tipo == "varanda" && mx >= v.x - E && mx <= v.x + v.l + E && my >= v.y - E && my <= v.y + v.p + E) { ligacoes.push((i, v)); }
            }
            else { ligacoes.push((i, usize::MAX)); }
        } else {
            match achar(&q.para) {
                Some(k) if k != i && no_contorno(&p.divisoes[k], s) => ligacoes.push((i, k)),
                _ => e.push(format!("porta {} → {}: as divisões não partilham essa parede", q.de, q.para)),
            }
        }
    }
    // num andar entra-se pela escada
    if p.nivel > 0 { ligacoes.extend(p.divisoes.iter().enumerate().filter(|(_, d)| d.tipo == "escada").map(|(i, _)| (i, usize::MAX))); }
    // Alcance a partir da rua; `sem_quartos` não atravessa quartos.
    let alcance = |sem_quartos: bool| {
        let mut visto = vec![false; p.divisoes.len()];
        let mut fila: Vec<usize> = ligacoes.iter().filter(|l| l.1 == usize::MAX).map(|l| l.0).collect();
        while let Some(i) = fila.pop() {
            if visto[i] { continue; }
            visto[i] = true;
            if sem_quartos && p.divisoes[i].tipo == "quarto" { continue; }
            for &(a, b) in &ligacoes {
                if a == i && b != usize::MAX { fila.push(b); }
                if b == i { fila.push(a); }
            }
        }
        visto
    };
    let todas = alcance(false);
    for (i, d) in p.divisoes.iter().enumerate() {
        if fechada(d) && !todas[i] { e.push(format!("{}: sem acesso desde a entrada", d.nome)); }
    }
    let visitas = alcance(true);
    if p.nivel == 0 && !p.divisoes.iter().enumerate().any(|(i, d)| d.tipo == "wc" && visitas[i]) {
        e.push("nenhum WC acessível a visitas sem passar por um quarto".into());
    }
    e
}

fn desenhar(p: &Projecto) -> String {
    const K: f64 = 40.0; // px por metro
    let t = &p.terreno;
    let (w, h) = (t.largura * K + 120.0, t.profundidade * K + 190.0);
    // a rua fica em baixo
    let px = |x: f64| 60.0 + x * K;
    let py = |y: f64| 80.0 + (t.profundidade - y) * K;
    let mut s = String::new();
    let _ = write!(s, r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="DejaVu Sans, sans-serif" text-anchor="middle"><rect width="100%" height="100%" fill="#fff"/>"##);
    let nome = p.nome.replace('&', "&amp;").replace('<', "&lt;");
    let _ = write!(s, r#"<text x="{}" y="30" font-size="20" font-weight="bold">{nome}</text><text x="{}" y="52" font-size="12">Terreno {:.0} × {:.0} m · estudo preliminar</text>"#, w / 2.0, w / 2.0, t.largura, t.profundidade);
    let rect = |s: &mut String, x: f64, y: f64, l: f64, pr: f64, estilo: &str| {
        let _ = write!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" {estilo}/>"#, px(x), py(y + pr), l * K, pr * K);
    };
    rect(&mut s, 0.0, 0.0, t.largura, t.profundidade, r##"fill="#f3f7ee" stroke="#555" stroke-width="2""##);
    rect(&mut s, t.recuo_lado, t.recuo_frente, t.largura - 2.0 * t.recuo_lado, t.profundidade - t.recuo_frente - t.recuo_fundo, r##"fill="none" stroke="#999" stroke-dasharray="6 5""##);
    site::desenhar_envelope(t,&mut s,px,py,2.0);
    for d in &p.divisoes {
        let estilo = if fechada(d) { r##"fill="#fff" stroke="#111" stroke-width="6""## } else { r##"fill="#eee" stroke="#666" stroke-width="2" stroke-dasharray="5 3""## };
        rect(&mut s, p.casa.x + d.x, p.casa.y + d.y, d.l, d.p, estilo);
    }
    let linha = |s: &mut String, seg: (f64, f64, f64, f64), cor: &str, larg: f64| {
        let _ = write!(s, r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{cor}" stroke-width="{larg}"/>"#,
            px(p.casa.x + seg.0), py(p.casa.y + seg.1), px(p.casa.x + seg.2), py(p.casa.y + seg.3));
    };
    let div = |id: &str| p.divisoes.iter().find(|d| d.id == id).unwrap();
    for j in &p.janelas {
        let g = segmento(div(&j.de), &j.lado, j.pos, j.largura).unwrap();
        linha(&mut s, g, "#fff", 7.0);
        linha(&mut s, g, "#1e78c8", 3.0);
    }
    for q in &p.portas {
        let g = segmento(div(&q.de), &q.lado, q.pos, q.largura).unwrap();
        linha(&mut s, g, "#fff", 8.0);
        linha(&mut s, g, "#b5651d", 2.0);
    }
    for d in &p.divisoes {
        let (cx, cy) = (px(p.casa.x + d.x + d.l / 2.0), py(p.casa.y + d.y + d.p / 2.0));
        if d.tipo == "corredor" {
            let _ = write!(s, r#"<text transform="translate({},{cy}) rotate(-90)" font-size="11">{} {:.2} m</text>"#, cx + 4.0, d.nome, d.l);
        } else {
            let _ = write!(s, r#"<text x="{cx}" y="{}" font-size="13" font-weight="bold">{}</text><text x="{cx}" y="{}" font-size="11">{:.2} × {:.2} m</text><text x="{cx}" y="{}" font-size="11">{:.1} m²</text>"#,
                cy - 10.0, d.nome, cy + 6.0, d.l, d.p, cy + 21.0, d.l * d.p);
        }
    }
    let _ = write!(s, r##"<text x="{}" y="{}" font-size="14" letter-spacing="6">RUA</text><text x="{}" y="{}" font-size="11">Azul: janelas · Castanho: portas/vãos · Verde: área edificável · Tracejado: recuos</text><text x="{}" y="{}" font-size="11">Linhas pelos eixos. Não serve para construir sem revisão técnica.</text></svg>"##,
        w / 2.0, py(0.0) + 30.0, w / 2.0, py(0.0) + 60.0, w / 2.0, py(0.0) + 80.0);
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|v|v=="normas-mz") {
        if let Err(e)=normas_mz::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.get(1).is_some_and(|v|v=="engenharia") {
        if let Err(e)=redes::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.get(1).is_some_and(|v|v=="fem3d") {
        if let Err(e)=fem3d::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.get(1).is_some_and(|v|v=="entregar") {
        if let Err(e)=entrega::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.get(1).is_some_and(|v|v=="codec-lab") {
        if let Err(e)=codec_lab::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.get(1).is_some_and(|v|v=="nativo") {
        if let Err(e)=nativos::cli(&args[2..]){eprintln!("erro: {e}");std::process::exit(2);}
        return;
    }
    if args.len() == 4 && args[1] == "conceber" {
        if let Err(e) = layout::executar(&args[2], &args[3]) { eprintln!("erro: {e}"); std::process::exit(2); }
        return;
    }
    if args.len() == 3 && args[1] == "viabilidade" {
        let pr: analise::Programa = std::fs::read_to_string(&args[2]).map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
            .unwrap_or_else(|e| { eprintln!("erro: {e}"); std::process::exit(2) });
        let r = analise::viabilidade(&pr);
        println!("{}: {}", pr.nome, r.veredicto);
        for l in r.linhas { println!("- {l}"); }
        return;
    }
    if args.len() == 2 && args[1] == "biblioteca" { print!("{}", biblioteca::catalogo()); return; }
    if args.len() == 5 && args[1] == "inspiracao" {
        let (Ok(q), Ok(a)) = (args[2].parse::<u32>(), args[3].parse::<f64>()) else { eprintln!("uso: planta inspiracao quartos area pasta"); std::process::exit(2) };
        let todas = inspiracao::carregar();
        let l = inspiracao::escolher(&todas, q, a, 6);
        let pasta = std::path::Path::new(&args[4]);
        let r = std::fs::create_dir_all(pasta).map_err(Box::<dyn std::error::Error>::from)
            .and_then(|_| saida::folha(&saida::fontes(), pasta, "Plantas de inspiracao", &inspiracao::folha(&l, &format!("Plantas de inspiração · {q} quartos, cerca de {a:.0} m²")), 1.0));
        match r { Ok(_) => print!("{}", inspiracao::texto(&l)), Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
        return;
    }
    if args.len() == 3 && args[1] == "atlas" {
        // 60 plantas por tipologia (T1 a T4), 12 por folha, por área crescente
        let todas = inspiracao::carregar();
        let pasta = std::path::Path::new(&args[2]);
        let fontes = saida::fontes();
        let r = (|| -> Result<(), Box<dyn std::error::Error>> {
            std::fs::create_dir_all(pasta)?;
            for q in 1..=4u32 {
                let mut l: Vec<&inspiracao::Planta> = todas.iter().filter(|p| p.q == q).collect();
                l.sort_by(|a, b| a.area.total_cmp(&b.area));
                let n = l.len().min(60);
                let l: Vec<_> = (0..n).map(|i| l[i * l.len() / n]).collect();
                for (i, g) in l.chunks(12).enumerate() {
                    saida::folha(&fontes, pasta, &format!("atlas T{q} {}", i + 1), &inspiracao::folha(g, &format!("Atlas T{q} · folha {}", i + 1)), 1.0)?;
                }
            }
            Ok(())
        })();
        if let Err(e) = r { eprintln!("{e}"); std::process::exit(1) }
        return;
    }
    if args.len() == 4 && args[1] == "opcoes" {
        if let Err(e) = gerar_opcoes(&args[2], std::path::Path::new(&args[3])) { eprintln!("erro: {e}"); std::process::exit(2); }
        return;
    }
    if args.len() != 3 { eprintln!("uso: planta projecto.json pasta_de_saida | planta viabilidade programa.json | planta opcoes pedido.json pasta | planta conceber pedido.json pasta"); std::process::exit(2); }
    let p: Projecto = std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .unwrap_or_else(|e| { eprintln!("erro: {e}"); std::process::exit(2) });
    let erros = validar_tudo(&p);
    if !erros.is_empty() {
        eprintln!("FALHAS NAS VERIFICAÇÕES PRELIMINARES ({}):", erros.len());
        for e in erros { eprintln!("- {e}"); }
        std::process::exit(1);
    }
    if let Err(e) = gerar(&p, std::path::Path::new(&args[1]).parent().unwrap_or(std::path::Path::new(".")), std::path::Path::new(&args[2])) { eprintln!("erro: {e}"); std::process::exit(2); }
    let area: f64 = p.todas_divisoes().filter(|d| fechada(d)).map(|d| d.l * d.p).sum();
    println!("VERIFICAÇÕES PRELIMINARES EXECUTADAS · área fechada {area:.1} m² · não equivale a aprovação técnica ou municipal");
}

fn gerar_opcoes(pedido: &str, pasta: &std::path::Path) -> saida::R {
    let pd: opcoes::Pedido = serde_json::from_str(&std::fs::read_to_string(pedido)?)?;
    let (us, ops) = opcoes::gerar(&pd)?;
    std::fs::create_dir_all(pasta)?;
    let t = opcoes::texto(&pd, &us, &ops);
    println!("{}\n{t}", pd.nome);
    std::fs::write(pasta.join("Opcoes.txt"), &t)?;
    if ops.is_empty() {
        for nome in ["Opcoes.svg", "Opcoes.png", "Opcoes.pdf"] {
            match std::fs::remove_file(pasta.join(nome)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
    } else {
        saida::folha_opcoes(pasta, &opcoes::desenhar(&pd, &us, &ops))?;
    }
    Ok(())
}

fn gerar(p: &Projecto, origem: &std::path::Path, pasta: &std::path::Path) -> saida::R {
    let sitio = match &p.localizacao { Some(l) => Some(localizacao::carregar(l, origem)?), None => None };
    match &sitio {
        None => println!("REVER: sem \"localizacao\": o caderno sai sem planta de localização e sem norte"),
        Some(s) => {
            let (frente, lado) = (s.lados[0].0, s.lados[1].0);
            if (frente - p.terreno.largura).abs() > 1.0 || (lado - p.terreno.profundidade).abs() > 1.0 {
                println!("REVER: cantos dão frente {frente:.1} m e lado {lado:.1} m, mas o projecto usa {} × {} m", p.terreno.largura, p.terreno.profundidade);
            }
        }
    }
    std::fs::create_dir_all(pasta)?;
    std::fs::write(pasta.join("Topologia.json"), topologia::exportar(p)?)?;
    std::fs::write(pasta.join("Planta.arch"), archlang::exportar(p))?;
    let fontes = saida::fontes();
    let pisos = p.pisos_todos();
    let quartos = p.todas_divisoes().filter(|d| d.tipo == "quarto").count();
    let (mut electricas, mut hidraulicas) = (Vec::new(), Vec::new());
    let (mut quadros, mut loicas_pisos) = (Vec::new(), Vec::new());
    for (k, q) in pisos.iter().enumerate() {
        let suf = if k == 0 { String::new() } else { format!(" andar {k}") };
        saida::folha(&fontes, pasta, &format!("Planta baixa{suf}"), &desenhar(q), 2.0)?;
        let loicas = comum::loicas(q);
        let (electrica, circuitos) = electrica::desenhar(q, &loicas);
        quadros.push(circuitos);
        loicas_pisos.push(loicas.clone());
        saida::folha(&fontes, pasta, &format!("Planta electrica{suf}"), &electrica, 1.0)?;
        let (hidraulica, avisos) = hidraulica::desenhar(q, &loicas, quartos);
        saida::folha(&fontes, pasta, &format!("Planta hidraulica{suf}"), &hidraulica, 1.0)?;
        for a in avisos { println!("AVISO: {a}"); }
        electricas.push(electrica);
        hidraulicas.push(hidraulica);
    }
    normas::escolher(&p.estrutura.norma)?;
    let solo = &p.estrutura.solo;
    if !solo.is_empty() && estrutura::tensao_presumida(solo).is_none() { return Err(format!("solo \"{solo}\" desconhecido").into()); }
    let est = estrutura::calcular(p);
    let f4=ifc::exportar(p,&est,ifc::Esquema::Ifc4);
    let f23=ifc::exportar(p,&est,ifc::Esquema::Ifc2x3);
    ifc::validar_step(&f4,ifc::Esquema::Ifc4)?;
    ifc::validar_step(&f23,ifc::Esquema::Ifc2x3)?;
    std::fs::write(pasta.join("Modelo.ifc"), &f4)?;
    std::fs::write(pasta.join("Modelo_IFC4.ifc"), &f4)?;
    std::fs::write(pasta.join("Modelo_IFC2X3.ifc"), &f23)?;
    cad::exportar(p,&est,&pasta.join("CAD"))?;
    nativos::exportar_estrutura(p,&est,pasta)?;
    fem3d::exportar(&est,pasta)?;
    coordenacao::exportar(p,&est,pasta)?;
    normas_mz::exportar(p,&est,&quadros,pasta)?;
    let estruturais = estrutura::folhas(p, &est);
    for (nome, svg) in &estruturais { saida::folha(&fontes, pasta, nome, svg, 1.0)?; }
    let pormenores = armaduras::pormenores(&p.nome, &est);
    saida::folha(&fontes, pasta, "Pormenores de armaduras", &pormenores, 1.0)?;
    std::fs::write(pasta.join("Mapa de armaduras.csv"), armaduras::csv(&est.mapa))?;
    std::fs::write(pasta.join("Quantidades.csv"), est.csv())?;
    for a in &est.alertas { println!("REVER: {a}"); }
    println!("Estrutura: {} pilares, {} vigas, {} lajes · cargas {:.0} kN = reacções {:.0} kN", est.pilares.len(), est.vigas.len(), est.lajes.len(), est.carga, est.reaccao);
    let pormenor_escada = p.divisoes.iter().find(|d| d.tipo == "escada" && p.n_pisos() > 1)
        .and_then(|d| escada::dimensionar(d).ok()).map(|g| escada_desenho::desenhar(&p.nome, &est, &g)).unwrap_or_default();
    for (nome, s) in &pormenor_escada { saida::folha(&fontes, pasta, nome, s, 1.0)?; }
    let casa = casa3d::construir(p);
    std::fs::write(pasta.join("Casa 3D.glb"), casa.glb())?;
    let vista = render::perspectiva(&casa, p);
    vista.gravar(&pasta.join("Perspectiva.png"))?;
    let fachadas = render::fachadas(&casa, p)?;
    saida::folha(&fontes, pasta, "Fachadas", &fachadas, 1.0)?;
    for a in analise::criticar(p, &est, sitio.as_ref()) { if a.grau == analise::Grau::Critico { println!("CRÍTICO: {}", a.texto); } }
    let em_falta = desenhos::montar(&fontes, pasta, p, &est, &desenhos::Fontes { electricas: &electricas, hidraulicas: &hidraulicas,
        sitio: sitio.as_ref(), estruturais: &estruturais, pormenores: &pormenores, escada: &pormenor_escada, quadros: &quadros, loicas: &loicas_pisos, fachadas: &fachadas, vista: &vista })?;
    if !em_falta.is_empty() { println!("REVER: carimbo sem {} (preencher em \"identificacao\")", em_falta.join(", ")); }
    Ok(())
}
