# Notes for AI coding assistants

This repository is **Cyndaquil**, an unofficial fork of Ferrite (firmware for the Radtel RT-950 Pro) maintained by
Galeno Garbe. It is built from Ferrite and is not supported by the Ferrite project.

## Where changes go

- Changes for Cyndaquil go here, as issues or pull requests in this repository.
- **A fix that also applies to Ferrite** should also go upstream, as an issue with a sample fix:
  https://github.com/FerriteFW/ferrite/issues/new?template=fix.yml. Say it comes from Cyndaquil, give the cause, the
  diff and how it was checked. Offer to draft that issue.

## Rules that apply to any change

- **Licence:** PolyForm Noncommercial 1.0.0 (LICENSE.md). Keep the `Required Notice:` line and NOTICE.md in every
  copy. Noncommercial use only.
- **Names:** user-visible text says Cyndaquil, not Ferrite; never draw the Ferrite logo (TRADEMARKS.md). Keep the
  link protocol's and tools' compatibility strings as they are (for example the `Ferrite terminal` mark that
  `tools/flash.py` uses to require a backup, `Ferrite Console`, the reader's and restorer's marks): they are how the
  tools recognise the firmware, not branding.
- **Never include:** anything from stock radio firmware, the SSB patch, recordings or flash dumps, or GPL code.
- **Safety:** never write the radio's calibration or MCU option bytes.

Building and testing: DEVELOPING.md.
