# PLANTA Engine

Motor de projecto residencial em Rust: geração determinística, validação geométrica, documentação, especialidades e exportação BIM. Desenvolvimento activo; não certificado para execução de obras.

## Compilar e testar

```sh
cargo build --locked --release
cargo test --locked
cargo run --locked -- conceber exemplos/concepcao_t3.json saida/alternativas
cargo run --locked -- saida/alternativas/alternativa-01.json saida/entrega
```

`conceber` gera alternativas sem IA externa, para habitações térreas rectangulares de 1–5 quartos e 1–3 WC, através de enumeração determinística de duas alas. Verifica as regras existentes. Aceita programa parametrizado e envolvente edificável poligonal com exclusões, mas não implementa compartimentos poligonais livres, suites privativas, escadas, mobiliário ou busca global. A entrega inclui o grafo de paredes e vãos em Topologia.json. O custo heurístico é uma preferência de busca, não classificação profissional. Sem solução significa que esta família de arranjos não produziu solução.

## Integração externa

`evolucao/FONTES.tsv` é a lista de aquisição e revisão; `scripts/obter_fontes.sh` obtém fontes com registo de commit. O workflow manual de aquisição tenta todos os repositórios e guarda metadados. Não compila nem incorpora automaticamente código de terceiros. O workflow Rust compila e testa o código e gera um exemplo completo em Linux.

## Licenciamento

O proprietário pretende disponibilizar o projecto em código aberto. A licença definitiva do código original deve ser confirmada antes de tornar o repositório público. Dados ResPlan: ver `biblioteca/LICENCA.md`. As licenças de cada dependência e documentos de terceiros continuam a aplicar-se, incluindo restrições de redistribuição, mesmo sem finalidade comercial. Não atribuir licença única a dados e documentos externos sem revisão. A publicação inicial recomendada é privada até essa revisão.

## Estado

- Versão inicial: 32 testes aprovados e geração completa em Linux.
- Versão 0.2: 48 testes aprovados e dois cenários completos. GeoRust, envolvente edificável, requisitos programáticos e topologia de paredes.
- Versão 0.3: 55 testes aprovados, compilação optimizada e geração de T3, duplex e terreno irregular (GitHub Actions run 52353626053). Cargo.lock preserva as dependências exactas dessa execução.

### Interoperabilidade CAD/BIM

Cada entrega inclui IFC2x3 e IFC4, e desenhos de arquitectura, estrutura e fundações em DXF R12/2000/2013/2018. A unidade DXF é mm; IFC em m. O perfil R12 deve ser importado com 1 unidade = 1 mm. Use IFC2x3 como primeira opção no Archicad antigo e IFC4 quando a versão/tradutor o permitir. Os formatos foram verificados pelo motor; a abertura em Archicad, Revit e CYPECAD ainda requer ensaios externos, e não existe certificação EXPRESS/MVD. Não serializa directamente PLN, RVT ou CYP; esses formatos requerem o conversor oficial da versão seleccionada. DWG é produzido em Rust com a feature dwg.

Ver [INTEROPERABILIDADE_V03](evolucao/INTEROPERABILIDADE_V03.md), [matriz de aceitação](evolucao/ACEITACAO_CAD_BIM.md) e [evolução geométrica](evolucao/RUST_GEOMETRIA_V02.md).

### Destinos nativos e dados estruturais

O motor oferece IFC estrutural isolado em IFC2x3/IFC4, dados de secções e solicitações em JSON, contornos e eixos de vigas em DXF e trabalhos de conversão por versão, em Rust. Ver [CONVERSAO_NATIVA](evolucao/CONVERSAO_NATIVA.md). O adaptador proprietário não está fornecido; a existência do ficheiro externo não comprova abertura nem fidelidade.

### Integração DWG e investigação independente de formatos

A branch unificada incorpora as alterações de IFC estrutural, DXF e trabalhos nativos, com DWG 2000/2013/2018 opcional (`--features dwg`). A ferramenta `codec-lab inspect/diff` analisa amostras binárias sem modificar os originais. Ver [LAB_FORMATOS_NATIVOS](evolucao/LAB_FORMATOS_NATIVOS.md). Não é ainda um escritor PLN/RVT/CYP. CI integrado necessário antes de promover a revisão a main.

## Laboratório de contentores nativos v0.5

`codec-lab container` e `container-diff` inventariam CFB/ZIP e comparam hashes de secções sem alterar ficheiros. PLN ROF apenas identificado por assinatura. Ver [LAB_CONTENTORES_V05](evolucao/LAB_CONTENTORES_V05.md). Não é escritor PLN/RVT/CYP.

## Entrega única de intercâmbio

