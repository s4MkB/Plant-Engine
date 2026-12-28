# Auditoria estática — estado de partida
Data: 28-12-2026. Base: ZIP fornecido. As observações seguintes são hipóteses técnicas verificáveis no código; não são resultados de testes executados.

| Evidência | Risco | Acção |
|---|---|---|
| `main.rs`: `Divisao` guarda x,y,l,p; `PAREDE=0.15` | Compartimentos rectangulares alinhados; espessuras e áreas livres inadequadas a paredes variáveis | Modelo canónico poligonal e paredes por segmento, migração por adaptador |
| `main.rs`: `validar_tudo` amostrava 25 pontos por divisão em pisos superiores | Uma faixa vazia entre pontos não é detectada | Correcção experimental entregue: união de rectângulos por varrimento; não implica apoio estrutural |
| `main.rs`: `validar` verifica alcance por grafo de portas e área de janela com altura assumida | Não garante largura livre de percurso, abertura real, luz ou ventilação | Grafo semântico + espaço navegável, catálogo real de vãos, simulação separada |
| `main.rs`: recuos por largura/profundidade; `localizacao.rs`: polígono geográfico independente | Planta aceite num rectângulo pode violar limites reais | Uma única parcela métrica; diferenças e offsets; restrições locais |
| `localizacao.rs`: UTM manual; zona calculada por longitude; divisão pelo comprimento da frente | Casos degenerados, zona 61 na longitude 180°, datum, equador e eixo invertido | PROJ, validação topológica e testes de ida/volta; recusar frente nula |
| `opcoes.rs`: alternativas de blocos por arranjo e nota heurística | Implantação não equivale a distribuição interior | Solucionador de programa, restrições, portas e janelas; ranking transparente |
| `inspiracao.rs`: leitura por caixas envolventes e proximidade | Adjacência estimada pode confundir contacto com circulação; janela próxima pode não servir a divisão | Polígonos e grafo tipado; auditar escala e IDs ResPlan |
| `ifc.rs`: contador GlobalId reinicia em cada exportação; caixas alinhadas | IDs repetidos entre projectos; exportador parcial; interoperabilidade não demonstrada | IDs persistentes por elemento e projecto, propriedades e relações IFC; validação externa |
| `archlang.rs`: pode deslocar/reduzir portas ao exportar | Desenhos divergentes do modelo | Não alterar dimensões silenciosamente; emitir incompatibilidade e corrigir no modelo canónico |
| `estrutura.rs`, `portico.rs`, `normas.rs`: modelo e famílias simplificados | Não provar segurança estrutural, acções e combinações incompletas | Benchmark analítico, solver independente, perfis normativos revistos, geotecnia e sismo; bloquear emissão executiva |
| `electrica.rs`: queda de tensão simplificada e impedância de fonte presumida | Dados reais podem divergir | Perfil local, método de instalação, temperatura, impedância, selectividade, esquema de terra |
| `hidraulica.rs`: desenho baseado em aparelhos; verificar alcance do dimensionamento | Traçado gráfico não assegura hidráulica, declive ou ventilação | Rede de nós e troços com cotas, caudal, perda de carga; benchmark EPANET apenas água pressurizada |
| `desenhos.rs`, `cortes.rs`, `casa3d.rs`, `render.rs`: saídas próprias | Divergência entre disciplinas e escalas | Vistas derivadas do modelo único, testes de correspondência e renderização |
| `NORMAS.md`, `regras.md`: fontes não oficiais e jurisdições distintas | Falsa conformidade legal | Registo de regras com artigo, versão, vigência, jurisdição, evidência, estado de revisão |
| `main.rs`: anteriormente imprimia APROVADA | Confusão com licenciamento | Texto alterado para verificações preliminares; saídas ainda devem ser revistas individualmente |
| Ambiente: ausência de cargo/rustc e DNS externo bloqueado | Não se pode confirmar compilação, testes nem clones | CI cloud, aquisição controlada, revisão de lockfiles, relatório de execução |

O código antigo é preservado salvo a correcção identificada em main.rs. Nenhuma afirmação de conformidade normativa ou aptidão construtiva pode ser feita nesta fase.
