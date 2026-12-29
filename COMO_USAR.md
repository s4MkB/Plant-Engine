# Motor de plantas (Rust)
    cargo build --release
    ./target/release/planta exemplos/t3.json saida/
Gera: planta baixa, eléctrica, hidráulica, estrutural, fundações, memória de cálculo (SVG, PNG, PDF),
pormenores de armaduras, mapa de armaduras e quantidades (CSV), perspectiva, fachadas cotadas e modelo 3D (GLB).

Estrutura no JSON (tudo opcional):
    "estrutura": { "norma": "eurocodigo", "sigma_adm_kpa": 150, "coef_sismico": 0.1, "vento_kpa": 1.1 }
Solo (em vez de sigma_adm_kpa): "solo": "areia_media" (rocha, cascalho_denso, areia_densa, areia_media, areia_solta, argila_rija, argila_media, argila_mole).
Ambiente: "ambiente": 1 (interior), 2 (exterior, por defeito) ou 3 (agressivo, junto ao mar).
Normas disponíveis e limites: ver NORMAS.md. O cálculo é pré-dimensionamento e não substitui o engenheiro.

A planta só é gerada se passar as regras de arquitectura (REGEU de Moçambique).
No telemóvel será preciso incluir um tipo de letra: hoje usa os do sistema.

## Caderno de entrega

Cada execução grava `Caderno <nome>.pdf` (A3: capa, índice, memória descritiva, arquitectura, instalações,
estabilidade e memória de cálculo), mais `Memoria descritiva.pdf` e `Memoria de calculo.pdf` em separado.

O carimbo é preenchido a partir do campo opcional `identificacao` do JSON:

    "identificacao": { "dono": "", "local": "", "projectista": "", "calculista": "", "tecnico": "", "data": "", "fase": "" }

Campo vazio sai como linha em branco e o programa avisa. `data` vazia usa o dia; `fase` vazia sai "ESTUDO PRÉVIO".

## Planta de localização

    "localizacao": { "cantos": [[lat, lon], [lat, lon], [lat, lon], [lat, lon]], "mapa": "zona.osm",
                     "bairro": "", "distrito": "", "provincia": "" }

Os cantos vêm por ordem à volta do terreno; os dois primeiros são o lado da estrada. Decimais com pelo menos 6 casas.
O ficheiro `.osm` obtém-se em openstreetmap.org, botão "Exportar", e fica na mesma pasta do JSON.
`exemplos/t3_localizacao.json` usa dados fictícios e sai com marca de água.

## Vários pisos
`divisoes`, `portas` e `janelas` descrevem o rés-do-chão; cada andar entra em `pisos: [{divisoes, portas, janelas}]` (máximo 3 pisos). Exemplo: `exemplos/duplex.json`.
- Cada piso tem uma divisão `"tipo":"escada"` no mesmo rectângulo (cerca de 2,2 × 4,4 m entre eixos).
- As divisões fechadas de um andar têm de assentar sobre o piso de baixo (não há consolas).
- A escada usa critérios de boa prática, ainda não confirmados num artigo do REGEU moçambicano.

## Sapatas conjuntas
Quando duas sapatas se sobrepõem, o motor junta-as numa sapata rectangular centrada nas cargas (SC1, SC2…).

## Análise crítica

Antes de desenhar, ver se o pedido do cliente cabe no terreno:

    planta viabilidade exemplos/programa_apertado.json

Campos do pedido: `terreno`, `pisos_max`, `quartos`, `suites`, `escritorio`, `garagem`, `lavandaria` e, opcionais,
`indice_ocupacao_max`, `custo_m2`, `orcamento`, `moeda`. Responde CABE, CABE COM CONDIÇÕES ou NÃO CABE, com alternativas.
As áreas confortáveis e os 22 % para paredes e circulação são critérios do motor, não regulamento.

Ao gerar um projecto, o caderno ganha a folha AC com os pontos CRÍTICO, ATENÇÃO e A MELHORAR.

## Memórias de instalações

O caderno inclui a memória eléctrica (ME) e a de águas e esgotos (MH). As potências dos equipamentos são hipóteses:
substituir pelas dos aparelhos reais. Fontes e limitações em `pesquisa/`.

## Cálculo estrutural

