# Blindar a estrutura antes de desenhar mais

A prioridade é **fechar quatro falhas do cálculo que podem estar do lado inseguro**, antes de acrescentar funções: falta a combinação de carga permanente mínima com vento ou sismo, o comprimento de encurvadura dos pilares é fixo em 0,8, o corte nos pilares correntes não é verificado e a viga de patamar não entra no pórtico. O motor não se valida contra o Neufert nem contra o CYPECAD, mas contra o texto do RSA e do REBAP, contra casos resolvidos à mão e contra um segundo programa de cálculo. O texto oficial destes regulamentos está acessível, mas vários quadros e fórmulas só existem em imagem e ainda não foram lidos em fonte primária. Do CYPECAD há um manual de cálculo público, mas não há código fonte; do ArchiCAD aproveitam-se as ideias, não as bibliotecas. Há código permissivo em Rust e Python que serve de apoio, e material de inspiração muito acima das 200 peças em plantas e vãos, mas quase nada de cortes de moradias. Todo o resultado continua a ser pré-dimensionamento, a validar e assinar por engenheiro.

Já feito hoje: os cortes A-A e B-B são desenhados; os pilares do patamar são dimensionados como pilares curtos (corte pela capacidade, 1,1 × 2 MRd / altura livre, com cintas em toda a altura); e estão incluídas 683 plantas ResPlan (CC BY 4.0) com um comando de inspiração. Os pórticos continuam sem o nó a meia altura.

**Actualização depois desta auditoria, no mesmo dia.** Três das quatro falhas descritas abaixo foram tratadas no motor: o pórtico passou a ter os casos só com cargas permanentes mais vento ou sismo; o comprimento de encurvadura passou a ser calculado para nós móveis (EN 1992-1-1, expressão 5.16), nunca inferior à altura; o corte de todos os pilares é verificado pela capacidade e as cintas apertam quando necessário. Também se avisa quando o solo é argila mole ou areia solta. **Continuam por fazer** o nó a meia altura no pórtico e a alternância de sobrecargas. O texto que se segue descreve o motor antes destas correcções.

## As normas estão acessíveis, mas os quadros exigem transcrição humana

