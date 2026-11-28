<p align="center"><img alt="Cyndaquil" src="docs/cyndaquil-icon.png" width="160"></p>

<h1 align="center">Cyndaquil</h1>

<p align="center"><b>Firmware livre para o Radtel RT-950 Pro</b>, feito a partir do <a href="https://github.com/FerriteFW/ferrite">Ferrite</a>.</p>

> **Build não oficial.** Cyndaquil é um fork do Ferrite mantido por Galeno Garbe. Não é uma versão do Ferrite e
> **não tem suporte do projeto Ferrite**: dúvidas e bugs do Cyndaquil vêm para este repositório, não para o Ferrite.
> Guarde o seu backup.

*English: Cyndaquil is an unofficial firmware for the Radtel RT-950 Pro, built from Ferrite and not supported by the
Ferrite project. Issues for this build belong here.*

## O que muda em relação ao Ferrite 0.9.8

- **Waterfall do band scope maior e com gradiente**: 26 linhas de histórico (antes 12), 16 tons de cor (de preto e
  azul a amarelo e vermelho, de -130 a -40 dBm) e uma legenda de cores sob a escala. Ligado por padrão.
- **Marine DSC (MENU 0 4 6)**: com um slot no canal 70 (156,525 MHz), as chamadas DSC entram no event log; um alerta
  de socorro abre a tela **DSC DISTRESS** (natureza, posição, MMSI, hora UTC). Desligado por padrão.
- **Dados do dono (MENU 0 7 0)**: indicativo, nome, telefone e e-mail, editados no próprio rádio. Depois do logo,
  o cartão com esses dados aparece por 3 s (qualquer tecla pula), para quem achar o rádio saber de quem é. Liga e
  desliga em MENU 0 7 3 3; ligado por padrão.
- **Interface em português (MENU 0 7 3 4)**: menus, avisos, alertas e textos de ajuda em português, com o jargão de
  rádio mantido em inglês ([glossário](docs/glossario-pt.md)). Português é o padrão; English continua disponível, e
  a primeira página do setup já pergunta o idioma (▲▼ troca na hora).
- **Identidade própria**: nome Cyndaquil no About, no boot, no terminal e no status APRS; ícone próprio no boot.
- Pequenas correções de documentação e de CI.

As correções que também servem ao Ferrite foram propostas a ele:
[#291](https://github.com/FerriteFW/ferrite/issues/291),
[#292](https://github.com/FerriteFW/ferrite/issues/292),
[#295](https://github.com/FerriteFW/ferrite/issues/295).

Todo o resto (slots A/B/C, canais e zonas, APRS, FM, HF, GPS, alertas de tempo, terminal) é o do Ferrite: veja o
[guia do Ferrite](https://github.com/FerriteFW/docs) para o uso do rádio.

## Instalar

1. **Faça o backup completo do rádio** antes de tudo. O jeito mais simples é o
   [Ferrite Console](https://github.com/FerriteFW/console/releases) (Install faz o backup primeiro e só segue depois
   que você salva o arquivo). Guarde esse arquivo: é a sua volta ao firmware de fábrica.
2. Baixe o `cyndaquil-VERSÃO.ffw` em [Releases](https://github.com/galenoferreira/cyndaquil/releases).
3. No Ferrite Console: **Install › Advanced** (ou Firmware Update), marque **"Allow unsigned files"** e escolha o
   arquivo. Pelo cabo, com o backup: `.venv/bin/python tools/flash.py PORTA cyndaquil-VERSÃO.ffw --backup backup.bin --dev-unsigned`.
4. O About (MENU 0 9 8) mostra a versão do release (por exemplo `v0.9.8-5`) e o commit, ao lado de "Não oficial"
   ("Unofficial" em inglês).

Voltar ao firmware de fábrica: **Back to stock** no Ferrite Console, com o seu backup.

Os builds do Cyndaquil não são assinados pela chave do Ferrite; por isso o "Allow unsigned files".

## Segurança

Herdada do Ferrite: o transmissor é mantido desligado antes de tudo no power-on; a calibração de fábrica e a área de
update do bootloader nunca são gravadas; os limites de transmissão (bandas, potência, timeout, bateria) são checados
no próprio firmware.

## Desenvolvimento

Build, testes e simulador: [DEVELOPING.md](DEVELOPING.md). Resumo: `just setup` uma vez, `just test`, `cargo simw`
(o simulador abre em escala 2x; `cargo simw -- --scale 1` para o tamanho real), `just image tx` para a imagem.

## Contribuir

Issues e sugestões aqui no repositório: [CONTRIBUTING.md](CONTRIBUTING.md). Uma correção que também vale para o
Ferrite deve ir também para ele, como issue, para que todos os usuários recebam.

## Licença e créditos

- Código sob [PolyForm Noncommercial 1.0.0](LICENSE.md): uso **não comercial** apenas. Não venda o Cyndaquil, nem o
  instale em rádios à venda.
- `Required Notice: Copyright 2026 Alex Harvey (https://ferritefw.dev)`: o Ferrite, base deste firmware.
- Mudanças do Cyndaquil: copyright 2026 Galeno Garbe, sob a mesma licença. Detalhes em [NOTICE.md](NOTICE.md).
- Código de terceiros (crates, fontes): [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
- "Ferrite" e o logo do Ferrite são do FerriteFW ([TRADEMARKS.md](TRADEMARKS.md)); o Cyndaquil não usa o logo.
- "Cyndaquil" é usado aqui só como nome deste projeto, sem relação com a Nintendo, a Game Freak ou The Pokémon
  Company. O ícone é um desenho original.
