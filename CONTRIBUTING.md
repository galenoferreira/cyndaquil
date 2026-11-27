# Contribuir com o Cyndaquil

Issues são a forma mais útil de ajudar: bugs, ideias e correções.

## Bugs

- O que você fez, o que aconteceu, o que esperava.
- A linha de versão do About (MENU 0 9 8), por exemplo `Cyndaquil 0.9.8 682c3de`.
- Se testou no rádio, no simulador (`cargo simw`) ou nos dois.

## Correções e ideias

- Descreva a correção num issue, com o diff se tiver. Pull requests pequenos e focados também são bem-vindos.
- Diga como verificou: `just test`, `just lint`, o simulador, ou um rádio e qual build.
- **Correção que também vale para o Ferrite?** Abra também um issue no Ferrite
  (https://github.com/FerriteFW/ferrite/issues/new?template=fix.yml): assim todos os usuários recebem, e este fork
  fica mais perto do original.

## Nunca inclua

Nada do firmware de fábrica do rádio, do patch SSB, gravações ou dumps de flash, nem código sob licença incompatível
com a PolyForm Noncommercial (como GPL).

## Regras de segurança do código

- Nunca grave a calibração (SPI 0x00F000-0x00FFFF), a área de update (0x300000 em diante) nem os option bytes do MCU.
- Código chamado por interrupção, ou por amostra ou pixel, fica na flash rápida: `tools/slowcheck.py` reprova o build
  se não ficar.
