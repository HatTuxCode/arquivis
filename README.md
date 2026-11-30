# Arquivis

<img src="data/icons/scalable/apps/io.github.hattuxcode.Arquivis.svg" width="96" alt="Ícone do Arquivis">

Gerenciador de arquivos rápido e orientado ao teclado para Linux (GTK 4, Wayland).

O Arquivis é uma versão modificada do [Strata](https://github.com/LGSE/strata)
1.2.2, da LGSE Ltd. Não é um lançamento oficial do Strata nem é mantido por
seus autores; problemas desta versão devem ser relatados aqui.

## Diferenças em relação ao Strata

- Extração de RAR (inclusive em várias partes) pelo 7-Zip, isolado com bubblewrap,
  com progresso em porcentagem e cancelamento. Sem o `7z`, usa o UnRAR embutido.
- A extração sempre cria uma pasta com o nome do arquivo compactado.
- Montagens de discos desconectados não aparecem na lista de dispositivos.
- Nome, ícone, ID (`io.github.hattuxcode.Arquivis`) e pastas de configuração próprios.
- Atualizador embutido desligado, pois ele instalaria o Strata original.

As ações personalizadas continuam compatíveis: variáveis `STRATA_ACTION_*`, o
módulo `strata_actions` e as cores `@strata_*` do `style.css` mantêm o nome.

## Compilar e instalar

Requer Rust 1.98, GTK 4, GStreamer, Poppler e bubblewrap. O `7z` é opcional.

```sh
cargo build --release --locked
install -Dm755 target/release/arquivis ~/.local/bin/arquivis
install -Dm644 data/icons/scalable/apps/io.github.hattuxcode.Arquivis.svg \
  -t ~/.local/share/icons/hicolor/scalable/apps/
install -Dm644 data/io.github.hattuxcode.Arquivis.desktop -t ~/.local/share/applications/
```

`install.sh`, `package.nix` e `packaging/` vêm do Strata, não foram adaptados e
instalam ou empacotam o projeto original. A documentação em `docs/` também é a do
Strata.

## Licença

MIT. Copyright (c) 2026 LGSE Ltd. Veja [LICENSE](LICENSE) e
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
