# PLANTA Native V3 | Matriz de compatibilidade e reprodução

29 de Dezembro de 2026. Base 1c2449a, branch dev/native-writers. As provas são locais. **Nenhum projecto foi aberto, editado e regravado numa aplicação comercial nesta execução.** Trabalhar em cópias descartáveis. Não usar para obra. Os executáveis do laboratório foram compilados com rustc 1.101.0, bibliotecas da compilação Cargo anterior e MinGW para Windows. Os testes foram executados em Linux. O núcleo planta permanece o da entrega anterior. O código novo corre em Rust sem IA. Apenas a verificação opcional archicad-check comunica com uma instância local.

[Recibos e fontes das amostras](ensaios.json) · [Fase anterior](../GRAFO.md) · [Compilação e origens](../README.md)

## RVT

Experiência comum nas nove versões do modelo estrutural básico da Autodesk. Modificação de Mark da laje Floor 495352, de S-3.5 para M-3.5. Cada ensaio parte do original correspondente. Não se converte entre anos. Houve igualdade dos identificadores e relações recuperados antes e depois. Os índices cobrem os campos que o leitor consegue interpretar.

| Versão lida | Identidades | Partitions | Chave de parâmetro | Releitura da marca |
|---|---:|---:|---|---|
| 2019 | 13810 | 15 | 32 bits | Sim |
| 2020 | 13853 | 17 | 32 bits | Sim |
| 2021 | 13924 | 18 | 32 bits | Sim |
| 2022 | 14034 | 19 | 32 bits | Sim |
| 2023 | 13821 | 20 | 32 bits | Sim |
| 2024 | 13819 | 21 | 64 bits | Sim |
| 2025 | 13861 | 20 | 64 bits | Sim |
| 2026 | 13936 | 21 | 64 bits | Sim |
| 2027 | 13958 | 22 | 64 bits | Sim |

Os links directos e SHA-256 estão em ensaios.json, RVT, ano, origem e indice.fonte. A amostra de 2019 usa sublinhados no nome original. Consultar também a [página de amostras](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-GetStarted/files/GUID-61EF2F22-3A1F-4317-B925-1E85F138BE88.htm). O leitor e a versão declarada devem concordar. Manter a largura UTF-16. Exemplos com directórios novos, executável no PATH e originais locais.

```sh
planta-native-probe rvt-mark 2027.rvt 495352 S-3.5 M-3.5 edit2027
planta-native-probe rvt-mark 2024.rvt 512319 Pc-2.1 MZ-3.1 fundA
planta-native-probe rvt-mark 2024.rvt 512321 Pl-2.1 MZ-2.1 fundB
```

Em 2024 foram lidas duas variantes de fundação classificadas como FamilyInstance no inventário e StructuralFoundation nos parâmetros. As marcas repetidas não distinguiam oito elementos de cada série. No membro gzip que inclui os dois alvos há sete ocorrências de cada marca. O escritor testa duas ocorrências do ElementId em 64 bits, separadas por 62 bytes, com prefixo D3 02 01 00 00 00 antes da segunda. O texto inicia 335 ou 347 bytes após o segundo ID. O perfil só se activa para marcas repetidas da classe e versão ensaiadas. Nova leitura exige correspondência dos parâmetros e identidades.

Contraprova externa à implementação Rust, com olefile e zlib, sobre os onze pares RVT. Compararam-se os fluxos CFB e os dados após remoção dos intervalos de página de 353 bytes a cada 64896 bytes. No fluxo alterado, a parte anterior e posterior ao membro seleccionado coincidiu. Após descompressão, a substituição de uma única cadeia na posição indicada reproduziu exactamente o novo conteúdo. Os outros fluxos foram idênticos. Limites em aberto incluem metadados de página, tabelas de novos elementos, registos de revisão, regeneração de vistas e criação integral de RVT.

## PLN

| Perfil | Resultado |
|---|---|
| 20–27 | Sem prova local de escrita por versão |
| 28 INT | 120 para 121 paredes. 966 para 967 registos seleccionados. 1246 para 1248 ligações resolvidas |
| 28 USA | 130 para 131 paredes. 987 para 988 registos seleccionados. 1536 para 1538 ligações resolvidas |
| 29–30 | Sem prova local de escrita por versão |

