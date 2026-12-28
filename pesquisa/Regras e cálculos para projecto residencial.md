# Fechar lacunas antes de prometer projectos completos

O motor em Rust pode produzir **um pré-projecto rastreável de moradia de 1 a 3 pisos**, mas não um projecto "completo" no sentido de licenciável sem revisão, porque faltam análise de pórtico, vários elementos estruturais, o curto-circuito eléctrico e dados que só se obtêm no terreno. A base recomendada é o REGEU moçambicano de 1960 para arquitectura, o Decreto n.º 15/2004 para águas e esgotos, RSA e REBAP (referência técnica portuguesa, já revogada em Portugal) para estrutura e RTIEBT para electricidade, com uma só família de normas estruturais por projecto. Nenhum repositório Rust encontrado substitui este trabalho: as crates permissivas resolvem bem desenho e exportação, o cálculo de betão armado existe apenas em projectos muito novos, e **o ArchLang não é Rust, é TypeScript**. A análise crítica pedida (se o programa cabe no lote e o que um arquitecto e um engenheiro apontariam) já existe no motor em primeira versão, mas julga sobretudo áreas. "Sem deixar nada por adivinhar" só se cumpre se o motor recusar presumir solo, água, energia e regras municipais, e disser em cada folha o que não verificou.

Sobre a fiabilidade: os diplomas foram lidos por extracção automática, vários em cópias não oficiais, e os quadros em imagem não foram lidos. O estado do motor descrito aqui vem da leitura do código em `/home/claude/planta/src` em 28-12-2026. Os 13 testes passam e os exemplos T2, T3 e duplex geram saída, o que prova coerência interna, não correcção de engenharia.

## Cada regra precisa de origem declarada, porque o quadro moçambicano tem buracos