Pórticos planos por direcção, ligados em cada piso (diafragma), com vento e sismo por forças estáticas; torção acidental
e 2.ª ordem global aproximada; pilares em flexão composta desviada, de secção igual; vigas pela envolvente; vigas de
fundação para os momentos da base; lajes com bordos contínuos (BS 8110); 5 kN/m² nas lajes sob varandas de andar.
O solver foi conferido contra o PyNite num pórtico de dois vãos e dois pisos.
Também calcula lintéis, platibanda e base do reservatório.

## Modelo IFC

Cada projecto gera `Modelo.ifc` (IFC4): paredes, portas, janelas, compartimentos, lajes, vigas, pilares e fundações.
Validado com IfcOpenShell. Não leva as armaduras nem as instalações.

## Opções para o terreno

    planta opcoes exemplos/opcoes_2casas_kitnet.json saida

Recebe o lote, os recuos, os pisos permitidos e as habitações pedidas (0 quartos = kitnet). Devolve até 3 arranjos com
esquema (`Opcoes.pdf`), prós, contras e a recomendação. São volumes de implantação, ainda não plantas.

A quantidade de habitações é definida em `unidades[].quantas` (por omissão, uma).
Para pedir dois T3 e doze kitnets no mesmo projecto, use
`"unidades": [{"nome":"T3","quartos":3,"quantas":2},{"nome":"Kitnet","quartos":0,"quantas":12}]`.
Até seis habitações o motor ensaia todos os agrupamentos por pisos. Acima disso
experimenta pilhas de uma a três habitações, agrupadas por área, e disposições em filas.
Em terrenos muito largos selecciona larguras de fila representativas. Todas as opções
apresentadas incluem o programa completo. Uma pesquisa sem resultado é registada
em `Opcoes.txt`. A pesquisa usa o rectângulo do lote e os recuos indicados.

## O que o motor ainda não faz

- Análise sísmica dinâmica (espectro, modos). As forças são estáticas e os coeficientes são de estudo prévio.
- Consolas, depósito elevado, paredes resistentes, pilares rectangulares, muros de suporte.
- Plantas detalhadas geradas automaticamente a partir das opções de ocupação.
- Armaduras e instalações no IFC.
- A corrente de curto-circuito na rede é uma hipótese (1 a 6 kA), a confirmar na EDM.

## ArchLang

Cada projecto gera `Planta.arch` (ArchLang, MIT). Para validar ou converter em SVG/DXF (precisa de Node 18 ou superior):

    npx -y @chanmeng666/archlang@1.81.1 compile Planta.arch -o planta.svg

As portas podem ser deslocadas alguns centímetros no `.arch`, porque o ArchLang exige 10 cm de ombreira.

## Sol, ventos e lençol freático

Folhas CL do caderno. Dados opcionais no projecto:

    "clima": { "latitude": -25.97, "azimute_frente": 180, "vento_verao": 90, "lencol_m": 3.5 }

`azimute_frente` é para onde olha a fachada principal (0 norte, 90 este). Sem ele, usa os cantos do terreno; sem estes, o estudo é marcado como não confirmado. `lencol_m` deve vir de um poço ou sondagem.

## Biblioteca e estilos

`planta biblioteca` lista os tipos de janela, porta, portão e os estilos.

No projecto: `"estilo": "tropical"` e, em cada janela ou porta, `"tipo": "persiana"` (opcional; sem ele vale o do estilo).
Estilos: moderno, minimalista, tropical, tradicional, classico, bizantino. O estilo muda cores, beiral, vãos e fachada; a disposição dos compartimentos é escolhida por quem escreve o projecto, seguindo a descrição do estilo.
Os portões ainda só existem no catálogo (o projecto não tem muro).

## Plantas de inspiração

`planta inspiracao 3 120 pasta` mostra seis plantas reais de 3 quartos e cerca de 120 m², de uma biblioteca de 683
(selecção da ResPlan, CC BY 4.0; ver `biblioteca/LICENCA.md`). Servem de ponto de partida para escrever o projecto.

`planta atlas pasta` desenha 240 dessas plantas (60 por tipologia, T1 a T4), 12 por folha.

## Cortes

Cada projecto gera os cortes A-A e B-B (no caderno e em `Cortes.pdf`), marcados na planta cotada.
