# PLANTA Engine — Rust-first: implantação e programa arquitectónico

## Política técnica

O código do motor deve ser Rust. Bibliotecas upstream C/C++/Python permanecem referências/benchmarks externos e não dependências obrigatórias. Scripts de automação não constituem o motor. A primeira integração é GeoRust (geo =0.32.0, default-features=false), com os seus algoritmos e dependências geométricas Rust. Não activar PROJ/GDAL nativos.

## Novas entradas

`terreno.area_edificavel` opcional: `exterior` e `exclusoes` são anéis de coordenadas locais em metros, dentro do rectângulo cadastral. O polígono é uma envolvente edificável previamente estabelecida pelo projectista, adicional aos recuos rectangulares existentes; não é um cálculo legal automático de recuos. São permitidos limites oblíquos, concavidades e exclusões. O motor rejeita anéis inválidos e testa a cobertura topológica do compartimento inteiro, não amostras.

`programa`: área livre mínima de quarto, WC, cozinha, sala, largura livre do corredor e área bruta máxima opcional. Ver `exemplos/concepcao_irregular.json`.

A geração continua limitada à família de duas alas com compartimentos rectangulares. Pesquisa até 25 posições por alternativa; não prova inviabilidade global. O índice JSON apresenta custo heurístico e métricas de área. Os pesos são heurísticos, não uma norma. Os desenhos de implantação e planta preliminar representam a envolvente e exclusões com regra par-ímpar. A modelação livre de paredes poligonais continua pendente.

## Rastreabilidade

- https://docs.rs/crate/geo/0.32.0
- https://docs.rs/geo/0.32.0/geo/algorithm/validation/
- https://github.com/georust/geo

A licença de cada dependência deve acompanhar a distribuição. A licença do código original ainda requer decisão do proprietário. Não alegar certificação estrutural ou municipal.

## Grafo de paredes

`Topologia.json` é produzido em cada entrega. As arestas dos compartimentos são quantizadas a 1 micrómetro, divididas nos encontros em T e partilhadas sem duplicar paredes interiores. Cada segmento regista os compartimentos incidentes, classificação geométrica, comprimento e intervalos de vãos. Os conflitos de vãos aparecem como avisos, sem substituir o validador existente. Não representa espessura, material, elementos resistentes ou paredes curvas. Os exportadores IFC e as especialidades ainda não consomem este grafo; essa migração é uma intervenção posterior.
