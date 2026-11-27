# Notas de Lançamento / Release Notes — `v2026.11.22.0` (GeoEstabil)

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

<details>
<summary><strong id="ptbr">🇧🇷 Português (BR) — Marco Inicial `v2026.11.22.0`</strong></summary><br>

**Data de Lançamento:** 22 de novembro de 2026  
**Versão Semântica (Cargo):** `2026.11.22` | **Versão Empacotada:** `2026.11.22.0`  
**Autor:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)

## Novidades Principais

1. **Estabilidade Visual e Eliminação de Oscilações:**
   * Aperfeiçoamento da resposta visual de todos os botões, abas e controles interativos da interface gráfica.
   * Eliminação completa de tremores, vibrações e oscilações nos layouts vizinhos durante o deslocamento do cursor do mouse.
2. **Otimização de Memória de Vídeo e Fluidez do Sistema:**
   * Otimização integral do pipeline gráfico para operar com consumo reduzido de memória de vídeo da GPU.
   * Eliminação de travamentos, lentidão e congelamentos de tela mesmo com múltiplos aplicativos e janelas abertas no Windows.
3. **Manual de Instruções Completo e Documentação CLI:**
   * Documentação bilíngue exaustiva cobrindo todas as 5 abas operacionais, parâmetros de solo, taludes e muros de contenção.
   * Roteiro completo de utilização de todos os comandos do utilitário de terminal (`geoestabil-cli`), com sintaxe e exemplos práticos.
4. **Consistência de Empacotamento e Distribuição:**
   * Sincronização automatizada e padronizada de manifestos da Microsoft Store, instaladores e documentação técnica do repositório.
5. **Atualização Rust Edition 2024, Organização em `library/` e Suíte Unificada:**
   * Compatibilização integral do código-fonte e do utilitário `version-editor` com **Rust Edition 2024 / Cargo 1.100.0**, migração das definições de empacotamento para `library/`, distribuição externa enxuta, capturas de tela em `images/interfaces/` e tarefa dedicada para compilação e execução unificada dos testes em `builds/suite/`.

</details>

<details>
<summary><strong id="english-us">🇺🇸 English (US) — Initial Release `v2026.11.22.0`</strong></summary><br>

**Release Date:** November 22, 2026  
**Semantic Version (Cargo):** `2026.11.22` | **Packaged Version:** `2026.11.22.0`  
**Author:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)

## Core Highlights

1. **Visual Stability and Elimination of Interface Jitter:**
   * Enhanced visual responsiveness across all buttons, tabs, and interactive controls in the graphical presentation layer.
   * Complete elimination of hover vibrations, flickering, and inadvertent layout shifts of neighboring components on mouse hover.
2. **Video Memory Optimization and System Smoothness:**
   * Full optimization of the GPU graphics pipeline to operate with minimal dedicated video memory consumption.
   * Elimination of screen freezes, lags, and display lockups even when multitasking with several applications open in Windows.
3. **Comprehensive User Manual and CLI Documentation:**
   * Exhaustive bilingual documentation covering all 5 operational workspaces, soil parameters, slopes, and retaining walls.
   * Complete operational guide for every command of the terminal utility (`geoestabil-cli`), featuring syntax and practical examples.
4. **Packaging Consistency and Distribution Integrity:**
   * Automated, standardized synchronization of Microsoft Store manifests, installers, and technical repository documentation.
5. **Rust Edition 2024 Upgrade, `library/` Organization, and Unified Test Suite:**
   * Full compatibility upgrade of the codebase and `version-editor` tool to **Rust Edition 2024 / Cargo 1.100.0**, migration of packaging definitions to `library/`, minimal external distribution, screenshots under `images/interfaces/`, and a dedicated task for unified test compilation and execution in `builds/suite/`.

</details>
