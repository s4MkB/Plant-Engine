//! Texto em folhas A3 de duas colunas: memória descritiva e memória de cálculo.
use crate::caderno::{linha, quebrar, rect, texto, Pagina, AH, AW, AX, AY};
use crate::estrutura::{flexao, Estrutura, BETAO, PILAR_H, REVEST};
use crate::{fechada, nome_piso, Projecto, PAREDE};

const COL: f64 = (AW - 10.0) / 2.0;
const F: f64 = 2.9;
const ENT: f64 = 4.3;

pub struct Texto { paginas: Vec<String>, col: usize, y: f64 }
impl Texto {
    pub(crate) fn novo() -> Texto { Texto { paginas: vec![String::new()], col: 0, y: AY + 6.0 } }
    fn x(&self) -> f64 { AX + 2.0 + self.col as f64 * (COL + 8.0) }
    fn reservar(&mut self, h: f64) {
        if self.y + h <= AY + AH - 2.0 { return; }
        if self.col == 0 { self.col = 1; } else { self.col = 0; self.paginas.push(String::new()); }
        self.y = AY + 6.0;
    }
    fn s(&mut self) -> &mut String { self.paginas.last_mut().unwrap() }
    pub(crate) fn titulo(&mut self, t: &str) {
        self.reservar(22.0);
        self.y += 3.0;
        let (x, y) = (self.x(), self.y);
        texto(self.s(), x, y, t, 4.0, "start", true);
        linha(self.s(), x, y + 1.6, x + COL, y + 1.6, 0.3, "#000");
        self.y += 7.5;
    }
    pub(crate) fn p(&mut self, t: &str) {
        for l in quebrar(t, (COL / (F * 0.57)) as usize) {
            self.reservar(ENT);
            let (x, y) = (self.x(), self.y);
            texto(self.s(), x, y, &l, F, "start", false);
            self.y += ENT;
        }
        self.y += 1.5;
    }
    /// Fórmula ou conta, em linha própria e recuada.
    pub(crate) fn f(&mut self, t: &str) {
        self.reservar(ENT);
        let (x, y) = (self.x() + 5.0, self.y);
        texto(self.s(), x, y, t, F, "start", false);
        self.y += ENT;
    }
    /// `larg` são proporções das colunas; o cabeçalho repete-se ao mudar de coluna.
    pub(crate) fn tabela(&mut self, larg: &[f64], cab: &[&str], linhas: &[Vec<String>]) {
        let total: f64 = larg.iter().sum();
        let tam = 2.5;
        let cabecalho = |t: &mut Texto| {
            let (mut x, y) = (t.x(), t.y);
            rect(t.s(), x, y - 3.4, COL, 4.8, r##"fill="#e8e8e8""##);
            for (c, l) in cab.iter().zip(larg) { texto(t.s(), x + 1.0, y, c, tam, "start", true); x += l / total * COL; }
            t.y += 4.8;
        };
        self.reservar(16.0);
        cabecalho(self);
        for l in linhas {
            let (antes, col) = (self.paginas.len(), self.col);
            self.reservar(4.4);
            if antes != self.paginas.len() || col != self.col { cabecalho(self); }
            let (mut x, y) = (self.x(), self.y);
            for (c, w) in l.iter().zip(larg) { texto(self.s(), x + 1.0, y, c, tam, "start", false); x += w / total * COL; }
            let x = self.x();
            linha(self.s(), x, y + 1.3, x + COL, y + 1.3, 0.1, "#999");
            self.y += 4.4;
        }
        self.y += 3.0;
    }
    pub(crate) fn paginas(self, prefixo: &str, titulo: &str, especialidade: &'static str) -> Vec<Pagina> {
        let n = self.paginas.len();
        self.paginas.into_iter().enumerate().map(|(i, mut corpo)| {
            linha(&mut corpo, AX + 2.0 + COL + 4.0, AY + 3.0, AX + 2.0 + COL + 4.0, AY + AH - 3.0, 0.15, "#aaa");
            Pagina { codigo: format!("{prefixo}-{:02}", i + 1), titulo: if n > 1 { format!("{titulo} ({}/{n})", i + 1) } else { titulo.to_string() }, especialidade, escala: "sem escala".into(), corpo }
        }).collect()
    }
}

pub(crate) fn n(v: f64, c: usize) -> String { format!("{v:.c$}").replace('.', ",") }
fn mm2(m: f64) -> String { n(m * 1e4, 2) }
fn livre(d: &crate::Divisao) -> f64 { (d.l - PAREDE) * (d.p - PAREDE) }
fn solo_origem(p: &Projecto) -> String {
    if p.estrutura.sigma_adm_kpa.is_some() { "valor indicado nos dados do projecto, sem relatório de ensaio anexo".into() }
    else if !p.estrutura.solo.is_empty() { format!("valor presumido para \"{}\", a confirmar por ensaio", p.estrutura.solo.replace('_', " ")) }
    else { "valor assumido pelo programa, sem qualquer informação do terreno".into() }
}

pub fn descritiva(p: &Projecto, e: &Estrutura, sitio: Option<&crate::localizacao::Sitio>) -> Vec<Pagina> {
    let id = &p.identificacao;
    let t = &p.terreno;
    let ou = |v: &str| if v.is_empty() { "por indicar".to_string() } else { v.to_string() };
    let fech: Vec<_> = p.todas_divisoes().filter(|d| fechada(d)).collect();
    let bruta: f64 = fech.iter().map(|d| d.l * d.p).sum();
    let util: f64 = fech.iter().map(|d| livre(d)).sum();
    let varandas: f64 = p.todas_divisoes().filter(|d| !fechada(d)).map(|d| d.l * d.p).sum();
    let implantada: f64 = p.divisoes.iter().map(|d| d.l * d.p).sum();
    let quartos = p.todas_divisoes().filter(|d| d.tipo == "quarto").count();
    let nn = p.n_pisos();
    let pisos_txt = if nn == 1 { "de um piso".to_string() } else { format!("de {nn} pisos (rés-do-chão e {} andar(es))", nn - 1) };
    let mut x = Texto::novo();
    x.titulo("1. Objecto");
    x.p(&format!("A presente memória descreve o estudo prévio de \"{}\", habitação unifamiliar {pisos_txt}, tipologia T{quartos}, com cobertura em laje. Reúne a arquitectura, o pré-dimensionamento da estrutura em betão armado e o esquema das instalações de electricidade, águas e esgotos.", p.nome));
    x.tabela(&[1.0, 2.0], &["Identificação", ""], &[
        vec!["Dono da obra".into(), ou(&id.dono)], vec!["Local".into(), ou(&id.local)],
        vec!["Autor do projecto".into(), ou(&id.projectista)], vec!["Técnico responsável".into(), ou(&id.tecnico)]]);
    x.titulo("2. Terreno e implantação");
    x.p(&format!("Terreno de {} × {} m ({} m²). Recuos considerados: {} m à frente, {} m de cada lado e {} m ao fundo. Os limites e as cotas do terreno não foram levantados: devem ser confirmados no local antes da implantação.", n(t.largura, 2), n(t.profundidade, 2), n(t.largura * t.profundidade, 0), n(t.recuo_frente, 2), n(t.recuo_lado, 2), n(t.recuo_fundo, 2)));
    match sitio {
        Some(q) => { let g = q.centro_geo(); x.p(&format!("Localização: centro do terreno em {:.6}, {:.6} (WGS84); área entre os cantos indicados {} m². Ver plantas L-01 e L-02.{}", g.0, g.1, n(q.area, 0), if q.dados.ficticio { " DADOS FICTÍCIOS, DE EXEMPLO." } else { "" })); }
        None => x.p("Localização e orientação por indicar."),
    }
    x.tabela(&[2.0, 1.0], &["Área", "Valor"], &[
        vec!["Área coberta fechada (pelos eixos)".into(), format!("{} m²", n(bruta, 1))],
        vec!["Área útil (sem paredes)".into(), format!("{} m²", n(util, 1))],
        vec!["Varandas".into(), format!("{} m²", n(varandas, 1))],
        vec!["Ocupação do terreno".into(), format!("{} %", n(implantada / (t.largura * t.profundidade) * 100.0, 1))]]);
    x.titulo("3. Programa e verificação do REGEU");
    x.p("Verificação feita pelo programa segundo o Regulamento Geral das Edificações Urbanas de Moçambique (1960), lido em cópia não oficial. Áreas medidas entre faces de parede. A luz natural exige vãos com pelo menos 1/8 da área do compartimento (artigo 31).");
    let pisos = p.pisos_todos();
    let linhas: Vec<Vec<String>> = pisos.iter().flat_map(|q| q.divisoes.iter().map(move |d| (q, d))).filter(|(_, d)| fechada(d)).map(|(q, d)| {
        let vaos: f64 = q.janelas.iter().filter(|j| j.de == d.id).map(|j| j.largura * if d.tipo == "wc" { 0.6 } else { 1.2 }).sum::<f64>() + 0.0;
        let exig = ["quarto", "sala", "cozinha"].contains(&d.tipo.as_str());
        vec![if nn == 1 { d.nome.clone() } else { format!("{} · {}", d.nome, if q.nivel == 0 { "r/c".to_string() } else { nome_piso(q.nivel) }) }, format!("{} × {}", n(d.l - PAREDE, 2), n(d.p - PAREDE, 2)), n(livre(d), 2), n(vaos, 2), if exig { n(livre(d) / 8.0, 2) } else { "-".into() }]
    }).collect();
    x.tabela(&[2.2, 1.4, 0.9, 0.9, 0.9], &["Compartimento", "Livre (m)", "Área m²", "Vãos m²", "Mín. m²"], &linhas);
    x.p("Mínimos verificados: quartos e salas 9 m² e círculo de 2,00 m (artigos 27 e 29); cozinha 6 m² (artigo 28); corredores 1,20 m (artigo 30). O pé-direito do modelo é de 2,80 m. As restantes exigências do regulamento não são verificadas pelo programa.");
    x.titulo("4. Solução construtiva");
    x.p(&format!("Fundações directas em sapatas de betão armado (conjuntas onde as isoladas se sobreporiam), ligadas por vigas de fundação de 20 cm de largura. Pilares e vigas de betão armado {} com aço {}. Lajes maciças de {} cm; cobertura com platibanda. Paredes de alvenaria de blocos com 15 cm, rebocadas nas duas faces.", e.norma.betao, e.norma.aco, n(e.h_laje * 100.0, 0)));
    x.p("Sobre os vãos deve haver lintéis apoiados pelo menos 20 cm de cada lado, e as paredes devem ser ligadas aos pilares.");
    if let Some(s) = &e.escada {
        x.p(&format!("Escada interior em betão armado, de dois lanços de {} m de largura e patamar: {} espelhos de {} cm e cobertores de {} cm por piso (2e + c = {} cm). Prever guarda com pelo menos 0,90 m e corrimão. Dimensões definidas por critérios de boa prática, não verificadas contra o artigo do REGEU.", n(s.largura, 2), 2 * (s.n + 1), n(s.e * 100.0, 1), n(s.b * 100.0, 0), n((2.0 * s.e + s.b) * 100.0, 1)));
    }
    x.titulo("5. Acabamentos propostos (a confirmar pelo dono da obra)");
    x.tabela(&[1.0, 2.0], &["Elemento", "Proposta"], &[
        vec!["Pavimentos".into(), "Mosaico cerâmico; antiderrapante nos WC e varandas".into()],
        vec!["Paredes".into(), "Reboco e tinta; azulejo nas zonas húmidas".into()],
        vec!["Tectos".into(), "Reboco da laje e tinta".into()],
        vec!["Caixilharia".into(), "Alumínio e vidro, com rede mosquiteira".into()],
        vec!["Portas".into(), "Madeira; a exterior com fechadura de segurança".into()],
        vec!["Cobertura".into(), "Impermeabilização com pendente mínima de 2 %".into()]]);
    x.titulo("6. Instalações de águas e esgotos");
    x.p("Água da rede com contador, bomba e reservatório; água quente por termoacumulador. Esgoto das louças para caixas de inspecção, fossa séptica e poço absorvente, com caixa de gordura na cozinha. Pluviais separados do esgoto. As dimensões da fossa e do poço são provisórias: o poço exige ensaio de infiltração, distância a furos de água e verificação do nível freático.");
    x.titulo("7. Instalação eléctrica");
    x.p("Alimentação monofásica a 230 V, 50 Hz, com quadro junto à entrada, circuitos separados de iluminação, tomadas e equipamentos, diferenciais de 30 mA e ligação à terra. A potência a contratar, a secção da entrada e a queda de tensão ficam por calcular.");
    x.titulo("8. Por completar antes do licenciamento");
    for l in ["Levantamento topográfico e confirmação do título de uso da terra.", "Estudo do solo e do nível freático.", "Cortes construtivos e pormenores.", "Projecto de estabilidade e das instalações assinado por técnicos inscritos.", "Requisitos do município do local da obra."] { x.p(&format!("· {l}")); }
    x.paginas("MD", "Memória descritiva e justificativa", "Geral")
}

pub fn calculo(p: &Projecto, e: &Estrutura) -> Vec<Pagina> {
    let no = &e.norma;
    let c = e.recobrimento;
    let h = e.h_laje;
    let g = BETAO * h + REVEST;
    let nn = p.n_pisos();
    let ms = |m: (u32, f64)| format!("Ø{}//{}", m.0, n(m.1, 2));
    let area = |fi: u32| std::f64::consts::PI * (fi as f64 / 2000.0).powi(2);
    let mut x = Texto::novo();
    x.titulo("1. Objecto e regulamentos");
    x.p(&format!("Pré-dimensionamento da estrutura de betão armado de \"{}\". Regulamentos de referência: {}. Método dos estados limites: resistência (estado limite último) e, em utilização, flecha e abertura de fendas.", p.nome, no.nome));
    x.p("Não é um projecto de estabilidade. O sismo e o vento entram como forças estáticas em pórticos planos (sem análise dinâmica) e nada dispensa a revisão e assinatura de um engenheiro civil inscrito.");
    x.titulo("2. Materiais");
    x.tabela(&[2.0, 1.0], &["Propriedade", "Valor"], &[
        vec!["Betão".into(), no.betao.to_string()], vec!["Aço".into(), no.aco.to_string()],
        vec!["Tensão de cálculo do betão no bloco".into(), format!("{} MPa", n(no.sigma_c / 1000.0, 2))],
        vec!["Tensão de cálculo do aço fsyd".into(), format!("{} MPa", n(no.fyd / 1000.0, 1))],
        vec!["Tensão de aderência fbd".into(), format!("{} MPa", n(no.fbd / 1000.0, 2))],
        vec!["Módulo de elasticidade do betão".into(), format!("{} GPa", n(no.ecm / 1e6, 1))],
        vec!["Resistência média à tracção fctm".into(), format!("{} MPa", n(no.fctm / 1000.0, 2))],
        vec![format!("Recobrimento (ambiente {})", e.ambiente), format!("{} cm", n(c * 100.0, 0))]]);
    x.titulo("3. Acções e combinação");
    x.p(&format!("Laje: peso próprio {} × {} = {} kN/m², mais revestimentos {} kN/m², total g = {} kN/m². Sobrecarga de cobertura q = {} kN/m².", n(BETAO, 0), n(h, 2), n(BETAO * h, 2), n(REVEST, 2), n(g, 2), n(e.sobrecarga, 2)));
    x.f(&format!("qsd = {} g + {} q = {} kN/m²", n(no.gama_g, 2), n(no.gama_q, 2), n(e.qsd, 2)));
    if nn > 1 { x.p(&format!("Lajes com piso por cima: revestimento 1,50 e divisórias 1,00 kN/m², sobrecarga de habitação 2,00 kN/m². As paredes alinhadas com vigas são somadas à viga. A escada descarrega nas vigas que contornam o vão. Cargas dos {nn} níveis acumuladas nos pilares.")); }
    x.p(&format!("Zona sísmica {} e zona de vento {}. Platibanda: 2,0 kN/m nas vigas exteriores. Onde há varanda no piso de cima a sobrecarga é 5,00 kN/m² (RSA art. 36). As varandas assentam em pilares: o motor não projecta consolas.", e.zonas.0, e.zonas.1));
    x.p(&format!("Sismo por forças estáticas: coeficiente β = {} sobre o peso de cada piso, distribuído em altura com o produto peso × cota. Vento: pressão {} kN/m² com coeficiente global 1,3 sobre a largura exposta. São valores de estudo prévio, a confirmar pelo projectista.", n(e.beta, 2), n(e.q_vento, 2)));
    let linhas: Vec<Vec<String>> = e.accoes.iter().enumerate().map(|(k, a)| vec![(k + 1).to_string(), n(a.0, 2), n(a.1, 1), n(a.2, 1), n(a.3, 1)]).collect();
    x.tabela(&[0.6, 0.8, 1.0, 1.0, 1.0], &["Nível", "Cota m", "Sismo kN", "Vento x", "Vento y"], &linhas);
    x.p(&format!("Terreno: tensão admissível {} kPa ({}).", n(e.solo, 0), solo_origem(p)));
    x.p(&format!("Descida de cargas: {} kN aplicados e {} kN recebidos pelos pilares.", n(e.carga, 0), n(e.reaccao, 0)));

    x.titulo("4. Lajes");
    x.p("Lajes armadas em duas direcções com os coeficientes da BS 8110 (3.5.3.5), atendendo a quais bordos são contínuos; com ly/lx acima de 2, faixa numa só direcção. Momento M = β·qsd·lx², sendo lx o vão menor. A flecha e as fendas verificam-se pela repartição de Rankine-Grashof, que é mais desfavorável. Armadura superior nos bordos contínuos para o momento negativo e mínima nos bordos de extremidade.");
    if let Some((i, l)) = e.lajes.iter().enumerate().max_by(|a, b| (a.1.msd.0.max(a.1.msd.1)).total_cmp(&b.1.msd.0.max(b.1.msd.1))) {
        let (a, b) = (l.x1 - l.x0, l.y1 - l.y0);
        let d = l.h - c - 0.008;
        let c_ = crate::estrutura::coeficientes(a, b, l.continua);
        let (dir, m, beta_, mneg, esp) = if l.msd.0 >= l.msd.1 { ("x", l.msd.0, c_.0, l.mneg.0, l.esp.0) } else { ("y", l.msd.1, c_.1, l.mneg.1, l.esp.1) };
        let calc = flexao(no, m, 1.0, d).unwrap_or(0.0);
        x.p(&format!("Exemplo: laje L{}, {} × {} m, direcção {dir} (a mais esforçada).", i + 1, n(a, 2), n(b, 2)));
        x.f(&format!("bordos contínuos: {} de 4   β = {}", l.continua.iter().filter(|&&v| v).count(), n(beta_, 4)));
        x.f(&format!("Msd = β·qsd·lx² = {} kNm/m   M apoio = {} kNm/m", n(m, 2), n(mneg, 2)));
        x.f(&format!("d = h − rec. − Ø/2 = {} m", n(d, 3)));
        x.f(&format!("μ = Msd/(fc·b·d²) = {}", n(m / (no.sigma_c * d * d), 3)));
        x.f(&format!("As = {} cm²/m   As,mín = {} cm²/m", mm2(calc), mm2(no.rho_min * d)));
        x.f(&format!("Adoptado {} = {} cm²/m", ms(esp), mm2(area(esp.0) / esp.1)));
    }
    let linhas: Vec<Vec<String>> = e.lajes.iter().enumerate().map(|(i, l)| vec![if nn == 1 { format!("L{}", i + 1) } else { format!("L{} ({})", i + 1, l.nivel) }, format!("{} × {}", n(l.x1 - l.x0, 2), n(l.y1 - l.y0, 2)), format!("{} / {}", n(l.msd.0, 2), n(l.msd.1, 2)), ms(l.esp.0), ms(l.esp.1)]).collect();
    x.tabela(&[0.6, 1.3, 1.4, 1.1, 1.1], &["Laje", "Vãos x × y", "Msd x / y", "Armad. x", "Armad. y"], &linhas);

    x.titulo("5. Vigas");
    x.p("Largura de 20 cm. Cargas verticais das lajes por áreas de influência, mais peso próprio e platibanda. Momentos e esforços transversos saem da envolvente dos pórticos (secção 6.1), com a armadura inferior nunca abaixo da do vão simplesmente apoiado e a superior para o maior entre o momento de apoio e p·L²/12. RSA e REBAP foram revogados em Portugal (DL 95/2019) e usam-se aqui como referência técnica. Estribos Ø6 de dois ramos.");
    if let Some((i, v)) = e.vigas.iter().enumerate().max_by(|a, b| a.1.msd.total_cmp(&b.1.msd)) {
        let d = v.h - c - 0.015;
        let calc = flexao(no, v.msd, 0.20, d).unwrap_or(0.0);
        x.p(&format!("Exemplo: viga V{} (a de maior momento), L = {} m, secção 20 × {} cm.", i + 1, n(v.vao, 2), n(v.h * 100.0, 0)));
        x.f(&format!("p = {} kN/m   Msd = {} kNm   Vsd = {} kN", n(v.w, 2), n(v.msd, 2), n(v.vsd, 2)));
        x.f(&format!("d = {} m   μ = {}", n(d, 3), n(v.msd / (no.sigma_c * 0.20 * d * d), 3)));
        x.f(&format!("As = {} cm²   As,mín = {} cm²", mm2(calc), mm2(no.rho_min * 0.20 * d)));
        x.f(&format!("Adoptado {}Ø{} = {} cm²; estribos Ø6//{}", v.inf.0, v.inf.1, mm2(v.inf.0 as f64 * area(v.inf.1)), n(v.estribos, 2)));
        x.f(&format!("Flecha {} mm ≤ {} mm; fenda {} mm ≤ {} mm", n(v.flecha.0 * 1000.0, 1), n(v.flecha.1 * 1000.0, 1), n(v.fenda.0, 2), n(v.fenda.1, 2)));
    }
    let linhas: Vec<Vec<String>> = e.vigas.iter().enumerate().map(|(i, v)| vec![format!("V{}", i + 1), n(v.vao, 2), n(v.h * 100.0, 0), n(v.w, 1), n(v.msd, 1), n(v.vsd, 1), format!("{}Ø{}", v.inf.0, v.inf.1), format!("{}Ø{}", v.sup.0, v.sup.1), n(v.estribos, 2)]).collect();
    x.tabela(&[0.7, 0.8, 0.5, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8], &["Viga", "Vão m", "h", "p", "Msd", "Vsd", "Inf.", "Sup.", "Estr. m"], &linhas);

    x.titulo("6. Pilares");
    x.p("Cada direcção é analisada como um conjunto de pórticos planos ligados em cada piso por um diafragma rígido (método dos deslocamentos), com rigidez fendilhada de 0,7 EI nos pilares e 0,5 EI nas vigas e base encastrada. Combinações: gravidade; gravidade ± 1,5 vento; serviço ± 1,5 sismo. A torção acidental entra pelo factor 1 + 0,6 x/a (RSA art. 32) e os efeitos de 2.ª ordem globais pela ampliação 1/(1 − θ) quando θ > 0,1.");
    x.titulo("6.1. Deslocamentos");
    let desl: Vec<Vec<String>> = ["x", "y"].iter().zip(e.deriva).map(|(d, v)| vec![d.to_string(), format!("{} %", n(100.0 * v.0, 2)), "1,50 %".into(), n(v.1, 3)]).collect();
    x.tabela(&[0.8, 1.2, 1.0, 1.0], &["Direcção", "Entre pisos", "Limite", "θ"], &desl);
    x.p(&format!("Secção de cada pilar verificada em flexão composta por compatibilidade de deformações (4 varões nos cantos; secção igual em todos os pilares, para não concentrar a força horizontal nos mais grossos), com flexão desviada pela soma linear das duas direcções e excentricidade acidental e de 2.ª ordem (N·e). Altura do primeiro tramo {} m.", n(PILAR_H, 2)));
    if let Some((i, q)) = e.pilares.iter().enumerate().max_by(|a, b| a.1.nsd.total_cmp(&b.1.nsd)) {
        x.p(&format!("Exemplo: pilar P{} (o mais carregado).", i + 1));
        x.f(&format!("Secção {0} × {0} cm   λ = {1}", n(q.lado * 100.0, 0), n(q.lambda, 0)));
        x.f(&format!("Nsd = {} kN   Msd = {} kNm", n(q.nsd, 1), n(q.msd, 1)));
        x.f(&format!("MRd(N) = {} kNm com {}Ø{}; verifica (Msd + M outra direcção)/MRd ≤ 1", n(q.mrd, 1), q.barras.0, q.barras.1));
    }
    let linhas: Vec<Vec<String>> = e.pilares.iter().enumerate().map(|(i, q)| vec![format!("P{}", i + 1), n(q.nsd, 0), format!("{0}×{0}", n(q.lado * 100.0, 0)), format!("{}Ø{}", q.barras.0, q.barras.1), n(q.msd, 1), n(q.mrd, 1), n(q.lambda, 0), n(q.cintas, 2)]).collect();
    x.tabela(&[0.7, 0.8, 0.9, 0.9, 0.8, 0.8, 0.5, 0.8], &["Pilar", "Nsd kN", "Secção", "Armad.", "Msd", "Mrd", "λ", "Cintas m"], &linhas);

    if nn > 1 { x.p(&format!("Cada pilar mantém a secção em toda a altura, dimensionada para a carga acumulada na base. Tramos superiores com {} m.", n(crate::escada::PISO, 2))); }
    x.titulo("7. Sapatas");
    x.p("Lado obtido da carga de serviço, incluindo paredes, com 10 % para o peso próprio, mínimo de 0,70 m. Os momentos da base dos pilares são tomados pelas vigas de fundação da mesma direcção; onde não há viga, ficam na sapata, que cresce até a tensão de ponta não exceder 1,1 da admissível (1,25 com vento ou sismo). Flexão na consola, punçoamento e corte com os esforços majorados pela excentricidade.");
    let linhas_vf: Vec<Vec<String>> = e.fund.iter().enumerate().map(|(i, v)| vec![format!("VF{}", i + 1), n(v.vao, 2), format!("20×{}", n(v.h * 100.0, 0)), n(v.med, 1), format!("{}Ø{} por face", v.n, v.fi)]).collect();
    if let Some((i, q)) = e.pilares.iter().enumerate().filter(|q| q.1.conj.is_none()).max_by(|a, b| a.1.n_serv.total_cmp(&b.1.n_serv)) {
        x.f(&format!("S{}: lado ≥ √(1,1 × {} / {}) = {} m", i + 1, n(q.n_serv, 0), n(e.solo, 0), n((1.1 * q.n_serv / e.solo).sqrt(), 2)));
        x.f(&format!("Adoptado {0} × {0} × {1} m, {2} nas 2 direcções", n(q.sapata, 2), n(q.hs, 2), ms(q.malha)));
        x.f(&format!("Punçoamento: actuante/resistente = {} ≤ 1,00", n(q.punc, 2)));
    }
    let linhas: Vec<Vec<String>> = e.pilares.iter().enumerate().filter(|q| q.1.conj.is_none()).map(|(i, q)| vec![format!("S{}", i + 1), n(q.n_serv, 0), n(q.sapata, 2), n(q.hs, 2), ms(q.malha), n(q.punc, 2)]).collect();
    x.tabela(&[0.8, 1.0, 0.9, 0.8, 1.2, 1.0], &["Sapata", "Nserv kN", "Lado m", "h m", "Malha", "Punç."], &linhas);

    for (k, g) in e.conjuntas.iter().enumerate() {
        let nomes = g.pilares.iter().map(|i| format!("P{}", i + 1)).collect::<Vec<_>>().join(" e ");
        x.p(&format!("SC{}: sapata conjunta de {nomes}, porque as sapatas isoladas se sobrepunham. Centrada na resultante das cargas, {} × {} × {} m, calculada como viga invertida rígida: Msd = {} kNm (em baixo) e {} kNm (em cima). Longitudinal inferior {}, superior {}, transversal {}. Punçoamento {} ≤ 1,00.",
            k + 1, n(g.x1 - g.x0, 2), n(g.y1 - g.y0, 2), n(g.h, 2), n(g.msd.0, 1), n(g.msd.1, 1), ms(g.inf), ms(g.sup), ms(g.trans), n(g.punc, 2)));
    }

    x.titulo("7.1. Vigas de fundação");
    x.p("Armadura igual nas duas faces, porque o momento inverte com o sentido da acção; estribos Ø6//0,20.");
    x.tabela(&[0.8, 0.8, 0.8, 0.9, 1.4], &["Viga", "Vão m", "Secção", "Msd kNm", "Armadura"], &linhas_vf);

    x.titulo("8. Estados limites de utilização");
    x.p("Flecha a longo prazo (fluência 2,5) e abertura de fendas, apresentadas como calculado / limite.");
    let par = |v: (f64, f64), k: f64, casas: usize| format!("{} / {}", n(v.0 * k, casas), n(v.1 * k, casas));
    let mut linhas: Vec<Vec<String>> = e.lajes.iter().enumerate().map(|(i, l)| vec![format!("L{}", i + 1), par(l.flecha, 1000.0, 1), par(l.fenda, 1.0, 2)]).collect();
    linhas.extend(e.vigas.iter().enumerate().map(|(i, v)| vec![format!("V{}", i + 1), par(v.flecha, 1000.0, 1), par(v.fenda, 1.0, 2)]));
    x.tabela(&[0.8, 1.4, 1.4], &["Elemento", "Flecha mm", "Fenda mm"], &linhas);

    if let Some(sc) = &e.sec {
        x.titulo("9. Elementos secundários");
        x.p("Lintéis de 15 cm de largura apoiados 15 cm de cada lado, com a alvenaria em arco de descarga sobre o vão.");
        let linhas: Vec<Vec<String>> = sc.lintels.iter().enumerate().map(|(i, q)| vec![format!("LT{}", i + 1), n(q.vao, 2), q.quantos.to_string(), format!("15×{}", n(q.h * 100.0, 0)), n(q.comp, 2), n(q.msd, 2), format!("{}Ø{} + 2Ø8", q.n, q.fi)]).collect();
        x.tabela(&[0.6, 0.8, 0.6, 0.8, 0.8, 0.8, 1.2], &["Ref.", "Vão m", "N.º", "Secção", "L m", "Msd", "Armadura"], &linhas);
        let p = &sc.platibanda;
        x.p(&format!("Platibanda de {} m: pilaretes de 15×15 com 4Ø8 afastados {} m ({} unidades em {} m) e cinta de coroamento com 2Ø8. Momento do vento por pilarete {} kNm; resistente {} kNm.", n(p.altura, 2), n(p.espaco, 2), p.pilaretes, n(p.perimetro, 1), n(p.msd, 2), n(p.mrd, 2)));
        let t = &sc.reservatorio;
        x.p(&format!("Reservatório de {} L ao nível do terreno: base de {}×{} m com {} cm e malha Ø8//0,20. Tensão no solo {} kPa. Depósito elevado ou sobre a laje não está previsto e exige novo cálculo.", n(t.litros, 0), n(t.lado, 2), n(t.lado, 2), n(t.h * 100.0, 0), n(t.tensao, 0)));
    }

    x.titulo("10. Quantidades de betão armado");
    let mut linhas: Vec<Vec<String>> = e.quant.iter().map(|q| vec![q.0.to_string(), n(q.1, 2), n(q.2, 0), n(q.3, 1)]).collect();
    let s = e.quant.iter().fold((0.0, 0.0, 0.0), |a, q| (a.0 + q.1, a.1 + q.2, a.2 + q.3));
    linhas.push(vec!["TOTAL".into(), n(s.0, 2), n(s.1, 0), n(s.2, 1)]);
    x.tabela(&[2.2, 1.0, 1.0, 1.0], &["Elemento", "Betão m³", "Aço kg", "Cofr. m²"], &linhas);
    x.p("Aço com 10 % de desperdício. Não inclui alvenarias, acabamentos, instalações nem mão-de-obra.");

    if let Some(s) = &e.escada {
        x.titulo("10. Escada");
        let v = &s.laje;
        x.p("Escada em U de betão armado. Cada lanço com o seu patamar é uma faixa simplesmente apoiada: em baixo na sapata de arranque (rés-do-chão) ou na viga de chegada (andares) e em cima na viga de patamar, a meia altura do piso, apoiada nos pilares das extremidades.");
        x.titulo("10.1 Cargas e laje");
        x.f(&format!("g = 25·(h/cos α + e/2) + 1,50 = {} kN/m²   q = {} kN/m²", n(s.g, 2), n(s.q, 2)));
        x.p("O peso do troço inclinado é aplicado também no patamar (do lado da segurança).");
        x.f(&format!("psd = {} g + {} q = {} kN/m²   L = {} m", n(no.gama_g, 2), n(no.gama_q, 2), n(v.psd, 2), n(v.vao, 2)));
        x.f(&format!("h = {} cm   d = {} cm", n(v.h * 100.0, 0), n(v.d * 100.0, 1)));
        x.f(&format!("Msd = psd·L²/8 = {} kNm/m", n(v.msd, 2)));
        x.f(&format!("As necessário {} cm²/m; mínimo {} cm²/m; adoptado {} = {} cm²/m", mm2(v.as_nec), mm2(v.as_min), ms(s.principal), mm2(v.as_ef)));
        x.f(&format!("Vsd = {} kN/m ≤ VRd = {} kN/m (sem estribos)", n(v.vsd, 1), n(v.vrd, 1)));
        x.f(&format!("Flecha a longo prazo {} mm (limite {} mm)", n(v.flecha.0 * 1000.0, 1), n(v.flecha.1 * 1000.0, 1)));
        x.f(&format!("Fenda {} mm (limite {} mm)", n(v.fenda.0, 2), n(v.fenda.1, 2)));
        x.f(&format!("Distribuição {}; superior nos apoios {}", ms(s.distrib), ms(s.superior)));
        x.titulo("10.2 Vigas de patamar e de chegada");
        let linhas: Vec<Vec<String>> = [("VP", &s.vp), ("VC", &s.vc)].iter().map(|(nome, g)| vec![nome.to_string(), format!("20×{}", n(g.v.h * 100.0, 0)), n(g.v.vao, 2), n(g.v.psd, 1), n(g.v.msd, 1), format!("{}Ø{}", g.inf.0, g.inf.1), n(g.v.vsd, 1), format!("Ø6//{}", n(g.estribos, 2)), n(g.v.flecha.0 * 1000.0, 1)]).collect();
        x.tabela(&[0.6, 0.8, 0.7, 0.9, 0.8, 0.8, 0.7, 1.0, 0.8], &["Viga", "Secção", "Vão m", "psd kN/m", "Msd kNm", "Inferior", "Vsd kN", "Estribos", "Flecha mm"], &linhas);
        x.p("A carga das vigas é a reacção da laje (psd·L/2) aplicada em toda a largura, mais o peso próprio. A viga de chegada é calculada com a mesma reacção.");
        x.titulo("10.3 Sapata de arranque");
        x.f(&format!("N = {} kN/m   B = {} cm   h = {} cm", n(s.sapata.n_serv, 1), n(s.sapata.b * 100.0, 0), n(s.sapata.h * 100.0, 0)));
        x.f(&format!("tensão no solo = {} kPa ≤ {} kPa", n(s.sapata.tensao, 0), n(e.solo, 0)));
        x.titulo("10.4 Pilares curtos junto ao patamar");
        x.p("A viga de patamar aperta os pilares a meia altura e torna-os curtos, com risco de rotura frágil por corte num sismo. O corte de cálculo é o da capacidade do pilar, V = 1,1 × 2 MRd / altura livre (EC8 5.4.2.3), resistido só pelas cintas, em toda a altura, com s ≤ mín(b0/2; 175 mm; 8 Ø) e nunca mais de 10 cm.");
        for (i, q) in e.pilares.iter().enumerate() {
            if let Some((lcl, v, vmax)) = q.curto { x.p(&format!("P{}: altura livre {:.2} m; MRd pela capacidade; V = {:.0} kN; biela VRd,máx = {:.0} kN; cintas Ø{} de 2 ramos a {:.0} cm (em toda a altura).", i + 1, lcl, v, vmax, q.cint_fi, q.cintas * 100.0).replace('.', ",")); }
        }
        x.p("Alternativa preferível, a decidir pelo engenheiro: apoiar o patamar sem o ligar aos pilares (pendurais ou viga afastada). Por confirmar: os pórticos continuam a aplicar a escada nas vigas dos pisos, sem modelar o nó a meia altura.");
    }
    x.titulo(if e.escada.is_some() { "11. Por verificar pelo engenheiro" } else { "10. Por verificar pelo engenheiro" });
    for l in ["Estudo do solo, profundidade das sapatas e nível freático.", "Análise sísmica dinâmica (aqui só há forças estáticas) e pormenorização dos nós.",
        "Pormenorização final das armaduras e dispensas.", "Ligação das paredes aos pilares e juntas."] { x.p(&format!("· {l}")); }
    for a in &e.alertas { x.p(&format!("· Alerta do programa: {a}.")); }
    x.paginas("MC", "Memória de cálculo", "Estabilidade")
}

/// Minuta para o técnico responsável preencher e assinar.
pub fn termo(p: &Projecto) -> Pagina {
    let id = &p.identificacao;
    let campo = |v: &str| if v.is_empty() { "______________________________".to_string() } else { v.to_string() };
    let mut s = String::new();
    let cx = AX + AW / 2.0;
    texto(&mut s, cx, AY + 30.0, "TERMO DE RESPONSABILIDADE", 8.0, "middle", true);
    texto(&mut s, cx, AY + 39.0, "Minuta: só tem valor depois de preenchida e assinada. Confirmar o modelo exigido pelo município.", 3.0, "middle", false);
    let corpo = [
        format!("Eu, {}, engenheiro(a) civil / arquitecto(a), inscrito(a) na respectiva ordem sob o n.º ____________, portador(a) do documento de identificação n.º ____________, residente em ______________________________,", campo(&id.tecnico)),
        format!("declaro, para efeitos de licenciamento, que assumo a responsabilidade pelo projecto de \"{}\", a construir em {}, de que é dono da obra {}.", p.nome, campo(&id.local), campo(&id.dono)),
        "Declaro que verifiquei as peças escritas e desenhadas que o compõem e que o projecto observa o Regulamento Geral das Edificações Urbanas e as demais normas técnicas aplicáveis.".to_string(),
        "Especialidades abrangidas (assinalar):   [  ] Arquitectura   [  ] Estabilidade   [  ] Águas e esgotos   [  ] Electricidade".to_string(),
    ];
    let mut y = AY + 62.0;
    for t in &corpo { for l in quebrar(t, 105) { texto(&mut s, AX + 40.0, y, &l, 3.9, "start", false); y += 7.5; } y += 6.0; }
    y += 14.0;
    texto(&mut s, AX + 40.0, y, "Local e data: ______________________________", 3.9, "start", false);
    linha(&mut s, cx - 60.0, y + 32.0, cx + 60.0, y + 32.0, 0.3, "#000");
    texto(&mut s, cx, y + 38.0, "O técnico responsável (assinatura e carimbo)", 3.2, "middle", false);
    Pagina { codigo: "TR-01".into(), titulo: "Termo de responsabilidade".into(), especialidade: "Geral", escala: "sem escala".into(), corpo: s }
}
