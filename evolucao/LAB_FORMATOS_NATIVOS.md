# Laboratório de formatos nativos — Rust, investigação independente

Objectivo: criar codecs de leitura e escrita PLN, RVT e de obra CYPE, na medida em que especificações, amostras autorizadas e licenças o permitam. Não há nesta revisão um serializador proprietário.

## Protocolo de amostras

Gerar com a aplicação legítima e licenciada um projecto vazio, guardar duas vezes sem alteração, depois projectos de um único elemento (parede, pilar, viga, laje, abertura) e variantes que mudam exactamente um parâmetro conhecido: comprimento, posição, material, piso. Repetir por versão. Registar aplicação/build, unidade, sistema operativo, operação, referência geométrica em IFC/JSON e origem/licença da amostra. Usar apenas projectos sintéticos próprios; não publicar modelos de clientes nem dados de terceiros. Não contornar licenças ou mecanismos de protecção.

## Ferramenta existente

```sh
planta codec-lab inspect amostra.pln
planta codec-lab diff amostra-a.pln amostra-b.pln
```

Produz JSON de classificação indicativa por assinatura (DWG, CFB, ZIP, STEP ou desconhecida), tamanho, entropia, blocos nulos e intervalos de diferenças. Leitura limitada a 128 MiB por amostra; não abre arquivos comprimidos nem altera o original. Não determina a versão PLN/RVT/CYP por extensão. As diferenças são por offset; alterações de compressão podem tornar a comparação binária insuficiente.

## Portas de aceitação do futuro codec

1. Corpus com origem e permissões comprovadas, mais ficheiros de controlo que não sejam do mesmo formato.
2. Leitura do contentor, tabela de secções, limites, integridade e revisão; rejeitar entradas inválidas.
3. Leitura semântica de um elemento com confronto ao modelo conhecido. Preservar campos desconhecidos em round-trip quando seguro.
4. Escrita mínima de ficheiro vazio e de um elemento, abertura no programa oficial, medição e regravação.
5. Incremento por classe, propriedades e versão; testes de corrupção, recursos limitados, leitura independente e reabertura.
6. Só declarar formato suportado para combinação de versão e funcionalidade efectivamente testada.

O laboratório e o motor são Rust. A aplicação comercial é um oráculo independente de validação, não dependência obrigatória do motor. O coordenador de conversão existente continua disponível como caminho alternativo.