Obter os dois Backcountry do [Twindo](https://sampledata.twindo.com/twindo-sample-files). Cada receita contém o hash exacto do PLN esperado. O comando recusa uma origem diferente. Os GUIDs da receita estão na ordem de bytes do ficheiro.

```sh
planta-native-probe pln-add-wall ac28.pln wall.json INT
planta-native-probe pln-add-wall usa.pln usa-wall.json USA
planta-native-probe pln-graph INT/parede.experimental.pln grafo
planta-native-probe pln-logical INT/parede.experimental.pln
```

O escritor acrescenta um BL ao fim do ficheiro e reescreve no piso o vector de associações de operação 1, a contagem e os comprimentos. Os offsets preexistentes ficam fixos. O piso deve ser directo, modo 84 hexadecimal, com 16 bytes de capacidade adicional. A parede de referência deve ser simples, modo 85 e caber no bloco. Um identificador determinístico deriva de origem, piso e ID. A rotina verifica colisões nas chaves BL percorridas e referências reconhecidas. O novo corpo escreve ID, quatro coordenadas, duas espessuras iguais, altura e cota inferior. O volume local de 2,4 m³ decorre de 4 × 0,20 × 3 m.

O protótipo fornece materiais, campos opacos, partes do cabeçalho e referências. Há cinco novas referências exteriores à selecção por parede. A validade desses campos, a relação com as demais tabelas, a colocação do bloco no fim e o tratamento da margem interna do piso continuam sem confirmação da Graphisoft. Não se actualizam encontros, desenhos, cortes, objectos dependentes ou caches nativas. O volume usa um prisma centrado no eixo e coordenadas verticais locais.

Duas janelas recusadas na fase anterior foram estreitadas de 0,9 para 0,8375 m. A recompressão preserva um prefixo QuickLZ e termina com literais para ajustar o comprimento. Após reversão, a sequência de hashes dos 13407 BL expandidos foi igual à original. Os bytes comprimidos globais diferiram. Os outros dois ensaios anteriores continuam a recuperar o ficheiro exacto.

## CYPECAD

O [perfil ASCII oficial](https://learning.cype.com/en/faq/how-to-import-ascii-files-into-cypecad/) é uma via de importação para fundações. Guardar os três exemplos oficiais em originais. A leitura para JSON e escrita subsequente reproduziram byte a byte NUDOS.asc, BARRAS.asc e REAC.asc. São 504 nós, 940 barras, 40 apoios e 14 hipóteses com 560 vectores de seis componentes. O programa controla a matriz de apoios e hipóteses, referências, duplicados e perdas de precisão. Mantém o sinal nos extremos e usa o módulo do número para procurar o nó. Não se atribuem unidades SI ou convenções de eixo não comprovadas. As 19 colunas numéricas finais da secção mantêm a ordem da amostra. A validação das propriedades mecânicas continua pendente.

```sh
planta-native-probe cype-asc-read originais dados
planta-native-probe cype-asc-write dados/modelo.json refeito
planta-native-probe cype-asc-write fundacao.json exemplo
planta-native-probe cype-detail fundacao.json detalhe.json analise
planta-native-probe cyp-preserve entrada.cyp arquivo
```

A demonstração autónoma contém quatro nós, duas barras HOR 30x30 e dois casos de reacção. As combinações de teste somam as seis componentes ponderadas por apoio. Cada um dos dois varões está ligado a uma barra e tem uma poligonal local de 900 mm. O ficheiro detalhe.json de saída é próprio do PLANTA, sem descontos de dobragem, verificação de recobrimento, ancoragem ou dimensionamento normativo. As combinações e varões não são transmitidos pelos três ASC.

CYP 3/1 permite recompactar todos os membros existentes preservando conteúdo e ordem, incluindo membros opacos. Verificação positiva só nos sete IFC Builder 2025.b. Não foi encontrada uma amostra estrutural autorizada C3E/C3P com dados e resultados associados. A [lista oficial](https://info.cype.com/pt/tema/lista-de-extensoes-de-ficheiros-do-cype/) identifica extensões. Não fornece o esquema dos registos. Continuam desconhecidos o cabeçalho e tabelas de C3E, a associação de cada C3P aos pisos, o mapeamento dos membros DAT, a invalidação e recriação de RES e os códigos de um arquivo CYP estrutural. Não se aplica o código 120003 do IFC Builder a uma obra nova.

## Validação comercial e testes

1. Usar cópias descartáveis e a versão original. Registar produto, compilação, ficheiro, hash e todas as mensagens de reparação. Qualquer reparação coloca o ensaio em revisão.
2. No Archicad 28 abrir a cópia e, com o projecto activo, executar `planta-native-probe archicad-check INT/receipt.json 19723` na porta efectiva da instância. A [interface JSON](https://archicadapi.graphisoft.com/JSONInterfaceDocumentation/) permite consultar produto, tipo, GUID e caixa 3D. A implementação usa HTTP local simples, sem varrimento, e foi testada com respostas simuladas. Confere extensões com tolerância de 1 mm. Não autentica o caminho do projecto, posição absoluta ou propriedades.
3. No Revit conferir o elemento por UniqueId, Mark e propriedades originais. Alternativa de ensaio em ambiente autorizado com [Autodesk Automation](https://aps.autodesk.com/en/docs/design-automation/v3/overview), se houver motor compatível. Nenhum ficheiro foi enviado para processamento comercial.
4. No CYPECAD importar os três ASC pela opção de importação ASCII. Conferir eixos, unidades, sinais, secções e hipóteses antes de qualquer cálculo. Guardar e comparar a obra completa com e sem resultados. A importação não certifica escrita directa de C3E.
5. Em cada aplicação editar um parâmetro, guardar como outro ficheiro, fechar e reabrir. Comparar geometria, vistas, relações e persistência da alteração. Registar qualquer corrupção ou perda. Não há resultados desta fase comercial.

Para repetir os testes na raiz do repositório, exportar PLANTA_INT, PLANTA_USA, PLANTA_WALLS e PLANTA_ASC com os caminhos dos PLN, walls-2019-function.rvt e pasta oficial ASC. PLANTA_RESULTS aponta para uma pasta com os nove originais ANO.rvt e as nove saídas editANO/marca.experimental.rvt, produzidas com o comando de laje acima para cada ano.

```sh
cargo test --locked --manifest-path crates/planta-native-probe/Cargo.toml -- --include-ignored
```