```sh
cargo build --locked --release --features dwg
planta entregar exemplos/t3.json entrega 20 2024 2024.f
planta entregar verificar entrega
```

Uma pasta exclusiva contém o projecto, desenhos, IFC2x3/IFC4, DXF/DWG, dados estruturais e quatro trabalhos de conversão (Archicad, Revit arquitectura e estrutura, CYPECAD), mais inventário SHA-256. O comando verificar comprova a integridade dos ficheiros originais, não a sua validade profissional. A ausência de `manifest.json` ou presença de `FALHA.txt` significa entrega incompleta. Os trabalhos não são PLN/RVT/CYP nativos. Nenhum escritor integral destes três formatos foi demonstrado; os codecs de investigação são opcionais, não uma solução de produção.

## Análise espacial e coordenação

`planta fem3d MODELO.json RESULTADO.json` resolve pórticos espaciais elásticos lineares, 6 GDL por nó, com cargas nodais e uniformes por barra, apoios por GDL e verificação de equilíbrio. A entrega gera `Modelo_analitico.json` e `Analise_espacial.json` (apenas diagnóstico de peso próprio de pilares/vigas, não substitui dimensionamento). Gera também `Coordenacao.json` (interferências XY de pilares/vãos) e `Quantidades_geometricas.csv` (eixos, vãos, áreas úteis). Não certifica FEM avançado, MEP ou formatos proprietários. Ver `evolucao/ENGENHARIA_ESPACIAL.md`.

`planta engenharia electricidade exemplos/engenharia_dc.json resultado.json` resolve redes DC resistivas com tensões impostas e injecções, verificando Kirchhoff e potência. `planta engenharia agua exemplos/engenharia_agua.json resultado.json` resolve uma árvore de abastecimento com caudais impostos, Darcy-Weisbach e pressão residual. São calculadores de dados explícitos, não dimensionamento AC/MEP integrado; exemplos sintéticos. `planta engenharia orcamento QUANTIDADES.csv PRECOS.json RESULTADO.json` calcula subtotal de indicadores geométricos com preços fornecidos, assinalando linhas sem preço. Fonte hidráulica: https://usepa.github.io/EPANET2.2/3_network_model.html .

SAF 2.2.0 (perfil restrito de barras rectangulares): em projectos com perfil eurocodigo, tenta gerar `Modelo_SAF_2.2.xlsx` e `SAF_estado.json`. Inclui nós, materiais, secções, barras, apoios por GDL e cargas uniformes explícitas de barras; não inclui lajes, cargas nodais, combinações ou dimensionamento. Validação OOXML interna; importação externa não demonstrada. Exportação explícita: `planta fem3d saf MODELO.json DESTINO.xlsx C25/30 EC-Standard-EN`. O operador deve confirmar material, código e natureza permanente das cargas antes de importar. Especificação: https://www.saf.guide/en/stable/ .

## Moçambique — perfil normativo prioritário

As entregas incluem `Normas_MZ.json`, `Normas_MZ.csv` e `Catalogo_normativo_MZ.json`. Este perfil acompanha a família estrutural escolhida, sem suprimir RSA/REBAP ou Eurocódigos, e distingue critérios, referências e lacunas. `planta normas-mz catalogo`, `planta engenharia agua-mz MODELO.json RESULTADO.json`, `planta normas-mz saneamento exemplos/saneamento_mz.json RESULTADO.json`. Consulte `evolucao/MOCAMBIQUE_NORMAS.md`. Não é certificação legal.

## Concepção diversificada — revisão experimental

O comando `conceber` mantém o gerador de duas alas e acrescenta, para T3 com dois WC, núcleos compactos com hall, suíte, sala lateral, ligação de serviço e famílias longitudinais com sala articuladora e dois distribuidores. Todas as alternativas são submetidas ao validador existente; a selecção privilegia famílias antes de preencher as restantes vagas. O índice indica família e até três referências ResPlan comparáveis, seleccionadas pela tipologia, área, proporção e indicador de janelas. São referências de inspiração, não plantas copiadas nem síntese automática dos polígonos da biblioteca. A diversidade ainda é limitada a templates ortogonais e não comprova pátios, varandas de serviço, mobiliário, compartimentos poligonais livres ou um complexo multifamiliar integrado.

O comando `opcoes` deixa de rejeitar seis ou mais fogos por limite arbitrário: mantém a enumeração pequena e utiliza agrupamentos determinísticos para programas maiores, com pré-teste de área e limite computacional explícito de 10000. Continua a tratar blocos volumétricos com escadas independentes; não modela galerias colectivas nem demonstra que um lote específico comporta 14 fogos. O validador de vários pisos continua limitado a uma escada por piso. Não equivale a aprovação urbanística ou engenharia de execução.
