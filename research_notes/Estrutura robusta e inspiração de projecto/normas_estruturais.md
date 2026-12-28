# Normas estruturais para o motor (RSA, REBAP, Eurocódigos, acções em Moçambique)

## 1. Onde está cada texto oficial, e o que significam as marcas

### Takeaway
O texto integral do RSA e do REBAP lê-se no portal oficial do Diário da República (a página precisa de JavaScript). Os quadros e as fórmulas desenhadas só existem no PDF oficial digitalizado, sem camada de texto, e por isso **não foram lidos em fonte primária**.

Marcas usadas em todo o documento:
- **[P]** lido no texto primário oficial (transcrição HTML do DR ou diploma no Boletim da República).
- **[S]** só em fonte secundária (cópia não oficial, tese, apontamentos, resumo).
- **[D]** calculado ou deduzido por mim a partir de valores marcados.
- **[NE]** não encontrado.

### Cited Findings
- [P] RSA: Decreto-Lei 235/83, DR n.º 125/1983, Série I, 31-05-1983; o portal indica "Em vigor" (em Portugal) — [DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672); PDF digitalizado (quadros, figuras, anexos) — [PDF](https://files.diariodarepublica.pt/1s/1983/05/12500/19912024.pdf)
- [P] REBAP: Decreto-Lei 349-C/83, DR n.º 174/1983, 7.º Suplemento, 30-07-1983 — [DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595); PDF digitalizado — [PDF](https://files.diariodarepublica.pt/1s/1983/07/17407/00990166.pdf); há também [versão consolidada](https://diariodarepublica.pt/dr/legislacao-consolidada/decreto-lei/1983-123306028) (não lida)
- [S] Cópia não oficial do REBAP em PDF com texto — [WordPress](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- Lista de Eurocódigos publicados (LNEC, não aberta) — [LNEC](https://www.lnec.pt/uploads/630a6c16-a9c4-4b8e-b467-36ad3f2736cd.pdf)

### Inferences
- Para fechar os quadros (I, II, III e figura 1 do RSA; I a XVII do REBAP) uma pessoa tem de abrir os dois PDF digitalizados e transcrever. É o passo de validação mais importante antes de confiar no motor.
- Os comentários do regulamento (letra diferente no original) não são matéria regulamentar, e a transcrição HTML não os distingue visualmente.

### Gaps
- Eurocódigos: as normas em si são pagas; só usei publicações do JRC, fabricantes de software e apontamentos. Todos os valores EC abaixo são [S]. Anexos Nacionais: [NE].

## 2. RSA: pesos próprios, sobrecargas, coeficientes psi

### Takeaway
Habitação: 2,0 kN/m² (1,5 com compartimentos definidos até cerca de 20 m²), acessos privados 3,0, faixa de 1 m em varandas 5,0. Os psi de habitação (0,4/0,3/0,2) estão num quadro em imagem.

### Cited Findings
Fonte de todos os [P] desta secção: [RSA no DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672).
- [P] art. 14: aço 77 kN/m³; betão simples 24; betão armado e pré-esforçado 25. Outros materiais: justificar por bibliografia especializada (o RSA não dá alvenaria nem revestimentos).
- [P] art. 15: paredes divisórias, em pavimentos que distribuem bem a carga, como carga uniforme por m² igual a uma percentagem do peso de 1 m de parede (altura total): 40% nas utilizações 35.1.1 a) (habitação), 30% em b) e c).
- [P] art. 34.2: cobertura ordinária 0,3 kN/m² (projecção horizontal) ou 1,0 kN concentrada (só elementos secundários, não simultânea); terraço não acessível 1,0 kN/m²; terraço acessível 2,0 kN/m². art. 34.3: psi das coberturas em geral nulos (excepto terraços acessíveis de usos 35.1.2).
- [P] art. 35.1.1 a): habitação, quartos de hotel: 2,0 kN/m²; 1,5 kN/m² "para habitações em que a compartimentação esteja perfeitamente definida" e compartimentos da ordem de 20 m² no máximo.
- [P] art. 35.1.1 b) 3,0 (escritórios, salas de aula); c) 4,0; d) 5,0; e) 6,0 kN/m². art. 35.1.2: garagem particular de ligeiros 4,0.
- [P] art. 35.1.3: divisórias de posição desconhecida tratam-se como sobrecarga com os valores do art. 15.
- [P] art. 36: varandas 5,0 kN/m² numa faixa de 1 m junto ao parapeito; resto igual ao compartimento contíguo; psi iguais aos do compartimento, aplicados a toda a superfície.
- [P] art. 37.1: acessos (escadas, rampas, galerias, átrios, corredores) iguais aos pavimentos servidos, com mínimo 3,0 (privados) e 5,0 (públicos), excepto átrios e corredores interiores das habitações.
- [P] art. 39: guardas, força horizontal no topo 0,5 kN/m (privado), 1,0 kN/m (público); psi nulos.
- [P] art. 35.2: os psi dos pavimentos estão no quadro III (imagem). O comentário do art. 9.º dá, para uso 35.1.1 c): psi0 = 0,7 e psi2 = 0,4.
- [S] Habitação (35.1.1 a): psi0 = 0,4 como acção acompanhante e psi2 = 0,2 com sismo — [tese ISEP, quadros 16-19](https://recipp.ipp.pt/bitstreams/6be44d28-bd38-4850-bb7b-0ed573859ef6/download) (a tese não diz se são transcrição do RSA). A mesma tese usa 2,0 geral, 3,0 escadas, 0,3 cobertura ordinária.
- [P] art. 18.2 temperatura: psi = 0,6/0,5/0,3.

### Inferences
- [D] Sobrecarga de cobertura de habitação deve ser escolhida pelo tipo de cobertura (0,3 / 1,0 / 2,0), não um valor único.

### Gaps
- [NE] psi1 = 0,3 para habitação: não o confirmei em nenhuma fonte lida. O trio 0,4/0,3/0,2 deve ser confirmado no quadro III do PDF.
- [NE] Pesos de alvenaria, telhas, rebocos em fonte oficial.

## 3. RSA: vento

### Takeaway
O RSA publica as expressões da velocidade de rajada, o que permite calcular a pressão no motor sem a figura 1.

### Cited Findings
Fonte [P]: [RSA no DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672).
- [P] art. 20: zona A = generalidade do território; zona B = Açores, Madeira, faixa costeira de 5 km e altitudes acima de 600 m (e locais da zona A muito expostos).
- [P] art. 21: rugosidade I = interior urbano com edifícios de médio e grande porte; II = restantes (rural, periferia).
- [P] art. 24: rugosidade I: v = 18 (h/10)^0,28 + 14; II: v = 25 (h/10)^0,20 + 14 (m, m/s); w = 0,613 v² (N/m²). Constante abaixo de 15 m (I) e de 10 m (II). Zona B: w = 1,2 x w da zona A.
- [P] art. 22.3 e 24.2: estruturas com igual resposta em qualquer rumo (simetria de revolução): w x 1,3.
- [P] art. 24.3: psi = 0,4/0,2/0; psi0 = 0,6 em edifícios com usos 35.1.2 e 35.1.3 quando a sobrecarga é a acção de base.
- [P] art. 7.1: não combinar, no mesmo elemento, sobrecargas de pessoas (ou de cobertura ordinária) com neve ou vento. (Ver, porém, o exemplo do art. 9.º, que combina sobrecarga 35.1.1 c) com vento.)
- [P] art. 23: o método estático não serve para frequências próprias abaixo de cerca de 0,5 Hz.
- [S] Coeficientes de pressão interior (anexo I): +0,2 (duas faces permeáveis, vento normal a face permeável); -0,3 (vento normal a face impermeável, ou quatro faces igualmente permeáveis); 0,75 delta_pe (face permeável dominante); delta_p = delta_pe - delta_pi — [Brady, U. Évora](http://rdpc.uevora.pt/bitstream/10174/15463/1/TESE%20-%20Luisa%20Brady.pdf)
- [S] Valores arredondados 0,70 kN/m² (rug. I, até 15 m) e 0,90 kN/m² (rug. II, até 10 m), zona A — [Brady](http://rdpc.uevora.pt/bitstream/10174/15463/1/TESE%20-%20Luisa%20Brady.pdf)

### Inferences
- [D] Pelas fórmulas: I, h <= 15 m: v = 34,2 m/s, w = 0,715 kN/m²; II, h <= 10 m: v = 39,0 m/s, w = 0,932 kN/m². Casas de 1 a 3 pisos caem praticamente sempre nos patamares constantes (rural).
- A zona A/B é uma divisão de Portugal; em Moçambique não se transpõe (ver secção 6).

### Gaps
- [NE] Coeficientes de forma de paredes e coberturas (anexo I, figuras/quadros em imagem).

## 4. RSA: sismo, combinações e coeficientes de segurança

### Takeaway
Método simplificado: beta = beta0 x alfa / eta, limitado entre 0,04 alfa e 0,16 alfa. gama_g = 1,5 (1,0 se favorável), gama_q = 1,5.

### Cited Findings
Fonte [P]: [RSA](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672).
- [P] art. 28: zonas A, B, C, D por ordem decrescente de sismicidade (só Portugal). art. 29.2: terreno I = rochas e solos coerentes rijos; II = coerentes muito duros, duros, médios e incoerentes compactos; III = coerentes moles e muito moles e incoerentes soltos. art. 29.3: psi do sismo nulos.
- [P] art. 30.4, edifícios "correntes" (método estático): sem distribuição desproporcionada massa/rigidez em planta; sem grandes variações em altura; malha ortogonal não demasiado deformável; pisos como diafragma indeformável. O comentário precisa: distância centro de massa / centro de rigidez <= 15% da dimensão perpendicular; frequência > 0,5 Hz e > 8/n.
- [P] art. 30.5: fora dessas condições, mas com alguma ductilidade: forças = 0,22 alfa x cargas (vertical: menos um terço).
- [P] art. 30.6: dispensa instabilidade de conjunto se o deslocamento relativo entre pisos < 1,5% da altura.
- [P] art. 31.2: beta = beta0 alfa/eta; 0,04 alfa <= beta; com ductilidade não precisa de exceder 0,16 alfa.
- [P] art. 31 (estimativa): f = 12/n (pórtico), 16/n (pórtico-parede), 6b/h (parede), em Hz, pressupondo alvenarias em proporção normal.
- [P] art. 31.1: beta multiplica G + psi2 Q. art. 32.2: forças ao nível dos pisos, com excentricidades (figura 2); em estrutura simétrica e uniforme, factor de torção qsi = 1 + 0,6 x/a.
- [P] REBAP art. 33.2, coeficientes eta (ductilidade normal / melhorada): pórtico 2,5/3,5; pórtico-parede 2,0/2,5; parede 1,5/2,0. art. 33.4: menos 30% para edifícios essenciais. Vertical: 1,0 — [REBAP](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595)
- [S] alfa: A 1,0; B 0,7; C 0,5; D 0,3 — [tese IST](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090418549/dissertacao_ricardo_VF.pdf)
- [S] beta0 (f em Hz): terreno I: 0,17 raiz(f) para 0,5 <= f < 5,6, 0,40 para f >= 5,6; II: 0,20 raiz(f) para 0,5 <= f < 4,0, 0,40 acima; III: 0,23 raiz(f) para 0,5 <= f < 2,0, 0,32 acima — [mesma tese](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090418549/dissertacao_ricardo_VF.pdf)
- [P] art. 9.2 e exemplo: fundamental Sd = 1,5 G + 1,5 (Q_base + soma psi0 Q_i); com sismo de base Sd = G + 1,5 E + psi2 Q; acidental Sd = G + Fa + psi2 Q. art. 9.3: gama_g 1,5 / 1,0; gama_q 1,5.
- [P] art. 10: equilíbrio com gama_f justificados. art. 12 (utilização, gama = 1): rara = Gm + Qk base + psi1 outras; frequente = Gm + psi1 base + psi2 outras; quase permanente = Gm + psi2 Q.
- [P] REBAP art. 47.2: gama_g pode descer a 1,35 para permanentes previstas com muito rigor (pré-esforço: 1,2). art. 47.3: gama_c = 1,5; gama_s = 1,15 — [REBAP](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595)

### Inferences
- [D] Moradia de 2 pisos em pórtico: f = 6 Hz, logo beta0 = 0,40 em terrenos I e II e 0,32 em III; com alfa = 1,0 e eta = 2,5, beta = 0,16 (I, II), que coincide com o tecto 0,16 alfa.
- Usar eta = 3,5 só é legítimo se o motor cumprir todo o capítulo XII do REBAP.

### Gaps
- [NE] em fonte legível: expressão da força por piso F_ki e das excentricidades e1i/e2i (imagens do art. 32.2). Transcrever do PDF antes de implementar; não usar de memória.
- [NE] Anexo III (espectros de potência).

## 5. REBAP: materiais, flexão, esforço transverso, punçoamento

### Takeaway
B20/B25/B30: fcd = 10,7/13,3/16,7 MPa. Transverso Vrd = Vcd + Vwd com bielas a 45º, tau1 = 0,6 fctd, tau2 = 0,3 fcd. Atenção: a classe B é definida por cubos; B25 não é C25/30.

### Cited Findings
[P] = [REBAP no DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595); [S-WP] = [cópia WordPress](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf).
- [P] memória justificativa: a designação das classes continua a privilegiar o ensaio em cubos.
- [S-WP] art. 19: fcd 10,7 / 13,3 / 16,7 MPa e fctd 0,93 / 1,07 / 1,20 MPa (B20/B25/B30), gama_c = 1,5.
- [S-WP] art. 25: fsyd = fsyk/1,15, diagrama bilinear.
- [P] art. 52: secções planas; betão sem tracção; ecu = 3,5 por mil (variando até 2 por mil em compressão uniforme); es máx. 10 por mil. Flexão desviada: (Mx/Mx0)^a + (My/My0)^a = 1, a = 1,2 (rectangular com armadura igual nas 4 faces) ou 1 por segurança.
- [S-WP] parábola-rectângulo é o diagrama do betão (art. 20); ver memória [P], que confirma a opção.
- [P] art. 49.2: redistribuição delta >= 0,44 + 1,25 x/d (<= B40); 0,75 <= delta <= 1 (nós fixos), 0,90 (nós móveis). art. 50.2: lajes contínuas, +/- 25% nos apoios.
- [P] art. 53.2: Vcd = tau1 bw d. Lajes sem armadura transversal: multiplicar por 0,6 (1,6 - d), d em m, factor >= 0,6. Vcd = 0 com tracção significativa; com compressão, factor 1 + M0/MSd <= 2.
- [P] art. 53.3: Vwd = 0,9 d (Asw/s) fsyd (1 + cotg a) sen a, 45º <= a <= 90º. art. 53.4: VRd <= tau2 bw d. Comentário: tau1 = 0,6 fctd, tau2 = 0,3 fcd (quadros VI e VII).
- [P] art. 54: VRd = vRd u; vRd = eta tau1 d; eta = 1,6 - d >= 1; u = contorno mínimo a distância >= d/2 da área carregada. Válido se a área carregada estiver a >= 5d de bordos livres. Com armadura: 4/3 da componente normal (fsyd <= 350 MPa), no máximo 1,6 x o valor sem armadura.

### Inferences
- [D] tau1 = 0,56 / 0,64 / 0,72 MPa e tau2 = 3,2 / 4,0 / 5,0 MPa (B20/B25/B30), pelas expressões do comentário; confirmar contra os quadros VI e VII.
- [D] A400: fsyd = 348 MPa; A500: 435 MPa.
- [D] fcd 13,3 x 1,5 = 20 MPa cilíndrico: B25 corresponde aproximadamente a C20/25, B30 a C25/30. O motor não deve tratar "B25" e "C25/30" como iguais.

### Gaps
- [NE] em primário: quadro IV (valores de cálculo) e quadro dos aços; expressões de punçoamento excêntrico (imagens).
- Fundações: não há capítulo de sapatas no índice oficial do REBAP (o comentário do art. 51 apenas as refere).

## 6. Moçambique: acções e regulamento próprio

### Takeaway
Não encontrei regulamento moçambicano geral de estruturas, mas existe um zonamento oficial de ciclones e sismos: Diploma Ministerial 122/2021, obrigatório para edificações **escolares**.

### Cited Findings
- [P] Diploma Ministerial n.º 122/2021, BR I Série n.º 206, 26-10-2021 (Ministérios da Educação e das Obras Públicas): aprova directrizes de resiliência para edificações escolares (novas, reabilitação, reconstrução) — [BR via FAOLEX](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- [P] art. 8, zonas de ciclone: I 43-57 m/s (155-207 km/h), 113-119 daN/m²; II 31-43 m/s, 59-113; III 19-31 m/s, 22-59; IV < 19 m/s, < 22 — [mesmo](https://faolex.fao.org/docs/pdf/moz206228.pdf). A legenda do anexo I dá valores "normais" e "extremos" que não coincidem totalmente com o artigo.
- [P] art. 9, sismo (10% em 50 anos): zona I (Mercalli VIII) 0,163-0,244 g; II (VII) 0,040-0,163 g; III (VI) <= 0,040 g. Os mapas (anexos) são imagens; não há lista de distritos — [mesmo](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- [P] o diploma não nomeia norma estrutural (nem RSA nem Eurocódigos); remete para "normas técnicas moçambicanas" — [mesmo](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- [S] Notícia ONU-Habitat sobre o decreto de escolas resilientes — [ONU-Habitat](https://unhabitat.org/news/24-jun-2022/mozambique-launches-decree-to-enforce-school-buildings-be-climate-resilient)
- [S] O OpenQuake refere que o país se apoia em regulamentos portugueses, sem zonamento sísmico próprio — [OpenQuake](https://docs.openquake.org/global_risk_model/africa/exposure/design_regulations.html)
- [S] Estudo académico (UP Moçambique) usa REBAP e RSA como "regulamentos em vigor" no país, sem citar diploma moçambicano — [UP](https://repositorio.up.ac.mz/server/api/core/bitstreams/98220d2c-57af-4d88-89d4-0e7419d5e558/content)
- [S] Banco Mundial: maior perigosidade sísmica a noroeste de Lichinga (Niassa) e em Manica; projecto sismo-resistente em geral não aplicado — [perfil de risco](https://documents1.worldbank.org/curated/en/845611574234249644/text/Disaster-Risk-Profile-Mozambique.txt)
- [S] GFDRR: vento de 10 min para período de retorno de 100 anos entre 26 e 38 m/s nas escolas estudadas — [GFDRR](https://www.gfdrr.org/sites/default/files/publication/1230818-002-ZKS-0008-r-Multi-Hazard%20Risk%20Assessment%20for%20the%20Schools%20Sector%20in%20Mozambique%20final.pdf)

### Inferences
- [D] Pela relação w = 0,613 v², 57 m/s dá cerca de 199 daN/m² (os restantes limites 113, 59 e 22 batem certo). O "119" do art. 8 é provavelmente gralha de 199. Não o corrigir sem confirmar no BR.
- [D] A zona I de ciclone (até cerca de 2,0 kN/m²) excede muito o RSA rural (0,93, ou 1,12 em zona B). Um motor para o litoral moçambicano que use só o RSA pode subdimensionar coberturas e ligações. Recomendo que o vento seja um parâmetro de local, com as zonas do DM 122/2021 como referência (aplicação a habitação é escolha de projecto, não obrigação).
- [D] Para sismo, mapear alfa do RSA às zonas moçambicanas não tem base normativa; é melhor pedir ag/zona ao utilizador e usar espectro EC8 ou um coeficiente declarado.

### Gaps
- [NE] Regulamento moçambicano geral de acções ou betão; norma INNOQ que adopte os Eurocódigos; diploma que mande aplicar RSA/REBAP (a aplicação é prática corrente, segundo fontes secundárias). Confirmar com a Ordem dos Engenheiros de Moçambique ou o MOPHRH.
- Atribuição de distritos às zonas: só nos mapas do BR (ler visualmente).

## 7. REBAP: pilares, encurvadura, flecha, fendilhação

### Takeaway
As regras de encurvadura estão quase todas em texto oficial e são directamente implementáveis. A flecha dispensa cálculo se se cumprirem as relações vão/altura.

### Cited Findings
[P] = [REBAP no DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595).
- [P] art. 59: lambda = l0/i (secção só de betão); l0 = eta l. Nós fixos: eta = min(0,7 + 0,05(a1+a2); 0,85 + 0,05 a_min) <= 1. Nós móveis: min(1,0 + 0,15(a1+a2); 2,0 + 0,3 a_min). a = soma rigidez dos pilares / soma das vigas no nó. Sapata com encastramento parcial a = 1; perfeito 0; rotulada 10.
- [P] art. 61.2: momento adicional NSd (ea + e2 + ec), por direcção; art. 61.3: verificação desviada linear Mx'/Mx0 + My'/My0 <= 1.
- [P] art. 61.4, dispensa se: MSd/NSd >= 3,5 h (lambda <= 70), ou >= 3,5 h lambda/70; ou lambda <= 35 (nós móveis); ou, nós fixos, lambda <= 50 - 15 (MSd,b/MSd,a).
- [P] art. 62.2 (nós fixos): MSd = max(0,6 Ma + 0,4 Mb; 0,4 Ma).
- [P] art. 63.2: ea = l0/300 >= 2 cm. art. 63.3: e2 = (1/r) l0²/10; 1/r = (5/h) x 10^-3 x eta, eta = 0,4 fcd Ac/NSd <= 1. art. 63.4: ec = (MSg/NSg + ea) [exp(fi_c NSg/(NE - NSg)) - 1].
- [S] ec desprezável se MSd/(NSd h) >= 2,0 e lambda <= 70; fi_c corrente 2,5 (art. 63.4); lambda máx. 140 (art. 64) — [cópia](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf). O limite 140 está também [P] no art. 120.2.
- [S] art. 58, nós fixos: condição global com limite 0,2 + 0,1 n (n < 4) ou 0,6 (n >= 4); a expressão do primeiro membro é imagem — [cópia](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- [P] art. 72.2: flecha limite vão/400 (combinações frequentes); se afectar divisórias, <= 1,5 cm. art. 72.3: considera-se satisfeita cumprindo arts. 89, 102, 113.
- [P] art. 89.1: li/h <= 20 eta (vigas), eta = 1,4 (A235), 1,0 (A400), 0,8 (A500); com divisórias também li/h <= (120/li) eta (comentário: 8000 a/li x eta).
- [P] art. 102.2: lajes li/h <= 30 eta; com divisórias li/h <= (180/li) eta (comentário: 12000 a/li x eta); li = alfa l (menor vão), em m.
- [P] art. 70: wk = 1,7 wm; wm = srm x esm; esm = (ss/Es)[1 - b1 b2 (ssr/ss)²] >= 0,4 ss/Es; b1 = 1 (alta aderência; A400 EL e redes A500 EL contam) ou 0,5; b2 = 0,5 (frequente/quase perm.) ou 1,0 (rara). art. 70.3: em casos correntes e ambiente pouco ou moderadamente agressivo, dispensa cálculo se cumpridos os espaçamentos dos arts. 91 e 105. art. 71: compressão máx. 0,8 fcd (combinações raras).

### Inferences
- Para o motor: aplicar primeiro art. 89/102 como pré-dimensionamento e só calcular flechas quando falhar.

### Gaps
- [NE] quadro XIII/XV (alfa do vão equivalente), expressão de srm, valores de w do art. 68, quadro XIV (espaçamento máximo em vigas): imagens.

## 8. REBAP: disposições construtivas (lajes, vigas, pilares, recobrimento, amarração)

### Takeaway
Os mínimos construtivos estão em texto oficial; diâmetros de dobragem e coeficientes de emenda estão em quadros não lidos.

### Cited Findings
[P] = [REBAP no DR](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595); [S] = [cópia](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf).
- [P] art. 77.2: distância livre entre varões >= maior diâmetro e >= 2 cm.
- [P] art. 78.2 recobrimento (< B30, elementos não laminares): 2,0 / 3,0 / 4,0 cm (pouco / moderadamente / muito agressivo); menos 0,5 em lajes, menos 0,5 em B30-B40; mínimo absoluto 1,5 cm; nunca menor que o diâmetro. art. 151: tolerância -0,5 cm.
- [P] art. 80.2: boa aderência: varões a 45-90º, ou elemento <= 25 cm na betonagem, ou metade inferior, ou a > 30 cm da face superior. Outras: fbd x 0,7.
- [S] art. 80.4: fbd = 0,3 fcd (aderência normal) ou 2,25 fctd (alta).
- [S] art. 81: lb,net = a1 (As,cal/As,ef)(fi/4)(fsyd/fbd); a1 = 0,7 (curvas, em tracção) ou 1; mínimos 10 fi, 100 mm, 0,3 lb (tracção), 0,6 lb (compressão).
- [S] art. 84: emenda lb,o = a2 lb,net >= 15 fi e >= 20 cm (a2 no quadro XII).
- [S] art. 90: rho mín. = 100 As/(bt d) = 0,25 (A235), 0,15 (A400), 0,12 (A500); máx. 4% (tracção ou compressão).
- [P] art. 92-93: translação al = d (estribos verticais), 0,75 d ou 0,5 d com inclinados [S]; [P] art. 93.2: levar >= 1/4 da armadura de vão aos apoios; amarrar para Fs = VSd al/d; apoios directos permitem reduzir 1/3.
- [P] art. 94: ramos <= d e <= 60 cm; percentagem mínima de estribos 0,16 / 0,10 / 0,08 (A235/A400/A500); s <= 0,9d (máx. 30 cm) se VSd <= tau2 bw d/6; 0,5d (25 cm) até 2/3 tau2 bw d; 0,3d (20 cm) acima.
- [P] art. 96: armadura de alma se h > 1 m, >= 4% da longitudinal por face.
- [P] art. 100: laje = largura > 5 x espessura; recomenda-se armar em duas direcções se vão maior <= 2 x menor. art. 102.1: espessura mín. 5 cm (terraço não acessível), 7 (cargas distribuídas), 10/12 (cargas concentradas), 15 (sobre pilares).
- [P] art. 104: mínimos do art. 90 em cada direcção. art. 105: s <= 1,5 h e <= 35 cm. art. 106: levar >= 1/2 da armadura de vão aos apoios; al = 1,5 d sem estribos. art. 107.2: 1,2d/0,6d no vão; 1,5d <= 60 cm transversal. art. 108: distribuição >= 20% da principal, s <= 35 cm; sobre apoios não considerados, até >= 1/4 do vão. art. 109: bordos livres, 2 varões + transversal 0,025 d cm²/m (A400/A500), 0,05 d (A235).
- [P] art. 110: punçoamento, armadura até 1,5d, afastamentos <= 0,75d.
- [P] art. 114-117 (aligeiradas): nervura >= 5 cm, faces a <= 80 cm; lajeta >= 5 cm (3-4 com blocos); malha <= 25 cm (35 paralela às nervuras).
- [P] art. 120: pilar >= 20 cm (15 em T/L/I com rectângulos de 20 de comprimento); lambda <= 140.
- [P] art. 121: As >= 0,8% (A235) ou 0,6% (A400/A500); reduzível se o betão sobra, nunca < 0,4% / 0,3%; máx. 8% incluindo emendas; fi >= 12 (A235) ou 10 mm; 1 por canto, 6 em circulares; s <= 30 cm (faces <= 40 cm: só cantos).
- [P] art. 122: cintas s <= min(12 fi_L menor; menor dimensão; 30 cm); fi >= 8 mm se fi_L >= 25; ângulo <= 135º em torno de cada varão (dispensa a < 15 cm de varão travado).
- [P] arts. 124-126: parede >= 10 cm, lambda <= 120, armadura vertical 0,4/0,3% a 4%.
- [P] arts. 148-149: tolerâncias: secção +/- 0,05a (a < 40 cm); d +/- 0,075d (d <= 20 cm).

Ductilidade melhorada (só se eta melhorado), [P]:
- art. 143: viga b >= h/4 e >= 20 cm; l/h >= 4; x/d <= 0,3 junto aos nós; armadura de uma face >= 50% da oposta; >= 2 fi 12 por face; em 2d: estribos fechados s <= 0,25d e 15 cm, 1.º a <= 5 cm; Vcd = 0; VSd por capacidade (1,25 MRd).
- art. 144: NSd <= 0,6 fcd Ac; lado >= 30 cm; lambda <= 70; As 0,6% (A400/A500) a 6%; pilar forte-viga fraca; zonas extremas (>= maior dimensão e h/6): s <= 10 cm, fi >= 8 mm; sem emendas nessas zonas.
- art. 145: cintas nos nós s <= 10 cm.

### Inferences
- Um pilar 20x20 (mínimo corrente) só é compatível com ductilidade normal (eta = 2,5).

### Gaps
- [NE] quadro X (diâmetros de dobragem), XI (fbd tabelado), XII (a2).
- [P, por ausência no índice oficial] o REBAP não tem artigo sobre **escadas** nem sobre **pilares curtos** (as "consolas curtas", arts. 135-137, são outra coisa). Escadas dimensionam-se como lajes; dimensões geométricas pertencem ao REGEU (fora deste âmbito). Pilares curtos: capacidade ao corte (art. 144.5 como boa prática) e revisão por engenheiro.

## 9. Eurocódigos: equivalentes e diferenças materiais

### Takeaway
Diferenças que mudam resultados: gama_G 1,35 vs 1,5; psi0 de habitação 0,7 vs 0,4; classes de betão (cubo/cilindro); transverso de biela variável; punçoamento a 2d vs d/2; recobrimentos nominais maiores.

### Cited Findings (todos [S])
- EC0: gama_G 1,35/1,00; gama_Q 1,5/0; psi (hab., cat. A) 0,7/0,5/0,3; vento 0,6/0,2/0; cobertura H 0/0/0 — [VUT Brno](https://www.fce.vutbr.cz/bzk/simunek.p/prvky/01_cv1_zatizeni_teorie_tabulky.pdf); confirmado para habitação em [UBI](https://ubibliorum.ubi.pt/bitstreams/a3b93171-c48c-4274-a636-9687804e9064/download)
- EC1: pisos cat. A 1,5-2,0 kN/m² (Qk 2-3 kN); escadas 2,0-4,0; varandas 2,5-4,0; cobertura H recomendado 0,4 e 1,0 kN — [VSB](https://homel.vsb.cz/~ros11/EN/01%20Actions%20on%20structures/02%20EN%201991-1-1%20Imposed%20loads%20on%20buildings.pdf)
- EC1 vento: vb = cdir cseason vb0; qb = 0,5 x 1,25 vb²; cr = 0,19 (z0/0,05)^0,07 ln(z/z0); z0/zmin por categoria: 0: 0,003/1; I: 0,01/1; II: 0,05/2; III: 0,3/5; IV: 1,0/10 m; betão simples 24 kN/m³ — [JRC Handbook 3](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2021-12/handbook3.pdf)
- EC2: fcd = acc fck/gama_c (acc = 1,0 no diapositivo); VRd,c = 0,12 k (100 rho fck)^(1/3) bw d, k = 1 + raiz(200/d[mm]), rho <= 0,02; VRd,s = (Asw/s) z fywd cot(teta), 1 <= cot <= 2,5; punçoamento u1 a 2d; l/d = K[11 + 1,5 raiz(fck) r0/r + 3,2 raiz(fck)(r0/r - 1)^1,5] (r <= r0), r0 = raiz(fck) x 10^-3, K = 1,0 / 1,3 / 1,5 / 1,2 / 0,4; fbd = 2,25 n1 n2 fctd — [JRC, Walraven](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/EN1992_1_Walraven.pdf)
- EC2 emendas: a6 = raiz(rho1/25), entre 1,0 e 1,5 — [eurocodes.fi](https://www.eurocodes.fi/wp-content/uploads/1992/sahkoinen1992/EN-1992.pdf)
- EC2 pormenorização: As,min viga/laje 0,26 fctm/fyk bd >= 0,0013 bd; máx. 0,04; estribos Asw,min = 0,08 b s raiz(fck)/fyk, s <= 0,75d; lajes s <= 3h <= 400 mm (2h <= 250 nas zonas de momento máximo); pilares: armadura máx. 0,04 bh, cintas fi >= max(6; fi_L/4), s <= min(20 fi_L; b; 400 mm), x 0,6 junto a vigas/lajes e emendas — [Concrete Centre](https://concretecentre.com/Codes/Eurocode-2/Detailing.aspx). O mínimo de armadura longitudinal de pilar saiu corrompido ("0,10 NEd/fyk ... 0,002 bh"): **confirmar** antes de usar.
- EC2 2.ª ordem: lambda_lim = 20 A B C / raiz(n); A = 1/(1+0,2 fi_ef) (0,7 por defeito), B = raiz(1+2w) (1,1), C = 1,7 - rm (0,7); n = NEd/(Ac fcd) — [Tekla](https://help.trimble.com/doc/tekla-structural-designer/2024/ref_columnstackclassificationcolumnsec2)
- EC2 recobrimento: c_nom = c_min + 10 mm; S4/XC4 c_min,dur = 30 mm — [eurocodeapplied](https://eurocodeapplied.com/design/en1992/concrete-cover/details/ec2-concrete-cover-detailed-calculation)
- EC7: DA1-1 = A1+M1+R1; DA1-2 = A2+M2+R1; DA2 = A1+M1+R2; DA3 = A(1/2)+M2+R3. A1 1,35/1,5; A2 1,0/1,3; M2: tan(fi') e c' 1,25, cu 1,4; R2 capacidade resistente 1,4. Capacidade drenada R/A' = c'Nc.. + q'Nq.. + 0,5 g'B'Ng.. — [JRC EUR 26227](https://publications.jrc.ec.europa.eu/repository/bitstream/JRC85029/lbna26227enn.pdf)
- EC8 terrenos (S; TB; TC; TD) Tipo 1: A 1,0;0,15;0,4;2,0 | B 1,2;0,15;0,5;2,0 | C 1,15;0,2;0,6;2,0 | D 1,35;0,2;0,8;2,0 | E 1,4;0,15;0,5;2,0. Tipo 2 (Ms <= 5,5): A 1,0;0,05;0,25;1,2 | B 1,35;0,05;0,25;1,2 | C 1,5;0,1;0,25;1,2 | D 1,8;0,1;0,3;1,2 | E 1,6;0,05;0,25;1,2 — [JRC, Carvalho](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/S2_EC8-Lisbon_E%20CARVALHO.pdf)
- EC8 DCM (tabelas lidas com formatação degradada): pilares: zona crítica max(hc; bc; 0,45 m; lcl/6), cintas fi >= 6, s <= min(8 dbL; b0/2; 175 mm), armadura máx. 4%; vigas: zona crítica hw, s <= min(8 dbL; hw/4; 24 dbw; 225 mm) — [JRC EUR 25204](https://publications.jrc.ec.europa.eu/repository/bitstream/JRC68411/lbna25204enn.pdf)

### Inferences
- [D] Para a mesma moradia, 1,35 G + 1,5 Q (EC) é em geral menos exigente que 1,5 G + 1,5 Q (RSA). Não misturar famílias.

### Gaps
- [NE] escolhas dos Anexos Nacionais português e sul-africano; xi da eq. 6.10b; vmin do EC2 em forma legível; quadro 4.4N completo (XC1 a XC3, XS); diâmetros de mandril EC2; As,max/min de pilar confirmado; regra de pilar curto do EC8 (lcl/hc < 3): não localizada nas fontes lidas; factores de importância do EC8; regras de alvenaria simples.

## 10. Prioridades para o motor (síntese)

### Takeaway
O perfil rsa-rebap pode agora ser conferido contra texto oficial em quase tudo o que é texto; o que falta são quadros e figuras.

### Cited Findings
- Ver secções 2 a 8 (artigos citados).

### Inferences
- Verificar no código: (1) equivalência B25 vs C25/30; (2) psi por família; (3) dispensa de encurvadura com a terceira condição do art. 61.4; (4) relações vão/altura 20 eta (vigas) e 30 eta (lajes) e limite vão/400 em vez do método de flecha do EC2 no perfil REBAP; (5) vento como dado de local, sem assumir zonas portuguesas; (6) limites de ductilidade quando eta > valor normal.
- Todo o resultado continua a exigir validação e assinatura por engenheiro.

### Gaps
- Lista para transcrição manual a partir dos PDF oficiais: RSA quadros I, II, III, figura 1, fórmulas do art. 32.2, anexo I; REBAP quadros IV, VI, VII, X a XV, art. 58, art. 70.2, art. 90.
