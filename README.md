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

Cada entrega inclui IFC2x3 e IFC4, e desenhos de arquitectura, estrutura e fundações em DXF R12/2000/2013/2018. A unidade DXF é mm; IFC em m. O perfil R12 deve ser importado com 1 unidade = 1 mm. Use IFC2x3 como primeira opção no Archicad antigo e IFC4 quando a versão/tradutor o permitir. Os formatos foram verificados pelo motor; a abertura em Archicad, Revit e CYPECAD ainda requer ensaios externos, e não existe certificação EXPRESS/MVD. Não exporta PLN ou RVT. A funcionalidade opcional DWG encontra-se disponível através de `cargo build --locked --release --features dwg`. A primeira execução (run 52354142550) compilou, passou 55 testes e gerou DWG binário 2000/2013/2018 de arquitectura, estrutura e fundações, com controlo geométrico de ida e volta. A importação efectiva no Archicad e restantes programas continua por ensaiar.

Ver [INTEROPERABILIDADE_V03](evolucao/INTEROPERABILIDADE_V03.md), [matriz de aceitação](evolucao/ACEITACAO_CAD_BIM.md) e [evolução geométrica](evolucao/RUST_GEOMETRIA_V02.md).