O [RSA](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672) e o [REBAP](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595) lêem-se no Diário da República; os quadros e figuras estão nos PDF digitalizados do [RSA](https://files.diariodarepublica.pt/1s/1983/05/12500/19912024.pdf) e do [REBAP](https://files.diariodarepublica.pt/1s/1983/07/17407/00990166.pdf). Confirmam-se em texto oficial os pesos volúmicos, a **sobrecarga de habitação de 2,0 kN/m²**, o mínimo de 3,0 em escadas privadas, as expressões do vento e do coeficiente sísmico e γg = γq = 1,5. Os coeficientes ψ de habitação (0,4, 0,3 e 0,2) estão num quadro em imagem; só o 0,4 e o 0,2 apareceram em fonte secundária ([tese ISEP](https://recipp.ipp.pt/bitstreams/6be44d28-bd38-4850-bb7b-0ed573859ef6/download)). Alguém tem de abrir os PDF e transcrever os quadros I a III e o anexo I do RSA, as fórmulas do art. 32.2 e os quadros IV, VI, VII e X a XV do REBAP.

Os Eurocódigos não são um sinónimo. Usam γG = 1,35 e ψ0 de habitação 0,7 ([VUT Brno](https://www.fce.vutbr.cz/bzk/simunek.p/prvky/01_cv1_zatizeni_teorie_tabulky.pdf)), bielas de inclinação variável e punçoamento a 2d ([JRC](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/EN1992_1_Walraven.pdf)). As classes de betão também diferem: o REBAP designa por cubos, e **B25 corresponde aproximadamente a C20/25, não a C25/30**. Esses valores vieram de fontes secundárias, e os Anexos Nacionais não foram obtidos.

Para Moçambique não se encontrou um regulamento geral de estruturas próprio. Existe o [Diploma Ministerial 122/2021](https://faolex.fao.org/docs/pdf/moz206228.pdf), feito para escolas, com zonas de ciclone até 57 m/s e sismo até 0,244 g. O texto lido dá "113-119 daN/m²" para a zona I, mas 57 m/s correspondem a cerca de 199, pelo que há provável erro de extracção. O motor já usa 1,99 kN/m² por defeito; deve dizer no relatório que é um valor reconstruído, a confirmar no Boletim da República. Os coeficientes sísmicos 0,16, 0,11 e 0,05 por zona não têm base normativa.

O Neufert é uma obra protegida e não foi usado. Substitui-se por regras citáveis: o REGEU moçambicano para áreas, corredores e vãos (lido em [cópia não oficial](https://www.slideshare.net/slideshow/regeupdf/253804545)), o [RGEU português](https://fenix.tecnico.ulisboa.pt/downloadFile/282093452092527/RGEU.pdf) para escadas (cobertor mínimo 0,25 m, espelho máximo 0,193 m), o [DL 163/2006](https://rdpc.uevora.pt/bitstream/10174/11734/6/Anexo%202_Decreto-Lei%20n.%c2%ba%20163_2006.pdf) para acessibilidade e a [norma britânica de áreas](https://www.gov.uk/government/publications/technical-housing-standards-nationally-described-space-standard/technical-housing-standards-nationally-described-space-standard), de licença aberta, como referência de conforto. Só a primeira é base para Moçambique; as outras entram como aviso.

## A auditoria do código revela falhas que os testes actuais não apanham

Esta secção resulta da leitura de `estrutura.rs`, `portico.rs`, `normas.rs`, `verif.rs`, `armaduras.rs` e `escada_estrutura.rs`. É uma revisão estática: o motor não foi executado sobre projectos para medir o efeito de cada falha. Há 22 testes no código, quase todos de peças isoladas, e nenhum verifica o dimensionamento de um edifício completo.

### Quatro falhas do lado potencialmente inseguro

**Falta o caso de carga gravítica mínima.** `portico.rs` analisa cinco casos: gravidade de cálculo, vento nos dois sentidos com essa gravidade e sismo nos dois sentidos com a carga de serviço. Não existe 1,0 G ± 1,5 W. O RSA prevê γg = 1,0 quando a permanente é favorável ([RSA, art. 9.º](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)). Com menos esforço axial, um pilar pouco carregado resiste a menos momento e a sapata derruba mais facilmente. Na verificação da sapata, o esforço sob vento é ainda obtido dividindo por 1,5 um caso que inclui toda a sobrecarga, o que sobrestima o peso estabilizante. Também não há alternância de sobrecarga entre vãos.

**O comprimento de encurvadura é sempre 0,8 vezes 3,6 m.** O REBAP dá l0 = η l, com η até 1 em estruturas de nós fixos e **η não inferior a 1 em nós móveis** ([art. 59](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595)). Um pórtico sem paredes resistentes não demonstra ser de nós fixos. Num pilar de 20 cm, passar l0 de 2,88 para 3,6 m leva a esbelteza de 50 para 62 e a excentricidade de segunda ordem (com η de curvatura = 1) de 2,1 para 3,2 cm. A amplificação global que o motor aplica quando θ > 0,1 não substitui esta verificação. Faltam ainda a excentricidade de fluência ou a sua dispensa (arts. 61.4 e 63.4) e, na flexão desviada, as excentricidades adicionais na segunda direcção (art. 61.2).

**O corte nos pilares correntes não é verificado.** O pórtico devolve aos pilares apenas N e M, e `Norma::cintas` escolhe o espaçamento só pelo diâmetro e pela secção. O espaçamento cumpre a regra construtiva do art. 122, mas nenhum cálculo compara o corte do vento ou do sismo com a resistência.

**A escada tem dois percursos de carga incompatíveis.** A viga de patamar é calculada como apoiada nos pilares a meia altura, mas a carga da escada é entregue às vigas de piso que contornam o vão. O pórtico não recebe a reacção nem o momento a meia altura e o lanço inclinado não entra como contraventamento. A verificação de pilar curto agora existente é uma boa protecção local e usa a altura livre real, como deve ser: a meio piso, a relação altura/secção fica perto de 4,8 e o gatilho do EC8 (menor que 3) não dispara. O corte de cálculo sobe **2,25 vezes**, de 43,7 para 98,2 kN no caso de ensaio abaixo. Recalculei esse caso de forma independente e os valores fecham (MRd = 53,6 kNm, com fcd = 16,67 MPa); com α_cc = 0,85, como no perfil `eurocodigo`, ficam 52,0 kNm e 95,3 kN. Falta calcular o corte também pela análise, tratar o caso lcl < 1,5 h com diagonais ou rejeição, e assinalar pilares encurtados por alvenaria a meia altura ([Fardis, JRC](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/S5_EC8-Lisbon_M%20FARDIS.pdf)). Se a arquitectura permitir, é melhor separar o patamar dos pilares principais; essa alternativa é juízo de projecto, sem fonte lida.

### Lacunas de rigor que convém fechar a seguir

As lajes usam coeficientes do **BS 8110 nos dois perfis**, o que contraria a regra de `NORMAS.md` de não misturar famílias sem, pelo menos, o declarar. Esse método pressupõe armadura de torção nos cantos. O mapa de armaduras coloca armadura superior nos bordos, que se cruza nos cantos, mas não a confronta com essa exigência (isto é conhecimento geral, a confirmar no texto do BS 8110).

O sismo e o vento actuam em dois pórticos planos ligados por diafragma, com a torção aproximada pelo factor 1 + 0,6 x/a. O RSA só admite o método estático em edifícios regulares, em que a distância entre centro de massa e centro de rigidez não excede 15% da dimensão perpendicular ([art. 30.4](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)); o motor não calcula essa distância. O factor 1,3 aplicado ao vento deve ter a sua origem declarada, porque o art. 22.3 o associa a outro tipo de forma.

As fundações dependem de uma tensão admissível. O motor calcula sapatas mesmo para `argila_mole` (40 kPa) e `areia_solta` (50 kPa), e nesses terrenos deve parar e pedir sondagem. A [BS 8004](https://environment.uwe.ac.uk/geocal/foundations/founbear.htm) só dá valores presumidos contra rotura, sem assentamentos.

### Verificar em profundidade significa cinco camadas independentes

A primeira camada são cálculos à mão por elemento. A segunda são invariantes em todos os exemplos: soma das reacções igual à soma das cargas, simetria numa casa simétrica, e mais armadura ou menor vão nunca piorarem o resultado. A terceira é um segundo solver: o teste `dois_vaos_dois_pisos` já imprime números para o PyNite, mas não os compara automaticamente. A quarta é a comparação, em três moradias, com o CYPECAD licenciado, explicando cada diferença superior a, por exemplo, 10% (limiar proposto). A quinta é a revisão assinada por um engenheiro.

A obra também falha fora do cálculo. Casos moçambicanos mostram armadura diferente da aprovada e escoramento deficiente numa laje em [Maputo](https://opais.co.mz/houve-negligencia-na-queda-da-laje-da-zen-ii/), lajes finas e recobrimento insuficiente num [edifício em Maxixe](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6694.pdf) e ausência de pormenorização de escadas e fundações num [prédio da 24 de Julho](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6670.pdf). São edifícios maiores do que moradias, mas justificam imprimir recobrimentos, classe de betão, escoramento e amarrações nas peças desenhadas.

## Do CYPECAD copia-se o método, do ArchiCAD a ideia de modelo único

O [manual de cálculo do CYPECAD](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf) descreve uma análise **matricial 3D linear**, com seis graus de liberdade por nó e cada piso como diafragma rígido. As lajes maciças são discretizadas numa malha de barras até 25 cm, as paredes em elementos de placa, o sismo é modal-espectral com CQC e a segunda ordem é uma amplificação opcional por um índice global. Gera combinações automaticamente, verifica vigas em pelo menos 14 pontos por vão e dimensiona pilares em flexão desviada com encurvadura. As escadas são resolvidas à parte e as reacções aplicadas à estrutura, que é exactamente o passo que aqui está incompleto. O manual admite que o programa não verifica sozinho os deslocamentos entre pisos.

Duas cautelas limitam o que se pode tirar dele. A edição lida cita regulamentos espanhóis antigos, e a leitura foi automática, com fórmulas em imagem ilegíveis; há secção do REBAP que não foi extraída. Os valores normativos têm de vir das normas. **Não há código fonte público**, e não procurei versões obtidas por outras vias. Também não examinei as instalações do seu computador: a pesquisa foi só em documentação pública. Usar o CYPECAD com licença para comparar resultados é legítimo; desmontar o programa não é o caminho.

O que falta ao motor face ao CYPECAD é sobretudo amplitude: relatórios por verificação com artigo citado, avisos por elemento, fluência, incêndio, sismo modal e mais peças desenhadas ([funcionalidades](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/), [documentos](https://info.cype.com/en/product/cypecad-documents-and-exporting/)). Cada verificação deve mostrar acção, resistência, rácio e artigo.

Do ArchiCAD vale a pena reproduzir o modelo único com pisos, camadas e vistas derivadas (plantas, [cortes e alçados](https://help.graphisoft.com/AC/30/INT/Topics/050_ViewsVB/050_ViewsVB-8.html)), mapas tirados das propriedades dos objectos e objectos paramétricos. O [contrato de licença](https://graphisoft.com/legal/license-agreements/archicad-eula) proíbe engenharia inversa e redistribuição, e o [guia GDL](https://help.graphisoft.com/AC/27/INT/GDL.pdf) tem todos os direitos reservados. Não se importam ficheiros `.gsm`: cria-se um formato próprio de objectos e troca-se informação por IFC.

## O código aberto serve mais para confrontar do que para copiar

Nada foi auditado nem executado; as capacidades são as que os autores declaram. Não se encontrou implementação aberta do RSA ou do REBAP, pelo que essas verificações terão de ser escritas a partir dos diplomas.

| Projecto | Licença | Uso proposto |
|---|---|---|
| [faer](https://docs.rs/faer/latest/faer/) | MIT | Dependência para sistemas esparsos quando houver 3D |
| [PyNite](https://github.com/JWock82/PyNite) | MIT | Primeiro oráculo: pórticos 3D, P-Delta, modal, placas |
| [structuralcodes](https://github.com/fib-international/structuralcodes) e [concreteproperties](https://github.com/robbievanleeuwen/concrete-properties) | Apache-2.0 e MIT | Confrontar diagramas N-My-Mz de pilares |
| [aich-fea](https://github.com/aich-live/aich-fea) e [open-analysis](https://github.com/andrewcoul/open-analysis) | MIT ou Apache-2.0 | Rust com diafragma, P-Delta e CQC; muito jovens, sem adopção |
| [femr](https://github.com/ml-rust/femr) | Apache-2.0 | Referência para cascas e mapas de ferros; muito jovem |
| [stabileo](https://github.com/lambdaclass/stabileo), [XC](https://github.com/xcfem/xc), [Frame3DD](https://hpgavin.github.io/frame3dd/) | AGPL-3.0, GPL-3.0, GPL-3.0+ | Só comparar resultados |
| [OpenSees](https://openseesdocumentation.readthedocs.io/en/latest/developer/license.html) | Licença restrita para uso comercial | Não incorporar |
| [acadrust](https://github.com/hakanaktt/acadrust), [dxf](https://lib.rs/crates/dxf), [ifc-lite](https://lib.rs/crates/ifc-lite-core) | MPL-2.0, MIT, MPL-2.0 | DXF, DWG e IFC |

O passo técnico seguinte é um pórtico 3D próprio com diafragma por transformação mestre-escravo ([formulação](https://opensees.github.io/OpenSeesDocumentation/user/manual/model/mp_constraint/rigidDiaphragm.html)), depois análise modal com [CQC](https://www.nrc.gov/docs/ML0608/ML060870067.pdf) e só então lajes por elementos de placa. Substituir já o solver actual por uma biblioteca de um autor sem utilizadores conhecidos trocaria um risco visível por outro escondido.

## Plantas e vãos sobram; cortes de moradias faltam

As quantidades são as declaradas pelas fontes. Apenas as 683 plantas ResPlan estão no motor; nada mais foi descarregado.

| Conteúdo | Fonte | Quantidade | Licença e cuidado |
|---|---|---|---|
| Plantas vectoriais | [ResPlan](https://github.com/m-agour/ResPlan) | 17 000 | CC BY 4.0; 683 já incluídas |
| Plantas 2D | [HouseExpo](https://github.com/TeaganLi/HouseExpo) | 35 126 | MIT; derivado do SUNCG |
| Portas e janelas, planta e alçado | [Perdaw](https://github.com/alexandru-filip/perdaw-dataset) | 28 800 imagens, 40 classes | MIT; geradas de objectos 3D; confirmar os ficheiros |
| Modelos IFC | [GNI-BIM](https://github.com/ZijianWang-ZW/GNI-BIM-Dataset) | 224 | CC BY 4.0; parte residencial desconhecida |
| Casa IFC de exemplo (Duplex) e outros | [buildingSMART](https://github.com/buildingsmart-community/Community-Sample-Test-Files) | não contados | CC BY 4.0 |
| Fachadas rectificadas | [CMP](https://cmp.felk.cvut.cz/~tylecr1/facade/) | 606 | CC BY-SA; partilha nos mesmos termos; fora do GitHub |
| Plantas, alçados e cortes históricos | [HABS](https://www.loc.gov/collections/historic-american-buildings-landscapes-and-engineering-records/about-this-collection/) | mais de 581 000 desenhos | Verificar [cada item](https://www.loc.gov/item/va0602/); fora do GitHub |
| Mobiliário e vãos 3D | [Sweet Home 3D](https://www.sweethome3d.com/import-models/) | cerca de 1 500 | Free Art, CC BY ou domínio público; fora do GitHub |
| Símbolos, incluindo 22 de corte | [floor-plan-symbols](https://github.com/shengyustudio/floor-plan-symbols) | 184 | Licença própria restritiva; não é livre |

Para uso comercial, evitar [CubiCasa5k](https://zenodo.org/record/2613548) e [LSAA](https://github.com/ZPdesu/lsaa-dataset), ambos CC BY-NC-SA. **Não se encontrou um conjunto aberto de cortes de moradias** nem de projectos residenciais africanos completos. A saída é gerar cortes e alçados a partir do próprio modelo, o que já começou, e usar HABS para estudar o grafismo. As plantas ResPlan vêm de anúncios imobiliários e não são tipologias moçambicanas: ensinam disposição e proporção, não regras. Para clima, um guia da [ONU-Habitat](https://unhabitat.org/sites/default/files/2026/11/sustainable_building_design.pdf) aconselha alongar o edifício no eixo este-oeste e evitar quartos a poente; citar, sem redistribuir o documento. Para aprender com as plantas, o mais útil é medir nelas estatísticas (áreas, proporções, adjacências) e usá-las para pontuar soluções geradas. As CC BY exigem manter a atribuição.

## Conclusão

O ganho de robustez não vem de imitar a interface de um programa comercial, mas de tornar cada resultado refutável: uma regra com artigo, um rácio, um teste com resposta conhecida e um segundo cálculo. O motor tem uma base coerente para moradias de um ou dois pisos, mas "verifica" significa hoje "passa as verificações que existem", e a falta de uma verificação não gera alerta. Por isso o relatório entregue ao cliente deve listar também o que não foi verificado. As plantas e bibliotecas melhoram a arquitectura; não reduzem o risco estrutural e podem esperar pelos quatro primeiros pontos.

## Alterações e testes por ordem de prioridade

| N.º | Alteração no motor | Teste de aceitação |
|---|---|---|
| 1 | Acrescentar 1,0 G ± 1,5 W e G + E com N mínimo; usar esse caso em pilares, sapatas, derrube e deslizamento; alternar sobrecarga | Pilar leve com vento forte: N do caso mínimo inferior ao actual e sapata igual ou maior |
| 2 | Devolver o corte dos pilares no pórtico e dimensionar cintas em todos (análise e, em ductilidade, capacidade) | Consola: V = H; aumentar o vento nunca alarga as cintas |
| 3 | Classificar nós fixos ou móveis (art. 58) e calcular l0 por direcção (art. 59); fluência; excentricidades nas duas direcções | Pilar 20 cm, pórtico móvel: l0 ≥ altura livre e λ ≥ 62 para 3,6 m |
| 4 | Nó a meia altura, pilar partido em dois, reacções e momentos da viga de patamar aplicados aí; V = máximo entre análise e capacidade | Dois troços por pilar no patamar; equilíbrio total; caso SC-1 |
| 5 | Assinalar pilares encurtados por alvenaria parcial; rejeitar ou armar com diagonais se lcl < 1,5 h | Janela alta encostada a pilar gera alerta |
| 6 | Recusar sapatas automáticas em solo mole, areia solta ou aterro; exigir origem da tensão admissível | `argila_mole` devolve erro com pedido de sondagem |
| 7 | Transcrever os quadros oficiais; pôr ψ, materiais e limites em tabelas com artigo e estado (confirmado ou não) | Cada constante tem fonte; um teste falha se faltar |
| 8 | Calcular centro de massa, centro de rigidez e frequência; avisar quando o método estático não se aplica | Planta em L assimétrica gera aviso acima de 15% |
| 9 | Declarar o uso do BS 8110 e verificar armadura de canto, ou adoptar método da família escolhida; declarar o factor 1,3 do vento | Laje de bordos simples tem armadura de canto verificada |
| 10 | Relatório por elemento com acção, resistência, rácio e artigo, e lista do que não foi verificado | Nenhum elemento sem rácio |
| 11 | Comparação automática com PyNite e, em três casas, com CYPECAD | Diferenças registadas e explicadas |
| 12 | Só depois: pórtico 3D, modal com CQC, lajes em placa, DXF e mais bibliotecas | Massas modais somam a massa total; placa de referência |

Os casos de referência seguintes devem entrar na suíte de testes. Os três primeiros foram recalculados nesta revisão; os restantes têm de ser conferidos no original antes de servirem de referência.

| Caso | Dados | Resultado esperado |
|---|---|---|
| SC-1, pilar curto | 25×25, 4Ø16, C25/30 com fcd 16,67, A500, recobrimento 30 mm, cinta 8, N = 300 kN, lcl = 1,20 m | MRd 53,6 kNm; V 98,2 kN (43,7 com 2,70 m) |
| BM-1, viga em flexão | 200×400, d = 360, fcd 16,67, fyd 435, M = 60 kNm | As 414 mm² |
| Laje de Marcus (comparação de método) | 4×5 m, q = 10 kN/m², quatro apoios simples | mx 8,82 e my 5,65 kNm/m |
| [Punçoamento EC2](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf) | V = 705 kN, pilar 500, d = 164, fck 25, ρ = 0,83% | vEd 1,22 no perímetro de controlo, vRd,c 0,66 MPa |
| [Transverso EC2](https://www.theconcreteinitiative.eu/images/ECP_Documents/Eurocode2_WorkedExamples.pdf) | bw 150, z 500, estribos 2Ø12 a 150, fck 30 | VRd,s cerca de 380 kN |
| [Placa de Timoshenko](https://arxiv.org/pdf/1001.3016) (para o futuro elemento de placa) | Quadrada, simplesmente apoiada, ν = 0,3 | w = 0,00406 qa⁴/D; M = 0,0479 qa² |
