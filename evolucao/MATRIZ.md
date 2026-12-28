# Matriz de implementação e portas de qualidade

Estados: E = existente, não certificado; P = alteração experimental entregue; F = futuro, não implementado. Prioridades P0 crítica, P1 seguinte, P2 ampliação. Os números de ensaios e tolerâncias propostos são metas internas, não normas de construção.

| ID | Área | Estado / prioridade | Reaproveitamento | Critério de aceitação |
|---|---|---|---|---|
| 01 | Baseline, CI, inventário | F/P0 | Cargo lock actual | build/test locked, saídas de exemplos arquivadas, versões e hashes |
| 02 | Geometria de cobertura entre pisos | P/P0 | código novo próprio | 6 testes novos, vão estreito detectado, sem dupla contagem |
| 03 | Polígonos/booleanas/offsets | F/P0 | geo, iOverlay | L, U, furo, parede oblíqua, contactos, degeneração; comparação com GEOS |
| 04 | Topologia e parede por elemento | F/P0 | domínio próprio | parede comum única, áreas líquidas/brutas distintas, abertura com host |
| 05 | Programa, grafo funcional | E/F/P0 | analise.rs, ResPlan | T1–T5, relações de acesso e adjacência separadas |
| 06 | Solucionador layout | F/P0 | PlanScript MIT; CP-SAT/Z3 a avaliar | gerar a partir de intenção sem LLM, validar todas as restrições, informar falhas |
| 07 | Circulação e ergonomia | E/F/P0 | biblioteca.rs, PlanScript | acessos, portas sem colisão, WC de visitas, mobiliário e folgas |
| 08 | Terreno e CRS | E/F/P0 | PROJ/GDAL | terreno irregular, recuos reais, transformação reversível e fonte identificada |
| 09 | Normas e registo de regras | E/F/P0 | normas.rs, fontes oficiais | cada regra auditável, UNKNOWN bloqueia conformidade |
| 10 | Vãos, luz e ventilação | E/F/P1 | PlanScript, clima.rs | área de abertura efectiva, orientação, obstruções e critérios locais |
| 11 | Geração multicamada | E/F/P1 | solver e escada.rs | alinhamento escadas e shafts; verificar alturas e rota |
| 12 | CAD 3D e cobertura | E/F/P1 | Truck | volume sem auto-intersecção, subtracção real de vãos |
| 13 | BIM/IFC | E/F/P1 | IfcOpenShell, buildingSMART | validação STEP/esquema, IDs persistentes, round-trip, IDS |
| 14 | Estrutura (FEM) | E/F/P1 | portico.rs, bibliotecas Rust a verificar | consola, viga, pórtico, laje, estabilidade e equilíbrio; revisão técnica |
| 15 | Armaduras/fundações | E/F/P1 | armaduras.rs/sapatas.rs | ULS/SLS, ancoragem, quantidades, solo de ensaio, verificação independente |
| 16 | Água/esgotos/pluvial | E/F/P1 | EPANET (pressão) | balanço de massa, perdas, declives, cotas e ventilação; casos manuais |
| 17 | Electricidade | E/F/P1 | electrica.rs | cargas, protecção, queda, curto, terra; dados EDM e norma confirmados |
| 18 | Coordenação de especialidades | F/P1 | rstar/Parry | colisões e folgas com relatórios BCF ou JSON; teste intencional |
| 19 | Clima/energia/iluminação | E/F/P2 | EnergyPlus opcional | fontes meteorológicas, métricas e comparação independente |
| 20 | DXF/SVG/PDF, apresentação | E/F/P1 | dxf-rs, ArchLang, resvg | escala impressa, layers, cotas consistentes, legibilidade e cortes |
| 21 | Quantidades e custos | E/F/P2 | quantidades existentes | sem duplicação de paredes; unidades, fonte de preços e data |
| 22 | Cloud, segurança, API | F/P1 | CLI Rust | isolamento, quotas, cancelamento, entradas malformadas, replay |
| 23 | Biblioteca e aprendizagem | E/F/P2 | ResPlan, Graph2Plan | splits sem fuga de dados, atribuição, validação geométrica, diversidade |
| 24 | Gestão de licenças | F/P0 | manifest/lock de fontes | LICENSE por SHA, avisos, dependências e revisão comercial |
| 25 | Revisão humana e entrega | E/F/P0 | caderno.rs/memoria.rs | estado preliminar em todas as saídas, assinaturas/revisão conforme lei |

Ordem: 01/02/24 → 03/04/08/09 → 05/06/07 → 10/11/12/13/20 → 14/15/16/17/18 → 19/21/22/23. Revisão humana transversal. Não desenvolver simultaneamente todas as integrações antes de ter uma referência de comparação.
