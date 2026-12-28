# Laboratório v0.5: análise de contentores
O laboratório distingue assinatura indicativa de descodificação semântica. Reaproveita cfb (0.17.0), zip (2.4.2, sem descompressão) e sha2 (0.10.9). Não depende de SDK proprietário. O código detecta o prefixo ROF FDB documentado pelo cadmpeg para PLN modernos, mas ainda não interpreta os blocos PLN.
- `planta codec-lab container FICHEIRO`: inventário CFB/ZIP, nomes internos, tamanhos, SHA-256 por stream CFB ou bytes ZIP brutos.
- `planta codec-lab container-diff A B`: diferenças por caminho, não por posição binária; indica entradas adicionadas, removidas, alteradas e não verificadas.
- Limites: ficheiro 128 MiB, 8192 entradas, 32 MiB por stream, 128 MiB de leitura acumulada. Não extrai, não descifra ou descomprime ZIP.
- Testes usam contentores CFB/ZIP reais gerados sinteticamente; não equivalem a testes RVT/CYPE. O leitor CFB estrito pode rejeitar ficheiros reais tolerados pelo software de origem. Hash ZIP bruto não verifica CRC nem equivalência descomprimida.
## Próxima aquisição de evidência
Reutilizar o leitor rvt-rs Apache-2.0 e o leitor cadmpeg-codec-pln após fixar revisão e validar licenças/corpus. Não copiar ficheiros proprietários de amostra sem permissão. Primeiro comparar duas gravações sem edição, depois uma única alteração conhecida de parede/pilar/viga/laje. Guardar referência IFC e parâmetros medidos. Protocolo em LAB_FORMATOS_NATIVOS.md.
## Fontes
- https://docs.rs/cfb/0.17.0/cfb/
- https://docs.rs/zip/2.4.2/zip/
- https://docs.rs/sha2/0.10.9/sha2/
- https://docs.rs/cadmpeg-codec-pln/latest/cadmpeg_codec_pln/
- https://github.com/DrunkOnJava/rvt-rs/blob/main/CLEANROOM.md
