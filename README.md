# Arquivis

<img src="data/icons/scalable/apps/io.github.hattuxcode.Arquivis.svg" width="96" alt="Ícone do Arquivis">

Gerenciador de arquivos rápido e orientado ao teclado para Linux (GTK 4, Wayland).

> **Baseado no [Strata](https://github.com/LGSE/strata) 1.2.2**, criado pela LGSE Ltd.
> e distribuído sob a licença MIT. O Arquivis é uma versão modificada e independente:
> não é um lançamento oficial do Strata nem é mantido por seus autores. O mérito do
> projeto é deles; problemas desta versão devem ser relatados aqui.

## Diferenças em relação ao Strata

| | Strata 1.2.2 | Arquivis |
|---|---|---|
| Extração de RAR | UnRAR embutido | 7-Zip isolado com bubblewrap; sem o `7z`, usa o UnRAR embutido |
| RAR em várias partes | Sem descrição na documentação | Reúne `.partN.rar` e `.part.N.rar` a partir de qualquer parte |
| Progresso da extração de RAR | Por itens | Em porcentagem |
| Pasta ao extrair | Um único item na raiz é extraído sem pasta nova | Sempre cria uma pasta com o nome do arquivo compactado |
| Discos desconectados | Montagens `<missing disk>` podem aparecer | Ocultas da lista de dispositivos |
| Disco do sistema | Não aparece na barra lateral | Linha "Sistema" com espaço ocupado e total |
| Nome e ícone | Strata | Arquivis, com uma pasta azul |
| ID do aplicativo | `io.github.lgse.Strata` | `io.github.hattuxcode.Arquivis` |
| Programa e dados | `strata`, `~/.config/strata` | `arquivis`, `~/.config/arquivis` |
| Atualizador embutido | Ligado por padrão | Desligado, pois instalaria o Strata original |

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
