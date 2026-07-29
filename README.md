# SLAIMG

Projeto completo do artigo **“Como um computador sabe qual programa deve abrir um arquivo?”**.

O formato `.slaimg` guarda uma imagem indexada simples: cabeçalho, paleta RGB,
índices de pixels e checksum CRC-32.

```bash
cargo test
cargo run -- create example.slaimg
cargo run -- info example.slaimg
cargo run -- view example.slaimg
```

O visualizador abre uma janela nativa. Em servidores sem interface gráfica, use
os comandos `create` e `info`, que funcionam normalmente.
