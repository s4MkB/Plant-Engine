# Estrutura e pré-dimensionamento de moradias de 1-2 pisos em Moçambique

Aviso de método: as páginas foram lidas através de uma ferramenta que devolve extractos/resumos, não o texto integral. Os valores numéricos devem ser conferidos no original antes de serem fixados no código da aplicação. Tudo o que está em "Inferências" é proposta ou conhecimento não verificado, não é norma.

## Que códigos estão legalmente referidos ou são usuais em Moçambique?

### Takeaway
A regulamentação estrutural referida para Moçambique é a portuguesa herdada de antes de 1975 (betão armado 1967, solicitações 1961, aço 1965, REGEU 1960). REBAP, RSA (1983) e Eurocódigos aparecem como prática de projecto, mas não encontrei diploma moçambicano que os adopte.

### Cited Findings
- Um documento do projecto "Escolas Seguras" enumera: Regulamento de Estruturas de Betão Armado (Decreto 47723, 1967), Regulamento de Estruturas de Aço para Edifícios (Decreto 46160, 1965), Regulamento de Solicitações em Edifícios e Pontes (Decreto 44041, 1961) e REGEU (Diploma Legislativo 1976, 1960). Refere que um código de construção ainda estava por redigir — [capacity4dev, Safer Schools](https://capacity4dev.europa.eu/media/79379/download/1b4b32c3-bc26-4c4f-878e-ba9c22f21dac_en)
- Um guia da ACIS refere o REGEU (Diploma Legislativo de 10/05/1960) e as Directrizes para a Construção Civil (26/03/1956) como regras técnicas de edificação — [ACIS, Construção](https://www.acismoz.com/wp-content/uploads/2017/06/Construcao-Edicao-I.pdf)
- Existe um trabalho académico em Moçambique (Repositório da UP) intitulado "Análise comparativa do impacto do custo de material no uso do REBAP, RSA e o Eurocódigo 0, 1 e 2" (só o título foi obtido, o texto não) — [repositorio.up.ac.mz](https://repositorio.up.ac.mz/items/c9c045fa-6115-4d8e-a00a-e6d185d6cd69/full)

#### Assinatura, licenciamento e responsabilidade técnica
- O Decreto 2/2004, de 31 de Março, regula o licenciamento de obras particulares. O projecto de arquitectura leva termo de responsabilidade; os projectos complementares (estabilidade, escavação/contenção, águas e saneamento; art. 18) levam declaração de responsabilidade dos especialistas. Fonte secundária (guia ACIS) — [ACIS](https://www.acismoz.com/wp-content/uploads/2017/06/Construcao-Edicao-I.pdf)
- Segundo o mesmo guia, em administração directa: moradias até 200 m² podem qualificar; obras com mais de 150 m², mais de um piso, ou com lajes/vigas de betão armado têm de ser "autoconstrução assistida". A assistência é prestada por especialistas registados no ministério das obras públicas; engenheiros têm de estar inscritos na Ordem dos Engenheiros (Lei 16/2002) — [ACIS](https://www.acismoz.com/wp-content/uploads/2017/06/Construcao-Edicao-I.pdf)
- Isenções referidas (art. 4): obras puramente decorativas e alterações interiores sem mudança estrutural substancial — [ACIS](https://www.acismoz.com/wp-content/uploads/2017/06/Construcao-Edicao-I.pdf)
- A Ordem dos Engenheiros tinha em 2022 uma **proposta** de regulamento de actos de engenharia reservados a Membros Efectivos; os anexos com a lista de actos não foram obtidos e a aprovação não está confirmada — [OrdEM](https://ordeng.org.mz/wp-content/uploads/2022/11/ACTOS-DE-ENGENHARIA-da-OrdEM-Introducao-Proposta-AGE-01.12.2022.pdf)
- Para escolas (Diploma Ministerial 122/2021, art. 6): projectos por profissionais qualificados com responsabilidade técnica, aprovação pelas autoridades, ensaio de materiais no LEM ou laboratório acreditado, fiscalização qualificada — [Diploma 122/2021, FAOLEX](https://faolex.fao.org/docs/pdf/moz206228.pdf)

### Inferences
- O REBAP (DL 349-C/83) e o RSA (DL 235/83) são diplomas portugueses posteriores à independência, pelo que não vigoram automaticamente em Moçambique. A aplicação deve apresentá-los como "referência técnica usual", não como lei moçambicana.
- Recomendação para a aplicação: toda a saída estrutural deve dizer "pré-dimensionamento indicativo; requer projecto de estabilidade assinado por engenheiro civil inscrito na Ordem". Com 2 pisos ou lajes/vigas de betão, assumir sempre que é necessário técnico.

### Gaps
- Não obtive o texto oficial do Decreto 2/2004 nem confirmei se continua em vigor sem alterações.
- Não obtive nenhum diploma que adopte REBAP, RSA, Eurocódigos ou normas SANS em Moçambique, nem posturas municipais (a tentativa sobre uma postura falhou).
- Não verifiquei normas moçambicanas (INNOQ) de blocos, cimento ou aço.

## Valores mínimos numéricos e relações vão/altura (com cláusulas)

### Takeaway
O REBAP dá mínimos verificáveis por artigo (laje, vigas, pilares, recobrimento); para alvenaria de blocos a referência numérica regional é a SANS 10400-K; para fundações só há guias, não há valor moçambicano.

### Cited Findings

#### Materiais e recobrimento (REBAP)
- Classes de betão B15 a B55 (art. 13, Quadro I), pares cubo/cilindro em MPa: B20 = 20/16, B25 = 25/20, B30 = 30/25. B15 só para estruturas de pouca importância. γc = 1,5 (art. 19); γs = 1,15 (art. 25); Es = 200 GPa (art. 24). Aços referidos: A235, A400, A500 — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Recobrimento mínimo (art. 78), armadura ordinária, elementos não laminares, betão < B30: 2,0 cm (ambiente pouco agressivo), 3,0 cm (moderadamente), 4,0 cm (muito agressivo). Reduções: 0,5 cm em elementos laminares; 0,5 cm para B30-B40; 1,0 cm acima de B40; nunca abaixo de 1,5 cm nem do diâmetro do varão — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- EC2 Quadro 4.4N, classe estrutural S4, cmin,dur: XC1 = 15 mm; XC2/XC3 = 25 mm; o extracto indica XD1/XS1 = 30 mm (ver Inferências: provável erro). cnom = cmin + Δc — [workshop EC2](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf)
- Classe XS1 = sais transportados pelo ar, sem contacto directo com água do mar (zonas costeiras) — [EN 1992-1-1, Quadro 4.1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)

#### Lajes (REBAP)
- Art. 102.1, espessura mínima: 5 cm (cobertura não acessível); 7 cm (cargas principalmente distribuídas); 10 cm (cargas concentradas relativamente importantes); 12 cm (muito importantes); 15 cm (lajes apoiadas directamente em pilares) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 102.2 a): li/h ≤ 30·η, li = α·l; η = 1,4 (A235), 1,0 (A400), 0,8 (A500) (η definido no art. 89). Art. 102.2 b) impõe limite mais severo para lajes com divisórias (fórmula ilegível no extracto) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Lajes aligeiradas (arts. 113-117): nervura ≥ 5 cm; distância livre entre nervuras ≤ 80 cm; lajeta ≥ 5 cm sem blocos, 4 ou 3 cm com blocos conforme o afastamento (> ou ≤ 50 cm) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)

#### Vigas (REBAP)
- Art. 89: li/h ≤ 20·η — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 90: armadura longitudinal de tracção mínima ρ = As/(bt·d): 0,25% (A235), 0,15% (A400), 0,12% (A500); máximo 4% da secção — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 94: estribos ρw mínimo 0,16% (A235), 0,10% (A400), 0,08% (A500); espaçamento ≤ 0,9d e ≤ 30 cm (esforço transverso baixo), ≤ 0,5d e 25 cm (médio), ≤ 0,3d e 20 cm (alto) (unidade % conforme definição do regulamento) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Exemplo académico: α = 1,0 (simplesmente apoiada), 0,9 (contínua num apoio), 0,8 (contínua nos dois) — [relatório, core.ac.uk](https://core.ac.uk/download/159373428.pdf)

#### Pilares e paredes de betão (REBAP)
- Art. 120: dimensão mínima 20 cm (15 cm em rectângulos componentes); esbelteza λ ≤ 140 — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 121: armadura longitudinal ≥ 0,8% (A235) ou 0,6% (A400/A500), ≤ 8%; um varão em cada canto; diâmetro ≥ 12 mm (A235) ou 10 mm (A400/A500); afastamento ≤ 30 cm — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 122: espaçamento das cintas ≤ mínimo de (12 Ø longitudinal menor; menor dimensão do pilar; 30 cm) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Art. 124: parede de betão com espessura ≥ 10 cm, esbelteza ≤ 120 — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)

#### Acções
- RSA e RSEP 1961, sobrecarga em habitação: 200 kgf/m² (≈ 2,0 kN/m²) — [dissertação IST](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090418549/dissertacao_ricardo_VF.pdf)
- Exemplo que cita o RSA: cobertura inclinada 0,3 kN/m² (art. 34.2 a); cobertura plana 1,0 kN/m² (art. 34.2 b); pisos de habitação 2,0 kN/m² (art. 35.1.1 a) — [tese UBI](https://ubibliorum.ubi.pt/bitstreams/3b13a84a-7199-4906-a569-a4a1af9809d4/download)
- Exemplo com Eurocódigo 1 (anexo nacional português): pisos de habitação 2,0 kN/m²; escadas 3,0 kN/m²; cobertura 1,0 kN/m² — [core.ac.uk](https://core.ac.uk/download/159373428.pdf)

#### Regras práticas de pré-dimensionamento (não são cláusulas normativas)
- Laje maciça: h ≈ vão principal / 30 — [tese UBI](https://ubibliorum.ubi.pt/bitstreams/3b13a84a-7199-4906-a569-a4a1af9809d4/download)
- Viga: h ≈ l0/10 a l0/12 (l0 = distância entre pontos de momento nulo) — [tese UBI](https://ubibliorum.ubi.pt/bitstreams/3b13a84a-7199-4906-a569-a4a1af9809d4/download)
- Pilar: Ac (m²) ≈ 10⁻⁴ × NEd (kN); o exemplo partiu de 30×30 cm — [tese UBI](https://ubibliorum.ubi.pt/bitstreams/3b13a84a-7199-4906-a569-a4a1af9809d4/download)
- Sapatas: a mesma tese não dá regra; usou σadm = 0,30 MPa para o seu terreno em Portugal (não transferível) — [tese UBI](https://ubibliorum.ubi.pt/bitstreams/3b13a84a-7199-4906-a569-a4a1af9809d4/download)

#### Alvenaria de blocos (SANS 10400-K:2011, África do Sul)
- Resistência mínima, piso único ou piso superior: 3,0 MPa (bloco oco), 4,0 MPa (maciço). Piso inferior de 2 pisos: 7,0 MPa (oco), 10 MPa (maciço). Enchimento em pórticos: 3,0/4,0 MPa. Argamassa classe II — [SANS 10400-K](https://ia801406.us.archive.org/5/items/za.sans.10400.k.2011/za.sans.10400.k.2011.pdf)
- Paredes que suportam lajes ou coberturas de betão: ≥ 140 mm (pano simples) ou 90 mm por pano (parede dupla) — [SANS 10400-K](https://ia801406.us.archive.org/5/items/za.sans.10400.k.2011/za.sans.10400.k.2011.pdf)
- Exemplos de painel máximo (comprimento × altura): 7,5 × 2,7 m (exterior, oco 190 mm, sem aberturas, Quadro 1); até 8,5 × 4,6 m (interior, 190 mm, Quadro 3). Os limites dependem de espessura e aberturas — [SANS 10400-K](https://ia801406.us.archive.org/5/items/za.sans.10400.k.2011/za.sans.10400.k.2011.pdf)
- Vão de asnas/barrotes entre paredes: ≤ 6,0 m (paredes 90/110 mm); ≤ 8,0 m (≥ 140 mm); massa da cobertura ≤ 80 kg/m². Lintéis obrigatórios sobre todas as portas e janelas — [SANS 10400-K](https://ia801406.us.archive.org/5/items/za.sans.10400.k.2011/za.sans.10400.k.2011.pdf)

#### Fundações
- Regras empíricas SANS 10400 (versão 1990, citadas num site não oficial; só bom terreno, construções simples): sapata corrida ≥ 200 mm de espessura; largura ≥ 600 mm (paredes portantes de alvenaria) e ≥ 400 mm (interiores não portantes). Para 2 pisos, dimensionar pelas cargas reais — [sans10400.org.za](https://sans10400.org.za/?p=175)
- Guia do Malawi: profundidade ≥ 500 mm; 700 mm em cascalho compacto seco; 1000 mm em solos argilosos; sapata corrida de betão armado preferida 700 × 250 mm sobre 50 mm de areia compactada — [Malawi Safer House Guidelines](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf)

#### Geotecnia
- As areias vermelhas da costa, do norte de Moçambique ao KwaZulu-Natal, foram objecto de estudo sobre o seu comportamento (Rust, Heymann e Jones, 2008); a página só dá o resumo — [repositório UP (Pretória)](https://repository.up.ac.za/items/d7296969-9d43-411b-9017-cae9f28000ce). O título de outro registo refere potencial de colapso em solos arenosos parcialmente saturados de Mozal — [UP](https://repository.up.ac.za/handle/2263/8585)

### Inferences
- XS1/S4 no EN 1992-1-1 é, segundo o meu conhecimento (não verificado aqui), cmin,dur = 35 mm; 30 mm corresponde a XC4. Usar 35 mm + Δc até confirmar.
- Proposta de predefinições para a aplicação (decisão de projecto, não norma): betão B25 (C20/25), aço A400; na costa, recobrimento 4 cm em elementos exteriores e fundações; laje maciça h = máx(12 cm; vão menor/30); viga h = vão/10-12, b = 20 cm; pilar ≥ 20×20 cm (frequentemente 20×20 basta numa moradia).
- Verificação da regra do pilar: área de influência 4×4 m, 2 níveis, cerca de 10 kN/m² de cálculo por nível dá NEd ≈ 320 kN e Ac ≈ 0,032 m² (18×18 cm); governa o mínimo de 20 cm do art. 120. A carga de 10 kN/m² é suposição.
- Sapata: A = N_serviço / σadm (mecânica elementar). Sem estudo de solo, qualquer σadm é suposição; um valor prudente tipo 100 kPa pode servir de predefinição visível e editável (não encontrei fonte moçambicana).
- Pesos próprios usuais (conhecimento não verificado nesta pesquisa): betão armado 25 kN/m³.
- Geotecnia: a aplicação deve pedir o tipo de solo (areia solta/colapsível, argila expansiva ou preta, aterro, zona alagável) e, nesses casos, recomendar sondagem e engenheiro antes de propor fundações.

### Gaps
- Quadros α (XIII, XV) do REBAP, fórmulas dos limites para divisórias e Quadro 7.4N do EC2 (l/d) não foram lidos.
- Textos do RSA (arts. 34, 35) não lidos no original (Diário da República exige JavaScript); sobrecargas de escadas e varandas segundo o RSA não confirmadas. A tese UBI usa 2,0 kN/m² em escadas, o anexo do EC1 citado usa 3,0.
- Não há valores de tensão admissível de solos para Moçambique, nem regra de sapatas moçambicana.
- Não há dimensionamento de madeira ou asnas por norma (só o guia do Malawi).

## Construção resiliente a ciclones, cheias e sismos

### Takeaway
O Diploma Ministerial 122/2021 (escolas) é a referência oficial moçambicana encontrada para zonas de vento, sismo e cheia; os detalhes construtivos numéricos vêm de guias (ONU-Habitat/Escolas Seguras, Shelter Cluster, Malawi) e não são obrigatórios para moradias.

### Cited Findings

#### Zonamento (Diploma 122/2021; aplica-se a escolas)
- Vento (art. 8, Anexo I): Zona I 43-57 m/s (155-207 km/h), pressão "113-119 daN/m²" (ver Inferências); Zona II 31-43 m/s, 59-113 daN/m²; Zona III 19-31 m/s, 22-59 daN/m²; Zona IV < 19 m/s, < 22 daN/m² — [Diploma 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- Sismo (art. 9): Zona I (MM VIII) 0,163-0,244 g; Zona II (MM VII) 0,040-0,163 g; Zona III (MM VI) ≤ 0,040 g — [Diploma 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- Cheia (Anexo III): Zona I nível > 2,5 m; Zona II 1-2,5 m; Zona III < 1 m; usar a cota máxima histórica (art. 10.2). Não fixa altura de piso — [Diploma 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- Seis pacotes de projectos-tipo combinam zonas, com velocidades ciclónicas de cálculo de 120, 180 ou 210 km/h (art. 12.3); os Catálogos de Medidas Técnicas são referidos mas não estão no texto obtido — [Diploma 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- Perigosidade sísmica de Moçambique classificada como "média" (10% de probabilidade de sismo potencialmente danoso em 50 anos) — [ThinkHazard](https://thinkhazard.org/en/report/170-mozambique/EQ)
- Estudo GFDRR para escolas: vento sustentado (10 min) para período de retorno de 100 anos entre 26 e 38 m/s; factor de rajada de 3 s = 1,38 — [GFDRR](https://www.gfdrr.org/sites/default/files/publication/1230818-002-ZKS-0008-r-Multi-Hazard%20Risk%20Assessment%20for%20the%20Schools%20Sector%20in%20Mozambique%20final.pdf)

#### Cobertura
- Chapa ≥ 0,6 mm (a comum de 0,3 mm é inadequada); reforçar empenas e ligações; evitar beirais grandes — [Escolas Seguras](https://capacity4dev.europa.eu/media/79379/download/1b4b32c3-bc26-4c4f-878e-ba9c22f21dac_en)
- Guia sísmico: chapa IBR 0,6 mm; quatro águas preferida em zona ciclónica; asnas a cerca de 2,0-2,2 m nos desenhos — [capacity4dev](https://capacity4dev.europa.eu/media/79394/download/1010ed9a-1554-4640-a3c6-a800a2a8bdc2_en)
- Shelter Cluster: inclinação 30-45°; chapa ≥ 0,5 mm; madres de madeira a 60 cm; pregos de 2 em 2 ondas, na crista; amarrar cobertura às paredes — [Building with Winds](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/Building%20with%20Winds.pdf)
- Malawi: chapa metálica 20-30° (noutra secção recomenda 30-45° ou quatro águas); beiral 500-750 mm; madres 50×75 mm a ≤ 700 mm; barrotes 50×150 mm a ≤ 1100 mm; asnas acima de 4 m de largura; chapa 0,5 mm (nunca < 0,3 mm); 3 voltas de arame galvanizado por barrote, ancoradas em ≥ 600 mm de alvenaria — [Malawi](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf)
- SANS 10400-K: ancoragem com 2 arames galvanizados de 2,4 mm ou fita 30×1,2 / 30×1,6 mm; embebimento (Quadro 30) 300-600 mm em unidades maciças e 400-1000 mm em ocas — [SANS 10400-K](https://ia801406.us.archive.org/5/items/za.sans.10400.k.2011/za.sans.10400.k.2011.pdf)

#### Paredes, cintas, aberturas, implantação
- Alvenaria confinada com pilar a cada 4 m e vigas de betão armado mostrou rigidez suficiente (sismo de Machaze, 2006); planta simétrica, poucas aberturas — [Escolas Seguras](https://capacity4dev.europa.eu/media/79379/download/1b4b32c3-bc26-4c4f-878e-ba9c22f21dac_en)
- Guia sísmico: fundações ≥ 80 cm de profundidade, armadura contínua; viga de pavimento 300×200 mm; lintel/reforço de vãos 150×150 mm; 4 varões 3/8" com estribos 1/4" (afastamento indicado de forma inconsistente; 20 cm no texto); aberturas ≥ 40 cm dos cantos (o mesmo extracto também refere 20 cm); comprimento/largura ≤ 3 — [capacity4dev](https://capacity4dev.europa.eu/media/79394/download/1010ed9a-1554-4640-a3c6-a800a2a8bdc2_en)
- Malawi: vão ≤ 1200 mm; soma dos vãos ≤ 1/3 da parede; ≥ 600 mm entre vãos e dos cantos; lintel com apoio ≥ 200 mm; cinta com largura da parede, preferencialmente 150 mm de altura, 4Ø12 e estribos Ø6 a 150 mm; paredes transversais a ≤ 3,5-4 m — [Malawi](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf)
- Implantação: ≥ 50 m de rios; não construir em/abaixo de taludes > 30° sem protecção — [Malawi](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf)

#### Cheias
- Malawi: soco ≥ 300 mm acima do terreno (máx. 700 mm) ou acima da cota de cheia esperada — [Malawi](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf)
- Shelter Cluster: exemplo de casa sobre plataforma de 40 cm — [Building with Winds](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/Building%20with%20Winds.pdf)

### Inferences
- A pressão "113-119 daN/m²" da Zona I é quase certamente erro de leitura: q = 0,613·v² para 43-57 m/s dá cerca de 113-199 daN/m². Confirmar no Boletim da República.
- Predefinições sugeridas para moradias (compostas a partir dos guias, não obrigatórias): planta compacta com L/B ≤ 3; quatro águas, 25-35°; chapa ≥ 0,6 mm; madres ≤ 60 cm na zona costeira; cinta de betão armado contínua e pilaretes nos cantos, intersecções e a ≤ 4 m; soco ≥ 30 cm e sempre acima da cota histórica de cheia.
- Vãos de 1200 mm do guia do Malawi são para construção não engenheirada; numa moradia com lintéis calculados pode exceder-se, mas a aplicação deve sinalizar.

### Gaps
- Não obtive a lista de províncias/distritos por zona de vento, sismo ou cheia (está nos mapas em imagem dos anexos). Sem isso a aplicação não pode atribuir a zona pelo nome do local; deve pedir a zona ao utilizador ou digitalizar os mapas.
- Não obtive os Catálogos de Medidas Técnicas do Diploma 122/2021 nem os projectos-tipo.
- Não encontrei guia oficial do INGD com valores numéricos para habitação; o PDF da ONU-Habitat sobre escolas seguras não abriu e o relatório de 2026 sobre Guara-Guara não traz medidas construtivas.