O REGEU fixa áreas por compartimento. Segundo uma [cópia não oficial](https://www.slideshare.net/slideshow/regeupdf/253804545), o art. 25 pede **2,80 m de pé-direito livre (2,60 m em edificações isoladas até 3 pisos)**, o art. 27 compartimentos de pelo menos 9 m² (com um ou dois de 12 m² conforme o número, e excepções até 7,5 m²), o art. 28 cozinha de 6 m², o art. 29 um círculo de 2,00 m em quartos e salas, o art. 30 corredores de 1,20 m e o art. 31 vãos de **1/8 da área, com 1 m² no mínimo cada**. O motor verifica os arts. 27 a 31 entre faces de parede, não o conjunto do regulamento. Recuos e índices são municipais: o [código de Nampula de 2021](https://cmnampula.gov.mz/wp-content/uploads/2024/11/CODIGO-DE-POSTURA-MUNICIPAL-VERSAO-FINAL-2021.pdf) dá um exemplo, mas devem ser campos a preencher por município.

Para escadas **não se obteve nenhum artigo moçambicano**. O [RGEU português](https://www.cm-viseu.pt/fotos/editor2/rgeu.pdf), que não é lei em Moçambique, admite 0,80 m de largura em moradia unifamiliar, e os seus limites de degrau (espelho até 0,193 m, cobertor de 0,25 m) referem-se a habitação colectiva. O motor usa lanços de pelo menos 0,90 m, cobertor de 0,28 m e espelho próximo de 0,167 m, que são critérios de boa prática. Pé-direito na escada, guardas e corrimão continuam sem fonte. A [postura de Maputo de 2018](https://cmmaputo.gov.mz/wp-content/uploads/2025/10/BR_136_III_SERIE_2018.pdf-_-POSTURA-MUNICIPAL-SOBRE-CONSTRUCOES-E-EDIFICACOES-1.pdf) é o documento mais útil a obter.

Na estrutura, Portugal revogou o RSA e o REBAP pelo DL 95/2019, com transição até 2022 ([dissertação IST](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090420289/Dissertacao%20de%20Mestrado%20-%2052009.pdf)). Um [documento de escolas seguras](https://capacity4dev.europa.eu/media/79379/download/1b4b32c3-bc26-4c4f-878e-ba9c22f21dac_en) indica para Moçambique regulamentos anteriores (betão 1967, acções 1961, aço 1965). Não se encontrou diploma que adopte o RSA de 1983, o REBAP ou os Eurocódigos. Na electricidade, o [Decreto 60/2021](https://arene.org.mz/wp-content/uploads/2022/08/Decreto_60.2021_Aprova_Regulamento_Licencas_para_Instalacoes_Electricas_revoga_Decreto_10.2020.pdf) trata do licenciamento e não nomeia norma de cálculo. Cada memória deve por isso dizer que a norma é uma escolha do projectista e que um técnico inscrito assina.

## A estrutura está calculada elemento a elemento e ainda não como pórtico

### Acções e materiais

Os valores seguintes vêm do [RSA (DL 235/83)](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672).

| Acção ou regra | Valor | Artigo |
|---|---|---|
| Coeficientes | 1,5 nas desfavoráveis; 1,0 nas permanentes favoráveis | 9 |
| Peso do betão armado | 25 kN/m³ | 14 |
| Divisórias móveis (habitação) | 40 % do peso de 1 m de parede, por m² | 15 |
| Cobertura inclinada / terraço não acessível / acessível | 0,3 / 1,0 / 2,0 kN/m² | 34 |
| Habitação | 2,0 kN/m² (1,5 em plantas fixas com divisões até cerca de 20 m²) | 35 |
| Garagem de ligeiros | 4,0 kN/m² | 35 |
| Varanda | **5,0 kN/m² numa faixa de 1 m junto à guarda** | 36 |
| Escada privada | pelo menos 3,0 kN/m² | 37 |
| Impulso na guarda ou platibanda privada | 0,5 kN/m | 39 |

Os coeficientes ψ da habitação estão num quadro em imagem que não foi lido; não os fixar no código. Do [REBAP (cópia não oficial)](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf) saem: B25 com fcd = 13,3 e fctd = 1,07 MPa; recobrimento de 2, 3 ou 4 cm conforme o ambiente (menos 0,5 cm em lajes, nunca abaixo de 1,5 cm); amarração lb = (Ø/4)(fsyd/fbd), com fbd = 2,25 fctd; pilar de 20 cm no mínimo, armadura de 0,6 a 8 % em A400 e cintas até min(12Ø, menor lado, 30 cm); viga com pelo menos 0,15 % de armadura em A400 e estribos a 0,9d, 0,5d ou 0,3d conforme o esforço transverso (art. 94); flecha até vão/400, ou 1,5 cm onde há divisórias.

### Vento e sismo

O RSA dá a pressão do vento por w = 0,613 v², o que resulta, até 10 m, em cerca de 0,93 kPa na zona A em terreno corrente. Moçambique é muito mais severo em zona ciclónica: o [Diploma Ministerial 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf), feito para escolas, dá 43 a 57 m/s na zona I e acelerações de 0,163 a 0,244 g na zona sísmica I. O método estático do RSA usa β = β0 α/η, entre 0,04α e 0,16α, com η = 2,5 em pórticos de ductilidade normal. **Não há correspondência oficial entre as zonas moçambicanas e α, nem mapa por distrito legível.** O motor usa β = 0,16/0,11/0,05 e vento 1,99/1,13/0,59/0,22 kPa: são hipóteses de engenharia, com a zona introduzida pelo utilizador, e o factor 1,3 aplicado ao vento é um coeficiente de força assumido.

### Elementos: o que existe e o que falta

| Elemento | Método actual | Falta |
|---|---|---|
| Lajes | Rankine-Grashof em faixas simplesmente apoiadas, flecha e fendas | Continuidade em duas direcções, torção nos cantos, momento negativo calculado (hoje Ø8//0,20 fixo), corte |
| Vigas | Vão isostático; apoios pela equação dos três momentos; estribos por escalões do art. 94 | Alternância de sobrecarga, ligação a pilares, envolventes |
| Pilares | N, excentricidade de 2.ª ordem com η = 0,4 fcd Ac/N, V·h/2 | Momentos das vigas, flexão desviada, fluência, estrutura não contraventada |
| Sapatas isoladas e conjuntas | Carga axial, punçoamento, viga invertida nas conjuntas | Momento, excentricidade, deslizamento, sapatas de extrema com viga de equilíbrio |
| Escada | Faixa isostática, pormenor com varões cruzados na quebra | Verificação de corte, amarração e flecha completas |
| Vigas de fundação | 20×30 com 4Ø10 fixos | Cálculo para parede e tracção |
| Consolas, varandas | Só pilares de alpendre | Consola e faixa de 5 kN/m² |
| Lintéis, cintas, platibanda, depósito, cobertura | Platibanda e paredes só como carga | Dimensionamento e pormenor |

A análise de pórtico é a lacuna principal: sem ela não há momentos nos pilares nem vento e sismo piso a piso. O caminho é um resolutor de rigidez 2D por alinhamento, depois verificação N-M por fibras e, para lajes, os coeficientes do Quadro 3.14 da [BS 8110](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf), declarados como método britânico. O limite de 0,35 m na amarração, o espaçamento de estribos sem escalões e a falta de desenho da escada, falhas de uma revisão anterior, já foram corrigidos.

A revisão do código encontrou mais quatro pontos a corrigir. O perfil Eurocódigo usa a mesma expressão de η do art. 63 do REBAP nos pilares, o que mistura famílias. A resistência ao corte no perfil REBAP não aplica o factor 0,6(1,6−d) das peças sem estribos (art. 53), cerca de 16 % optimista numa sapata com d = 0,20 m. Uma sapata isolada que chegue a 60 cm sem verificar o corte não gera alerta (só o punçoamento o gera). E o solo por omissão é presumido: a [BS 8004, citada pela UWE](https://environment.uwe.ac.uk/geocal/foundations/founbear.htm), dá apenas intervalos preliminares, como 100 a 300 kPa para areia média.

A memória de estabilidade deve conter dados, norma e o seu estatuto, materiais, acções com artigos, combinações, modelo, cada elemento com fórmula, substituição, resultado e aproveitamento, quantidades e a lista do não verificado. Como referência para as peças desenhadas, a [Portaria 255/2023](https://files.diariodarepublica.pt/1s/2023/08/15200/0001800108.pdf) portuguesa pede fundações, plantas e cortes cotados, secções de todos os elementos, atravessamentos, juntas e pormenores a 1:50 ou maiores.

## As memórias de electricidade e de água já calculam, com limites claros

### Electricidade

A alimentação confirmada é [230/400 V a 50 Hz](https://arene.org.mz/wp-content/uploads/2023/06/Resolucao-Normativa-n.o-4ARENE2022-Regulamento-de-Qualidade-de-Servico-e-Relacoes.pdf). As [RTIEBT](https://files.dre.pt/gratuitos/1s/2006/09/17501.pdf) portuguesas dão a potência mínima monofásica (3,45 kVA com 1 compartimento, 6,90 com 2 a 6, 10,35 acima), até 8 pontos por circuito em regra, secções mínimas (iluminação 1,5 mm², tomadas 2,5, fogão 4), a coordenação Ib ≤ In ≤ Iz, queda de tensão de 3 % na iluminação e 5 % nos outros usos, e terra TT com menos de 100 Ω. Em método B1, a corrente admissível com 2 condutores a 30 °C é de 17,5, 24, 32, 41 e 57 A para 1,5 a 10 mm², corrigida por 0,87 a 40 °C e 0,80 para dois circuitos por tubo.

As RTIEBT não fixam tomadas por divisão. A [NBR 5410, lida em resumo](https://engenharia360.com/quantas-tomadas-deve-ter-em-cada-comodo/), pede uma por 5 m de perímetro em salas e quartos e uma por 3,5 m na cozinha; o motor usa contagens fixas (5 na sala, 4 no quarto, 6 na cozinha), que a memória não deve apresentar como regra da NBR. Os factores de simultaneidade vêm de [apontamentos da UFRJ](https://www.coe.ufrj.br/~kleber/INST_ELET_RES_PARTE_02.pdf) de origem normativa não identificada. A temperatura de 40 °C, os comprimentos e as potências dos aparelhos são hipóteses. **O curto-circuito não é verificado**, porque falta a corrente de curto-circuito no ponto da EDM; os escalões contratáveis e o esquema de terra entregue também não foram obtidos.

### Água, esgotos e pluviais

Esta é a especialidade com melhor base legal, o [Decreto 15/2004](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf), completado pelo [Decreto 30/2003](https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf) (125 L/hab/dia mínimos em aglomerados acima de 2 000 habitantes).

| Aparelho | Água (L/s) | Descarga (L/min) | Ramal de esgoto mínimo (mm) |
|---|---|---|---|
| Sanita com autoclismo | 0,10 | 90 | 90 |
| Lavatório | 0,10 | 30 | 40 |
| Chuveiro | 0,15 | 30 | 40 |
| Lava-louça | 0,20 | 30 | 50 |
| Máquina de lavar roupa | 0,20 | 60 | 50 |

O decreto pede pressão de 50 a 600 kPa nos aparelhos (150 a 300 recomendados), velocidade de 0,5 a 2,0 m/s, ramais de esgoto a 1 a 4 %, colector de 100 mm no mínimo, caixas a 15 m no máximo e fossa com mais de 2 m³, a 1,50 m de edifícios e limites e a 15 m de origens de água (30 m em areia). As curvas de simultaneidade são gráficos, pelo que o motor usa expressões portuguesas: Qc = 0,55 Qa^0,52 ([manual ERSARA](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)) e Qc = 7,3497 Qa^0,5352 ([manual Top Informática](https://www.topinformatica.pt/manuais/redes-de-aguas-residuais-e-pluviais-classico-memoria-de-calculo.pdf)). A chuva de Maputo vem do anexo 16 (cerca de 267 mm/h para 5 anos e 5 minutos); fora de Maputo é preciso a curva local.

Três pontos ficam por confirmar no diploma impresso: a fórmula de volume da fossa (o motor usa a brasileira [NBR 7229](https://macae.rj.gov.br/midia/uploads/NBR%207229%20de%201993%20-%20Projeto%20Constru%C3%A7%C3%A3o%20e%20Opera%C3%A7%C3%A3o%20de%20Sistemas%20de%20Tanques%20Septicos.pdf)), o sinal do expoente no diâmetro do tubo de queda e os gráficos de ventilação. A infiltração de 33 L/m²/dia é a taxa de areia fina da [Oxfam](https://sswm.info/sites/default/files/reference_attachments/OXFAM%202008%20Septic%20Tank%20Guidelines.pdf) e exige ensaio no local. No código há ainda duas incoerências: a planta desenha um só poço, enquanto a memória calcula vários (dois no caso de um T3), e a escolha do colector, dos tubos pluviais e do cabo de entrada assume o maior valor da lista sem alertar quando nenhum verifica.

## A análise crítica deve poder dizer "não" antes de desenhar

O motor já tem o comando `planta viabilidade programa.json`. Calcula a implantação possível depois de recuos e índice, compara-a com o programa em 1 a 3 pisos e responde CABE, CABE COM CONDIÇÕES ou NÃO CABE. No exemplo apertado (T5 com duas garagens, um piso, lote 12×20), responde que precisa de pelo menos 135 m² para 108 m² disponíveis e propõe menos quartos, mais pisos ou estacionamento descoberto. O parecer sobre o projecto aponta quartos estreitos, falta de ventilação cruzada, WC a abrir para sala ou cozinha, WC sem zona húmida por baixo, janelas a poente, sapatas fora do lote, solo presumido e vãos longos.

Os limiares (12 % de circulação mais 10 % de paredes, 9,7 m² de escada, 14 a 18 m² por carro, 2,60 m de quarto) são critérios de projecto, não regulamento. Proponho que a próxima versão separe três níveis de decisão. São **impeditivos** o programa que não cabe, a falta de espaço para fossa e infiltração às distâncias legais, o lençol freático ou cota de cheia incompatíveis, a ausência de DUAT ou licença possível e a estrutura que não verifica. São **condições** o solo sem sondagem, a pressão de água ou potência por confirmar, o declive sem levantamento e o orçamento insuficiente. São **melhorias** as questões de conforto. Acrescentaria forma irregular do lote, afastamentos dos arts. 22 e 24 do REGEU, acesso de viaturas, drenagem do terreno e custo por fases. Há um risco a fechar já: nos exemplos, um `sigma_adm_kpa` escrito à mão silencia o alerta crítico de solo. O campo deve exigir a origem do valor (ensaio, relatório, presunção).

| Dado que o motor não pode adivinhar | Sem ele |
|---|---|
| Levantamento, limites, DUAT, recuos e índices | Só parecer preliminar |
| Sondagem, tensão admissível, nível freático | Fundações condicionais |
| Ensaio de infiltração e furos vizinhos | Fossa e poço provisórios |
| Pressão e continuidade da água | Depósito e bomba hipotéticos |
| Potência, fases, terra e curto-circuito da EDM | Protecções não verificadas |
| Zonas de vento e sismo | Forças horizontais hipotéticas |
| Custo local por m² e orçamento | Sem estimativa de viabilidade económica |

## Em Rust reutiliza-se a saída; o cálculo valida-se à parte

A pesquisa levantou 104 repositórios, 61 sobretudo em Rust, com leitura de README e licenças e sem executar código. Os mais úteis são estes.

| Repositório | Uso | Licença e reserva |
|---|---|---|
| [dxf-rs](https://github.com/ixmilia/dxf-rs) | Exportar DXF | MIT |
| [acadrust](https://github.com/hakanaktt/acadrust) | DXF e DWG | MPL-2.0 |
| [ifc-lite](https://github.com/LTplus-AG/ifc-lite) / [ifc_rs](https://github.com/MetabuildDev/ifc_rs) | IFC | MPL-2.0 / MIT, este em alfa |
| [i_overlay](https://github.com/iShape-Rust/iOverlay), [geo](https://github.com/georust/geo), [kurbo](https://github.com/linebender/kurbo) | União de paredes, áreas, curvas | MIT ou Apache-2.0 |
| [krilla](https://github.com/LaurenzV/krilla), [typst](https://github.com/typst/typst) | PDF e memórias | MIT/Apache; Apache-2.0 |
| [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | Mapas de quantidades | MIT ou Apache-2.0 |
| [faer](https://github.com/sarah-quinones/faer-rs) | Álgebra do resolutor de pórticos | MIT |
| [femr](https://github.com/ml-rust/femr) | Pórticos, verificações EC/ACI | Apache-2.0, criado este mês, por provar |
| [aich-fea](https://github.com/aich-live/aich-fea), [fe-engine](https://github.com/krank56/fe-engine) | Comparação de resultados | permissivas, muito jovens |
| [electr](https://github.com/ml-rust/electr), [mepr](https://github.com/ml-rust/mepr) | Cabos e tubagens | Apache-2.0, por provar; mepr sem esgotos |
| [epanet-rs](https://github.com/vitens/epanet-rs) | Verificar pressões | MIT ou Apache-2.0 |
| [proj4rs](https://github.com/3liz/proj4rs) | WGS84/UTM | MIT ou Apache-2.0 |
| [stabileo](https://github.com/lambdaclass/stabileo) | Só conferência manual | **AGPL-3.0**: não incorporar em produto fechado |

Não se encontrou projecto aberto reutilizável para fossas sépticas. Como oráculos de teste, fora do Rust, servem o [PyNite](https://github.com/JWock82/PyNite) e o [concreteproperties](https://github.com/robbievanleeuwen/concrete-properties), ambos MIT.

O [ArchLang](https://github.com/ChanMeng666/archlang) é uma linguagem de plantas em TypeScript, sob licença MIT, para Node 18 ou superior. A [especificação](https://raw.githubusercontent.com/ChanMeng666/archlang/main/spec.llm.md) usa milímetros, origem no canto superior esquerdo e y para baixo, com compartimentos, paredes, portas, janelas, escadas e níveis, e gera SVG, DXF e PDF; não se viu exportação IFC. A integração consiste em escrever um ficheiro `.arch` a partir do modelo e chamar a CLI com versão fixa, como passo opcional. O [archlang-mep](https://github.com/bytesCaleb/archlang-mep) produz folhas preliminares de instalações com regras da Nova Zelândia e serve só de modelo. **A exportação ArchLang, DXF e IFC ainda não existe no motor**, e nenhum exemplo foi compilado.

## A ordem de trabalho começa na segurança e só depois nas normas estrangeiras

Primeiro, os defeitos apontados acima e a origem obrigatória do solo. Segundo, pórtico plano com vento e sismo por piso, pilares N-M e sapatas com momento. Terceiro, lajes contínuas, consolas e varandas, vigas de fundação, lintéis, cintas, platibanda, depósito e cobertura. Quarto, curto-circuito. Quinto, DXF, ArchLang e IFC. Cada passo precisa de um teste com valor calculado fora do motor. A tabela seguinte dá alvos calculados pelos investigadores a partir das fórmulas citadas; não são exemplos publicados.

| Teste | Resultado esperado |
|---|---|
| Viga contínua, 2 vãos de 4 m, 20 kN/m | M apoio = −40 kNm; reacções 30, 100, 30 kN |
| Amarração B25/A400, Ø12 / Ø16 | 434 / 578 mm |
| Laje 4×4 m interior, 10 kN/m², BS 8110 | −4,96 / +3,84 kNm/m |
| Flexão M = 40 kNm, 20×36 cm úteis, B25/A400 | As = 3,45 cm² |
| Caudal de água com Qa = 2,05 L/s | Qc = 0,80 L/s |

As normas internacionais entram uma de cada vez, como perfis separados: a ordem proposta em `NORMAS.md` é ACI 318 com ASCE 7, depois NBR, depois SANS, e por fim Anexos Nacionais, EC7, EC8 e a 2.ª geração dos Eurocódigos. Há dados de [Eurocódigo 2](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf) suficientes para o que já está implementado. ACI, NBR e SANS só foram lidos em parte e devem ficar desactivados até haver textos completos e testes.

## Conclusão

A palavra "completo" deve ser uma propriedade verificada por projecto, não uma promessa do motor. Cada peça pode sair com um de três estados (verificado, assumido, não calculado), e o caderno só se chama completo quando não restar nenhum impeditivo. Isso transforma a análise crítica no centro do produto: protege o cliente que quer mais do que o lote permite e o técnico que vai assinar.

O maior retorno fora do código está em obter o REGEU integral, a postura do município de teste, páginas legíveis dos anexos do Decreto 15/2004 e os dados de ligação da EDM, e em pedir a um engenheiro e a um arquitecto moçambicanos inscritos que refaçam um projecto de exemplo de ponta a ponta. Nada do que aqui está foi confrontado com um projecto aprovado em Moçambique.
