# Regras de desenho técnico e medição de quantidades para plantas residenciais (motor SVG / PDF / DXF)

Recolha: 2026-12-27, apenas fontes públicas na web. Etiquetas usadas:
- **[NORMA]** texto ou amostra de uma norma;
- **[SEC]** fonte secundária (universidade, enciclopédia, blogue, fabricante);
- **[RT]** regra prática (rule-of-thumb);
- **[NV]** não verificado em fonte consultada (conhecimento geral ou proposta de engenharia). Deve ser confirmado antes de entrar no motor como regra fixa.

As páginas foram lidas através de uma ferramenta que resume e extrai o conteúdo. Antes de fixar valores críticos no código, convém abrir o URL e conferir.

## 1. Que convenções gráficas e de cotagem deve seguir a planta cotada?

### Takeaway
Há base verificável para cotagem (ISO/DIS 129-1), escalas (ISO 5455), folhas (ISO 5457), alturas de texto (ISO 3098) e notação residencial (NBR 6492). A série de espessuras ISO 128, as tramas de materiais (ISO 128-50) e os campos completos do carimbo (ISO 7200) não ficaram verificados.

### Cited Findings

**Linhas de cota e de chamada** (rascunho ISO/DIS 129-1.2 de 2012, projecto marcado "deleted"; a edição vigente é ISO 129-1:2018, não consultada) — [Amostra iteh](https://standards.iteh.ai/catalog/standards/iso/919a88fa-5ef8-4c75-a549-36a583d650b5/iso-dis-129-1-2) [NORMA, rascunho]
- Linhas de cota e de chamada são contínuas finas. Não usar eixos nem contornos como linha de cota.
- A linha de chamada ultrapassa a linha de cota em cerca de 8 x a espessura da linha e pode começar com folga de cerca de 8 x a espessura.
- Terminadores permitidos: seta fechada 30°, seta aberta 30°, seta aberta 90°, traço oblíquo ou ponto. Usar um só tipo de seta por conjunto de desenhos.
- O valor fica paralelo à linha de cota, a meio e ligeiramente acima, legível de baixo ou da direita, sem ser cortado por linhas.
- Se faltar espaço: valor sobre o prolongamento da linha ou numa linha de referência.
- Uma só altura de texto para cotas em cada desenho.

**NBR 6492 (versão antiga, editada para aulas; existe uma NBR 6492:2021)** — [PUC Goiás](https://professor.pucgoias.edu.br/SiteDocente/admin/arquivosUpload/17702/material/NBR%206492%20editada.pdf) [SEC]
- Cotas em metros para valores >= 1 m e em centímetros para < 1 m, com milímetros em expoente.
- Linhas de cota fora do desenho sempre que possível.
- A linha de chamada pára a 2–3 mm do ponto medido.
- Algarismos de 3 mm, a 1,5 mm da linha de cota. Não duplicar cotas. Cotas verticais só em cortes.
- Cotas de vãos referem-se ao vão acabado.
- Portas P1…Pn; janelas J1…Jn.
- Níveis sempre em metros: N.A. (nível acabado) e N.O. (nível em osso). O desenho do símbolo não foi extraível.
- Eixos verticais numerados 1, 2, 3; horizontais com letras A, B, C.
- Norte: N (verdadeiro); NM (magnético) só em estudos preliminares.
- Linha de corte forte e clara.
- Espessuras (correspondência extraída com incerteza): contornos cerca de 0,6 / 0,4 / 0,2 mm conforme a escala; auxiliares cerca de 0,1 mm; linhas internas menores que as de contorno; eixos mais finos que as internas; linha de cota igual ou inferior à de eixo.
- Alturas de letra: 2,0 / 2,5 / 3,5 / 4,5 mm (penas 0,2 / 0,3 / 0,4 / 0,8 mm).
- Escalas listadas: 1/2, 1/5, 1/10, 1/20, 1/25, 1/50, 1/75, 1/100, 1/200, 1/250, 1/500.

**Alturas de texto (ISO 3098)** — [draftsperson.net](https://blog.draftsperson.net/text-heights-in-drawings/) [SEC]
- Série 1,8 / 2,5 / 3,5 / 5 / 7 / 10 mm.
- 2,5 mm para cotas e notas; 3,5 mm para subtítulos e quadros; 5 mm para títulos; 7–10 mm para capa e carimbo.
- Altura no modelo = altura no papel x denominador da escala (2,5 mm a 1:100 = 250 mm; a 1:50 = 125 mm).
- Espessura do traço da letra: tipo B = h/10; tipo A = h/14.

**Escalas (ISO 5455:1979)** — [Amostra iteh](https://cdn.standards.iteh.ai/samples/11500/dc0452907ab547f5aee36c22006aa275/ISO-5455-1979.pdf) [NORMA, OCR]
- Redução: 1:2, 1:5, 1:10, 1:20, 1:50, 1:100, 1:200, 1:500, 1:1000, 1:2000, 1:5000, 1:10000. Natural 1:1.
- 1:25 e 1:75 aparecem na NBR 6492 mas não nesta lista.

**Folhas e carimbo (ISO 5457:1980; há edição 1999 não consultada)** — [Amostra iteh](https://cdn.standards.iteh.ai/samples/11505/a39b0eed90574bcc810a1a83d974e3e6/ISO-5457-1980.pdf) [NORMA, antiga]
- A0 841x1189; A1 594x841; A2 420x594; A3 297x420; A4 210x297 mm.
- Margens recomendadas: 20 mm (A0, A1) e 10 mm (A2–A4). Margem de arquivo à esquerda >= 20 mm (opcional).
- Moldura com traço >= 0,5 mm.
- Identificação do carimbo no canto inferior direito, comprimento máximo 170 mm.

**Conteúdo do carimbo** — [McGill](https://www.mcgill.ca/engineeringdesign/step-step-design-process/basics-graphics-communication/drawing-format-and-elements) [SEC, contexto mecânico]
- Obrigatório: número do desenho, título, nome da empresa ou organização, escala original, notas gerais, nome do desenhador com assinatura ou aprovação.
- Opcional: n.º da folha, data, n.º do trabalho.
- Margens usadas nessa fonte: 20 mm na encadernação e 10 mm nos outros lados.

**Partes da ISO 128 relevantes** — [Wikipedia ISO 128](https://en.wikipedia.org/wiki/ISO_128) [SEC]
- 128-2:2020 (convenções de linhas, substitui a 128-20), 128-21 (linhas em CAD), 128-22 (linhas de referência), 128-23 (desenhos de construção).

### Inferences
Perfil predefinido proposto para o motor. Tudo nesta lista é escolha de engenharia **[NV]**:
- Unidade interna: milímetro inteiro. A escala aplica-se só na exportação.
- Espessuras no papel, da série habitual 0,13 / 0,18 / 0,25 / 0,35 / 0,50 / 0,70 mm:
  - parede cortada 0,50;
  - vistas e aberturas 0,25;
  - cotas, chamadas e tramas 0,18;
  - eixos 0,18 traço-ponto;
  - arestas ocultas 0,25 tracejado;
  - moldura 0,70.
- Três cadeias de cotas por fachada, de dentro para fora: (1) vãos e panos de parede; (2) eixos ou paredes interiores; (3) total.
- Separação: cerca de 10 mm entre o desenho e a 1.ª cadeia e 7–10 mm entre cadeias.
- Terminador: traço oblíquo a 45°, prática comum em arquitectura.
- Teste automático: a soma das cotas parciais tem de ser igual à cota total.
- Escalas: planta, alçados e cortes 1:100 ou 1:50; implantação 1:200; localização 1:1000; pormenores 1:20, 1:10, 1:5. Folha A3 para casas pequenas a 1:100; A2 ou A1 a 1:50.
- Cota de nível na planta: símbolo circular com quadrantes e valor com sinal (por exemplo +0,15), relativo à soleira 0,00.
- Tramas: alvenaria cortada a 45°; betão armado com preenchimento sólido (ou pontos e triângulos a escalas grandes); terreno e aterro com padrões próprios. Confirmar contra ISO 128-50.
- Quadro de portas e janelas: código, largura, altura, peitoril, tipo de abertura, material, quantidade, compartimento. Gerar a partir do modelo, nunca à mão.
- Carimbo (até 170 mm de largura): requerente, localização (bairro, talhão, parcela), designação da obra, título do desenho, escala, data, n.º e revisão, folha x/y, autor com n.º de inscrição profissional e assinatura.

### Gaps
- ISO 128-2 (tabela de tipos e espessuras), ISO 128-50 (tramas) e ISO 7200 (campos do carimbo) não foram obtidas.
- Nenhuma fonte consultada define a ordem ou o espaçamento das cadeias de cotas.
- NBR 6492:2021 não foi lida.

## 2. Como nomear camadas CAD (ISO 13567)?

### Takeaway
O nome é uma cadeia de campos de largura fixa, sem separadores; o núcleo é agente (2), elemento (6) e apresentação (2).

### Cited Findings
Fonte: [Wikipedia ISO 13567](https://en.wikipedia.org/wiki/ISO_13567) [SEC]
- Campos por ordem: agente (2), elemento (6), apresentação (2), estado (1), sector (4), fase (1), projecção (1), escala (1), pacote de trabalho (2), campo livre.
- `-` significa "todos" ou "sem subdivisão"; `_` significa não usado ou não decidido.
- Agentes: `A-` arquitecto, `C-` eng. civil, `E-` electrotécnico, `S-` estruturas, `H-` AVAC, `L-` paisagista, `Q-` medidor, `W-` empreiteiro.
- Elemento: classificado por CI/SfB ou Uniclass (ex.: `G25---` parede em Uniclass, `B374` janela de cobertura em SfB).
- Apresentação: `E` elementos gráficos, `T` texto, `H` tramas, `D` cotas, `J` marcas de corte e pormenor, `K` revisões, `G` malha de eixos, `U` construção; no papel `B` moldura, `V` título e notas, `I` quadros e legendas. O 2.º carácter pode indicar idioma, pena ou altura de texto (`T2` = 2,5 mm).
- Estado: `N` novo, `E` existente a manter, `R` a demolir, `T` temporário, `O`/`F` posição original/final.
- Sector: `00--` rés-do-chão, `02--` 2.º piso, `-1--` cave, `SA--` corte AA, `EA--` alçado A.
- Projecção: 0 planta, 1 alçado, 2 corte, 3 modelo 3D. Escala: `E` 1:50, `F` 1:100, `G` 1:200.

### Inferences
- **[NV]** Usar a forma curta de 10 caracteres: `A-G25---E-` (paredes), `A-G25---H-` (trama), `A-G25---D-` (cotas associadas), `A-G25---T-`.
- **[NV]** Os códigos de elemento para portas, janelas, sanitários e electricidade dependem da tabela CI/SfB ou Uniclass escolhida. Guardar o mapeamento num ficheiro de configuração e permitir um perfil alternativo com nomes legíveis (`ARQ-PAREDE`, `ARQ-COTA`).

### Gaps
- O texto normativo ISO 13567-1/-2 e as tabelas de elementos não foram consultados. A obrigatoriedade dos campos não ficou confirmada.

## 3. Como exportar DXF, SVG e PDF em Rust?

### Takeaway
Há crates públicos para os três formatos: `dxf`, `printpdf` e `svg`. Um DXF R12 mínimo é muito simples; a partir de R13 exige várias tabelas e objectos.

### Cited Findings
- O DXF tem as secções HEADER, CLASSES, TABLES, BLOCKS, ENTITIES, OBJECTS, THUMBNAILIMAGE (e ACDSDATA em R2013+), e termina em EOF. Em R12 basta a secção ENTITIES — [ezdxf: estrutura](https://ezdxf.readthedocs.io/en/stable/dxfinternals/filestructure.html) [SEC]
- R13/R14+ exige: HEADER (`$ACADVER`, `$HANDSEED`); TABLES (LTYPE BYBLOCK, BYLAYER e CONTINUOUS; LAYER "0"; STYLE STANDARD; APPID ACAD; DIMSTYLE STANDARD; BLOCK_RECORD *MODEL_SPACE e *PAPER_SPACE); BLOCKS *MODEL_SPACE e *PAPER_SPACE; OBJECTS com dicionário raiz e ACAD_GROUP — [ezdxf](https://ezdxf.readthedocs.io/en/stable/dxfinternals/filestructure.html)
- `$ACADVER`: AC1009 = R11/R12; AC1015 = 2000; AC1018 = 2004; AC1021 = 2007; AC1024 = 2010; AC1027 = 2013; AC1032 = 2018 — [Autodesk](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-DXF/files/GUID-A85E8E67-27CD-4C59-BE61-4DC9FADBE74A.htm)
- `$INSUNITS` (código de grupo 70): 0 sem unidade, 4 mm, 5 cm, 6 m — [Autodesk](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-DXF/files/GUID-A85E8E67-27CD-4C59-BE61-4DC9FADBE74A.htm)
- Índice da referência DXF — [Autodesk DXF](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-DXF/files/index.htm)
- Crate `dxf` 0.6.2 (2026-10-03): lê e escreve DXF e DXB; exemplos na pasta `examples/` — [docs.rs/dxf](https://docs.rs/crate/dxf/latest). Licença MIT — [ixmilia/dxf-rs](https://github.com/ixmilia/dxf-rs)
- Crate `printpdf` 0.13.2 (2026-12-14), licença MIT (fontes de terceiros incluídas sob BSD-3): linhas, curvas Bézier, camadas, fontes Unicode com subconjunto, incorporação de SVG via `svg2pdf`, saída PDF/A — [docs.rs/printpdf](https://docs.rs/crate/printpdf/latest)
- Crate `svg` 0.18.0 (2024-09-27): compositor e analisador de SVG; a licença não consta na página — [docs.rs/svg](https://docs.rs/crate/svg/latest)

### Inferences
- **[NV]** Arquitectura: modelo geométrico em mm, depois uma lista intermédia de primitivas (linha, arco, polilinha, texto, trama, cota) com camada e pena, e três "backends" (SVG, PDF, DXF).
- **[NV]** DXF: modelo à escala 1:1 em mm, `$INSUNITS=4`, alvo AC1015 (2000) para suportar espessuras de linha e polilinhas leves. R12 é a opção de compatibilidade máxima, mas sem LWPOLYLINE nem `$INSUNITS`. Testar os ficheiros em LibreCAD e AutoCAD.
- **[NV]** Cotas em DXF: a entidade DIMENSION é editável mas mais complexa; uma primeira versão pode explodir as cotas em LINE e TEXT.
- **[NV]** PDF: converter mm em pontos (x 72/25,4) e imprimir a 100 %. Incluir uma escala gráfica para detectar impressão redimensionada.

### Gaps
- As versões DXF suportadas pelo crate `dxf` e o suporte a DXF binário não constam nas páginas lidas.
- crates.io não foi consultado directamente (usou-se docs.rs).

## 4. Que peças são exigidas para licenciar uma casa em Moçambique?

### Takeaway
A base identificada é o Decreto 2/2004 (licenciamento de obras particulares), complementado por posturas municipais. Obtive uma lista de documentos através de fontes secundárias, mas **não** a lista oficial desenho a desenho (plantas, alçados, cortes e respectivas escalas).

### Cited Findings

**Resumo do Decreto 2/2004 num guia empresarial** — [ACIS, Construção](https://www.acismoz.com/wp-content/uploads/2017/06/Construcao-Edicao-I.pdf) [SEC; guia de cerca de 2017]
- Informação prévia (art. 9): requerimento; memória descritiva; planta de localização à escala mínima 1:1000; para construção nova ou ampliação, planta de implantação à escala mínima 1:200 com alinhamento, perímetro e uso, mais fundações, n.º de pisos, áreas e volumes.
- Aprovação do projecto (art. 12): requerimento em duplicado; cópia autenticada do DUAT (obra nova) ou título de propriedade; extractos de planta síntese e planta topográfica com exposição solar; projecto de arquitectura; termo de responsabilidade do arquitecto.
- Complementos (arts. 18–19): estabilidade, escavação e contenção, redes de água e saneamento; declarações dos especialistas; compromisso do requerente.
- Licença de construção (arts. 22–23): requerimento, aprovação da arquitectura, estimativa de custo assinada; com empreiteiro, o alvará e a declaração de execução; por administração directa, mapa de áreas e declaração de acompanhamento técnico.
- Documentos em duplicado; afixar aviso na obra em 8 dias (art. 28).

**Prática em Maputo** — [ObrasExpress](https://www.obrasexpress.com/blog/licenciamento-de-obras-municipio-maputo) [SEC, comercial]
- DUAT, planta de localização, projecto de arquitectura, especialidades (estabilidade, águas, esgotos, electricidade), termo de responsabilidade, comprovativo de taxas.
- Parecer: prazo formal de 30 dias úteis; na prática 6–10 semanas.
- Causas de devolução: índices acima do permitido, afastamentos não respeitados, técnico sem inscrição válida.

**Nampula** — [Código de Postura 2021](https://cmnampula.gov.mz/wp-content/uploads/2024/11/CODIGO-DE-POSTURA-MUNICIPAL-VERSAO-FINAL-2021.pdf) [oficial municipal]
- Art. 20: licença emitida a titulares de licença ou título de uso da terra (DUAT).
- Art. 22: categoria B = até 80 m², um piso, não destinado a uso público e sem estrutura de betão armado; categoria A = as restantes construções permanentes.
- Art. 23: categorias A e B exigem técnico registado que assina os projectos.
- Art. 24(3): obras tipo C (habitação) com afastamentos de 3 m às laterais e 5 m à fachada principal.

**Maputo** — Existe a Postura sobre Construções e Edificações, BR III Série n.º 136, de 12-07-2018 — [PDF no CMM](https://cmmaputo.gov.mz/wp-content/uploads/2025/10/BR_136_III_SERIE_2018.pdf-_-POSTURA-MUNICIPAL-SOBRE-CONSTRUCOES-E-EDIFICACOES-1.pdf). **Não foi possível ler** (robots.txt do site inacessível). É a fonte prioritária a consultar manualmente.

### Inferences
Conjunto de desenhos que o motor deve saber gerar. É prática corrente e **[NV]** como exigência legal:
1. Planta de localização (1:1000 ou maior).
2. Planta de implantação (1:200 ou maior), com afastamentos e áreas.
3. Planta de cada piso, cotada (1:100 ou 1:50).
4. Planta de cobertura.
5. Alçados (4).
6. Cortes (pelo menos 2).
7. Quadro de vãos e quadro de áreas.
8. Fundações e estrutura.
9. Redes de água e de esgotos (com fossa séptica e dreno onde não há rede).
10. Instalação eléctrica.
11. Peças escritas: memória descritiva, estimativa de custo, termos de responsabilidade.

Os afastamentos e as categorias variam por município. O motor deve tratá-los como parâmetros por município e não como constantes. O resultado gerado precisa de ser revisto e assinado por técnico inscrito.

### Gaps
- Texto oficial do Decreto 2/2004 não consultado; vigência actual e eventuais alterações **não verificadas**.
- Lista municipal oficial de peças desenhadas, escalas, formato e número de cópias: não encontrada (Maputo, Matola, Beira, Nampula).
- Áreas mínimas de compartimentos e pé-direito mínimo: não encontrados.

## 5. Que regras usar na medição de quantidades?

### Takeaway
Há coeficientes públicos para blocos, argamassa de assentamento, reboco, betão, pintura e chapa IBR, quase todos brasileiros (SINAPI), de calculadoras ou de fabricantes. Para a taxa de aço residencial não encontrei valor fiável.

### Cited Findings

**Blocos** — [RivoCalc Moçambique](https://www.rivocalc.com/pt-mz/construcao/blocos-cimento-por-m2) [SEC, RT]
- Face de referência 40x20 cm; espessuras 20 (exteriores e estrutural), 15 (interiores resistentes), 10 (divisórias); meio bloco 20x20x20.
- Com junta de 1 cm (módulo 41x21): cerca de 11,6 blocos/m²; com 10 % de desperdício, cerca de 13.
- Desperdício: 5 % em paredes sem vãos; 10 % com vãos e cantos; até 15 % em reabilitação.
- Fórmula: N = arredondar acima [A x (1 + D/100) / ((L+J) x (H+J))], com unidades coerentes.
- Argamassa habitual 1:4 (cimento:areia, volume).

**Coeficientes SINAPI (Brasil)** — [CalculaCentro](https://calculacentro.com/blog/como-calcular-material-de-construcao) [SEC; incluem perdas]

| Bloco de betão (cm) | Blocos/m² | Argamassa de assentamento (m³/m²) |
|---|---|---|
| 9x19x39 | 13,1 | 0,0093 |
| 14x19x39 | 13,1 | 0,0111 |
| 19x19x39 | 13,1 | 0,0143 |

- Reboco interior: 10 mm = 0,0194 m³/m²; 17,5 mm = 0,0304 m³/m².
- Argamassa 1:2:8 por m³: 196,6 kg de cimento, 174,8 kg de cal hidratada, 1,17 m³ de areia.

| Betão (por m³, betoneira) | Cimento | Areia | Brita |
|---|---|---|---|
| 20 MPa | 322,7 kg (6,5 sacos de 50 kg) | 0,76 m³ | 0,59 m³ |
| 25 MPa | 361,8 kg (7,2 sacos) | 0,72 m³ | 0,59 m³ |

- A fonte não indica a água e aconselha não somar desperdício adicional a estes coeficientes.

**Argamassas, densidades para converter volume em peso** — [FEUP](https://paginas.fe.up.pt/~jcouti/MC2PraticasA.pdf) [SEC universitário]
- Baridade: cimento cerca de 1150 kg/m³; areia cerca de 1500 kg/m³.

**Aço (dados não aplicáveis directamente)** — [UNIPAMPA, TCC](https://repositorio.unipampa.edu.br/bitstream/riu/1660/1/%c3%8dndices%20e%20taxas%20de%20consumo%20de%20materiais%20em%20fun%c3%a7%c3%a3o%20da%20tipologia%20estrutural.pdf) [SEC]
- Caso com lajes maciças: aço 32,8 kg/m³ (lajes), 21,6 (vigas), 17,9 (pilares); cofragem 5,8 / 3,6 / 2,0 m²/m³.
- A extracção mostrou inconsistências e os valores de aço parecem baixos. **Não usar como predefinição.**

**Tinta** — [Ficha CIN 12-220](https://idoctec.cin.com/Home/Document/12220-DEC-CIN-BT-PT) [fabricante]
- CINACRYL Acetinado (esmalte acrílico aquoso de interior): 12–15 m²/L por demão; 2–3 demãos; rendimento prático de 6,8 m²/L para 2 demãos em branco. É um produto específico e não uma tinta plástica de parede genérica.

**Cobertura IBR** — [Specifile, ficha IBR](https://www.specifile.co.za/wp-content/uploads/2019/04/IBR.pdf) [fabricante/África do Sul]
- Largura útil 686 mm (total 740 mm).
- Sobreposição de topo: >= 150 mm com inclinação > 15°; >= 250 mm nas restantes.
- Inclinação mínima 5° ou 7,5° conforme o comprimento da água (limite indicado como 30 m).
- Vão máximo entre madres: 1,25–2,25 m (vão simples) e 1,40–2,50 m (vão duplo), conforme a espessura.
- Espessuras 0,40 a 0,80 mm. Parafusos de 65 mm (madre de aço) e 90 mm (madeira), com anilha de 26 mm.

### Inferences
Fórmulas propostas. Os coeficientes marcados **[NV]/[RT]** devem ser editáveis pelo utilizador.
- Área de parede = comprimento x altura menos vãos (descontar o vão real).
- Blocos: ter duas convenções. Bloco de face real 39x19 (nominal 40x20) com junta de 1 cm dá 12,5/m² antes de perdas (13,1 com 5 %). Face real 40x20 dá 11,6/m². **Medir o bloco local.**
- Espessura "15" e "20": mapear os coeficientes SINAPI de 14 e 19 cm como aproximação **[NV]**.
- Reboco = área das faces x espessura (volume teórico), mais 20–30 % de perdas e irregularidade **[NV, RT]**. Os coeficientes SINAPI já incluem perdas.
- Betão = volumes geométricos de sapatas, pilares, vigas, lajes e massame, mais 5 % **[NV, RT]** (não somar se os coeficientes já incluem perdas; o volume de betão e o consumo por m³ são coisas distintas).
- Aço, só para anteprojecto **[NV, RT, sem fonte]**: cerca de 80–100 kg/m³ em média; sapatas 50–80; lajes 60–100; vigas e pilares 90–150. Substituir pelo mapa de armaduras do projecto de estabilidade.
- Massa de varão = d²/162 kg/m, com d em mm (deduzido da geometria e da densidade 7850 kg/m³).
- Tinta (L) = área x demãos / rendimento por demão. Predefinição conservadora para parede: 8–10 m²/L por demão **[NV, RT]**.
- Cobertura: área inclinada = área em planta (com beirais) / cos(inclinação). N.º de chapas por água = arredondar acima (largura / 0,686), com mais uma se for preciso cobrir a sobreposição na extremidade. Comprimento = comprimento inclinado mais a aba no beiral. Cumeeiras, remates, parafusos e madres medem-se à parte.
- Cada linha do mapa de quantidades deve guardar fórmula, coeficiente, fonte e percentagem de perdas.

### Gaps
- Sem norma ou tabela moçambicana oficial de rendimentos.
- Sem fonte fiável para a taxa de aço em moradias.
- Sem fonte para tinta plástica exterior, primário, pavimentos, azulejo, água de amassadura, madres e asnas, nem densidade de parafusos por m².
- Dosagens de betão com cimentos vendidos em Moçambique (classes 32,5 e 42,5) não verificadas.
